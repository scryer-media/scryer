//! Open files, as the disk service hands them out.
//!
//! A root's files are not always the operating system's: a root can be
//! served by a backend of its own, whose open file is whatever that backend
//! keeps. [`DiskFile`] is the one handle for both, so a caller reads, seeks
//! and writes without learning which it holds. [`DiskFileAsync`] is the same
//! handle for async code.
//!
//! The few callers that need the operating system's own file (to lock it, or
//! to hand it to a child process) ask with [`DiskFile::into_os_file`], which
//! a file of another backend refuses.

use std::future::Future;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::SystemTime;

use tokio::io::{AsyncRead, AsyncSeek, AsyncWrite, ReadBuf};
use tokio::task::JoinHandle;

use super::backend::{self, RawStat, SyncOutcome};
use super::{Mark, OwnerOnly};

/// An open file of a backend that is not the operating system's. One handle
/// serves several threads at once, as an operating system file does: every
/// call takes it shared, and the positioned calls leave its position alone.
pub(crate) trait BackendFile: Send + Sync + 'static {
    fn read(&self, buf: &mut [u8]) -> io::Result<usize>;
    fn write(&self, bytes: &[u8]) -> io::Result<usize>;
    fn flush(&self) -> io::Result<()>;
    fn seek(&self, to: SeekFrom) -> io::Result<u64>;
    /// Fills `buf` from `offset`. A file that ends first answers
    /// [`io::ErrorKind::UnexpectedEof`].
    fn read_exact_at(&self, buf: &mut [u8], offset: u64) -> io::Result<()>;
    fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()>;
    /// What the handle says about its own file. Never a read of a name.
    fn stat(&self) -> io::Result<RawStat>;
    fn set_len(&self, len: u64) -> io::Result<()>;
    /// Makes what was written through the handle durable.
    fn sync(&self) -> io::Result<SyncOutcome>;
    /// Narrows the file's permissions to its owner.
    fn restrict_to_owner(&self, what: OwnerOnly) -> io::Result<()>;
}

enum Repr {
    System(std::fs::File),
    Backend(Box<dyn BackendFile>),
}

/// An open file from [`super::Disk::open_blocking`]. Reads, writes and seeks
/// block: use it from a blocking thread.
pub struct DiskFile {
    repr: Repr,
}

impl std::fmt::Debug for DiskFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.repr {
            Repr::System(file) => f.debug_tuple("DiskFile").field(file).finish(),
            Repr::Backend(_) => f.debug_struct("DiskFile").finish_non_exhaustive(),
        }
    }
}

impl From<std::fs::File> for DiskFile {
    fn from(file: std::fs::File) -> Self {
        Self {
            repr: Repr::System(file),
        }
    }
}

impl DiskFile {
    // The share backend is the first caller outside tests.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn of_backend(file: Box<dyn BackendFile>) -> Self {
        Self {
            repr: Repr::Backend(file),
        }
    }

    /// The operating system's file, where this is one.
    pub fn as_os_file(&self) -> Option<&std::fs::File> {
        match &self.repr {
            Repr::System(file) => Some(file),
            Repr::Backend(_) => None,
        }
    }

    /// The operating system's own file, for a step only it can take (a
    /// lock, a child process's output). Fails for a file on any other
    /// backend.
    pub fn into_local(self) -> io::Result<std::fs::File> {
        self.into_os_file().map_err(|_| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "the file is not on a disk of the operating system's",
            )
        })
    }

    /// The operating system's file, for a caller that must lock it or hand it
    /// to another process. A file of another backend comes back as it was.
    pub fn into_os_file(self) -> Result<std::fs::File, Self> {
        match self.repr {
            Repr::System(file) => Ok(file),
            repr @ Repr::Backend(_) => Err(Self { repr }),
        }
    }

    /// Makes what was written through the handle durable.
    pub(crate) fn sync(&self) -> io::Result<SyncOutcome> {
        match &self.repr {
            Repr::System(file) => backend::settled(file),
            Repr::Backend(file) => file.sync(),
        }
    }

    /// Narrows the file's permissions to its owner, where it has an owner.
    pub(crate) fn restrict_to_owner(&self, what: OwnerOnly) -> io::Result<()> {
        match &self.repr {
            #[cfg(unix)]
            Repr::System(file) => file.set_permissions(backend::owner_only(what)),
            // Permissions here are inherited access lists, not owner modes.
            #[cfg(not(unix))]
            Repr::System(_) => {
                let _ = what;
                Ok(())
            }
            Repr::Backend(file) => file.restrict_to_owner(what),
        }
    }

    /// What the handle says about its own file. Never a read of a name.
    pub(crate) fn stat(&self) -> io::Result<RawStat> {
        match &self.repr {
            Repr::System(file) => file.metadata().map(|metadata| RawStat::of(&metadata)),
            Repr::Backend(file) => file.stat(),
        }
    }

    /// The file's length now, read from the handle.
    pub fn len(&self) -> io::Result<u64> {
        match &self.repr {
            Repr::System(file) => file.metadata().map(|metadata| metadata.len()),
            Repr::Backend(file) => file.stat().map(|stat| stat.len),
        }
    }

    /// Whether the file is empty now, read from the handle.
    pub fn is_empty(&self) -> io::Result<bool> {
        self.len().map(|len| len == 0)
    }

    /// When the file was last modified, read from the handle.
    pub fn modified(&self) -> io::Result<SystemTime> {
        match &self.repr {
            Repr::System(file) => file.metadata()?.modified(),
            Repr::Backend(file) => file
                .stat()?
                .modified
                .ok_or_else(|| io::ErrorKind::Unsupported.into()),
        }
    }

    /// The file's mark, read from the handle: no probe of a name, so it never
    /// proves a link.
    pub fn mark(&self) -> io::Result<Mark> {
        match &self.repr {
            Repr::System(file) => file.metadata().map(|metadata| Mark::of(&metadata)),
            Repr::Backend(file) => file.stat().map(|stat| Mark::of_handle(&stat)),
        }
    }

    /// The file's permissions, read from the handle; `None` where its
    /// backend keeps none.
    pub fn permissions(&self) -> io::Result<Option<std::fs::Permissions>> {
        match &self.repr {
            Repr::System(file) => file.metadata().map(|metadata| Some(metadata.permissions())),
            Repr::Backend(_) => Ok(None),
        }
    }

    /// Gives the file `permissions`. Nothing to do where its backend keeps
    /// none.
    pub fn set_permissions(&self, permissions: std::fs::Permissions) -> io::Result<()> {
        match &self.repr {
            Repr::System(file) => file.set_permissions(permissions),
            Repr::Backend(_) => Ok(()),
        }
    }

    /// Makes what was written through the handle durable, or fails. A
    /// caller that can go on without the guarantee calls
    /// [`super::Disk::finish_blocking`] and reads its outcome instead.
    pub fn sync_all(&self) -> io::Result<()> {
        match &self.repr {
            Repr::System(file) => file.sync_all(),
            Repr::Backend(file) => file.sync()?.required(),
        }
    }

    /// Cuts the file to `len` bytes, or extends it with zeros.
    pub fn set_len(&self, len: u64) -> io::Result<()> {
        match &self.repr {
            Repr::System(file) => file.set_len(len),
            Repr::Backend(file) => file.set_len(len),
        }
    }

    /// Fill `buf` from `offset`, leaving the handle's position alone. A file
    /// that ends first answers [`io::ErrorKind::UnexpectedEof`].
    pub(crate) fn read_exact_at(&self, buf: &mut [u8], offset: u64) -> io::Result<()> {
        match &self.repr {
            Repr::System(file) => backend::read_exact_at(file, buf, offset),
            Repr::Backend(file) => file.read_exact_at(buf, offset),
        }
    }

    /// Write all of `bytes` at `offset`, leaving the handle's position alone.
    pub(crate) fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()> {
        match &self.repr {
            Repr::System(file) => backend::write_all_at(file, bytes, offset),
            Repr::Backend(file) => file.write_all_at(bytes, offset),
        }
    }
}

impl Read for &DiskFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match &self.repr {
            Repr::System(file) => {
                let mut file: &std::fs::File = file;
                file.read(buf)
            }
            Repr::Backend(file) => file.read(buf),
        }
    }
}

impl Write for &DiskFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match &self.repr {
            Repr::System(file) => {
                let mut file: &std::fs::File = file;
                file.write(bytes)
            }
            Repr::Backend(file) => file.write(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match &self.repr {
            Repr::System(file) => {
                let mut file: &std::fs::File = file;
                file.flush()
            }
            Repr::Backend(file) => file.flush(),
        }
    }
}

impl Seek for &DiskFile {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        match &self.repr {
            Repr::System(file) => {
                let mut file: &std::fs::File = file;
                file.seek(to)
            }
            Repr::Backend(file) => file.seek(to),
        }
    }
}

impl Read for DiskFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self).read(buf)
    }
}

impl Write for DiskFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        (&*self).write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}

impl Seek for DiskFile {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        (&*self).seek(to)
    }
}

/// An open file from [`super::Disk::open`], for async code.
pub struct DiskFileAsync {
    repr: AsyncRepr,
}

enum AsyncRepr {
    System(tokio::fs::File),
    Bridged(Bridged),
}

impl std::fmt::Debug for DiskFileAsync {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiskFileAsync").finish_non_exhaustive()
    }
}

impl From<DiskFile> for DiskFileAsync {
    fn from(file: DiskFile) -> Self {
        let repr = match file.into_os_file() {
            Ok(file) => AsyncRepr::System(tokio::fs::File::from_std(file)),
            Err(file) => AsyncRepr::Bridged(Bridged::new(file)),
        };
        Self { repr }
    }
}

impl DiskFileAsync {
    /// The blocking handle, once every started read and write has finished.
    /// A write that failed after it was accepted fails here.
    pub async fn into_std(self) -> io::Result<DiskFile> {
        match self.repr {
            AsyncRepr::System(file) => Ok(file.into_std().await.into()),
            AsyncRepr::Bridged(bridged) => bridged.into_file().await,
        }
    }

    /// The file's length now, read from the handle.
    pub async fn len(&self) -> io::Result<u64> {
        match &self.repr {
            AsyncRepr::System(file) => file.metadata().await.map(|metadata| metadata.len()),
            AsyncRepr::Bridged(bridged) => {
                let file = Arc::clone(&bridged.file);
                off_runtime(move || file.len()).await
            }
        }
    }

    /// The file's mark, read from the handle: no probe of a name, so it never
    /// proves a link.
    pub async fn mark(&self) -> io::Result<Mark> {
        match &self.repr {
            AsyncRepr::System(file) => file.metadata().await.map(|metadata| Mark::of(&metadata)),
            AsyncRepr::Bridged(bridged) => {
                let file = Arc::clone(&bridged.file);
                off_runtime(move || file.mark()).await
            }
        }
    }

    /// When the file was last modified, read from the handle.
    pub async fn modified(&self) -> io::Result<SystemTime> {
        match &self.repr {
            AsyncRepr::System(file) => file.metadata().await?.modified(),
            AsyncRepr::Bridged(bridged) => {
                let file = Arc::clone(&bridged.file);
                off_runtime(move || file.modified()).await
            }
        }
    }

    /// Makes the file's contents durable, or fails, once every started read
    /// and write has finished.
    pub async fn sync_data(&mut self) -> io::Result<()> {
        match &mut self.repr {
            AsyncRepr::System(file) => file.sync_data().await,
            AsyncRepr::Bridged(bridged) => {
                std::future::poll_fn(|cx| bridged.poll_settled(cx)).await?;
                let file = Arc::clone(&bridged.file);
                off_runtime(move || file.sync_all()).await
            }
        }
    }

    /// Cuts the file to `len` bytes, or extends it with zeros, once every
    /// started read and write has finished.
    pub async fn set_len(&mut self, len: u64) -> io::Result<()> {
        match &mut self.repr {
            AsyncRepr::System(file) => file.set_len(len).await,
            AsyncRepr::Bridged(bridged) => {
                std::future::poll_fn(|cx| bridged.poll_settled(cx)).await?;
                let file = Arc::clone(&bridged.file);
                off_runtime(move || file.set_len(len)).await
            }
        }
    }
}

async fn off_runtime<T: Send + 'static>(
    job: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    tokio::task::spawn_blocking(job)
        .await
        .map_err(io::Error::other)?
}

impl AsyncRead for DiskFileAsync {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match &mut self.repr {
            AsyncRepr::System(file) => Pin::new(file).poll_read(cx, buf),
            AsyncRepr::Bridged(bridged) => bridged.poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for DiskFileAsync {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        match &mut self.repr {
            AsyncRepr::System(file) => Pin::new(file).poll_write(cx, bytes),
            AsyncRepr::Bridged(bridged) => bridged.poll_write(cx, bytes),
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut self.repr {
            AsyncRepr::System(file) => Pin::new(file).poll_flush(cx),
            AsyncRepr::Bridged(bridged) => bridged.poll_settled(cx),
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut self.repr {
            AsyncRepr::System(file) => Pin::new(file).poll_shutdown(cx),
            AsyncRepr::Bridged(bridged) => bridged.poll_settled(cx),
        }
    }
}

impl AsyncSeek for DiskFileAsync {
    fn start_seek(mut self: Pin<&mut Self>, to: SeekFrom) -> io::Result<()> {
        match &mut self.repr {
            AsyncRepr::System(file) => Pin::new(file).start_seek(to),
            AsyncRepr::Bridged(bridged) => bridged.start_seek(to),
        }
    }

    fn poll_complete(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<u64>> {
        match &mut self.repr {
            AsyncRepr::System(file) => Pin::new(file).poll_complete(cx),
            AsyncRepr::Bridged(bridged) => bridged.poll_complete(cx),
        }
    }
}

/// The most one bridged read or write carries. A larger ask is served in
/// pieces, as any short read or write is.
const BRIDGE_CHUNK_BYTES: usize = 2 * 1024 * 1024;

/// A backend's blocking file behind the async traits: each read, write and
/// seek runs on a blocking thread, one at a time.
///
/// A write is accepted at once and carried out behind the caller, as tokio's
/// own file does it; its failure is reported by the next call or the flush.
/// So no call loses work when its future is dropped: a finished read is kept
/// for the next read, and a started write still lands.
struct Bridged {
    file: Arc<DiskFile>,
    state: State,
    /// Bytes a finished read left that no caller has taken yet.
    unread: Vec<u8>,
    /// Where the caller is, counted from the last seek's answer. Reported
    /// to a caller that asks; never used to place a read or a write, since
    /// a handle may arrive already moved or opened to append.
    position: u64,
    /// The last read finished with nothing and no caller has been told.
    ended: bool,
    /// The failure of a write that was already accepted.
    write_failure: Option<io::Error>,
}

enum State {
    Idle,
    Busy(JoinHandle<Done>),
}

enum Done {
    Read(io::Result<Vec<u8>>),
    Wrote(io::Result<()>),
    Sought(io::Result<u64>),
}

/// How far the file's own position is past the caller's, as the seek that
/// takes it back: never more than one bridged chunk.
fn read_ahead(unread: &[u8]) -> i64 {
    -i64::try_from(unread.len()).unwrap_or(i64::MAX)
}

impl Bridged {
    fn new(file: DiskFile) -> Self {
        Self {
            file: Arc::new(file),
            state: State::Idle,
            unread: Vec::new(),
            position: 0,
            ended: false,
            write_failure: None,
        }
    }

    async fn into_file(mut self) -> io::Result<DiskFile> {
        std::future::poll_fn(|cx| self.poll_settled(cx)).await?;
        self.rewind_unread().await?;
        Arc::try_unwrap(self.file).map_err(|_| io::Error::other("the file is still in use"))
    }

    /// Puts the file's own position back where the caller is.
    async fn rewind_unread(&mut self) -> io::Result<()> {
        if self.unread.is_empty() {
            return Ok(());
        }
        let back = read_ahead(&self.unread);
        self.unread.clear();
        let file = Arc::clone(&self.file);
        off_runtime(move || (&*file).seek(SeekFrom::Current(back)).map(drop)).await
    }

    /// Waits out the call in flight and records what it did. `Ok(Some(_))`
    /// is the answer of a seek, which only [`Self::poll_complete`] wants.
    fn poll_idle(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
        let State::Busy(task) = &mut self.state else {
            return Poll::Ready(Ok(None));
        };
        let done = match Pin::new(task).poll(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(done) => done,
        };
        self.state = State::Idle;
        Poll::Ready(match done.map_err(io::Error::other)? {
            Done::Read(read) => read.map(|bytes| {
                self.ended = bytes.is_empty();
                self.unread = bytes;
                None
            }),
            Done::Wrote(wrote) => {
                if let Err(error) = wrote {
                    self.write_failure = Some(error);
                }
                Ok(None)
            }
            Done::Sought(sought) => sought.map(|position| {
                self.position = position;
                Some(position)
            }),
        })
    }

    /// Idle, with every accepted write carried out, or its failure.
    fn poll_settled(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.poll_idle(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Err(error)) => Poll::Ready(Err(error)),
            Poll::Ready(Ok(_)) => Poll::Ready(self.write_failure.take().map_or(Ok(()), Err)),
        }
    }

    fn poll_read(&mut self, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        loop {
            if !self.unread.is_empty() {
                let taken = self.unread.len().min(buf.remaining());
                buf.put_slice(&self.unread[..taken]);
                self.unread.drain(..taken);
                self.position = self.position.saturating_add(taken as u64);
                return Poll::Ready(Ok(()));
            }
            if buf.remaining() == 0 {
                return Poll::Ready(Ok(()));
            }
            match self.poll_settled(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
                Poll::Ready(Ok(())) => {}
            }
            if !self.unread.is_empty() {
                continue;
            }
            // A read that finished with nothing is the end of the file.
            if std::mem::take(&mut self.ended) {
                return Poll::Ready(Ok(()));
            }
            let file = Arc::clone(&self.file);
            let wanted = buf.remaining().min(BRIDGE_CHUNK_BYTES);
            self.state = State::Busy(tokio::task::spawn_blocking(move || {
                let mut bytes = vec![0; wanted];
                Done::Read((&*file).read(&mut bytes).map(|read| {
                    bytes.truncate(read);
                    bytes
                }))
            }));
        }
    }

    fn poll_write(&mut self, cx: &mut Context<'_>, bytes: &[u8]) -> Poll<io::Result<usize>> {
        match self.poll_settled(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
            Poll::Ready(Ok(())) => {}
        }
        let accepted = bytes.len().min(BRIDGE_CHUNK_BYTES);
        let chunk = bytes[..accepted].to_vec();
        let file = Arc::clone(&self.file);
        // Bytes read ahead of the caller put the file's position past theirs.
        let back = (!self.unread.is_empty()).then(|| read_ahead(&self.unread));
        self.unread.clear();
        self.ended = false;
        self.position = self.position.saturating_add(accepted as u64);
        self.state = State::Busy(tokio::task::spawn_blocking(move || {
            Done::Wrote((|| {
                if let Some(back) = back {
                    (&*file).seek(SeekFrom::Current(back))?;
                }
                (&*file).write_all(&chunk)
            })())
        }));
        Poll::Ready(Ok(accepted))
    }

    fn start_seek(&mut self, to: SeekFrom) -> io::Result<()> {
        if matches!(self.state, State::Busy(_)) {
            return Err(io::Error::other(
                "another call on the file has not finished; wait for it before seeking",
            ));
        }
        // The file's own position is past the caller's by what was read ahead.
        let to = match to {
            SeekFrom::Current(by) => SeekFrom::Current(by.saturating_add(read_ahead(&self.unread))),
            other => other,
        };
        self.unread.clear();
        self.ended = false;
        let file = Arc::clone(&self.file);
        self.state = State::Busy(tokio::task::spawn_blocking(move || {
            Done::Sought((&*file).seek(to))
        }));
        Ok(())
    }

    fn poll_complete(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<u64>> {
        match self.poll_idle(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Err(error)) => Poll::Ready(Err(error)),
            Poll::Ready(Ok(_)) => Poll::Ready(Ok(self.position)),
        }
    }
}
