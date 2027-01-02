//! Refusals raised by the shared application services: access, title identity
//! and download client lookups.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason a refusal raised by the shared application services can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum ServiceReason {
        /// Maintenance operation in progress.
        MaintenanceOperationProgress => "SERVICES_MAINTENANCE_OPERATION_PROGRESS",
        /// You do not have permission to perform this action.
        ActionPermissionDenied => "SERVICES_ACTION_PERMISSION_DENIED",
        /// You do not have access to this library.
        LibraryAccessDenied => "SERVICES_LIBRARY_ACCESS_DENIED",
        /// A title identity is required.
        TitleIdentityRequired => "SERVICES_TITLE_IDENTITY_REQUIRED",
        /// Movie metadata response missing title was not found.
        MovieMetadataResponseMissingTitleNotFound => "SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND",
        /// Title ids must be positive.
        TitleIdsOutOfRange => "SERVICES_TITLE_IDS_OUT_OF_RANGE",
        /// Download client item id is required.
        DownloadClientItemIdRequired => "SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED",
        /// Completed download was not found.
        CompletedDownloadNotFound => "SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND",
        /// Download client  references proxy configuration , which was not found.
        DownloadClientReferencesProxyConfigurationWhichNotFound => "SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND",
        /// The download client is assigned a proxy that is disabled.
        DownloadClientAssignedProxyWhichDisabled => "SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED",
    }
}
