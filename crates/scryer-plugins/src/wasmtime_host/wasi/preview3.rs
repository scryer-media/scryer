//! WASI Preview 3: the `wasi:*@0.3.x` interfaces.
//!
//! The filesystem functions of this generation are `async`. The host answers
//! each of them the first time it is polled, because file operations of a
//! Preview 3 component run on the polling thread (see `context_builder`): a
//! guest reaches them from exports that may not suspend. Reading and writing a
//! file still needs an `async` export, for the future that ends each of them
//! (see `WasiGeneration::files_need_an_async_export`). It also means that an
//! operation, its attribution and its accounting are never interleaved with
//! another operation of the same guest, and that no write is left queued.

use std::io::{self, Seek, SeekFrom, Write};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use tokio::sync::oneshot;
use wasmtime::component::{
    Access, Accessor, FutureReader, Linker, Resource, ResourceType, Source, StreamConsumer,
    StreamReader, StreamResult,
};
use wasmtime::{AsContextMut, StoreContextMut};
use wasmtime_wasi::WasiView;
use wasmtime_wasi::filesystem::{Descriptor, WasiFilesystem, WasiFilesystemView};
use wasmtime_wasi::p3::bindings::filesystem::preopens;
use wasmtime_wasi::p3::bindings::filesystem::types::{self, HostDescriptorWithStore};
use wasmtime_wasi::p3::filesystem::FilesystemResult;

use crate::wasmtime_host::archive_filesystem_limits::{
    FileKey, FilesystemLimits, LimitsFilesystem, Root, WritePosition,
};

/// Most bytes written to a file in one go. The guest regains control between
/// writes, so its time budget is checked at least this often.
const MAX_WRITE_BYTES: usize = 1024 * 1024;

type FileResult<T> = Result<T, types::ErrorCode>;

pub(super) fn add_to_linker<T: WasiView + 'static>(linker: &mut Linker<T>) -> wasmtime::Result<()> {
    wasmtime_wasi::p3::add_to_linker(linker)
}

fn fs_result<T>(result: FilesystemResult<T>) -> wasmtime::Result<FileResult<T>> {
    match result {
        Ok(value) => Ok(Ok(value)),
        Err(error) => Ok(Err(error.downcast()?)),
    }
}

fn borrow(fd: u32) -> Resource<Descriptor> {
    Resource::new_borrow(fd)
}

/// Run `account` on the store's limits.
fn limits<T: LimitsFilesystem + 'static, R>(
    accessor: &Accessor<T>,
    account: impl FnOnce(&mut FilesystemLimits) -> R,
) -> R {
    accessor.with(|mut access| account(access.data_mut().filesystem_limits()))
}

async fn register_descriptor<T: LimitsFilesystem + 'static>(
    accessor: &Accessor<T>,
    fd: u32,
    root: Root,
) -> wasmtime::Result<()> {
    limits(accessor, |limits| limits.admit_descriptor(fd, root));
    if root == Root::Source {
        return Ok(());
    }
    let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
    let unattributed = |_| wasmtime::Error::msg("archive output descriptor attribution failed");
    let stat = fs_result(WasiFilesystem::stat(host, borrow(fd)).await)?.map_err(unattributed)?;
    if !matches!(stat.type_, types::DescriptorType::RegularFile) {
        return Ok(());
    }
    let hash =
        fs_result(WasiFilesystem::metadata_hash(host, borrow(fd)).await)?.map_err(unattributed)?;
    limits(accessor, |limits| {
        limits.admit_file(fd, (root, hash.lower, hash.upper), stat.size)
    })
}

/// Writes what a guest streams to one file, reserving the bytes of every write
/// before it is made.
struct LimitedFileWriter {
    file: Arc<std::fs::File>,
    key: FileKey,
    position: WritePosition,
    result: Option<oneshot::Sender<FileResult<()>>>,
}

impl LimitedFileWriter {
    fn finish(&mut self, result: FileResult<()>) {
        if let Some(sender) = self.result.take() {
            // The guest may have dropped the future that reports the result.
            let _ = sender.send(result);
        }
    }

    fn write_at(&self, offset: u64, bytes: &[u8]) -> io::Result<()> {
        let mut file = self.file.as_ref();
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(bytes)
    }
}

impl Drop for LimitedFileWriter {
    fn drop(&mut self) {
        self.finish(Ok(()));
    }
}

impl<D: LimitsFilesystem + 'static> StreamConsumer<D> for LimitedFileWriter {
    type Item = u8;

    fn poll_consume(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        mut store: StoreContextMut<D>,
        source: Source<'_, u8>,
        _finish: bool,
    ) -> Poll<wasmtime::Result<StreamResult>> {
        let len = source.remaining(&mut store)?.min(MAX_WRITE_BYTES);
        if len == 0 {
            // Ready for the bytes of the next write.
            return Poll::Ready(Ok(StreamResult::Completed));
        }
        // An error here ends the guest, as every refused reservation does.
        let (offset, next) = store.data_mut().filesystem_limits().admit_stream_write(
            self.key,
            self.position,
            len as u64,
        )?;
        let mut source = source.as_direct(store);
        let bytes = source.remaining()?;
        let bytes = &bytes[..len.min(bytes.len())];
        let written = bytes.len();
        if let Err(error) = self.write_at(offset, bytes) {
            self.finish(Err(error.into()));
            return Poll::Ready(Ok(StreamResult::Dropped));
        }
        source.mark_read(written);
        self.position = next;
        Poll::Ready(Ok(StreamResult::Completed))
    }
}

/// Stream `data` into the file behind `fd`, or `None` if the descriptor is not
/// one that can be written, which the original function reports.
fn limited_write<T: LimitsFilesystem + 'static>(
    mut store: StoreContextMut<'_, T>,
    fd: u32,
    data: StreamReader<u8>,
    position: WritePosition,
) -> wasmtime::Result<Result<FutureReader<FileResult<()>>, StreamReader<u8>>> {
    let ctx = store.data_mut();
    let file = match ctx.ctx().table.get(&borrow(fd))? {
        Descriptor::File(file) if !file.perms.write_not_permitted() => Arc::clone(&file.file),
        Descriptor::File(_) | Descriptor::Dir(_) => return Ok(Err(data)),
    };
    let limits = ctx.filesystem_limits();
    let Some(key) = limits.file_of(fd) else {
        return limits.deny();
    };
    let (sender, receiver) = oneshot::channel();
    data.pipe(
        &mut store,
        LimitedFileWriter {
            file,
            key,
            position,
            result: Some(sender),
        },
    )?;
    Ok(Ok(FutureReader::new(&mut store, receiver)?))
}

/// Shadow the functions through which a guest can grow a folder.
pub(super) fn add_filesystem_limits_to_linker<T: LimitsFilesystem + 'static>(
    linker: &mut Linker<T>,
) -> wasmtime::Result<()> {
    // Shadow only these functions; preserve the original resource definitions
    // and all other WASI operations.
    linker.allow_shadowing(true);
    linker
        .instance("wasi:filesystem/preopens@0.3.0")?
        .func_wrap("get-directories", |mut store, (): ()| {
            let ctx = store.data_mut();
            let directories = preopens::Host::get_directories(&mut ctx.filesystem())?;
            for (fd, name) in &directories {
                ctx.filesystem_limits().admit_preopen(fd.rep(), name);
            }
            Ok((directories,))
        })?;

    let mut filesystem = linker.instance("wasi:filesystem/types@0.3.0")?;
    filesystem.func_wrap_concurrent(
        "[method]descriptor.open-at",
        |accessor: &Accessor<T>,
         (fd, path_flags, path, open_flags, flags): (
            Resource<Descriptor>,
            types::PathFlags,
            String,
            types::OpenFlags,
            types::DescriptorFlags,
        )| {
            Box::pin(async move {
                let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
                let root = limits(accessor, |limits| limits.root_of(fd.rep()))?;
                if open_flags.contains(types::OpenFlags::CREATE)
                    && limits(accessor, |limits| limits.entries_full(root))
                {
                    let existing =
                        WasiFilesystem::stat_at(host, borrow(fd.rep()), path_flags, path.clone())
                            .await;
                    if existing.is_err() {
                        return limits(accessor, |limits| limits.deny());
                    }
                }
                let result = fs_result(
                    WasiFilesystem::open_at(host, fd, path_flags, path, open_flags, flags).await,
                )?;
                if let Ok(opened) = &result {
                    register_descriptor(accessor, opened.rep(), root).await?;
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_concurrent(
        "[method]descriptor.set-size",
        |accessor: &Accessor<T>, (fd, size): (Resource<Descriptor>, u64)| {
            Box::pin(async move {
                let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
                let id = fd.rep();
                limits(accessor, |limits| limits.descriptor_write(id, 0, size))?;
                let result = fs_result(WasiFilesystem::set_size(host, fd, size).await)?;
                if result.is_ok() {
                    limits(accessor, |limits| limits.resized(id, size));
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_concurrent(
        "[method]descriptor.create-directory-at",
        |accessor: &Accessor<T>, (fd, path): (Resource<Descriptor>, String)| {
            Box::pin(async move {
                let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
                let root = limits(accessor, |limits| limits.root_of(fd.rep()))?;
                if limits(accessor, |limits| limits.directories_full(root)) {
                    let existing = WasiFilesystem::stat_at(
                        host,
                        borrow(fd.rep()),
                        types::PathFlags::empty(),
                        path.clone(),
                    )
                    .await;
                    if existing.is_err() {
                        return limits(accessor, |limits| limits.deny());
                    }
                }
                let result = fs_result(WasiFilesystem::create_directory_at(host, fd, path).await)?;
                if result.is_ok() {
                    limits(accessor, |limits| limits.count_directory(root));
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap(
        "[method]descriptor.write-via-stream",
        |mut store: StoreContextMut<'_, T>,
         (fd, data, offset): (Resource<Descriptor>, StreamReader<u8>, u64)| {
            let position = WritePosition::Offset(offset);
            let result = match limited_write(store.as_context_mut(), fd.rep(), data, position)? {
                Ok(result) => result,
                Err(data) => WasiFilesystem::write_via_stream(
                    Access::<_, WasiFilesystem>::new(store.as_context_mut(), T::filesystem),
                    fd,
                    data,
                    offset,
                )?,
            };
            Ok((result,))
        },
    )?;
    filesystem.func_wrap(
        "[method]descriptor.append-via-stream",
        |mut store: StoreContextMut<'_, T>,
         (fd, data): (Resource<Descriptor>, StreamReader<u8>)| {
            let position = WritePosition::End;
            let result = match limited_write(store.as_context_mut(), fd.rep(), data, position)? {
                Ok(result) => result,
                Err(data) => WasiFilesystem::append_via_stream(
                    Access::<_, WasiFilesystem>::new(store.as_context_mut(), T::filesystem),
                    fd,
                    data,
                )?,
            };
            Ok((result,))
        },
    )?;
    filesystem.resource(
        "descriptor",
        ResourceType::host::<Descriptor>(),
        |mut store, id| {
            let ctx = store.data_mut();
            ctx.filesystem_limits().forget_descriptor(id);
            types::HostDescriptor::drop(&mut ctx.filesystem(), Resource::new_own(id))?;
            Ok(())
        },
    )?;
    filesystem.func_wrap_concurrent(
        "[method]descriptor.rename-at",
        |accessor: &Accessor<T>,
         (from, old_path, to, new_path): (
            Resource<Descriptor>,
            String,
            Resource<Descriptor>,
            String,
        )| {
            Box::pin(async move {
                let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
                let shared = limits(accessor, |limits| limits.shared_root(from.rep(), to.rep()));
                if shared.is_none() {
                    return Ok((Err(types::ErrorCode::NotPermitted),));
                }
                Ok((fs_result(
                    WasiFilesystem::rename_at(host, from, old_path, to, new_path).await,
                )?,))
            })
        },
    )?;
    filesystem.func_wrap_concurrent(
        "[method]descriptor.link-at",
        |accessor: &Accessor<T>,
         (from, flags, old_path, to, new_path): (
            Resource<Descriptor>,
            types::PathFlags,
            String,
            Resource<Descriptor>,
            String,
        )| {
            Box::pin(async move {
                let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
                let shared = limits(accessor, |limits| limits.shared_root(from.rep(), to.rep()));
                let Some(root) = shared else {
                    return Ok((Err(types::ErrorCode::NotPermitted),));
                };
                limits(accessor, |limits| limits.entry_capacity(root))?;
                let result = fs_result(
                    WasiFilesystem::link_at(host, from, flags, old_path, to, new_path).await,
                )?;
                if result.is_ok() {
                    limits(accessor, |limits| limits.count_entry(root));
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_concurrent(
        "[method]descriptor.symlink-at",
        |accessor: &Accessor<T>,
         (fd, source, destination): (Resource<Descriptor>, String, String)| {
            Box::pin(async move {
                let host = &accessor.with_getter::<WasiFilesystem>(T::filesystem);
                let root = limits(accessor, |limits| -> wasmtime::Result<Root> {
                    let root = limits.root_of(fd.rep())?;
                    limits.admit_symlink(root, source.len())?;
                    Ok(root)
                })?;
                let result =
                    fs_result(WasiFilesystem::symlink_at(host, fd, source, destination).await)?;
                if result.is_ok() {
                    limits(accessor, |limits| limits.count_entry(root));
                }
                Ok((result,))
            })
        },
    )?;
    linker.allow_shadowing(false);
    Ok(())
}
