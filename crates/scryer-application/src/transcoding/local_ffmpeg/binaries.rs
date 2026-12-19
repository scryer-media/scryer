//! Where the managed programs Scryer runs itself are: its ffmpeg and its
//! transcode worker.

use std::path::PathBuf;
use std::sync::Mutex;

/// One managed program on Scryer's own machine.
pub trait ManagedBinary: Send + Sync {
    /// The path of the active binary, or `None` when none is installed. Read
    /// once per dispatcher pass and once per run; it must not touch the disk.
    fn active(&self) -> Option<PathBuf>;

    /// Make `path` the active binary, or none: what an install or update
    /// does once the new binary is in place.
    fn set_active(&self, path: Option<PathBuf>);
}

/// Nothing is installed, and nothing can be made active.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoManagedBinary;

impl ManagedBinary for NoManagedBinary {
    fn active(&self) -> Option<PathBuf> {
        None
    }

    fn set_active(&self, _path: Option<PathBuf>) {}
}

/// A managed binary held in memory, set by whoever holds it.
#[derive(Debug, Default)]
pub struct InMemoryManagedBinary {
    path: Mutex<Option<PathBuf>>,
}

impl InMemoryManagedBinary {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path: Mutex::new(path),
        }
    }
}

impl ManagedBinary for InMemoryManagedBinary {
    fn active(&self) -> Option<PathBuf> {
        self.path
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn set_active(&self, path: Option<PathBuf>) {
        *self
            .path
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = path;
    }
}
