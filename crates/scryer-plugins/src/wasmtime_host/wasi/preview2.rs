//! WASI Preview 2: the `wasi:*@0.2.x` interfaces.

use wasmtime::component::{Linker, Resource, ResourceType};
use wasmtime_wasi::WasiView;
use wasmtime_wasi::filesystem::{Descriptor, WasiFilesystemView};
use wasmtime_wasi::p2::bindings::filesystem::{preopens, types};
use wasmtime_wasi::p2::bindings::io::streams;
use wasmtime_wasi::p2::pipe::MemoryInputPipe;
use wasmtime_wasi::p2::{DynInputStream, DynOutputStream, FsResult, StreamResult};

use crate::wasmtime_host::archive_filesystem_limits::{
    FileKey, LimitsFilesystem, Root, StreamPosition, WritePosition,
};

/// The capped in-memory output. It implements the output stream of both this
/// generation and the `AsyncWrite` that Preview 3 writes to.
pub(super) type OutputPipe = wasmtime_wasi::p2::pipe::MemoryOutputPipe;

/// A standard input with nothing in it, readable by both generations.
pub(super) fn empty_input() -> MemoryInputPipe {
    MemoryInputPipe::new(Vec::<u8>::new())
}

pub(super) fn add_to_linker<T: WasiView + 'static>(linker: &mut Linker<T>) -> wasmtime::Result<()> {
    wasmtime_wasi::p2::add_to_linker_async(linker)
}

fn fs_result<T>(result: FsResult<T>) -> wasmtime::Result<Result<T, types::ErrorCode>> {
    match result {
        Ok(value) => Ok(Ok(value)),
        Err(error) => Ok(Err(error.downcast()?)),
    }
}

fn stream_result<T: WasiView, R>(
    ctx: &mut T,
    result: StreamResult<R>,
) -> wasmtime::Result<Result<R, streams::StreamError>> {
    match result {
        Ok(value) => Ok(Ok(value)),
        Err(error) => Ok(Err(streams::Host::convert_stream_error(
            ctx.ctx().table,
            error,
        )?)),
    }
}

async fn settle_file_streams<T: LimitsFilesystem>(
    ctx: &mut T,
    file: FileKey,
) -> wasmtime::Result<()> {
    let streams: Vec<u32> = ctx
        .filesystem_limits()
        .streams
        .iter()
        .filter_map(|(id, position)| (position.file == file).then_some(*id))
        .collect();
    settle_stream_ids(ctx, streams).await
}

/// Wait for every file write still queued on an open output stream.
pub(super) async fn settle_filesystem_writes<T: LimitsFilesystem>(
    ctx: &mut T,
) -> wasmtime::Result<()> {
    let streams = ctx.filesystem_limits().streams.keys().copied().collect();
    settle_stream_ids(ctx, streams).await
}

async fn settle_stream_ids<T: LimitsFilesystem>(
    ctx: &mut T,
    streams: Vec<u32>,
) -> wasmtime::Result<()> {
    for id in streams {
        ctx.ctx()
            .table
            .get_mut(&Resource::<DynOutputStream>::new_borrow(id))?
            .write_ready()
            .await
            .map_err(|_| {
                wasmtime::Error::msg("archive output stream failed while settling file writes")
            })?;
    }
    Ok(())
}

async fn settle_descriptor<T: LimitsFilesystem>(ctx: &mut T, fd: u32) -> wasmtime::Result<()> {
    if let Some(file) = ctx.filesystem_limits().file_of(fd) {
        settle_file_streams(ctx, file).await?;
    }
    Ok(())
}

async fn settle_stream<T: LimitsFilesystem>(ctx: &mut T, stream: u32) -> wasmtime::Result<()> {
    if let Some(position) = ctx.filesystem_limits().streams.get(&stream).copied() {
        settle_file_streams(ctx, position.file).await?;
    }
    Ok(())
}

async fn attributed_stat<T: LimitsFilesystem>(
    ctx: &mut T,
    fd: u32,
) -> wasmtime::Result<types::DescriptorStat> {
    fs_result(types::HostDescriptor::stat(&mut ctx.filesystem(), Resource::new_borrow(fd)).await)?
        .map_err(|_| wasmtime::Error::msg("archive output descriptor attribution failed"))
}

async fn register_descriptor<T: LimitsFilesystem>(
    ctx: &mut T,
    fd: u32,
    root: Root,
) -> wasmtime::Result<()> {
    ctx.filesystem_limits().admit_descriptor(fd, root);
    if root == Root::Source {
        return Ok(());
    }
    let mut stat = attributed_stat(ctx, fd).await?;
    if stat.type_ != types::DescriptorType::RegularFile {
        return Ok(());
    }
    let hash = fs_result(
        types::HostDescriptor::metadata_hash(&mut ctx.filesystem(), Resource::new_borrow(fd)).await,
    )?
    .map_err(|_| wasmtime::Error::msg("archive output descriptor attribution failed"))?;
    let file = (root, hash.lower, hash.upper);
    // Native nonblocking writes may still be queued. Settle this inode before
    // a metadata refresh can lower the admitted logical EOF used by append.
    if ctx
        .filesystem_limits()
        .streams
        .values()
        .any(|position| position.file == file)
    {
        settle_file_streams(ctx, file).await?;
        stat = attributed_stat(ctx, fd).await?;
    }
    ctx.filesystem_limits().admit_file(fd, file, stat.size)
}

fn register_stream<T: LimitsFilesystem>(
    ctx: &mut T,
    fd: u32,
    stream: u32,
    position: WritePosition,
) -> wasmtime::Result<()> {
    let limits = ctx.filesystem_limits();
    let Some(file) = limits.file_of(fd) else {
        return limits.deny();
    };
    limits
        .streams
        .insert(stream, StreamPosition { file, position });
    Ok(())
}

async fn splice<T: LimitsFilesystem>(
    ctx: &mut T,
    dst: Resource<DynOutputStream>,
    src: Resource<DynInputStream>,
    len: u64,
) -> wasmtime::Result<Result<u64, streams::StreamError>> {
    settle_stream(ctx, dst.rep()).await?;
    let permit = match streams::HostOutputStream::check_write(
        ctx.ctx().table,
        Resource::new_borrow(dst.rep()),
    ) {
        Ok(value) => value,
        Err(error) => return stream_result(ctx, Err(error)),
    };
    let len = len.min(permit);
    if len == 0 {
        return Ok(Ok(0));
    }
    let data = match streams::HostInputStream::read(ctx.ctx().table, src, len) {
        Ok(value) => value,
        Err(error) => return stream_result(ctx, Err(error)),
    };
    let count = data.len() as u64;
    if count == 0 {
        return Ok(Ok(0));
    }
    // Read under the existing permit, then reserve only bytes actually returned.
    // A short read or EOF must not consume a requested transfer's full size.
    ctx.filesystem_limits().stream_write(dst.rep(), count)?;
    let result = streams::HostOutputStream::write(ctx.ctx().table, dst, data).map(|()| count);
    stream_result(ctx, result)
}

async fn blocking_splice<T: LimitsFilesystem>(
    ctx: &mut T,
    dst: Resource<DynOutputStream>,
    src: Resource<DynInputStream>,
    len: u64,
) -> wasmtime::Result<Result<u64, streams::StreamError>> {
    settle_stream(ctx, dst.rep()).await?;
    let permit = match ctx
        .ctx()
        .table
        .get_mut(&Resource::<DynOutputStream>::new_borrow(dst.rep()))?
        .write_ready()
        .await
    {
        Ok(value) => value as u64,
        Err(error) => return stream_result(ctx, Err(error)),
    };
    let len = len.min(permit);
    if len == 0 {
        return Ok(Ok(0));
    }
    let data = match streams::HostInputStream::blocking_read(ctx.ctx().table, src, len).await {
        Ok(value) => value,
        Err(error) => return stream_result(ctx, Err(error)),
    };
    let count = data.len() as u64;
    if count == 0 {
        return Ok(Ok(0));
    }
    ctx.filesystem_limits().stream_write(dst.rep(), count)?;
    let result = ctx
        .ctx()
        .table
        .get_mut(&dst)?
        .blocking_write_and_flush(data.into())
        .await
        .map(|()| count);
    stream_result(ctx, result)
}

/// Shadow the functions through which a guest can grow a folder.
pub(super) fn add_filesystem_limits_to_linker<T: LimitsFilesystem + 'static>(
    linker: &mut Linker<T>,
) -> wasmtime::Result<()> {
    // WASI resolves compatible earlier 0.2.x imports against this namespace.
    // Shadow only these functions; preserve the original resource definitions
    // and all other WASI operations.
    linker.allow_shadowing(true);
    linker
        .instance("wasi:filesystem/preopens@0.2.12")?
        .func_wrap("get-directories", |mut store, (): ()| {
            let ctx = store.data_mut();
            let directories = preopens::Host::get_directories(&mut ctx.filesystem())?;
            for (fd, name) in &directories {
                ctx.filesystem_limits().admit_preopen(fd.rep(), name);
            }
            Ok((directories,))
        })?;

    let mut filesystem = linker.instance("wasi:filesystem/types@0.2.12")?;
    filesystem.func_wrap_async(
        "[method]descriptor.open-at",
        |mut store,
         (fd, path_flags, path, open_flags, flags): (
            Resource<Descriptor>,
            types::PathFlags,
            String,
            types::OpenFlags,
            types::DescriptorFlags,
        )| {
            Box::new(async move {
                let ctx = store.data_mut();
                let root = ctx.filesystem_limits().root_of(fd.rep())?;
                if open_flags.contains(types::OpenFlags::CREATE)
                    && ctx.filesystem_limits().entries_full(root)
                {
                    let existing = types::HostDescriptor::stat_at(
                        &mut ctx.filesystem(),
                        Resource::new_borrow(fd.rep()),
                        path_flags,
                        path.clone(),
                    )
                    .await;
                    if existing.is_err() {
                        return ctx.filesystem_limits().deny();
                    }
                }
                let result = fs_result(
                    types::HostDescriptor::open_at(
                        &mut ctx.filesystem(),
                        fd,
                        path_flags,
                        path,
                        open_flags,
                        flags,
                    )
                    .await,
                )?;
                if let Ok(opened) = &result {
                    register_descriptor(ctx, opened.rep(), root).await?;
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_async(
        "[method]descriptor.write",
        |mut store, (fd, data, offset): (Resource<Descriptor>, Vec<u8>, u64)| {
            Box::new(async move {
                let ctx = store.data_mut();
                let id = fd.rep();
                settle_descriptor(ctx, id).await?;
                ctx.filesystem_limits()
                    .descriptor_write(id, offset, data.len() as u64)?;
                let result = fs_result(
                    types::HostDescriptor::write(&mut ctx.filesystem(), fd, data, offset).await,
                )?;
                if let Ok(count) = result {
                    ctx.filesystem_limits()
                        .wrote_through(id, offset.saturating_add(count));
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_async(
        "[method]descriptor.set-size",
        |mut store, (fd, size): (Resource<Descriptor>, u64)| {
            Box::new(async move {
                let ctx = store.data_mut();
                let id = fd.rep();
                settle_descriptor(ctx, id).await?;
                ctx.filesystem_limits().descriptor_write(id, 0, size)?;
                let result = fs_result(
                    types::HostDescriptor::set_size(&mut ctx.filesystem(), fd, size).await,
                )?;
                if result.is_ok() {
                    ctx.filesystem_limits().resized(id, size);
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_async(
        "[method]descriptor.create-directory-at",
        |mut store, (fd, path): (Resource<Descriptor>, String)| {
            Box::new(async move {
                let ctx = store.data_mut();
                let root = ctx.filesystem_limits().root_of(fd.rep())?;
                if ctx.filesystem_limits().directories_full(root) {
                    let existing = types::HostDescriptor::stat_at(
                        &mut ctx.filesystem(),
                        Resource::new_borrow(fd.rep()),
                        types::PathFlags::empty(),
                        path.clone(),
                    )
                    .await;
                    if existing.is_err() {
                        return ctx.filesystem_limits().deny();
                    }
                }
                let result = fs_result(
                    types::HostDescriptor::create_directory_at(&mut ctx.filesystem(), fd, path)
                        .await,
                )?;
                if result.is_ok() {
                    ctx.filesystem_limits().count_directory(root);
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap(
        "[method]descriptor.write-via-stream",
        |mut store, (fd, offset): (Resource<Descriptor>, u64)| {
            let ctx = store.data_mut();
            let id = fd.rep();
            let result = fs_result(types::HostDescriptor::write_via_stream(
                &mut ctx.filesystem(),
                fd,
                offset,
            ))?;
            if let Ok(stream) = &result {
                register_stream(ctx, id, stream.rep(), WritePosition::Offset(offset))?;
            }
            Ok((result,))
        },
    )?;
    filesystem.func_wrap(
        "[method]descriptor.append-via-stream",
        |mut store, (fd,): (Resource<Descriptor>,)| {
            let ctx = store.data_mut();
            let id = fd.rep();
            let result = fs_result(types::HostDescriptor::append_via_stream(
                &mut ctx.filesystem(),
                fd,
            ))?;
            if let Ok(stream) = &result {
                register_stream(ctx, id, stream.rep(), WritePosition::End)?;
            }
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
    filesystem.func_wrap_async(
        "[method]descriptor.rename-at",
        |mut store,
         (from, old_path, to, new_path): (
            Resource<Descriptor>,
            String,
            Resource<Descriptor>,
            String,
        )| {
            Box::new(async move {
                let ctx = store.data_mut();
                if ctx
                    .filesystem_limits()
                    .shared_root(from.rep(), to.rep())
                    .is_none()
                {
                    return Ok((Err(types::ErrorCode::NotPermitted),));
                }
                Ok((fs_result(
                    types::HostDescriptor::rename_at(
                        &mut ctx.filesystem(),
                        from,
                        old_path,
                        to,
                        new_path,
                    )
                    .await,
                )?,))
            })
        },
    )?;
    filesystem.func_wrap_async(
        "[method]descriptor.link-at",
        |mut store,
         (from, flags, old_path, to, new_path): (
            Resource<Descriptor>,
            types::PathFlags,
            String,
            Resource<Descriptor>,
            String,
        )| {
            Box::new(async move {
                let ctx = store.data_mut();
                let Some(root) = ctx.filesystem_limits().shared_root(from.rep(), to.rep()) else {
                    return Ok((Err(types::ErrorCode::NotPermitted),));
                };
                ctx.filesystem_limits().entry_capacity(root)?;
                let result = fs_result(
                    types::HostDescriptor::link_at(
                        &mut ctx.filesystem(),
                        from,
                        flags,
                        old_path,
                        to,
                        new_path,
                    )
                    .await,
                )?;
                if result.is_ok() {
                    ctx.filesystem_limits().count_entry(root);
                }
                Ok((result,))
            })
        },
    )?;
    filesystem.func_wrap_async(
        "[method]descriptor.symlink-at",
        |mut store, (fd, source, destination): (Resource<Descriptor>, String, String)| {
            Box::new(async move {
                let ctx = store.data_mut();
                let root = ctx.filesystem_limits().root_of(fd.rep())?;
                ctx.filesystem_limits().admit_symlink(root, source.len())?;
                let result = fs_result(
                    types::HostDescriptor::symlink_at(
                        &mut ctx.filesystem(),
                        fd,
                        source,
                        destination,
                    )
                    .await,
                )?;
                if result.is_ok() {
                    ctx.filesystem_limits().count_entry(root);
                }
                Ok((result,))
            })
        },
    )?;

    let mut io = linker.instance("wasi:io/streams@0.2.12")?;
    io.func_wrap_async(
        "[method]output-stream.write",
        |mut store, (stream, data): (Resource<DynOutputStream>, Vec<u8>)| {
            Box::new(async move {
                let ctx = store.data_mut();
                settle_stream(ctx, stream.rep()).await?;
                ctx.filesystem_limits()
                    .stream_write(stream.rep(), data.len() as u64)?;
                let result = streams::HostOutputStream::write(ctx.ctx().table, stream, data);
                Ok((stream_result(ctx, result)?,))
            })
        },
    )?;
    io.func_wrap_async(
        "[method]output-stream.blocking-write-and-flush",
        |mut store, (stream, data): (Resource<DynOutputStream>, Vec<u8>)| {
            Box::new(async move {
                let ctx = store.data_mut();
                settle_stream(ctx, stream.rep()).await?;
                ctx.filesystem_limits()
                    .stream_write(stream.rep(), data.len() as u64)?;
                let result = streams::HostOutputStream::blocking_write_and_flush(
                    ctx.ctx().table,
                    stream,
                    data,
                )
                .await;
                Ok((stream_result(ctx, result)?,))
            })
        },
    )?;
    io.func_wrap_async(
        "[method]output-stream.write-zeroes",
        |mut store, (stream, len): (Resource<DynOutputStream>, u64)| {
            Box::new(async move {
                let ctx = store.data_mut();
                settle_stream(ctx, stream.rep()).await?;
                ctx.filesystem_limits().stream_write(stream.rep(), len)?;
                let result = streams::HostOutputStream::write_zeroes(ctx.ctx().table, stream, len);
                Ok((stream_result(ctx, result)?,))
            })
        },
    )?;
    io.func_wrap_async(
        "[method]output-stream.blocking-write-zeroes-and-flush",
        |mut store, (stream, len): (Resource<DynOutputStream>, u64)| {
            Box::new(async move {
                let ctx = store.data_mut();
                settle_stream(ctx, stream.rep()).await?;
                ctx.filesystem_limits().stream_write(stream.rep(), len)?;
                let result = streams::HostOutputStream::blocking_write_zeroes_and_flush(
                    ctx.ctx().table,
                    stream,
                    len,
                )
                .await;
                Ok((stream_result(ctx, result)?,))
            })
        },
    )?;
    io.func_wrap_async(
        "[method]output-stream.splice",
        |mut store, (dst, src, len): (Resource<DynOutputStream>, Resource<DynInputStream>, u64)| {
            Box::new(async move {
                let ctx = store.data_mut();
                Ok((splice(ctx, dst, src, len).await?,))
            })
        },
    )?;
    io.func_wrap_async(
        "[method]output-stream.blocking-splice",
        |mut store, (dst, src, len): (Resource<DynOutputStream>, Resource<DynInputStream>, u64)| {
            Box::new(async move {
                let ctx = store.data_mut();
                Ok((blocking_splice(ctx, dst, src, len).await?,))
            })
        },
    )?;
    io.resource_async(
        "output-stream",
        ResourceType::host::<DynOutputStream>(),
        |mut store, id| {
            Box::new(async move {
                let ctx = store.data_mut();
                ctx.filesystem_limits().streams.remove(&id);
                streams::HostOutputStream::drop(ctx.ctx().table, Resource::new_own(id)).await?;
                Ok(())
            })
        },
    )?;
    linker.allow_shadowing(false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    use scryer_plugin_sdk::ArchiveExtractionLimits;
    use wasmtime_wasi::{WasiCtx, WasiCtxView};

    use crate::wasmtime_host::archive_filesystem_limits::FilesystemLimits;

    struct Guest {
        table: wasmtime::component::ResourceTable,
        wasi: WasiCtx,
        filesystem_limits: FilesystemLimits,
    }

    impl WasiView for Guest {
        fn ctx(&mut self) -> WasiCtxView<'_> {
            WasiCtxView {
                ctx: &mut self.wasi,
                table: &mut self.table,
            }
        }
    }

    impl LimitsFilesystem for Guest {
        fn filesystem_limits(&mut self) -> &mut FilesystemLimits {
            &mut self.filesystem_limits
        }
    }

    fn quota() -> FilesystemLimits {
        FilesystemLimits::new(ArchiveExtractionLimits {
            max_output_bytes: 8,
            max_scratch_bytes: 4,
            max_entries: 2,
            max_directories: 1,
            ..Default::default()
        })
    }

    async fn linked_filesystem_fixture() -> (
        wasmtime::Store<Guest>,
        wasmtime::component::Instance,
        tempfile::TempDir,
        tempfile::TempDir,
    ) {
        use wasmtime::component::{Component, ResourceTable};
        let engine = crate::wasmtime_host::engine::shared_async_engine();
        // Re-export the actual WASI imports. This exercises linker overrides
        // and compatible old interface versions without a guest decoder.
        let wasm = wat::parse_str(r#"(component
          (import "wasi:filesystem/types@0.2.0" (instance $fs
            (export "descriptor" (type $fd (sub resource)))
            (type $err (enum "access" "would-block" "already" "bad-descriptor" "busy" "deadlock" "quota" "exist" "file-too-large" "illegal-byte-sequence" "in-progress" "interrupted" "invalid" "io" "is-directory" "loop" "too-many-links" "message-size" "name-too-long" "no-device" "no-entry" "no-lock" "insufficient-memory" "insufficient-space" "not-directory" "not-empty" "not-recoverable" "unsupported" "no-tty" "no-such-device" "overflow" "not-permitted" "pipe" "read-only" "invalid-seek" "text-file-busy" "cross-device"))
            (export "error-code" (type $errX (eq $err)))
            (export "[method]descriptor.write" (func (param "self" (borrow $fd)) (param "buffer" (list u8)) (param "offset" u64) (result (result u64 (error $errX)))))
            (export "[method]descriptor.set-size" (func (param "self" (borrow $fd)) (param "size" u64) (result (result (error $errX)))))
          ))
          (alias export $fs "descriptor" (type $fd))
          (alias export $fs "error-code" (type $err))
          (export $fdX "descriptor" (type $fd))
          (export $errX "error-code" (type $err))
          (alias export $fs "[method]descriptor.write" (func $write))
          (alias export $fs "[method]descriptor.set-size" (func $size))
          (core module $memory
            (memory (export "memory") 1)
            (global $bump (mut i32) (i32.const 1024))
            (func (export "realloc") (param i32 i32 i32 i32) (result i32)
              (local $ptr i32)
              (local.set $ptr (global.get $bump))
              (global.set $bump (i32.add (global.get $bump) (local.get 3)))
              (local.get $ptr)))
          (core instance $mem (instantiate $memory))
          (alias core export $mem "memory" (core memory $memory))
          (alias core export $mem "realloc" (core func $realloc))
          (core func $write-low (canon lower (func $write) (memory $memory) (realloc $realloc)))
          (core func $size-low (canon lower (func $size) (memory $memory)))
          (core func $drop (canon resource.drop $fd))
          (core module $bridge
            (import "fs" "write" (func $write (param i32 i32 i32 i64 i32)))
            (import "fs" "size" (func $size (param i32 i64 i32)))
            (import "fs" "drop" (func $drop (param i32)))
            (func (export "write") (param i32 i32 i32 i64) (result i32)
              (call $write (local.get 0) (local.get 1) (local.get 2) (local.get 3) (i32.const 0))
              (call $drop (local.get 0))
              (i32.const 0))
            (func (export "size") (param i32 i64) (result i32)
              (call $size (local.get 0) (local.get 1) (i32.const 64))
              (call $drop (local.get 0))
              (i32.const 64)))
          (core instance $bridge (instantiate $bridge (with "fs" (instance
            (export "write" (func $write-low)) (export "size" (func $size-low)) (export "drop" (func $drop))))))
          (func (export "write") (param "self" (borrow $fdX)) (param "buffer" (list u8)) (param "offset" u64) (result (result u64 (error $errX)))
            (canon lift (core func $bridge "write") (memory $memory) (realloc $realloc)))
          (func (export "size") (param "self" (borrow $fdX)) (param "size" u64) (result (result (error $errX)))
            (canon lift (core func $bridge "size") (memory $memory)))
        )"#).unwrap();
        let component = Component::new(engine, wasm).unwrap();
        let mut linker = Linker::new(engine);
        add_to_linker(&mut linker).unwrap();
        add_filesystem_limits_to_linker(&mut linker).unwrap();
        let output = tempfile::tempdir().unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let mut builder = wasmtime_wasi::WasiCtxBuilder::new();
        builder
            .preopened_dir(
                output.path(),
                "/scryer/output",
                wasmtime_wasi::FsPerms::ReadWrite,
            )
            .unwrap();
        builder
            .preopened_dir(scratch.path(), "/tmp", wasmtime_wasi::FsPerms::ReadWrite)
            .unwrap();
        let mut store = wasmtime::Store::new(
            engine,
            Guest {
                table: ResourceTable::new(),
                wasi: builder.build(),
                filesystem_limits: quota(),
            },
        );
        store.set_epoch_deadline(crate::wasmtime_host::engine::deadline_ticks(
            std::time::Duration::from_secs(30),
        ));
        let instance = linker
            .instantiate_async(&mut store, &component)
            .await
            .unwrap();
        let directories =
            preopens::Host::get_directories(&mut store.data_mut().filesystem()).unwrap();
        for (fd, name) in directories {
            store
                .data_mut()
                .filesystem_limits
                .admit_preopen(fd.rep(), &name);
        }
        (store, instance, output, scratch)
    }

    #[tokio::test]
    async fn filesystem_quota_splice_short_reads_and_eof_charge_only_transferred_bytes() {
        use wasmtime_wasi::p2::pipe::MemoryInputPipe;
        let (mut store, _instance, output, _scratch) = linked_filesystem_fixture().await;
        let fd = fixture_file(store.data_mut(), Root::Output).await;
        let ctx = store.data_mut();
        let output_stream = types::HostDescriptor::write_via_stream(
            &mut ctx.filesystem(),
            Resource::new_borrow(fd),
            0,
        )
        .unwrap();
        let out = output_stream.rep();
        register_stream(ctx, fd, out, WritePosition::Offset(0)).unwrap();
        let input: DynInputStream = Box::new(MemoryInputPipe::new(vec![1; 3]));
        let src = ctx.table.push(input).unwrap().rep();
        assert_eq!(
            splice(
                ctx,
                Resource::new_borrow(out),
                Resource::new_borrow(src),
                4096
            )
            .await
            .unwrap()
            .unwrap(),
            3
        );
        streams::HostOutputStream::blocking_flush(&mut ctx.table, Resource::new_borrow(out))
            .await
            .unwrap();
        let second: DynInputStream = Box::new(MemoryInputPipe::new(vec![2; 5]));
        let second = ctx.table.push(second).unwrap().rep();
        assert_eq!(
            blocking_splice(
                ctx,
                Resource::new_borrow(out),
                Resource::new_borrow(second),
                4096
            )
            .await
            .unwrap()
            .unwrap(),
            5
        );
        let empty: DynInputStream = Box::new(MemoryInputPipe::new(Vec::<u8>::new()));
        let empty = ctx.table.push(empty).unwrap().rep();
        let result = blocking_splice(
            ctx,
            Resource::new_borrow(out),
            Resource::new_borrow(empty),
            4096,
        )
        .await
        .unwrap();
        assert_matches!(result, Ok(0) | Err(streams::StreamError::Closed));
        assert_eq!(ctx.filesystem_limits.bytes[0], 8);
        assert_eq!(
            ctx.filesystem_limits.streams[&out].position,
            WritePosition::Offset(8)
        );
        assert!(!ctx.filesystem_limits.denied);
        assert_eq!(
            std::fs::read(output.path().join("fixture.bin")).unwrap(),
            vec![1, 1, 1, 2, 2, 2, 2, 2]
        );
    }

    async fn fixture_file(ctx: &mut Guest, root: Root) -> u32 {
        let parent = *ctx
            .filesystem_limits
            .roots
            .iter()
            .find(|(_, value)| **value == root)
            .unwrap()
            .0;
        let file = types::HostDescriptor::open_at(
            &mut ctx.filesystem(),
            Resource::new_borrow(parent),
            types::PathFlags::empty(),
            "fixture.bin".into(),
            types::OpenFlags::CREATE,
            types::DescriptorFlags::READ | types::DescriptorFlags::WRITE,
        )
        .await
        .unwrap();
        register_descriptor(ctx, file.rep(), root).await.unwrap();
        file.rep()
    }

    #[tokio::test]
    async fn filesystem_quota_linked_old_wasi_write_stops_before_disk_growth() {
        let (mut store, instance, output, scratch) = linked_filesystem_fixture().await;
        let output_fd = fixture_file(store.data_mut(), Root::Output).await;
        let scratch_fd = fixture_file(store.data_mut(), Root::Scratch).await;
        let write = instance.get_typed_func::<(Resource<Descriptor>, Vec<u8>, u64), (Result<u64, types::ErrorCode>,)>(&mut store, "write").unwrap();
        assert_eq!(
            write
                .call_async(&mut store, (Resource::new_borrow(output_fd), vec![1; 8], 0))
                .await
                .unwrap()
                .0
                .unwrap(),
            8
        );
        assert_eq!(
            write
                .call_async(&mut store, (Resource::new_borrow(output_fd), vec![2; 8], 0))
                .await
                .unwrap()
                .0
                .unwrap(),
            8
        );
        assert_eq!(
            write
                .call_async(
                    &mut store,
                    (Resource::new_borrow(scratch_fd), vec![3; 4], 0)
                )
                .await
                .unwrap()
                .0
                .unwrap(),
            4
        );
        assert!(
            write
                .call_async(&mut store, (Resource::new_borrow(scratch_fd), vec![4], 4))
                .await
                .is_err()
        );
        assert!(store.data().filesystem_limits.denied);
        assert_eq!(
            std::fs::read(output.path().join("fixture.bin")).unwrap(),
            vec![2; 8]
        );
        assert_eq!(
            std::fs::read(scratch.path().join("fixture.bin")).unwrap(),
            vec![3; 4]
        );
    }

    #[tokio::test]
    async fn filesystem_quota_linked_preallocation_stops_before_disk_growth() {
        let (mut store, instance, output, _scratch) = linked_filesystem_fixture().await;
        let fd = fixture_file(store.data_mut(), Root::Output).await;
        let size = instance
            .get_typed_func::<(Resource<Descriptor>, u64), (Result<(), types::ErrorCode>,)>(
                &mut store, "size",
            )
            .unwrap();
        size.call_async(&mut store, (Resource::new_borrow(fd), 8))
            .await
            .unwrap()
            .0
            .unwrap();
        assert!(
            size.call_async(&mut store, (Resource::new_borrow(fd), 9))
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::metadata(output.path().join("fixture.bin"))
                .unwrap()
                .len(),
            8
        );
        assert!(store.data().filesystem_limits.denied);
    }

    #[tokio::test]
    async fn filesystem_quota_settles_queued_writes_before_size_refresh() {
        settlement_case(false).await;
    }

    #[tokio::test]
    async fn filesystem_quota_settles_all_queued_writes_before_returning_output() {
        settlement_case(true).await;
    }

    async fn settlement_case(all_streams: bool) {
        use std::future::Future;
        use tokio::io::AsyncReadExt;
        use wasmtime_wasi::p2::pipe::AsyncWriteStream;
        let (mut store, _instance, _output, _scratch) = linked_filesystem_fixture().await;
        let fd = fixture_file(store.data_mut(), Root::Output).await;
        let ctx = store.data_mut();
        let (writer, mut reader) = tokio::io::duplex(1);
        let stream: DynOutputStream = Box::new(AsyncWriteStream::new(4, writer));
        let stream = ctx.table.push(stream).unwrap().rep();
        register_stream(ctx, fd, stream, WritePosition::End).unwrap();
        ctx.filesystem_limits.stream_write(stream, 4).unwrap();
        streams::HostOutputStream::write(&mut ctx.table, Resource::new_borrow(stream), vec![1; 4])
            .unwrap();
        let settle = async {
            if all_streams {
                settle_filesystem_writes(ctx).await
            } else {
                settle_descriptor(ctx, fd).await
            }
        };
        tokio::pin!(settle);
        std::future::poll_fn(|cx| {
            assert!(settle.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
        // Draining the one-byte pipe explicitly releases the pending write;
        // no sleeps or scheduler-speed assumptions are involved.
        let mut received = [0; 4];
        tokio::time::timeout(
            std::time::Duration::from_secs(30),
            reader.read_exact(&mut received),
        )
        .await
        .unwrap()
        .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(30), settle)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(received, [1; 4]);
    }
}
