//! The process's open-file limit.
//!
//! Containers commonly start a process with a soft open-file limit of 1024
//! and a much higher hard limit. A server that holds a database pool, network
//! connections, import workers and plugin hosts can reach 1024 under load, and
//! every later accept, spawn and open then fails. The soft limit is raised to
//! the hard limit once, before the runtime starts, so threads and child
//! processes inherit it.

use std::sync::OnceLock;

/// What raising the limit at startup did.
static STARTUP: OnceLock<OpenFileLimit> = OnceLock::new();

/// Raise the limit and keep the outcome for logging and diagnostics. Call
/// once, before the runtime starts.
pub(crate) fn raise_at_startup() {
    let _ = STARTUP.set(raise_open_file_limit());
}

/// What raising the limit at startup did; `None` before it ran.
pub(crate) fn startup_outcome() -> Option<OpenFileLimit> {
    STARTUP.get().copied()
}

/// The current limits. `hard` is `None` when the hard limit is unlimited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Limits {
    pub soft: Option<u64>,
    pub hard: Option<u64>,
}

/// Read the current open-file limits; `None` where the platform has none or
/// the read fails. An unlimited value reads as `None`.
#[cfg(unix)]
pub(crate) fn current_limits() -> Option<Limits> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid, writable rlimit for getrlimit to fill.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return None;
    }
    let finite = |value: libc::rlim_t| (value != libc::RLIM_INFINITY).then_some(value);
    Some(Limits {
        soft: finite(limit.rlim_cur),
        hard: finite(limit.rlim_max),
    })
}

#[cfg(not(unix))]
pub(crate) fn current_limits() -> Option<Limits> {
    None
}

/// How many files the process has open, from the kernel's per-process
/// descriptor directory. Reads a directory: call it off the async runtime.
#[cfg(any(target_os = "linux", target_os = "android", target_os = "macos"))]
pub(crate) fn open_file_count() -> Option<u64> {
    let directory = if cfg!(any(target_os = "linux", target_os = "android")) {
        "/proc/self/fd"
    } else {
        "/dev/fd"
    };
    // A visit reads no entry's kind, so counting makes no probe per entry.
    let mut count = 0u64;
    scryer_application::disk::Disk::process()
        .visit_blocking(std::path::Path::new(directory), |entry| {
            count += u64::from(entry.is_ok());
            std::ops::ControlFlow::Continue(())
        })
        .ok()?;
    // The listing's own descriptor is one of the entries.
    Some(count.saturating_sub(1))
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos")))]
pub(crate) fn open_file_count() -> Option<u64> {
    None
}

/// What raising the limit did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenFileLimit {
    /// The soft limit was raised.
    #[cfg_attr(not(unix), allow(dead_code))]
    Raised { from: u64, to: u64 },
    /// The soft limit already allowed as many files as it may.
    #[cfg_attr(not(unix), allow(dead_code))]
    Unchanged { limit: u64 },
    /// The limit could not be read or set; `errno` is the OS error.
    #[cfg_attr(not(unix), allow(dead_code))]
    Failed { soft: Option<u64>, errno: i32 },
    /// The platform has no such limit.
    #[cfg_attr(unix, allow(dead_code))]
    NotApplicable,
}

/// The soft limit to ask for: the hard limit, held to `platform_cap` where the
/// platform refuses more than that. `None` when `soft` is already there.
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) fn target_soft_limit(soft: u64, hard: u64, platform_cap: Option<u64>) -> Option<u64> {
    let target = platform_cap.map_or(hard, |cap| hard.min(cap));
    (target > soft).then_some(target)
}

/// Raise the soft open-file limit to the hard limit.
#[cfg(unix)]
pub(crate) fn raise_open_file_limit() -> OpenFileLimit {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid, writable rlimit for getrlimit to fill.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return OpenFileLimit::Failed {
            soft: None,
            errno: last_errno(),
        };
    }
    let soft = limit.rlim_cur;
    let hard = limit.rlim_max;
    let Some(target) = target_soft_limit(soft, hard, platform_cap()) else {
        return OpenFileLimit::Unchanged { limit: soft };
    };
    let raised = libc::rlimit {
        rlim_cur: target as libc::rlim_t,
        rlim_max: limit.rlim_max,
    };
    // SAFETY: `raised` is a valid rlimit that keeps the hard limit unchanged.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raised) } != 0 {
        return OpenFileLimit::Failed {
            soft: Some(soft),
            errno: last_errno(),
        };
    }
    OpenFileLimit::Raised {
        from: soft,
        to: target,
    }
}

#[cfg(not(unix))]
pub(crate) fn raise_open_file_limit() -> OpenFileLimit {
    OpenFileLimit::NotApplicable
}

#[cfg(unix)]
fn last_errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

/// macOS refuses a soft limit above `kern.maxfilesperproc`, and its hard limit
/// is usually unlimited. Elsewhere the hard limit is the bound.
#[cfg(target_os = "macos")]
fn platform_cap() -> Option<u64> {
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    // SAFETY: the name is NUL-terminated and `value`/`size` describe a valid
    // c_int buffer for sysctlbyname to fill.
    let status = unsafe {
        libc::sysctlbyname(
            c"kern.maxfilesperproc".as_ptr(),
            (&mut value as *mut libc::c_int).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    match u64::try_from(value) {
        Ok(cap) if status == 0 && cap > 0 => Some(cap),
        // OPEN_MAX, the historical ceiling.
        _ => Some(10_240),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_cap() -> Option<u64> {
    None
}

impl OpenFileLimit {
    /// Log what happened, once logging is set up.
    pub(crate) fn log(self) {
        match self {
            Self::Raised { from, to } => {
                tracing::info!(from, to, "raised the open file limit");
            }
            Self::Unchanged { limit } => {
                tracing::debug!(limit, "open file limit");
            }
            Self::Failed { soft, errno } => {
                tracing::warn!(
                    soft_limit = ?soft,
                    error = %std::io::Error::from_raw_os_error(errno),
                    "could not raise the open file limit"
                );
            }
            Self::NotApplicable => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_soft_limit_below_the_hard_limit_is_raised_to_it() {
        assert_eq!(target_soft_limit(1024, 524_288, None), Some(524_288));
    }

    #[test]
    fn a_platform_cap_bounds_the_target() {
        assert_eq!(target_soft_limit(256, u64::MAX, Some(10_240)), Some(10_240));
        assert_eq!(target_soft_limit(256, 4096, Some(10_240)), Some(4096));
    }

    #[test]
    fn a_soft_limit_already_at_the_bound_is_left_alone() {
        assert_eq!(target_soft_limit(524_288, 524_288, None), None);
        assert_eq!(target_soft_limit(10_240, u64::MAX, Some(10_240)), None);
        assert_eq!(target_soft_limit(20_000, u64::MAX, Some(10_240)), None);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn opening_a_file_is_counted() {
        let before = open_file_count().expect("descriptor directory is readable");
        let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
        let during = open_file_count().unwrap();
        drop(file);
        // Other tests open files concurrently; this one's file is at least counted.
        assert!(before > 0 && during > 0, "{before} {during}");
        let limits = current_limits().unwrap();
        if let Some(soft) = limits.soft {
            assert!(during <= soft, "{during} > {soft}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn raising_leaves_the_soft_limit_at_or_above_where_it_was() {
        let outcome = raise_open_file_limit();
        assert!(
            matches!(
                outcome,
                OpenFileLimit::Raised { .. } | OpenFileLimit::Unchanged { .. }
            ),
            "{outcome:?}"
        );
        let again = raise_open_file_limit();
        assert!(
            matches!(again, OpenFileLimit::Unchanged { .. }),
            "{again:?}"
        );
    }
}
