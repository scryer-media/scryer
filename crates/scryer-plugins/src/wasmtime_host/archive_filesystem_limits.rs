//! What an archive plugin may add to the folders it can write.
//!
//! The accounting is independent of the guest request protocol and of the WASI
//! generation a guest writes through: the modules in `wasi` put it in front of
//! the filesystem functions of their generation, and a component that uses
//! several generations charges one budget.
//!
//! Reservations happen before writes, including preallocation and stream
//! writes. File identity, rather than names, prevents charging an overwrite or
//! a reopened descriptor twice. Reservations are not refunded: partial writes,
//! truncation and scratch-file removal cannot renew an invocation's budget.

use std::collections::HashMap;

use scryer_plugin_sdk::ArchiveExtractionLimits;
use wasmtime_wasi::WasiView;

/// Store data whose guest writes under [`FilesystemLimits`].
pub(super) trait LimitsFilesystem: WasiView {
    fn filesystem_limits(&mut self) -> &mut FilesystemLimits;
}

/// The preopened folder a descriptor was reached through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Root {
    /// Everything but the two writable folders. Not charged.
    Source,
    Output,
    Scratch,
}

/// A file by identity: its root and the two halves of its metadata hash, which
/// every generation computes alike.
pub(super) type FileKey = (Root, u64, u64);

/// Where a stream of writes to a file continues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WritePosition {
    Offset(u64),
    End,
}

#[derive(Clone, Copy)]
pub(super) struct StreamPosition {
    pub(super) file: FileKey,
    pub(super) position: WritePosition,
}

pub(crate) struct FilesystemLimits {
    limits: ArchiveExtractionLimits,
    /// Keyed by descriptor resource. The generations share one resource table,
    /// so a key names one descriptor whichever of them opened it.
    pub(super) roots: HashMap<u32, Root>,
    descriptors: HashMap<u32, FileKey>,
    files: HashMap<FileKey, u64>,
    sizes: HashMap<FileKey, u64>,
    /// Output streams that are resources of their own, by that resource.
    pub(super) streams: HashMap<u32, StreamPosition>,
    pub(super) bytes: [u64; 2],
    entries: [u64; 2],
    directories: [u64; 2],
    pub(super) denied: bool,
}

impl FilesystemLimits {
    pub(super) fn new(limits: ArchiveExtractionLimits) -> Self {
        Self {
            limits,
            roots: HashMap::new(),
            descriptors: HashMap::new(),
            files: HashMap::new(),
            sizes: HashMap::new(),
            streams: HashMap::new(),
            bytes: [0; 2],
            entries: [0; 2],
            directories: [0; 2],
            denied: false,
        }
    }

    pub(super) fn deny<T>(&mut self) -> wasmtime::Result<T> {
        self.denied = true;
        Err(wasmtime::Error::msg(
            "archive extraction filesystem limit exceeded",
        ))
    }

    fn index(root: Root) -> Option<usize> {
        match root {
            Root::Source => None,
            Root::Output => Some(0),
            Root::Scratch => Some(1),
        }
    }

    fn byte_cap(&self, index: usize) -> u64 {
        if index == 0 {
            self.limits.max_output_bytes
        } else {
            self.limits.max_scratch_bytes
        }
    }

    fn charge(&mut self, index: usize, growth: u64) -> wasmtime::Result<()> {
        let Some(total) = self.bytes[index]
            .checked_add(growth)
            .filter(|total| *total <= self.byte_cap(index))
        else {
            return self.deny();
        };
        self.bytes[index] = total;
        Ok(())
    }

    fn extent(&mut self, file: FileKey, end: u64) -> wasmtime::Result<()> {
        let Some(index) = Self::index(file.0) else {
            return Ok(());
        };
        let old = self.files.get(&file).copied().unwrap_or(0);
        self.charge(index, end.saturating_sub(old))?;
        self.files.insert(file, old.max(end));
        Ok(())
    }

    /// Record the preopened folder a guest was given under `name`.
    pub(super) fn admit_preopen(&mut self, fd: u32, name: &str) {
        let root = match name {
            "/scryer/output" => Root::Output,
            "/tmp" => Root::Scratch,
            _ => Root::Source,
        };
        self.roots.insert(fd, root);
    }

    /// The root of an open descriptor. Every descriptor is registered when it
    /// is handed out, so an unknown one is refused.
    pub(super) fn root_of(&mut self, fd: u32) -> wasmtime::Result<Root> {
        match self.roots.get(&fd).copied() {
            Some(root) => Ok(root),
            None => self.deny(),
        }
    }

    /// The writable file behind a descriptor, if it is one.
    pub(super) fn file_of(&self, fd: u32) -> Option<FileKey> {
        self.descriptors.get(&fd).copied()
    }

    /// Record a descriptor opened under `root`. It names no writable file until
    /// [`Self::admit_file`] says so.
    pub(super) fn admit_descriptor(&mut self, fd: u32, root: Root) {
        self.roots.insert(fd, root);
        self.descriptors.remove(&fd);
    }

    /// Charge the regular file behind an open descriptor at its present size.
    pub(super) fn admit_file(&mut self, fd: u32, file: FileKey, size: u64) -> wasmtime::Result<()> {
        if !self.files.contains_key(&file) {
            self.entry_capacity(file.0)?;
            self.count_entry(file.0);
        }
        self.extent(file, size)?;
        self.sizes.insert(file, size);
        self.descriptors.insert(fd, file);
        Ok(())
    }

    pub(super) fn forget_descriptor(&mut self, fd: u32) {
        self.roots.remove(&fd);
        self.descriptors.remove(&fd);
    }

    /// Reserve the bytes of a write, or of a resize, made through a descriptor.
    pub(super) fn descriptor_write(
        &mut self,
        fd: u32,
        offset: u64,
        len: u64,
    ) -> wasmtime::Result<()> {
        if self.roots.get(&fd) == Some(&Root::Source) {
            // The original read-only WASI preopen reports NotPermitted.
            return Ok(());
        }
        let Some(file) = self.descriptors.get(&fd).copied() else {
            return self.deny();
        };
        let Some(end) = offset.checked_add(len) else {
            return self.deny();
        };
        self.extent(file, end)
    }

    /// Record that `end` is now within the file behind a descriptor.
    pub(super) fn wrote_through(&mut self, fd: u32, end: u64) {
        if let Some(file) = self.file_of(fd) {
            self.grow(file, end);
        }
    }

    /// Record the size a descriptor's file was set to.
    pub(super) fn resized(&mut self, fd: u32, size: u64) {
        if let Some(file) = self.file_of(fd) {
            self.sizes.insert(file, size);
        }
    }

    fn grow(&mut self, file: FileKey, end: u64) {
        self.sizes
            .entry(file)
            .and_modify(|size| *size = (*size).max(end))
            .or_insert(end);
    }

    /// Reserve the next `len` bytes of a stream of writes to `file`. Returns the
    /// offset they go to and where the stream continues after them.
    pub(super) fn admit_stream_write(
        &mut self,
        file: FileKey,
        position: WritePosition,
        len: u64,
    ) -> wasmtime::Result<(u64, WritePosition)> {
        let offset = match position {
            WritePosition::Offset(offset) => offset,
            WritePosition::End => self.sizes.get(&file).copied().unwrap_or(0),
        };
        let Some(end) = offset.checked_add(len) else {
            return self.deny();
        };
        self.extent(file, end)?;
        self.grow(file, end);
        let next = match position {
            WritePosition::Offset(_) => WritePosition::Offset(end),
            WritePosition::End => WritePosition::End,
        };
        Ok((offset, next))
    }

    /// [`Self::admit_stream_write`] for a stream that is a resource.
    pub(super) fn stream_write(&mut self, stream: u32, len: u64) -> wasmtime::Result<()> {
        let Some(StreamPosition { file, position }) = self.streams.get(&stream).copied() else {
            // Stdout and stderr use existing size-bounded memory pipes. Every
            // filesystem output stream is registered when it is handed out.
            return Ok(());
        };
        let (_, position) = self.admit_stream_write(file, position, len)?;
        self.streams
            .insert(stream, StreamPosition { file, position });
        Ok(())
    }

    /// Whether no further file fits under `root`.
    pub(super) fn entries_full(&self, root: Root) -> bool {
        Self::index(root).is_some_and(|index| self.entries[index] >= self.limits.max_entries)
    }

    /// Whether no further folder fits under `root`.
    pub(super) fn directories_full(&self, root: Root) -> bool {
        Self::index(root)
            .is_some_and(|index| self.directories[index] >= self.limits.max_directories)
    }

    /// Refuse a new entry under `root` once its entries are used up.
    pub(super) fn entry_capacity(&mut self, root: Root) -> wasmtime::Result<()> {
        if self.entries_full(root) {
            return self.deny();
        }
        Ok(())
    }

    pub(super) fn count_entry(&mut self, root: Root) {
        if let Some(index) = Self::index(root) {
            self.entries[index] = self.entries[index].saturating_add(1);
        }
    }

    pub(super) fn count_directory(&mut self, root: Root) {
        if let Some(index) = Self::index(root) {
            self.directories[index] = self.directories[index].saturating_add(1);
        }
    }

    /// Reserve a symbolic link under `root`: one entry and the bytes of the
    /// path it holds.
    pub(super) fn admit_symlink(&mut self, root: Root, target_len: usize) -> wasmtime::Result<()> {
        self.entry_capacity(root)?;
        match Self::index(root) {
            Some(index) => self.charge(index, target_len as u64),
            None => Ok(()),
        }
    }

    /// The root two descriptors share. A move or link between preopens would
    /// carry uncharged scratch bytes into the output; copying through bounded
    /// writes remains available.
    pub(super) fn shared_root(&self, from: u32, to: u32) -> Option<Root> {
        let root = self.roots.get(&from).copied()?;
        (self.roots.get(&to) == Some(&root)).then_some(root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quota() -> FilesystemLimits {
        FilesystemLimits::new(ArchiveExtractionLimits {
            max_output_bytes: 8,
            max_scratch_bytes: 4,
            max_entries: 2,
            max_directories: 1,
            ..Default::default()
        })
    }

    #[test]
    fn filesystem_quota_counts_extents_not_overwrites_and_separates_scratch() {
        let mut quota = quota();
        let output = (Root::Output, 1, 0);
        let scratch = (Root::Scratch, 2, 0);
        quota.extent(output, 8).unwrap();
        quota.extent(output, 2).unwrap();
        quota.extent(output, 8).unwrap();
        quota.extent(scratch, 4).unwrap();
        assert_eq!(quota.bytes, [8, 4]);
        assert!(quota.extent(scratch, 5).is_err());
        assert!(quota.denied);
        assert_eq!(quota.bytes, [8, 4]);
    }

    #[test]
    fn filesystem_quota_rejects_overflow_and_combined_file_growth() {
        let mut quota = quota();
        quota.descriptors.insert(1, (Root::Output, 1, 0));
        quota.descriptor_write(1, 0, 6).unwrap();
        assert!(quota.extent((Root::Output, 2, 0), 3).is_err());
        assert_eq!(quota.bytes[0], 6);
        assert!(quota.descriptor_write(1, u64::MAX, 1).is_err());
        assert!(quota.descriptor_write(999, 0, 1).is_err());
    }

    #[test]
    fn filesystem_quota_preallocation_and_streams_share_file_identity() {
        let mut quota = quota();
        let key = (Root::Output, 1, 0);
        quota.descriptors.insert(1, key);
        quota.descriptors.insert(2, key);
        quota.descriptor_write(1, 0, 8).unwrap();
        quota.streams.insert(
            3,
            StreamPosition {
                file: key,
                position: WritePosition::Offset(0),
            },
        );
        quota.stream_write(3, 8).unwrap();
        assert_eq!(quota.bytes[0], 8);
        quota.streams.insert(
            4,
            StreamPosition {
                file: key,
                position: WritePosition::End,
            },
        );
        assert!(quota.stream_write(4, 1).is_err());
        assert_eq!(quota.bytes[0], 8);
    }
}
