//! Open files on a share: one that reads ranges, and one that writes a new
//! file from its first byte to its last.

use std::io::{self, SeekFrom};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use smb_share::{Delivered, ReadHandle, SharePath, Upload, UploadOptions, Verify};

use super::calls::ShareCall;
use super::driver::Link;
use super::failure::{ShareFailure, ShareUnsupported, unsupported};
use crate::backend::{Extra, RawStat, SyncOutcome};
use crate::handle::BackendFile;
use crate::{DiskFile, EntryKind, FileIdentity, OwnerOnly, Replace};

/// The most one request to a share carries here. A reader that asks for
/// less is read ahead of by this much, since each request is a round trip;
/// a writer's small writes are gathered to it.
const CHUNK_BYTES: usize = 1024 * 1024;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn request_len(len: usize) -> u32 {
    u32::try_from(len.min(CHUNK_BYTES)).unwrap_or(u32::MAX)
}

/// Opens the file at `at`, already read as the regular file `stat`.
pub(super) fn reading(link: &Arc<Link>, at: SharePath, stat: RawStat) -> io::Result<DiskFile> {
    let handle = link.read(ShareCall::OpenToRead, move |share| {
        let at = at.clone();
        async move { share.open_read(&at).await }
    })?;
    Ok(DiskFile::of_backend(Box::new(Reading {
        link: Arc::clone(link),
        handle: Arc::new(handle),
        stat,
        cursor: Mutex::default(),
    })))
}

struct Reading {
    link: Arc<Link>,
    handle: Arc<ReadHandle>,
    /// What the file read as when it was opened.
    stat: RawStat,
    cursor: Mutex<Cursor>,
}

#[derive(Default)]
struct Cursor {
    at: u64,
    /// Bytes read ahead of the caller, starting at `ahead_from`. Empty until
    /// the first read, and never more than one chunk.
    ahead: Vec<u8>,
    ahead_from: u64,
}

impl Reading {
    /// Up to `len` bytes from `offset`; fewer only at the end of the file.
    fn fetch(&self, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        let handle = Arc::clone(&self.handle);
        let len = request_len(len);
        self.link.wait(ShareCall::ReadBytes, async move {
            handle.read_at(offset, len).await
        })
    }
}

impl BackendFile for Reading {
    fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let mut cursor = lock(&self.cursor);
        let held = cursor
            .at
            .checked_sub(cursor.ahead_from)
            .and_then(|skip| usize::try_from(skip).ok())
            .filter(|skip| *skip < cursor.ahead.len());
        let skip = match held {
            Some(skip) => skip,
            None => {
                cursor.ahead = self.fetch(cursor.at, buf.len().max(CHUNK_BYTES))?;
                cursor.ahead_from = cursor.at;
                0
            }
        };
        let taken = (cursor.ahead.len() - skip).min(buf.len());
        buf[..taken].copy_from_slice(&cursor.ahead[skip..skip + taken]);
        cursor.at = cursor.at.saturating_add(taken as u64);
        Ok(taken)
    }

    fn write(&self, _bytes: &[u8]) -> io::Result<usize> {
        Err(unsupported(ShareUnsupported::WritingAFileOpenedToRead))
    }

    fn flush(&self) -> io::Result<()> {
        Ok(())
    }

    fn seek(&self, to: SeekFrom) -> io::Result<u64> {
        let mut cursor = lock(&self.cursor);
        let to = match to {
            SeekFrom::Start(to) => Some(to),
            SeekFrom::Current(by) => cursor.at.checked_add_signed(by),
            SeekFrom::End(by) => self.stat.len.checked_add_signed(by),
        };
        cursor.at = to.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(cursor.at)
    }

    fn read_exact_at(&self, mut buf: &mut [u8], mut offset: u64) -> io::Result<()> {
        while !buf.is_empty() {
            let bytes = self.fetch(offset, buf.len())?;
            if bytes.is_empty() {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            let taken = bytes.len().min(buf.len());
            buf[..taken].copy_from_slice(&bytes[..taken]);
            buf = &mut buf[taken..];
            offset = offset.saturating_add(taken as u64);
        }
        Ok(())
    }

    fn write_all_at(&self, _bytes: &[u8], _offset: u64) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::WritingAFileOpenedToRead))
    }

    fn stat(&self) -> io::Result<RawStat> {
        Ok(self.stat)
    }

    fn set_len(&self, _len: u64) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::WritingAFileOpenedToRead))
    }

    fn sync(&self) -> io::Result<SyncOutcome> {
        Ok(SyncOutcome::Durable)
    }

    fn restrict_to_owner(&self, _what: OwnerOnly) -> io::Result<()> {
        Ok(())
    }
}

/// Starts a new file at `at`. It is written under a temporary name beside
/// its own and takes its name when it is synced or dropped; `replace` says
/// whether a file holding the name then is replaced or fails the write.
pub(super) fn writing(link: &Arc<Link>, at: SharePath, replace: Replace) -> io::Result<DiskFile> {
    let options = UploadOptions {
        // The disk service proves a copy itself; this is the server's count.
        verify: Verify::SizeOnly,
        modified: None,
        replace: replace == Replace::Allowed,
    };
    let upload = link.change(ShareCall::StartFile, move |share| async move {
        share.upload(&at, options).await
    })?;
    Ok(DiskFile::of_backend(Box::new(Writing {
        link: Arc::clone(link),
        pen: Mutex::new(Pen::Open {
            upload,
            pending: Vec::new(),
            written: 0,
        }),
    })))
}

struct Writing {
    link: Arc<Link>,
    pen: Mutex<Pen>,
}

enum Pen {
    Open {
        upload: Upload,
        /// Bytes taken from the caller and not yet sent: under one chunk.
        pending: Vec<u8>,
        /// Every byte taken so far.
        written: u64,
    },
    /// The file has its name.
    Named(Delivered),
    /// The write failed; nothing was left under the file's name by it.
    Failed(ShareFailure),
}

impl Pen {
    fn failure(failure: &ShareFailure) -> io::Error {
        failure.clone().into()
    }

    /// Sends what is pending. A failed send ends the write and removes the
    /// temporary file, as far as the connection allows.
    fn send(&mut self, link: &Link) -> io::Result<()> {
        let Self::Open { pending, .. } = self else {
            return self.check();
        };
        if pending.is_empty() {
            return Ok(());
        }
        let chunk = std::mem::take(pending);
        self.with_upload(link, |mut upload| async move {
            match upload.write(&chunk).await {
                Ok(()) => Ok(upload),
                Err(error) => {
                    // The write's own failure is the answer.
                    let _ = upload.finish().await;
                    Err(error)
                }
            }
        })
    }

    /// Runs `step` on the upload and keeps what it hands back. Anything but
    /// an upload handed back ends the write.
    fn with_upload<F>(&mut self, link: &Link, step: impl FnOnce(Upload) -> F) -> io::Result<()>
    where
        F: Future<Output = Result<Upload, smb_share::ShareError>> + Send + 'static,
    {
        let failed = ShareFailure::Unsupported(ShareUnsupported::WritingAFinishedFile);
        let Self::Open {
            upload,
            pending,
            written,
        } = std::mem::replace(self, Self::Failed(failed))
        else {
            return self.check();
        };
        let failure = match link.hold(ShareCall::WriteBytes, step(upload)) {
            Ok(Ok(upload)) => {
                *self = Self::Open {
                    upload,
                    pending,
                    written,
                };
                return Ok(());
            }
            Ok(Err(error)) => ShareFailure::Share(error),
            Err(failure) => failure,
        };
        *self = Self::Failed(failure);
        self.check()
    }

    fn check(&self) -> io::Result<()> {
        match self {
            Self::Open { .. } => Ok(()),
            Self::Named(_) => Err(unsupported(ShareUnsupported::WritingAFinishedFile)),
            Self::Failed(failure) => Err(Self::failure(failure)),
        }
    }

    /// Sends the rest and gives the file its name.
    fn name(&mut self, link: &Link) -> io::Result<()> {
        if matches!(self, Self::Named(_)) {
            return Ok(());
        }
        self.send(link)?;
        let failed = ShareFailure::Unsupported(ShareUnsupported::WritingAFinishedFile);
        let Self::Open { upload, .. } = std::mem::replace(self, Self::Failed(failed)) else {
            return self.check();
        };
        *self = match link.hold(ShareCall::FinishFile, upload.finish()) {
            Ok(Ok(delivered)) => Self::Named(delivered),
            Ok(Err(error)) => Self::Failed(ShareFailure::Share(error)),
            Err(failure) => Self::Failed(failure),
        };
        match self {
            Self::Failed(failure) => Err(Self::failure(failure)),
            Self::Open { .. } | Self::Named(_) => Ok(()),
        }
    }

    fn position(&self) -> io::Result<u64> {
        match self {
            Self::Open { written, .. } => Ok(*written),
            Self::Named(delivered) => Ok(delivered.size),
            Self::Failed(failure) => Err(Self::failure(failure)),
        }
    }
}

impl BackendFile for Writing {
    fn read(&self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(unsupported(ShareUnsupported::ReadingAFileOpenedToWrite))
    }

    fn write(&self, bytes: &[u8]) -> io::Result<usize> {
        let mut pen = lock(&self.pen);
        pen.check()?;
        let Pen::Open {
            pending, written, ..
        } = &mut *pen
        else {
            return pen.check().map(|()| 0);
        };
        let taken = bytes.len().min(CHUNK_BYTES.saturating_sub(pending.len()));
        pending.extend_from_slice(&bytes[..taken]);
        *written = written.saturating_add(taken as u64);
        if pending.len() >= CHUNK_BYTES {
            pen.send(&self.link)?;
        }
        Ok(taken)
    }

    fn flush(&self) -> io::Result<()> {
        lock(&self.pen).send(&self.link)
    }

    /// Only to where the next byte goes: a new file is written in order.
    fn seek(&self, to: SeekFrom) -> io::Result<u64> {
        let at = lock(&self.pen).position()?;
        match to {
            SeekFrom::Current(0) => Ok(at),
            SeekFrom::Start(to) if to == at => Ok(at),
            SeekFrom::End(0) => Ok(at),
            SeekFrom::Start(_) | SeekFrom::Current(_) | SeekFrom::End(_) => {
                Err(unsupported(ShareUnsupported::WritingInPlace))
            }
        }
    }

    fn read_exact_at(&self, _buf: &mut [u8], _offset: u64) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::ReadingAFileOpenedToWrite))
    }

    fn write_all_at(&self, mut bytes: &[u8], offset: u64) -> io::Result<()> {
        if lock(&self.pen).position()? != offset {
            return Err(unsupported(ShareUnsupported::WritingInPlace));
        }
        while !bytes.is_empty() {
            let taken = self.write(bytes)?;
            bytes = &bytes[taken..];
        }
        Ok(())
    }

    fn stat(&self) -> io::Result<RawStat> {
        let pen = lock(&self.pen);
        let (len, identity) = match &*pen {
            Pen::Open { written, .. } => (*written, None),
            Pen::Named(delivered) => (delivered.size, self.link.numbers(delivered.identity)),
            Pen::Failed(failure) => return Err(Pen::failure(failure)),
        };
        Ok(RawStat {
            kind: EntryKind::File,
            len,
            modified: None,
            identity: identity
                .and_then(|identity| FileIdentity::from_raw(identity.volume, identity.file)),
            links: None,
            extra: Extra {
                device: identity.map(|identity| identity.volume),
                inode: identity.map(|identity| identity.file),
                unnumbered: identity.is_none(),
                ..Extra::default()
            },
        })
    }

    fn set_len(&self, len: u64) -> io::Result<()> {
        match lock(&self.pen).position()? == len {
            true => Ok(()),
            false => Err(unsupported(ShareUnsupported::WritingInPlace)),
        }
    }

    fn sync(&self) -> io::Result<SyncOutcome> {
        lock(&self.pen)
            .name(&self.link)
            .map(|()| SyncOutcome::Durable)
    }

    fn restrict_to_owner(&self, _what: OwnerOnly) -> io::Result<()> {
        Ok(())
    }
}

/// A file dropped without a sync still takes its name, as a local file's
/// bytes still land when its handle closes. A failure here has no one to
/// tell, as a failed close has none.
impl Drop for Writing {
    fn drop(&mut self) {
        let pen = self.pen.get_mut().unwrap_or_else(PoisonError::into_inner);
        if matches!(pen, Pen::Open { .. })
            && let Err(error) = pen.name(&self.link)
        {
            tracing::warn!(%error, "a file written to a share did not take its name");
        }
    }
}
