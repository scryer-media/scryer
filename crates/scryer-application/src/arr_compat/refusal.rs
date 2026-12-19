//! Stable names for the conditions the Sonarr/Radarr compatibility API
//! refuses a request on. Each travels beside the sentence as the error's
//! reason. A name states the condition, never the wording, and is API once
//! released.

/// The command name is not one this API runs.
pub const COMMAND_UNSUPPORTED: &str = "ARR_COMPAT_COMMAND_UNSUPPORTED";
/// The command names no record to act on.
pub const COMMAND_IDS_REQUIRED: &str = "ARR_COMPAT_COMMAND_IDS_REQUIRED";
/// The command names more records than one command may act on.
pub const COMMAND_TOO_MANY_IDS: &str = "ARR_COMPAT_COMMAND_TOO_MANY_IDS";

/// A file delete names no file.
pub const FILE_IDS_REQUIRED: &str = "ARR_COMPAT_FILE_IDS_REQUIRED";
/// A file delete names more files than one request may delete.
pub const FILE_TOO_MANY_IDS: &str = "ARR_COMPAT_FILE_TOO_MANY_IDS";
/// The job that removes a file ended in failure.
pub const FILE_DELETE_FAILED: &str = "ARR_COMPAT_FILE_DELETE_FAILED";
/// The job that removes a file had not finished when the request stopped
/// waiting for it; it goes on running.
pub const FILE_DELETE_UNFINISHED: &str = "ARR_COMPAT_FILE_DELETE_UNFINISHED";

/// The history record marked failed has no grab Scryer submitted to a client
/// that names a release: the grab is gone, or the download was only observed.
pub const HISTORY_NO_GRAB: &str = "ARR_COMPAT_HISTORY_NO_GRAB";

/// A download client test names no client Scryer has configured.
pub const DOWNLOAD_CLIENT_UNKNOWN: &str = "ARR_COMPAT_DOWNLOAD_CLIENT_UNKNOWN";
/// A download client test names a host, port or TLS setting other than the
/// client's own; only its URL base may differ.
pub const DOWNLOAD_CLIENT_ADDRESS_MISMATCH: &str = "ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH";
/// The client's type cannot be tested through this API: it is a plugin
/// client, or its settings name no host.
pub const DOWNLOAD_CLIENT_TEST_UNSUPPORTED: &str = "ARR_COMPAT_DOWNLOAD_CLIENT_TEST_UNSUPPORTED";

/// Every reason above.
pub const ALL: &[&str] = &[
    COMMAND_UNSUPPORTED,
    COMMAND_IDS_REQUIRED,
    COMMAND_TOO_MANY_IDS,
    FILE_IDS_REQUIRED,
    FILE_TOO_MANY_IDS,
    FILE_DELETE_FAILED,
    FILE_DELETE_UNFINISHED,
    HISTORY_NO_GRAB,
    DOWNLOAD_CLIENT_UNKNOWN,
    DOWNLOAD_CLIENT_ADDRESS_MISMATCH,
    DOWNLOAD_CLIENT_TEST_UNSUPPORTED,
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::ALL;

    #[test]
    fn every_reason_is_a_distinct_arr_compat_name_in_screaming_snake() {
        let distinct = ALL.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL.len(), "a reason is listed twice");
        for reason in ALL {
            assert!(reason.starts_with("ARR_COMPAT_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
        }
    }
}
