//! Platform setup that bounds a worker process.
//!
//! - Linux: `RLIMIT_DATA` caps the worker's heap from its first instruction.
//! - Windows: a job object caps the worker's commit charge, and kills it when
//!   the supervisor drops the job handle. The worker starts suspended and is
//!   resumed only once it is inside the job.
//! - macOS: no cap an unprivileged parent can set exists, so the supervisor
//!   samples the worker's footprint while jobs run and stops it when the
//!   footprint passes the limit.

use std::io;
use tokio::process::{Child, Command};

/// Held for the life of one worker process.
pub(crate) struct ProcessGuard {
    #[cfg(windows)]
    _group: scryer_application::child_process::ProcessGroup,
}

pub(crate) fn prepare(command: &mut Command, memory_limit: Option<u64>) -> io::Result<Setup> {
    #[cfg(target_os = "linux")]
    if let Some(bytes) = memory_limit {
        scryer_application::child_process::limit_child_data_segment(command, bytes);
    }
    #[cfg(windows)]
    {
        use windows_flags::{CREATE_NO_WINDOW, CREATE_SUSPENDED};
        let group = match memory_limit {
            Some(bytes) => {
                scryer_application::child_process::ProcessGroup::with_memory_limit(bytes)?
            }
            None => scryer_application::child_process::ProcessGroup::new()?,
        };
        command.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED);
        return Ok(Setup { group });
    }
    #[cfg(not(windows))]
    {
        let _ = (command, memory_limit);
        Ok(Setup {})
    }
}

/// Platform state between `prepare` and a spawned child.
pub(crate) struct Setup {
    #[cfg(windows)]
    group: scryer_application::child_process::ProcessGroup,
}

impl Setup {
    pub(crate) fn attach(self, child: &Child) -> io::Result<ProcessGuard> {
        #[cfg(windows)]
        {
            self.group.attach_and_resume(child)?;
            return Ok(ProcessGuard { _group: self.group });
        }
        #[cfg(not(windows))]
        {
            let _ = child;
            Ok(ProcessGuard {})
        }
    }
}

/// Whether the supervisor must enforce the memory cap by sampling.
pub(crate) const SAMPLES_FOOTPRINT: bool = cfg!(target_os = "macos");

/// The worker's current footprint, where sampling is how the cap is kept.
pub(crate) fn footprint_bytes(pid: u32) -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        scryer_application::child_process::physical_footprint_bytes(pid).ok()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pid;
        None
    }
}

#[cfg(windows)]
mod windows_flags {
    /// Process creation flags (winbase.h). Spelled out here so this crate
    /// needs no Windows bindings of its own.
    pub(super) const CREATE_SUSPENDED: u32 = 0x0000_0004;
    pub(super) const CREATE_NO_WINDOW: u32 = 0x0800_0000;
}
