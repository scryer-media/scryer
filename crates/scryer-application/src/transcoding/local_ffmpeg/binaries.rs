//! Where the managed ffmpeg Scryer runs itself is.

use std::path::PathBuf;
use std::sync::Mutex;

/// The managed ffmpeg on Scryer's own machine.
pub trait ManagedFfmpeg: Send + Sync {
    /// The path of the active managed ffmpeg, or `None` when none is
    /// installed. Read once per dispatcher pass and once per run; it must not
    /// touch the disk.
    fn active_ffmpeg(&self) -> Option<PathBuf>;
}

/// No managed ffmpeg is installed.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoManagedFfmpeg;

impl ManagedFfmpeg for NoManagedFfmpeg {
    fn active_ffmpeg(&self) -> Option<PathBuf> {
        None
    }
}

/// A managed ffmpeg held in memory, set by whoever holds it.
#[derive(Debug, Default)]
pub struct InMemoryManagedFfmpeg {
    path: Mutex<Option<PathBuf>>,
}

impl InMemoryManagedFfmpeg {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path: Mutex::new(path),
        }
    }

    /// Make `path` the active ffmpeg, or none.
    pub fn set(&self, path: Option<PathBuf>) {
        *self
            .path
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = path;
    }
}

impl ManagedFfmpeg for InMemoryManagedFfmpeg {
    fn active_ffmpeg(&self) -> Option<PathBuf> {
        self.path
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}
