//! Stable names for the conditions the Sonarr/Radarr compatibility API
//! refuses a request on. Each travels beside the sentence as the error's
//! reason. A name states the condition, never the wording, and is API once
//! released.

/// Why the Sonarr/Radarr compatibility API refused a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrCompatRefusal {
    /// The command name is not one this API runs.
    CommandUnsupported,
    /// The command names no record to act on.
    CommandIdsRequired,
    /// The command names more records than one command may act on.
    CommandTooManyIds,
    /// A file delete names no file.
    FileIdsRequired,
    /// A file delete names more files than one request may delete.
    FileTooManyIds,
    /// The job that removes a file ended in failure.
    FileDeleteFailed,
    /// The job that removes a file had not finished when the request stopped
    /// waiting for it; it goes on running.
    FileDeleteUnfinished,
    /// The history record marked failed has no grab Scryer submitted to a
    /// client that names a release: the grab is gone, or the download was
    /// only observed.
    HistoryNoGrab,
    /// A download client test names no client Scryer has configured.
    DownloadClientUnknown,
    /// A download client test names a host, port or TLS setting other than
    /// the client's own; only its URL base may differ.
    DownloadClientAddressMismatch,
    /// The client's type cannot be tested through this API: it is a plugin
    /// client, or its settings name no host.
    DownloadClientTestUnsupported,
}

impl ArrCompatRefusal {
    /// Every reason.
    pub const ALL: [Self; 11] = [
        Self::CommandUnsupported,
        Self::CommandIdsRequired,
        Self::CommandTooManyIds,
        Self::FileIdsRequired,
        Self::FileTooManyIds,
        Self::FileDeleteFailed,
        Self::FileDeleteUnfinished,
        Self::HistoryNoGrab,
        Self::DownloadClientUnknown,
        Self::DownloadClientAddressMismatch,
        Self::DownloadClientTestUnsupported,
    ];

    /// The reason as clients read it.
    pub const fn code(self) -> &'static str {
        match self {
            Self::CommandUnsupported => "ARR_COMPAT_COMMAND_UNSUPPORTED",
            Self::CommandIdsRequired => "ARR_COMPAT_COMMAND_IDS_REQUIRED",
            Self::CommandTooManyIds => "ARR_COMPAT_COMMAND_TOO_MANY_IDS",
            Self::FileIdsRequired => "ARR_COMPAT_FILE_IDS_REQUIRED",
            Self::FileTooManyIds => "ARR_COMPAT_FILE_TOO_MANY_IDS",
            Self::FileDeleteFailed => "ARR_COMPAT_FILE_DELETE_FAILED",
            Self::FileDeleteUnfinished => "ARR_COMPAT_FILE_DELETE_UNFINISHED",
            Self::HistoryNoGrab => "ARR_COMPAT_HISTORY_NO_GRAB",
            Self::DownloadClientUnknown => "ARR_COMPAT_DOWNLOAD_CLIENT_UNKNOWN",
            Self::DownloadClientAddressMismatch => "ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH",
            Self::DownloadClientTestUnsupported => "ARR_COMPAT_DOWNLOAD_CLIENT_TEST_UNSUPPORTED",
        }
    }

    /// The reason a code names; `None` for a code this API never sends.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::ArrCompatRefusal;

    #[test]
    fn every_reason_is_a_distinct_arr_compat_name_in_screaming_snake() {
        let codes = ArrCompatRefusal::ALL.map(ArrCompatRefusal::code);
        let distinct = codes.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), codes.len(), "a reason is listed twice");
        for reason in codes {
            assert!(reason.starts_with("ARR_COMPAT_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
        }
    }

    #[test]
    fn every_reason_reads_back_from_its_code() {
        for reason in ArrCompatRefusal::ALL {
            assert_eq!(ArrCompatRefusal::from_code(reason.code()), Some(reason));
        }
        assert_eq!(ArrCompatRefusal::from_code("ARR_COMPAT_SYNTHETIC"), None);
    }

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            ArrCompatRefusal::ALL.map(ArrCompatRefusal::code),
            [
                "ARR_COMPAT_COMMAND_UNSUPPORTED",
                "ARR_COMPAT_COMMAND_IDS_REQUIRED",
                "ARR_COMPAT_COMMAND_TOO_MANY_IDS",
                "ARR_COMPAT_FILE_IDS_REQUIRED",
                "ARR_COMPAT_FILE_TOO_MANY_IDS",
                "ARR_COMPAT_FILE_DELETE_FAILED",
                "ARR_COMPAT_FILE_DELETE_UNFINISHED",
                "ARR_COMPAT_HISTORY_NO_GRAB",
                "ARR_COMPAT_DOWNLOAD_CLIENT_UNKNOWN",
                "ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH",
                "ARR_COMPAT_DOWNLOAD_CLIENT_TEST_UNSUPPORTED",
            ]
        );
    }
}
