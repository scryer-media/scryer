//! Stable names for why a watch-history sweep of one media-server connection
//! was incomplete.
//!
//! Each one is stored beside the English sentence in
//! `media_server_signal_sync_state.last_error_code` and served as
//! `lastErrorCode`, so a client explains the condition in its own language
//! instead of showing or matching the sentence. A name states the condition,
//! never the wording, and is API once released: reword a sentence freely, but
//! do not rename or reuse its code.
//!
//! A row written before codes were stored has no code; it is read through its
//! sentence alone.

crate::reason_codes! {
    /// Why a watch-signal read or sync could not finish.
    pub enum WatchSyncReason {
        /// The connection has no stored credential to read with.
        CredentialMissing => "WATCH_SYNC_CREDENTIAL_MISSING",
        /// The connection's provider has no linked-account identity to read for.
        ProviderUnsupported => "WATCH_SYNC_PROVIDER_UNSUPPORTED",
        /// The stored server address cannot be used to build a request.
        BaseUrlInvalid => "WATCH_SYNC_BASE_URL_INVALID",
        /// A Plex connection names no server, so there is no library to read.
        PlexServerNotSelected => "WATCH_SYNC_PLEX_SERVER_NOT_SELECTED",
        /// The selected Plex server is not in the account's resources, or lists no
        /// address to reach it at.
        PlexServerUnreachable => "WATCH_SYNC_PLEX_SERVER_UNREACHABLE",
        /// A linked Plex account's id is not an account id the server can filter on.
        PlexAccountIdInvalid => "WATCH_SYNC_PLEX_ACCOUNT_ID_INVALID",
        /// A linked account has no provider user id to read for.
        ParticipantIdMissing => "WATCH_SYNC_PARTICIPANT_ID_MISSING",
        /// The server refused the credential.
        AccessDenied => "WATCH_SYNC_ACCESS_DENIED",
        /// The server answered with another non-success status.
        RequestRejected => "WATCH_SYNC_REQUEST_REJECTED",
        /// The request got no answer: timeout, connection failure, or similar.
        RequestFailed => "WATCH_SYNC_REQUEST_FAILED",
        /// The server answered, but not with the shape a listing has.
        ResponseUnreadable => "WATCH_SYNC_RESPONSE_UNREADABLE",
        /// Played items came back that could not be read as a movie or episode.
        ItemsUnreadable => "WATCH_SYNC_ITEMS_UNREADABLE",
        /// The server did not page as asked: it answered a later page from elsewhere,
        /// or stopped before the total it reported.
        PagingNotHonoured => "WATCH_SYNC_PAGING_NOT_HONOURED",
        /// The watched-set listing returned unwatched items, so its filter was not
        /// applied and the listing cannot be trusted as a played set.
        FilterNotHonoured => "WATCH_SYNC_FILTER_NOT_HONOURED",
        /// Played movies could not be matched to a Scryer title and nothing showed them
        /// to be outside Scryer (no usable external id, or a file inside a Scryer
        /// library), so a played Scryer title may be among them.
        UnmappedPlayedMovies => "WATCH_SYNC_UNMAPPED_PLAYED_MOVIES",
        /// An account's favourites include one that could not be placed on Scryer
        /// media and nothing showed it to be outside Scryer, so that account's
        /// favourites are not counted as known.
        UnplacedFavorites => "WATCH_SYNC_UNPLACED_FAVORITES",
        /// Scryer's own store could not read or write this connection's signals.
        StoreFailed => "WATCH_SYNC_STORE_FAILED",
        /// The signal source is not configured in this build.
        SourceUnavailable => "WATCH_SYNC_SOURCE_UNAVAILABLE",
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_is_a_distinct_watch_sync_name_in_screaming_snake() {
        let distinct = WatchSyncReason::CODES.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            WatchSyncReason::CODES.len(),
            "a reason is listed twice"
        );
        for reason in WatchSyncReason::CODES {
            assert!(reason.starts_with("WATCH_SYNC_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
            assert!(!reason.ends_with('_') && !reason.contains("__"), "{reason}");
        }
    }

    /// The web client keeps a literal copy of this list in
    /// `apps/scryer-web/lib/utils/watch-sync-reason.test.ts`; adding a reason
    /// here means adding it, and its translation, there too.
    #[test]
    fn the_reason_list_is_the_one_the_web_client_mirrors() {
        assert_eq!(WatchSyncReason::CODES.len(), 18);
    }
}
