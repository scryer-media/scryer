//! Stable names for the ways TorBox refuses, or cannot yet take, a request.
//!
//! Each travels beside the English sentence as `extensions.reason`: on a
//! `VALIDATION_ERROR` for a refusal the operator acts on, on a
//! `NOT_FOUND` for an item TorBox no longer holds, and on a
//! `TEMPORARY_UNAVAILABLE` for a condition that clears with time. A client can
//! tell them apart and say them in the operator's language. A name states the
//! condition, never the wording, and is API once released.

crate::reason_codes! {
    /// Why a TorBox call or download is refused or needs attention.
    pub enum TorboxRefusal {
        /// TorBox did not accept the API token: it is missing, wrong, or revoked.
        TokenRejected => "TORBOX_TOKEN_REJECTED",
        /// The account's TorBox plan does not include the requested feature.
        PlanRestricted => "TORBOX_PLAN_RESTRICTED",
        /// The account already has as many active downloads as its plan allows.
        ActiveLimit => "TORBOX_ACTIVE_LIMIT",
        /// TorBox asks the account to wait before adding another download.
        CooldownLimit => "TORBOX_COOLDOWN_LIMIT",
        /// The account has used its monthly allowance.
        MonthlyLimit => "TORBOX_MONTHLY_LIMIT",
        /// This instance has sent as many creates of this kind as TorBox allows in
        /// an hour.
        HourlyLimit => "TORBOX_HOURLY_LIMIT",
        /// The download is larger than the account's plan allows.
        DownloadTooLarge => "TORBOX_DOWNLOAD_TOO_LARGE",
        /// The download was only to be added if TorBox already had it cached, and it
        /// did not.
        NotCached => "TORBOX_NOT_CACHED",
        /// TorBox could not read the torrent or magnet it was given.
        InvalidTorrent => "TORBOX_INVALID_TORRENT",
        /// TorBox could not read the NZB it was given.
        InvalidNzb => "TORBOX_INVALID_NZB",
        /// The account already holds this download.
        DuplicateItem => "TORBOX_DUPLICATE_ITEM",
        /// TorBox holds no item with the given id.
        ItemNotFound => "TORBOX_ITEM_NOT_FOUND",
        /// The link TorBox was given to fetch is no longer reachable.
        LinkOffline => "TORBOX_LINK_OFFLINE",
        /// TorBox asked for fewer requests.
        RateLimited => "TORBOX_RATE_LIMITED",
        /// TorBox could not serve the request because of a fault on its side.
        Unavailable => "TORBOX_UNAVAILABLE",
        /// TorBox flagged a file of the download as infected, so it is not fetched.
        FileInfected => "TORBOX_FILE_INFECTED",
        /// TorBox holds a file of the download only inside a zip, which Scryer does
        /// not fetch.
        FileZipped => "TORBOX_FILE_ZIPPED",
        /// The finished download holds no video file to fetch.
        NoVideoFile => "TORBOX_NO_VIDEO_FILE",
        /// TorBox reports that it could not finish the download.
        RemoteFailed => "TORBOX_REMOTE_FAILED",
        /// The download is no longer in the TorBox account.
        ItemMissing => "TORBOX_ITEM_MISSING",
        /// A torrent has stopped making progress because no peer has its data.
        Stalled => "TORBOX_STALLED",
        /// The file paths TorBox reports cannot be laid out safely on disk.
        FilePathsUnusable => "TORBOX_FILE_PATHS_UNUSABLE",
        /// The request carries no torrent, magnet, or NZB this client can send.
        SourceMissing => "TORBOX_SOURCE_MISSING",
        /// TorBox offers no way to do this to a download in its current phase.
        ActionUnsupported => "TORBOX_ACTION_UNSUPPORTED",
        /// The client has no download with the given id.
        JobNotFound => "TORBOX_JOB_NOT_FOUND",
        /// The client configuration has no API token.
        TokenRequired => "TORBOX_TOKEN_REQUIRED",
        /// The account holds more items than Scryer reads to check a new download
        /// against, so the download is not sent.
        AccountTooLarge => "TORBOX_ACCOUNT_TOO_LARGE",
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_is_a_distinct_torbox_name_in_screaming_snake() {
        let distinct = TorboxRefusal::CODES.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            TorboxRefusal::CODES.len(),
            "a reason is listed twice"
        );
        for reason in TorboxRefusal::CODES {
            assert!(reason.starts_with("TORBOX_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
            assert!(!reason.ends_with('_') && !reason.contains("__"), "{reason}");
        }
    }
}
