//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why a source image could not be decoded.
    pub enum ImageDecodeReason {
        /// failed to decode image: {err}
        DecodeFailed => "MEDIA_IMAGE_DECODE_FAILED",
        /// failed to detect image format: {err}
        FormatDetectionFailed => "MEDIA_IMAGE_FORMAT_DETECTION_FAILED",
        /// image dimensions must be non-zero
        DimensionsEmpty => "MEDIA_IMAGE_DIMENSIONS_EMPTY",
        /// image declares more pixels than artwork may have
        DimensionsTooLarge => "MEDIA_IMAGE_DIMENSIONS_TOO_LARGE",
        /// progressive JPEG samples another component more finely across than its first component
        JpegSamplingUnsupported => "MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED",
        /// JPEG data ends before the last pixel
        Truncated => "MEDIA_IMAGE_TRUNCATED",
        /// unsupported image format
        FormatUnsupported => "MEDIA_IMAGE_FORMAT_UNSUPPORTED",
    }
}

scryer_application::reason_codes! {
    /// Why a cached JPEG could not be converted.
    pub enum CachedImageReason {
        /// cached image is not a JPEG
        ImageNotJpeg => "MEDIA_CACHED_IMAGE_NOT_JPEG",
        /// cached JPEG encoder returned invalid AVIF. A released code that is no
        /// longer raised; it stays so clients that know it keep translating it.
        AvifInvalid => "MEDIA_CACHED_AVIF_INVALID",
        /// cached JPEG encoder returned invalid WebP
        WebpInvalid => "MEDIA_CACHED_WEBP_INVALID",
        /// cached JPEG exceeds source size limit
        JpegTooLarge => "MEDIA_CACHED_JPEG_TOO_LARGE",
        /// failed to decode cached JPEG: {error}
        JpegDecodeFailed => "MEDIA_CACHED_JPEG_DECODE_FAILED",
        /// invalid cached JPEG size or target width
        JpegDimensionsInvalid => "MEDIA_CACHED_JPEG_DIMENSIONS_INVALID",
        /// unsupported cached JPEG kind
        JpegKindUnsupported => "MEDIA_CACHED_JPEG_KIND_UNSUPPORTED",
    }
}

scryer_application::reason_codes! {
    /// Why the image proxy refused a source or its response.
    pub enum ImageProxyReason {
        /// image proxy response bytes do not match its image content type
        ContentTypeMismatch => "MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH",
        /// image proxy response is too large
        ResponseTooLarge => "MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE",
        /// unapproved image proxy source
        SourceUnapproved => "MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED",
        /// unsupported image proxy content type
        ContentTypeUnsupported => "MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED",
    }
}

scryer_application::reason_codes! {
    /// Why title artwork could not be fetched or processed.
    pub enum TitleImageReason {
        /// artwork worker count must be between one and four
        ArtworkWorkerCountInvalid => "MEDIA_ARTWORK_WORKER_COUNT_INVALID",
        /// invalid title image URL: {error}
        UrlInvalid => "MEDIA_TITLE_IMAGE_URL_INVALID",
        /// title image exceeds max size of {} bytes
        TooLarge => "MEDIA_TITLE_IMAGE_TOO_LARGE",
        /// title image redirects are not allowed
        RedirectForbidden => "MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN",
        /// title image URL must not be empty
        UrlEmpty => "MEDIA_TITLE_IMAGE_URL_EMPTY",
        /// title image URL must not include credentials
        UrlCredentialsForbidden => "MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN",
        /// title image URL must use http or https
        UrlSchemeUnsupported => "MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED",
        /// title image URL must include a host
        UrlHostRequired => "MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED",
        /// unsupported title image content type: {content_type}
        ContentTypeUnsupported => "MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED",
        /// The image source failed public HTTP URL validation.
        SourceRejected => "MEDIA_IMAGE_SOURCE_REJECTED",
        /// The title image host is not an approved artwork provider.
        HostUnapproved => "MEDIA_TITLE_IMAGE_HOST_UNAPPROVED",
    }
}

scryer_application::reason_codes! {
    /// Why a library, its roots, a scan of it or a move into it was refused.
    pub enum LibraryStoreReason {
        /// batch size must be greater than 0
        ScanBatchSizeInvalid => "MEDIA_SCAN_BATCH_SIZE_INVALID",
        /// library {library_id} does not exist
        DestinationLibraryNotFound => "MEDIA_DESTINATION_LIBRARY_NOT_FOUND",
        /// library {} does not exist for facet {}
        FacetLibraryNotFound => "MEDIA_FACET_LIBRARY_NOT_FOUND",
        /// library {library_id}
        NotFound => "MEDIA_LIBRARY_NOT_FOUND",
        /// library path must be a directory
        PathNotDirectory => "MEDIA_LIBRARY_PATH_NOT_DIRECTORY",
        /// library path error: {err}
        PathUnavailable => "MEDIA_LIBRARY_PATH_UNAVAILABLE",
        /// library root '{path}' is already configured as root {conflicting}
        RootAlreadyConfigured => "MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED",
        /// library root {root_id}
        RootNotFound => "MEDIA_LIBRARY_ROOT_NOT_FOUND",
        /// a library root path cannot be empty
        RootPathEmpty => "MEDIA_LIBRARY_ROOT_PATH_EMPTY",
        /// library root cannot be removed while titles reference it
        RootReferenced => "MEDIA_LIBRARY_ROOT_REFERENCED",
        /// stored library root was resubmitted by path without its id
        RootIdRequired => "MEDIA_LIBRARY_ROOT_ID_REQUIRED",
        /// one library edit named the same stored root id more than once
        RootIdDuplicated => "MEDIA_LIBRARY_ROOT_ID_DUPLICATED",
        /// location operation {operation_id}
        LocationOperationNotFound => "MEDIA_LOCATION_OPERATION_NOT_FOUND",
        /// a transfer needs both a destination library and a destination root
        TransferDestinationRequired => "MEDIA_TRANSFER_DESTINATION_REQUIRED",
    }
}

scryer_application::reason_codes! {
    /// Why a library recovery was refused or stopped.
    pub enum RecoveryReason {
        /// Invalid recovery operation
        OperationInvalid => "MEDIA_RECOVERY_OPERATION_INVALID",
        /// Media changed during recovery
        MediaChanged => "MEDIA_RECOVERY_MEDIA_CHANGED",
        /// Missing recovery root
        RootMissing => "MEDIA_RECOVERY_ROOT_MISSING",
        /// Recovery canceled before catalog commit; original mappings preserved
        CanceledBeforeCommit => "MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT",
        /// Recovery catalog evidence limit exceeded; no changes made
        CatalogEvidenceLimitExceeded => "MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED",
        /// Recovery file has no durable verification receipt
        VerificationReceiptRequired => "MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED",
        /// Recovery identity changed
        IdentityChanged => "MEDIA_RECOVERY_IDENTITY_CHANGED",
        /// Recovery operation no longer exists
        OperationNotFound => "MEDIA_RECOVERY_OPERATION_NOT_FOUND",
        /// Recovery plan changed or remains unresolved
        PlanUnresolved => "MEDIA_RECOVERY_PLAN_UNRESOLVED",
        /// Recovery requires matching full verification receipts
        VerificationMismatch => "MEDIA_RECOVERY_VERIFICATION_MISMATCH",
        /// Recovery staging evidence limit exceeded
        StagingEvidenceLimitExceeded => "MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED",
        /// Recovery cannot be replanned in its current state
        NotReplannable => "MEDIA_RECOVERY_NOT_REPLANNABLE",
        /// Selected root changed
        SelectedRootChanged => "MEDIA_SELECTED_ROOT_CHANGED",
        /// Title no longer exists
        TitleNotFound => "MEDIA_RECOVERY_TITLE_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why a title could not be read, changed, matched or merged.
    pub enum TitleStoreReason {
        /// changing a title facet is not supported because titles cannot move between libraries
        FacetChangeUnsupported => "MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED",
        /// external ids already map to multiple titles
        ExternalIdAmbiguous => "MEDIA_EXTERNAL_ID_AMBIGUOUS",
        /// at least one title field must be provided
        UpdateEmpty => "MEDIA_TITLE_UPDATE_EMPTY",
        /// pending import {pending_import_id} could not be resolved for title {}
        PendingImportUnresolved => "MEDIA_PENDING_IMPORT_UNRESOLVED",
        /// selected movie has no supported identity
        MovieIdentityUnsupported => "MEDIA_MOVIE_IDENTITY_UNSUPPORTED",
        /// slug '{slug}' maps to multiple titles
        SlugAmbiguous => "MEDIA_TITLE_SLUG_AMBIGUOUS",
        /// title name cannot be empty
        NameEmpty => "MEDIA_TITLE_NAME_EMPTY",
        /// title {id}
        NotFound => "TITLE_NOT_FOUND",
        /// The selected titles cannot be merged.
        MergeBlocked => "MEDIA_TITLE_MERGE_BLOCKED",
    }
}

scryer_application::reason_codes! {
    /// Why a title tag could not be found, added or applied.
    pub enum TitleTagReason {
        /// a title can carry at most {MAX_USER_TAGS_PER_TITLE} tags; this change would leave it with {user_tag_count}
        LimitExceeded => "MEDIA_TITLE_TAG_LIMIT_EXCEEDED",
        /// title tag {id}
        NotFound => "MEDIA_TITLE_TAG_NOT_FOUND",
        /// A title tag with the normalized label already exists.
        AlreadyExists => "TAG_ALREADY_EXISTS",
    }
}

scryer_application::reason_codes! {
    /// Why a series' collection, episode or linked movie could not be read or changed.
    pub enum ShowStoreReason {
        /// collection {collection_id}
        CollectionNotFound => "MEDIA_COLLECTION_NOT_FOUND",
        /// episode {episode_id}
        EpisodeNotFound => "MEDIA_EPISODE_NOT_FOUND",
        /// at least one collection field must be provided
        CollectionUpdateEmpty => "MEDIA_COLLECTION_UPDATE_EMPTY",
        /// at least one episode field must be provided
        EpisodeUpdateEmpty => "MEDIA_EPISODE_UPDATE_EMPTY",
        /// series movie link {link_id}
        SeriesMovieLinkNotFound => "MEDIA_SERIES_MOVIE_LINK_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why a disc episode mapping was refused.
    pub enum DiscEpisodeReason {
        /// disc episode belongs to a different title or no longer exists
        TitleMismatch => "MEDIA_DISC_EPISODE_TITLE_MISMATCH",
        /// duplicate disc episode mapping
        MappingDuplicate => "MEDIA_DISC_EPISODE_MAPPING_DUPLICATE",
        /// invalid or incomplete disc episode mapping
        MappingInvalid => "MEDIA_DISC_EPISODE_MAPPING_INVALID",
    }
}

scryer_application::reason_codes! {
    /// Why a media file could not be changed or renamed.
    pub enum MediaFileReason {
        /// media file ownership changed
        OwnershipChanged => "MEDIA_FILE_OWNERSHIP_CHANGED",
        /// rename target path is required for move actions
        RenameTargetPathRequired => "MEDIA_RENAME_TARGET_PATH_REQUIRED",
    }
}

scryer_application::reason_codes! {
    /// Why a media request could not be read, approved or reopened.
    pub enum MediaRequestReason {
        /// only a dismissed media request can be reopened
        NotDismissed => "MEDIA_REQUEST_NOT_DISMISSED",
        /// media request {request_id}
        NotFound => "MEDIA_REQUEST_NOT_FOUND",
        /// media request is no longer pending
        StateNotPending => "MEDIA_REQUEST_STATE_NOT_PENDING",
        /// request is no longer pending
        NotPending => "MEDIA_REQUEST_NOT_PENDING",
        /// request title changed during approval; retry
        ApprovalTitleChanged => "MEDIA_REQUEST_APPROVAL_TITLE_CHANGED",
    }
}

scryer_application::reason_codes! {
    /// Why a list account, subscription, exclusion or selection could not be used.
    pub enum ListStoreReason {
        /// list account {id}
        AccountNotFound => "MEDIA_LIST_ACCOUNT_NOT_FOUND",
        /// list exclusion {id}
        ExclusionNotFound => "MEDIA_LIST_EXCLUSION_NOT_FOUND",
        /// list movie selection is missing
        MovieSelectionMissing => "MEDIA_LIST_MOVIE_SELECTION_MISSING",
        /// list subscription {id}
        SubscriptionNotFound => "MEDIA_LIST_SUBSCRIPTION_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why a lifecycle claim could not be extended or used.
    pub enum LifecycleClaimReason {
        /// claim extension must be in the future
        ExtensionNotFuture => "MEDIA_CLAIM_EXTENSION_NOT_FUTURE",
        /// claim extension must lengthen a live finite lease
        ExtensionNotLonger => "MEDIA_CLAIM_EXTENSION_NOT_LONGER",
        /// lifecycle claim is no longer live
        NotLive => "MEDIA_LIFECYCLE_CLAIM_NOT_LIVE",
    }
}

scryer_application::reason_codes! {
    /// Why a media server connection or its playback mapping could not be used.
    pub enum MediaServerStoreReason {
        /// media server connection {id}
        ConnectionNotFound => "MEDIA_SERVER_CONNECTION_NOT_FOUND",
        /// playback mapping connection ID does not match persistence target
        PlaybackConnectionMismatch => "MEDIA_PLAYBACK_CONNECTION_MISMATCH",
    }
}

#[cfg(test)]
mod tests {
    /// Every enum's codes beside the codes clients know, in order.
    const PINNED: &[(&[&str], &[&str])] = &[
        (
            super::ImageDecodeReason::CODES,
            &[
                "MEDIA_IMAGE_DECODE_FAILED",
                "MEDIA_IMAGE_FORMAT_DETECTION_FAILED",
                "MEDIA_IMAGE_DIMENSIONS_EMPTY",
                "MEDIA_IMAGE_DIMENSIONS_TOO_LARGE",
                "MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED",
                "MEDIA_IMAGE_TRUNCATED",
                "MEDIA_IMAGE_FORMAT_UNSUPPORTED",
            ],
        ),
        (
            super::CachedImageReason::CODES,
            &[
                "MEDIA_CACHED_IMAGE_NOT_JPEG",
                "MEDIA_CACHED_AVIF_INVALID",
                "MEDIA_CACHED_WEBP_INVALID",
                "MEDIA_CACHED_JPEG_TOO_LARGE",
                "MEDIA_CACHED_JPEG_DECODE_FAILED",
                "MEDIA_CACHED_JPEG_DIMENSIONS_INVALID",
                "MEDIA_CACHED_JPEG_KIND_UNSUPPORTED",
            ],
        ),
        (
            super::ImageProxyReason::CODES,
            &[
                "MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH",
                "MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE",
                "MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED",
                "MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED",
            ],
        ),
        (
            super::TitleImageReason::CODES,
            &[
                "MEDIA_ARTWORK_WORKER_COUNT_INVALID",
                "MEDIA_TITLE_IMAGE_URL_INVALID",
                "MEDIA_TITLE_IMAGE_TOO_LARGE",
                "MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN",
                "MEDIA_TITLE_IMAGE_URL_EMPTY",
                "MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN",
                "MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED",
                "MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED",
                "MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED",
                "MEDIA_IMAGE_SOURCE_REJECTED",
                "MEDIA_TITLE_IMAGE_HOST_UNAPPROVED",
            ],
        ),
        (
            super::LibraryStoreReason::CODES,
            &[
                "MEDIA_SCAN_BATCH_SIZE_INVALID",
                "MEDIA_DESTINATION_LIBRARY_NOT_FOUND",
                "MEDIA_FACET_LIBRARY_NOT_FOUND",
                "MEDIA_LIBRARY_NOT_FOUND",
                "MEDIA_LIBRARY_PATH_NOT_DIRECTORY",
                "MEDIA_LIBRARY_PATH_UNAVAILABLE",
                "MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED",
                "MEDIA_LIBRARY_ROOT_NOT_FOUND",
                "MEDIA_LIBRARY_ROOT_PATH_EMPTY",
                "MEDIA_LIBRARY_ROOT_REFERENCED",
                "MEDIA_LIBRARY_ROOT_ID_REQUIRED",
                "MEDIA_LIBRARY_ROOT_ID_DUPLICATED",
                "MEDIA_LOCATION_OPERATION_NOT_FOUND",
                "MEDIA_TRANSFER_DESTINATION_REQUIRED",
            ],
        ),
        (
            super::RecoveryReason::CODES,
            &[
                "MEDIA_RECOVERY_OPERATION_INVALID",
                "MEDIA_RECOVERY_MEDIA_CHANGED",
                "MEDIA_RECOVERY_ROOT_MISSING",
                "MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT",
                "MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED",
                "MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED",
                "MEDIA_RECOVERY_IDENTITY_CHANGED",
                "MEDIA_RECOVERY_OPERATION_NOT_FOUND",
                "MEDIA_RECOVERY_PLAN_UNRESOLVED",
                "MEDIA_RECOVERY_VERIFICATION_MISMATCH",
                "MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED",
                "MEDIA_RECOVERY_NOT_REPLANNABLE",
                "MEDIA_SELECTED_ROOT_CHANGED",
                "MEDIA_RECOVERY_TITLE_NOT_FOUND",
            ],
        ),
        (
            super::TitleStoreReason::CODES,
            &[
                "MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED",
                "MEDIA_EXTERNAL_ID_AMBIGUOUS",
                "MEDIA_TITLE_UPDATE_EMPTY",
                "MEDIA_PENDING_IMPORT_UNRESOLVED",
                "MEDIA_MOVIE_IDENTITY_UNSUPPORTED",
                "MEDIA_TITLE_SLUG_AMBIGUOUS",
                "MEDIA_TITLE_NAME_EMPTY",
                "TITLE_NOT_FOUND",
                "MEDIA_TITLE_MERGE_BLOCKED",
            ],
        ),
        (
            super::TitleTagReason::CODES,
            &[
                "MEDIA_TITLE_TAG_LIMIT_EXCEEDED",
                "MEDIA_TITLE_TAG_NOT_FOUND",
                "TAG_ALREADY_EXISTS",
            ],
        ),
        (
            super::ShowStoreReason::CODES,
            &[
                "MEDIA_COLLECTION_NOT_FOUND",
                "MEDIA_EPISODE_NOT_FOUND",
                "MEDIA_COLLECTION_UPDATE_EMPTY",
                "MEDIA_EPISODE_UPDATE_EMPTY",
                "MEDIA_SERIES_MOVIE_LINK_NOT_FOUND",
            ],
        ),
        (
            super::DiscEpisodeReason::CODES,
            &[
                "MEDIA_DISC_EPISODE_TITLE_MISMATCH",
                "MEDIA_DISC_EPISODE_MAPPING_DUPLICATE",
                "MEDIA_DISC_EPISODE_MAPPING_INVALID",
            ],
        ),
        (
            super::MediaFileReason::CODES,
            &[
                "MEDIA_FILE_OWNERSHIP_CHANGED",
                "MEDIA_RENAME_TARGET_PATH_REQUIRED",
            ],
        ),
        (
            super::MediaRequestReason::CODES,
            &[
                "MEDIA_REQUEST_NOT_DISMISSED",
                "MEDIA_REQUEST_NOT_FOUND",
                "MEDIA_REQUEST_STATE_NOT_PENDING",
                "MEDIA_REQUEST_NOT_PENDING",
                "MEDIA_REQUEST_APPROVAL_TITLE_CHANGED",
            ],
        ),
        (
            super::ListStoreReason::CODES,
            &[
                "MEDIA_LIST_ACCOUNT_NOT_FOUND",
                "MEDIA_LIST_EXCLUSION_NOT_FOUND",
                "MEDIA_LIST_MOVIE_SELECTION_MISSING",
                "MEDIA_LIST_SUBSCRIPTION_NOT_FOUND",
            ],
        ),
        (
            super::LifecycleClaimReason::CODES,
            &[
                "MEDIA_CLAIM_EXTENSION_NOT_FUTURE",
                "MEDIA_CLAIM_EXTENSION_NOT_LONGER",
                "MEDIA_LIFECYCLE_CLAIM_NOT_LIVE",
            ],
        ),
        (
            super::MediaServerStoreReason::CODES,
            &[
                "MEDIA_SERVER_CONNECTION_NOT_FOUND",
                "MEDIA_PLAYBACK_CONNECTION_MISMATCH",
            ],
        ),
    ];

    #[test]
    fn every_reason_keeps_its_code() {
        for (codes, pinned) in PINNED {
            assert_eq!(codes, pinned);
        }
    }

    #[test]
    fn every_declared_reason_is_listed() {
        let declared = include_str!("error_reasons.rs")
            .lines()
            .filter(|line| line.contains(" => \""))
            .count();
        let listed: usize = PINNED.iter().map(|(_, pinned)| pinned.len()).sum();
        assert_eq!(declared, listed);
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in PINNED.iter().flat_map(|(codes, _)| codes.iter()) {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(
                ["MEDIA_", "TAG_", "TITLE_"]
                    .iter()
                    .any(|prefix| code.starts_with(prefix))
            );
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
            );
        }
    }
}
