//! Operating-system controls for child processes the server supervises.
//!
//! Scripts and helper workers both need to own a child's process tree and,
//! for workers, to cap the memory a child can take. The calls that do this
//! differ per platform, so they live here once:
//!
//! - Windows: a job object that kills every member when its handle closes and
//!   can cap each member's committed memory.
//! - Linux: `RLIMIT_DATA`, set in the child between `fork` and `exec`.
//! - macOS: no kernel cap is available to an unprivileged parent, so the
//!   parent reads the child's physical footprint and acts on it.

#[cfg(windows)]
pub use windows::ProcessGroup;

/// Cap the data segment (heap and private anonymous mappings) of the child
/// that `command` will start. The limit applies from the child's first
/// instruction and is inherited by anything it starts.
#[cfg(target_os = "linux")]
pub fn limit_child_data_segment(command: &mut tokio::process::Command, bytes: u64) {
    // SAFETY: the closure runs between fork and exec, and only calls
    // setrlimit, which is async-signal-safe. It captures a plain integer.
    unsafe {
        command.pre_exec(move || {
            let limit = libc::rlimit {
                rlim_cur: bytes as libc::rlim_t,
                rlim_max: bytes as libc::rlim_t,
            };
            if libc::setrlimit(libc::RLIMIT_DATA, &limit) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

/// The physical memory footprint of a running process, as the kernel's
/// memory-pressure accounting sees it.
#[cfg(target_os = "macos")]
pub fn physical_footprint_bytes(pid: u32) -> std::io::Result<u64> {
    let pid = libc::c_int::try_from(pid)
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "pid out of range"))?;
    // SAFETY: an all-zero rusage_info_v2 is a valid value of a plain C struct.
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    // SAFETY: the buffer is the structure the V2 flavor documents and lives
    // for the duration of the call.
    let result = unsafe {
        libc::proc_pid_rusage(
            pid,
            libc::RUSAGE_INFO_V2,
            (&mut info as *mut libc::rusage_info_v2).cast::<libc::rusage_info_t>(),
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(info.ri_phys_footprint)
}

#[cfg(windows)]
mod windows {
    //! Own a child's Windows process tree before its first instruction runs.

    use std::io;
    use std::mem::size_of;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

    pub struct ProcessGroup(OwnedHandle);

    impl ProcessGroup {
        /// A job that kills every member when this guard is dropped.
        pub fn new() -> io::Result<Self> {
            Self::create(None)
        }

        /// A job that kills every member when this guard is dropped and
        /// refuses any member's commit charge beyond `bytes`.
        pub fn with_memory_limit(bytes: u64) -> io::Result<Self> {
            Self::create(Some(usize::try_from(bytes).unwrap_or(usize::MAX)))
        }

        fn create(memory_limit: Option<usize>) -> io::Result<Self> {
            // An unnamed, non-inheritable job. Only this guard owns its handle.
            let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = unsafe { OwnedHandle::from_raw_handle(raw) };
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if let Some(bytes) = memory_limit {
                limits.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                limits.ProcessMemoryLimit = bytes;
            }
            // The buffer is the documented structure for this information class.
            if unsafe {
                SetInformationJobObject(
                    job.as_raw_handle(),
                    JobObjectExtendedLimitInformation,
                    (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(Self(job))
        }

        /// The caller must spawn with CREATE_SUSPENDED and kill_on_drop enabled.
        /// Assignment happens before resuming, so no descendant can escape the job.
        pub fn attach_and_resume(&self, child: &tokio::process::Child) -> io::Result<()> {
            let process = child
                .raw_handle()
                .ok_or_else(|| io::Error::other("child exited before job assignment"))?;
            if unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), process) } == 0 {
                return Err(io::Error::last_os_error());
            }
            let pid = child
                .id()
                .ok_or_else(|| io::Error::other("child has no process id"))?;
            // Tokio retains the process handle but not CreateProcess's primary
            // thread handle. A suspended new process has only its initial thread;
            // discover that thread without allowing the process to execute first.
            let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
            if raw == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            let snapshot = unsafe { OwnedHandle::from_raw_handle(raw) };
            let mut entry = THREADENTRY32 {
                dwSize: size_of::<THREADENTRY32>() as u32,
                ..Default::default()
            };
            let mut found = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) };
            while found != 0 {
                if entry.th32OwnerProcessID == pid {
                    let raw = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) };
                    if raw.is_null() {
                        return Err(io::Error::last_os_error());
                    }
                    let thread = unsafe { OwnedHandle::from_raw_handle(raw) };
                    if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
                        return Err(io::Error::last_os_error());
                    }
                    return Ok(());
                }
                entry.dwSize = size_of::<THREADENTRY32>() as u32;
                found = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) };
            }
            Err(io::Error::other("suspended child thread was not found"))
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    #[test]
    fn reads_own_physical_footprint() {
        let bytes = super::physical_footprint_bytes(std::process::id()).expect("own footprint");
        assert!(bytes > 0);
    }
}
