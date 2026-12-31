//! Stable names for the ways an HTTP-family release cannot be grabbed or
//! downloaded.
//!
//! Each travels beside the English sentence as `extensions.reason` on a
//! `VALIDATION_ERROR`, so a client can tell them apart and say them in the
//! operator's language. A name states the condition, never the wording, and
//! is API once released.

crate::reason_codes! {
    /// Why a release offered as a plain HTTP download cannot be taken.
    pub enum HttpReleaseRefusal {
        /// The grab carries no HTTP release description: the listing that offered
        /// it has expired, and the release must be found by a new search.
        DetailsUnavailable => "HTTP_RELEASE_DETAILS_UNAVAILABLE",
        /// The provider reports the release as a live stream.
        Live => "HTTP_RELEASE_LIVE",
        /// The provider reports the release as announced but not yet available.
        Upcoming => "HTTP_RELEASE_UPCOMING",
        /// The provider reports the release as removed.
        Removed => "HTTP_RELEASE_REMOVED",
        /// The release offers no transport the HTTP downloader fetches.
        UnsupportedTransport => "HTTP_RELEASE_UNSUPPORTED_TRANSPORT",
        /// The release offers only separate audio and video tracks, which would
        /// need muxing.
        SeparateTracks => "HTTP_RELEASE_SEPARATE_TRACKS",
        /// The selection holds no direct media file.
        NoMediaResource => "HTTP_RELEASE_NO_MEDIA_RESOURCE",
        /// Subtitle sidecars are required and none in a wanted language is offered.
        NoSubtitleResource => "HTTP_RELEASE_NO_SUBTITLE_RESOURCE",
        /// No complete resource satisfies the required audio languages.
        NoAudioResource => "HTTP_RELEASE_NO_AUDIO_RESOURCE",
        /// The resource requires provider authentication the client cannot supply.
        UnsupportedAuth => "HTTP_RELEASE_UNSUPPORTED_AUTH",
        /// An opaque payload could not be identified as a supported video container.
        UnknownContainer => "HTTP_RELEASE_UNKNOWN_CONTAINER",
        /// A destination is already occupied by a different file.
        DestinationExists => "HTTP_RELEASE_DESTINATION_EXISTS",
        /// The filesystem cannot publish the partial without replacing a destination.
        PublicationFailed => "HTTP_RELEASE_PUBLICATION_FAILED",
        /// An existing output lacks matching durable publication evidence.
        RecoveryUnverified => "HTTP_RELEASE_RECOVERY_UNVERIFIED",
        /// A file's path or the job folder is not a plain relative path inside the
        /// job folder: it is absolute, empty, holds `..` or an empty component, or
        /// collides with another file of the same job.
        FilePathInvalid => "HTTP_RELEASE_FILE_PATH_INVALID",
        /// The job names more files than one download may hold.
        TooManyFiles => "HTTP_RELEASE_TOO_MANY_FILES",
        /// A file's link key is empty or longer than the downloader records.
        LinkKeyInvalid => "HTTP_RELEASE_LINK_KEY_INVALID",
        /// A file's link is resolved on demand, and this downloader has no resolver.
        LinkSourceUnavailable => "HTTP_RELEASE_LINK_SOURCE_UNAVAILABLE",
        /// The server kept refusing freshly resolved links for a file.
        LinkRefused => "HTTP_RELEASE_LINK_REFUSED",
        /// The link source kept asking to wait, and the file was given up on.
        LinkUnavailable => "HTTP_RELEASE_LINK_UNAVAILABLE",
        /// The disk ran out of space while a downloaded file was being written.
        DiskFull => "HTTP_RELEASE_DISK_FULL",
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_is_a_distinct_http_release_name_in_screaming_snake() {
        let distinct = HttpReleaseRefusal::CODES.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            HttpReleaseRefusal::CODES.len(),
            "a reason is listed twice"
        );
        for reason in HttpReleaseRefusal::CODES {
            assert!(reason.starts_with("HTTP_RELEASE_"), "{reason}");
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
