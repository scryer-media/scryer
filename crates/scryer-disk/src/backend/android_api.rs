//! What the running Android release lets an app call.
//!
//! An app's system call filter ends the process on a call it does not list,
//! so a call a release added to the list later is asked about here first and
//! never tried where it is missing.

#[cfg(target_os = "android")]
use std::sync::OnceLock;

/// The first Android release whose app filter lets `renameat2` through.
const RENAMEAT2_API_LEVEL: u32 = 30;

/// The longest value a system property holds, terminator included.
#[cfg(target_os = "android")]
const PROPERTY_VALUE_CAPACITY: usize = 92;

/// The release's API level, or `None` when the system does not say.
#[cfg(target_os = "android")]
fn api_level() -> Option<u32> {
    static LEVEL: OnceLock<Option<u32>> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        let mut value = [0u8; PROPERTY_VALUE_CAPACITY];
        // SAFETY: the name is NUL-terminated and `value` is the size the call
        // is documented to fill at most, terminator included.
        let length = unsafe {
            libc::__system_property_get(c"ro.build.version.sdk".as_ptr(), value.as_mut_ptr().cast())
        };
        let length = usize::try_from(length).ok()?;
        parse_api_level(value.get(..length)?)
    })
}

fn parse_api_level(value: &[u8]) -> Option<u32> {
    std::str::from_utf8(value).ok()?.trim().parse().ok()
}

/// Whether an exclusive rename may be attempted.
#[cfg(target_os = "android")]
pub(super) fn renameat2_allowed() -> bool {
    allows_renameat2(api_level())
}

/// An unknown release reads as one that does not allow the call.
fn allows_renameat2(level: Option<u32>) -> bool {
    level.is_some_and(|level| level >= RENAMEAT2_API_LEVEL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exclusive_rename_is_tried_only_from_the_release_that_allows_it() {
        assert!(!allows_renameat2(parse_api_level(b"29")));
        assert!(allows_renameat2(parse_api_level(b"30")));
        assert!(allows_renameat2(parse_api_level(b"36\n")));
    }

    #[test]
    fn a_release_that_does_not_say_is_not_trusted_with_the_call() {
        assert!(!allows_renameat2(None));
        assert!(!allows_renameat2(parse_api_level(b"")));
        assert!(!allows_renameat2(parse_api_level(b"unknown")));
        assert!(!allows_renameat2(parse_api_level(&[0xff, 0xfe])));
    }
}
