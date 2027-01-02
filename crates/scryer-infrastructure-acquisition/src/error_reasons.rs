//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why a release's download artifact could not be fetched.
    pub enum ArtifactReason {
        /// artifact download is not supported: no indexer artifact resolver is wired
        ResolverUnavailable => "ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE",
        /// The download artifact exceeded the redirect limit.
        RedirectLimitExceeded => "ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED",
        /// Download artifact redirects must use HTTP(S) or magnet URLs.
        RedirectSchemeUnsupported => "ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED",
        /// Download artifact redirects must use HTTP(S) URLs.
        HttpRedirectSchemeUnsupported => "ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED",
        /// Download artifact redirect location was invalid.
        RedirectLocationInvalid => "ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID",
        /// The download artifact redirect looped.
        RedirectLoop => "ACQUISITION_ARTIFACT_REDIRECT_LOOP",
        /// The download artifact redirect loop was exhausted.
        RedirectBudgetExhausted => "ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED",
        /// Download artifact redirect was missing a location.
        RedirectMissingLocation => "ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION",
        /// Download artifact URL is invalid.
        UrlInvalid => "ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID",
        /// an indexer artifact source is required
        IndexerSourceRequired => "ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED",
        /// Proxied download URL does not match the assigned indexer origin.
        OriginMismatch => "ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH",
        /// release has no download artifact to fetch
        Required => "ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED",
        /// {name} resolved the download URL, but the result was not an NZB, magnet URI, or torrent file.
        TypeUnsupported => "ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED",
    }
}

scryer_application::reason_codes! {
    /// Why an NZB payload was refused.
    pub enum NzbReason {
        /// nzb download payload is {}-compressed but could not be decompressed: {error}
        DecompressionFailed => "ACQUISITION_NZB_DECOMPRESSION_FAILED",
        /// nzb download payload contains content outside its root element
        TrailingContent => "ACQUISITION_NZB_TRAILING_CONTENT",
        /// nzb download payload did not look like xml
        PayloadNotXml => "ACQUISITION_NZB_PAYLOAD_NOT_XML",
        /// nzb download payload is a {format} file; only plain, gzip, zlib or zstd NZBs can be staged
        CompressionUnsupported => "ACQUISITION_NZB_COMPRESSION_UNSUPPORTED",
        /// nzb download payload root element must be <nzb>
        RootInvalid => "ACQUISITION_NZB_ROOT_INVALID",
        /// nzb download payload was not valid xml: {error}
        XmlInvalid => "ACQUISITION_NZB_XML_INVALID",
        /// nzb XML text decode failed: {error}
        TextDecodeFailed => "ACQUISITION_NZB_TEXT_DECODE_FAILED",
        /// {label} payload exceeded {MAX_NZB_BYTES} bytes
        StagedPayloadTooLarge => "ACQUISITION_STAGED_PAYLOAD_TOO_LARGE",
        /// {name} resolved invalid NZB bytes.
        ResolvedInvalid => "ACQUISITION_RESOLVED_NZB_INVALID",
        /// resolved NZB download artifact exceeded {} bytes
        ArtifactTooLarge => "ACQUISITION_NZB_ARTIFACT_TOO_LARGE",
    }
}

scryer_application::reason_codes! {
    /// Why the proxy chosen for a request could not be used.
    pub enum ProxyReason {
        /// caps refresh for indexer {} was not given its assigned proxy; refusing to send it directly
        IndexerCapsProxyRequired => "ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED",
        /// download client {} is assigned a proxy but the proxy repository is not wired
        RepositoryUnavailable => "ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE",
        /// download client {} is assigned proxy {proxy_config_id}, which is disabled
        DownloadProxyDisabled => "ACQUISITION_DOWNLOAD_PROXY_DISABLED",
        /// download client {} references proxy configuration {proxy_config_id}, which was not found
        DownloadProxyNotFound => "ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND",
        /// Proxy configuration was not found.
        IndexerProxyNotFound => "ACQUISITION_INDEXER_PROXY_NOT_FOUND",
        /// proxy config {id}
        ConfigNotFound => "ACQUISITION_PROXY_CONFIG_NOT_FOUND",
        /// Proxy is disabled for this indexer.
        IndexerProxyDisabled => "ACQUISITION_INDEXER_PROXY_DISABLED",
        /// The assigned transport proxy configuration is invalid.
        TransportProxyInvalid => "ACQUISITION_TRANSPORT_PROXY_INVALID",
    }
}

scryer_application::reason_codes! {
    /// Why the HTTP downloader refused its settings, its download directory or a
    /// download.
    pub enum HttpDownloadReason {
        /// bandwidth_limit_kbps must be zero or more, not {value}
        BandwidthLimitNegative => "ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE",
        /// {label} must be between 1 and {max}, not {value}
        SettingOutOfRange => "ACQUISITION_HTTP_SETTING_OUT_OF_RANGE",
        /// this download was already submitted to the HTTP downloader
        AlreadySubmitted => "ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED",
        /// the download directory {} is not a directory
        DirectoryNotDirectory => "ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY",
        /// the download directory {} is not reachable: {error}
        DirectoryUnreachable => "ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE",
        /// the download directory is not writable ({}): {error}
        DirectoryNotWritable => "ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE",
        /// a {} download cannot be paused
        NotPausable => "ACQUISITION_DOWNLOAD_NOT_PAUSABLE",
        /// a {} download cannot be resumed
        NotResumable => "ACQUISITION_DOWNLOAD_NOT_RESUMABLE",
        /// the HTTP downloader needs a download directory
        DirectoryRequired => "ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED",
        /// the HTTP downloader has no download {id}
        DownloadNotFound => "ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND",
        /// the HTTP downloader's download directory must be an absolute path, not {}
        DirectoryNotAbsolute => "ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE",
        /// the HTTP downloader's queue at {} is not writable: {error}
        QueueNotWritable => "ACQUISITION_HTTP_QUEUE_NOT_WRITABLE",
        /// the HTTP downloader's queue at {} cannot be inspected: {error}
        QueueUnreadable => "ACQUISITION_HTTP_QUEUE_UNREADABLE",
        /// the output name {raw:?} is not a plain file name
        OutputFilenameInvalid => "ACQUISITION_OUTPUT_FILENAME_INVALID",
    }
}

scryer_application::reason_codes! {
    /// Why a download client, its configuration or the routing to it was refused.
    pub enum DownloadClientReason {
        /// client id is required
        ClientIdRequired => "ACQUISITION_CLIENT_ID_REQUIRED",
        /// download client config {id}
        ConfigNotFound => "ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND",
        /// download client {} is disabled
        Disabled => "ACQUISITION_DOWNLOAD_CLIENT_DISABLED",
        /// download client not found: {client_id}
        RoutedClientNotFound => "ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND",
        /// download client not found for type: {client_type}
        TypeNotFound => "ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND",
        /// download client {pinned_client_id} does not exist
        NotFound => "ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND",
        /// download client item not found: {id}
        ItemNotFound => "ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND",
        /// download client is missing or disabled
        Unavailable => "ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE",
        /// download client {} has no valid base URL
        BaseUrlInvalid => "ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID",
        /// download client {} (sabnzbd) requires an API key or username/password
        CredentialsRequired => "ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED",
        /// invalid download client config JSON: {error}
        ConfigInvalid => "ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID",
        /// invalid URL: {error}
        UrlInvalid => "ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID",
        /// job ID and replacement password are required
        PasswordRetryInputRequired => "ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED",
        /// at least one download client config field must be provided
        UpdateEmpty => "ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY",
        /// replacement password is required
        ReplacementPasswordRequired => "ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED",
        /// sabnzbd requires an API key or username/password
        SabnzbdCredentialsRequired => "ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED",
        /// InfiniDysk requires an API key
        InfinidyskApiKeyRequired => "ACQUISITION_INFINIDYSK_API_KEY_REQUIRED",
        /// a selected client requires a release protocol
        ReleaseProtocolRequired => "ACQUISITION_RELEASE_PROTOCOL_REQUIRED",
        /// Selected download client is no longer eligible. Refresh routing and retry.
        RoutingStale => "ACQUISITION_DOWNLOAD_ROUTING_STALE",
        /// source hint must be an NZB URL; got {source_hint}
        SourceNotNzbUrl => "ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL",
        /// source hint is required to queue a download
        SourceRequired => "ACQUISITION_DOWNLOAD_SOURCE_REQUIRED",
        /// test connection is not supported for client type '{client_type}'
        ConnectionTestUnsupported => "ACQUISITION_CONNECTION_TEST_UNSUPPORTED",
        /// cannot compute base URL from config - host is required
        HostRequired => "ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED",
        /// unsupported download client type '{}' for config {}
        TypeUnsupported => "ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED",
        /// URL must not include embedded credentials
        UrlCredentialsForbidden => "ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN",
        /// URL must use http or https
        UrlSchemeUnsupported => "ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED",
        /// URL must include a host
        UrlHostRequired => "ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED",
        /// No enabled compatible download client is allowed by routing.
        NoRoutableClient => "ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT",
    }
}

scryer_application::reason_codes! {
    /// Why NZBGet, or a request to it, was refused.
    pub enum NzbgetReason {
        /// invalid nzbget job ID
        JobIdInvalid => "ACQUISITION_NZBGET_JOB_ID_INVALID",
        /// invalid nzbget queue id: {id}
        QueueIdInvalid => "ACQUISITION_NZBGET_QUEUE_ID_INVALID",
        /// NZBGet does not support this request signature.
        MethodUnavailable => "ACQUISITION_NZBGET_METHOD_UNAVAILABLE",
        /// The NZBGet server is older than the 12.0 release the append API needs.
        VersionUnsupported => "ACQUISITION_NZBGET_VERSION_UNSUPPORTED",
        /// NZBGet's KeepHistory is 0, so completed downloads vanish before they can be imported.
        KeepHistoryDisabled => "ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED",
    }
}

scryer_application::reason_codes! {
    /// Why an indexer, its configuration or a search of it was refused.
    pub enum IndexerReason {
        /// indexer caps base_url is invalid: {error}
        CapsBaseUrlInvalid => "ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID",
        /// indexer caps refresh requires a base_url
        CapsBaseUrlRequired => "ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED",
        /// indexer config_json is invalid: {error}
        ConfigJsonInvalid => "ACQUISITION_INDEXER_CONFIG_JSON_INVALID",
        /// indexer config {id}
        ConfigNotFound => "ACQUISITION_INDEXER_CONFIG_NOT_FOUND",
        /// indexer mapping changed; refresh routing and retry
        MappingChanged => "ACQUISITION_INDEXER_MAPPING_CHANGED",
        /// indexer routing is unavailable
        RoutingUnavailable => "ACQUISITION_INDEXER_ROUTING_UNAVAILABLE",
        /// Indexer settings changed during validation; reload and try again
        SettingsStale => "ACQUISITION_INDEXER_SETTINGS_STALE",
        /// indexer {id} no longer exists
        NotFound => "ACQUISITION_INDEXER_NOT_FOUND",
        /// invalid indexer error cursor
        ErrorCursorInvalid => "ACQUISITION_INDEXER_ERROR_CURSOR_INVALID",
        /// at least one indexer config field must be provided
        UpdateEmpty => "ACQUISITION_INDEXER_UPDATE_EMPTY",
        /// search facet is required
        SearchFacetRequired => "ACQUISITION_SEARCH_FACET_REQUIRED",
        /// unsupported ID search facet: {other}
        IdSearchFacetUnsupported => "ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED",
        /// unsupported indexer provider: '{provider}'
        ProviderUnsupported => "ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED",
        /// unsupported search facet: {other}
        SearchFacetUnsupported => "ACQUISITION_SEARCH_FACET_UNSUPPORTED",
    }
}

scryer_application::reason_codes! {
    /// Why Prowlarr, or a request to it, was refused.
    pub enum ProwlarrReason {
        /// Prowlarr parent configs are management-only; search through synced child indexers
        ParentSearchUnsupported => "ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED",
        /// The Prowlarr configuration is invalid.
        ConfigInvalid => "ACQUISITION_PROWLARR_CONFIG_INVALID",
        /// Prowlarr rejected the configured credentials.
        AuthFailed => "ACQUISITION_PROWLARR_AUTH_FAILED",
        /// The Prowlarr server is older than the oldest release Scryer supports.
        VersionUnsupported => "ACQUISITION_PROWLARR_VERSION_UNSUPPORTED",
    }
}

scryer_application::reason_codes! {
    /// Why a change to a seeding profile was refused.
    pub enum SeedingProfileReason {
        /// seeding profile name '{name}' is already in use
        NameConflict => "ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT",
        /// seeding profile {id}
        NotFound => "ACQUISITION_SEEDING_PROFILE_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why a reference to a Weaver job was refused.
    pub enum WeaverJobReason {
        /// invalid weaver job id: {id}
        IdInvalid => "ACQUISITION_WEAVER_JOB_ID_INVALID",
        /// invalid Weaver job identity
        IdentityInvalid => "ACQUISITION_WEAVER_JOB_IDENTITY_INVALID",
    }
}

scryer_application::reason_codes! {
    /// Why a Weaver reply could not be read. Each travels as
    /// [`scryer_application::AppError::RepositoryFailed`] beside the unchanged
    /// sentence.
    pub enum WeaverReplyReason {
        /// Weaver's reply was not the JSON document the request expects.
        Unreadable => "ACQUISITION_WEAVER_REPLY_UNREADABLE",
        /// Weaver's GraphQL reply carried neither data nor an error.
        DataMissing => "ACQUISITION_WEAVER_REPLY_DATA_MISSING",
        /// Weaver's reply left out the field the request asked for.
        ResultMissing => "ACQUISITION_WEAVER_REPLY_RESULT_MISSING",
        /// Weaver's reply passed the size Scryer reads for that request.
        TooLarge => "ACQUISITION_WEAVER_REPLY_TOO_LARGE",
    }
}

scryer_application::reason_codes! {
    /// What the connected Weaver is too old to serve.
    pub enum WeaverUnsupportedReason {
        /// Weaver's published schema does not support SystemMetrics.
        SystemMetrics => "ACQUISITION_WEAVER_SCHEMA_SYSTEM_METRICS_UNSUPPORTED",
        /// Weaver's published schema does not support QueueItems.
        QueueItems => "ACQUISITION_WEAVER_SCHEMA_QUEUE_ITEMS_UNSUPPORTED",
        /// Weaver's published schema does not support AttributeEquals.
        AttributeEquals => "ACQUISITION_WEAVER_SCHEMA_ATTRIBUTE_EQUALS_UNSUPPORTED",
        /// Weaver's published schema does not support HistoryItem.
        HistoryItem => "ACQUISITION_WEAVER_SCHEMA_HISTORY_ITEM_UNSUPPORTED",
        /// Weaver's published schema does not support HistoryItems.
        HistoryItems => "ACQUISITION_WEAVER_SCHEMA_HISTORY_ITEMS_UNSUPPORTED",
        /// Weaver's published schema does not support PostedFileNames.
        PostedFileNames => "ACQUISITION_WEAVER_SCHEMA_POSTED_FILE_NAMES_UNSUPPORTED",
        /// Weaver's published schema does not list a finished job's files.
        CompletedFiles => "ACQUISITION_WEAVER_SCHEMA_COMPLETED_FILES_UNSUPPORTED",
        /// Weaver's published schema does not support PasswordCandidates.
        PasswordCandidates => "ACQUISITION_WEAVER_SCHEMA_PASSWORD_CANDIDATES_UNSUPPORTED",
        /// Weaver's published schema does not support SubmitNzbInput.
        SubmitNzbInput => "ACQUISITION_WEAVER_SCHEMA_SUBMIT_NZB_INPUT_UNSUPPORTED",
        /// Weaver's published schema does not support SubmitInputArgument.
        SubmitInputArgument => "ACQUISITION_WEAVER_SCHEMA_SUBMIT_INPUT_ARGUMENT_UNSUPPORTED",
        /// Weaver's published schema does not support SubmissionAccepted.
        SubmissionAccepted => "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_ACCEPTED_UNSUPPORTED",
        /// Weaver's published schema does not support SubmissionStatus.
        SubmissionStatus => "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_STATUS_UNSUPPORTED",
        /// Weaver's published schema does not support SubmissionMessage.
        SubmissionMessage => "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_MESSAGE_UNSUPPORTED",
        /// Weaver's published schema does not support SubmissionJobId.
        SubmissionJobId => "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_JOB_ID_UNSUPPORTED",
        /// Weaver's published schema does not support SubmissionErrorCode.
        SubmissionErrorCode => "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_ERROR_CODE_UNSUPPORTED",
        /// Weaver's published schema does not support PauseQueueItem.
        PauseQueueItem => "ACQUISITION_WEAVER_SCHEMA_PAUSE_QUEUE_ITEM_UNSUPPORTED",
        /// Weaver's published schema does not support ResumeQueueItem.
        ResumeQueueItem => "ACQUISITION_WEAVER_SCHEMA_RESUME_QUEUE_ITEM_UNSUPPORTED",
        /// Weaver's published schema does not support PasswordArgument.
        PasswordArgument => "ACQUISITION_WEAVER_SCHEMA_PASSWORD_ARGUMENT_UNSUPPORTED",
        /// Weaver's published schema does not support ReprocessJob.
        ReprocessJob => "ACQUISITION_WEAVER_SCHEMA_REPROCESS_JOB_UNSUPPORTED",
        /// Weaver's published schema does not support DeleteFiles.
        DeleteFiles => "ACQUISITION_WEAVER_SCHEMA_DELETE_FILES_UNSUPPORTED",
        /// Weaver's published schema does not support DeleteFilesVariable.
        DeleteFilesVariable => "ACQUISITION_WEAVER_SCHEMA_DELETE_FILES_VARIABLE_UNSUPPORTED",
        /// Weaver's published schema does not support RemoveHistoryItems.
        RemoveHistoryItems => "ACQUISITION_WEAVER_SCHEMA_REMOVE_HISTORY_ITEMS_UNSUPPORTED",
        /// Weaver's published schema does not support CancelQueueItem.
        CancelQueueItem => "ACQUISITION_WEAVER_SCHEMA_CANCEL_QUEUE_ITEM_UNSUPPORTED",
        /// Weaver's published schema does not report a queue item's protocol.
        Protocol => "ACQUISITION_WEAVER_SCHEMA_PROTOCOL_UNSUPPORTED",
        /// Weaver's published schema does not report a queue item's torrent.
        Torrent => "ACQUISITION_WEAVER_SCHEMA_TORRENT_UNSUPPORTED",
        /// Weaver's published schema does not support SubmitTorrent.
        SubmitTorrent => "ACQUISITION_WEAVER_SCHEMA_SUBMIT_TORRENT_UNSUPPORTED",
        /// Weaver's published schema does not support RemoveTorrent.
        RemoveTorrent => "ACQUISITION_WEAVER_SCHEMA_REMOVE_TORRENT_UNSUPPORTED",
        /// Weaver's published schema does not support TorrentRowUpdates.
        TorrentRowUpdates => "ACQUISITION_WEAVER_SCHEMA_TORRENT_ROW_UPDATES_UNSUPPORTED",
        /// Weaver's published schema does not support QueueFilterInput.itemIds.
        QueueItemIds => "ACQUISITION_WEAVER_SCHEMA_QUEUE_ITEM_IDS_UNSUPPORTED",
        /// The Weaver is too old for torrents (or its version cannot be read). Its NZB
        /// use is unaffected; only torrent submission and removal are refused.
        Version => "ACQUISITION_WEAVER_VERSION_UNSUPPORTED",
    }
}

/// Fact on [`WeaverUnsupportedReason::Version`]: the oldest Weaver version that takes torrents.
pub const WEAVER_REQUIRED_VERSION_FACT: &str = "requiredVersion";
/// Fact on [`WeaverUnsupportedReason::Version`]: the version the Weaver reports, absent when it cannot be read.
pub const WEAVER_REPORTED_VERSION_FACT: &str = "reportedVersion";

#[cfg(test)]
mod tests {
    use super::*;

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            ArtifactReason::CODES,
            [
                "ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE",
                "ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED",
                "ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED",
                "ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED",
                "ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID",
                "ACQUISITION_ARTIFACT_REDIRECT_LOOP",
                "ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED",
                "ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION",
                "ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID",
                "ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED",
                "ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH",
                "ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED",
                "ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED",
            ]
        );
        assert_eq!(
            NzbReason::CODES,
            [
                "ACQUISITION_NZB_DECOMPRESSION_FAILED",
                "ACQUISITION_NZB_TRAILING_CONTENT",
                "ACQUISITION_NZB_PAYLOAD_NOT_XML",
                "ACQUISITION_NZB_COMPRESSION_UNSUPPORTED",
                "ACQUISITION_NZB_ROOT_INVALID",
                "ACQUISITION_NZB_XML_INVALID",
                "ACQUISITION_NZB_TEXT_DECODE_FAILED",
                "ACQUISITION_STAGED_PAYLOAD_TOO_LARGE",
                "ACQUISITION_RESOLVED_NZB_INVALID",
                "ACQUISITION_NZB_ARTIFACT_TOO_LARGE",
            ]
        );
        assert_eq!(
            ProxyReason::CODES,
            [
                "ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED",
                "ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE",
                "ACQUISITION_DOWNLOAD_PROXY_DISABLED",
                "ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND",
                "ACQUISITION_INDEXER_PROXY_NOT_FOUND",
                "ACQUISITION_PROXY_CONFIG_NOT_FOUND",
                "ACQUISITION_INDEXER_PROXY_DISABLED",
                "ACQUISITION_TRANSPORT_PROXY_INVALID",
            ]
        );
        assert_eq!(
            HttpDownloadReason::CODES,
            [
                "ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE",
                "ACQUISITION_HTTP_SETTING_OUT_OF_RANGE",
                "ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED",
                "ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY",
                "ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE",
                "ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE",
                "ACQUISITION_DOWNLOAD_NOT_PAUSABLE",
                "ACQUISITION_DOWNLOAD_NOT_RESUMABLE",
                "ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED",
                "ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND",
                "ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE",
                "ACQUISITION_HTTP_QUEUE_NOT_WRITABLE",
                "ACQUISITION_HTTP_QUEUE_UNREADABLE",
                "ACQUISITION_OUTPUT_FILENAME_INVALID",
            ]
        );
        assert_eq!(
            DownloadClientReason::CODES,
            [
                "ACQUISITION_CLIENT_ID_REQUIRED",
                "ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND",
                "ACQUISITION_DOWNLOAD_CLIENT_DISABLED",
                "ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND",
                "ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND",
                "ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND",
                "ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND",
                "ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE",
                "ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID",
                "ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED",
                "ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID",
                "ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID",
                "ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED",
                "ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY",
                "ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED",
                "ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED",
                "ACQUISITION_INFINIDYSK_API_KEY_REQUIRED",
                "ACQUISITION_RELEASE_PROTOCOL_REQUIRED",
                "ACQUISITION_DOWNLOAD_ROUTING_STALE",
                "ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL",
                "ACQUISITION_DOWNLOAD_SOURCE_REQUIRED",
                "ACQUISITION_CONNECTION_TEST_UNSUPPORTED",
                "ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED",
                "ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED",
                "ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN",
                "ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED",
                "ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED",
                "ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT",
            ]
        );
        assert_eq!(
            NzbgetReason::CODES,
            [
                "ACQUISITION_NZBGET_JOB_ID_INVALID",
                "ACQUISITION_NZBGET_QUEUE_ID_INVALID",
                "ACQUISITION_NZBGET_METHOD_UNAVAILABLE",
                "ACQUISITION_NZBGET_VERSION_UNSUPPORTED",
                "ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED",
            ]
        );
        assert_eq!(
            IndexerReason::CODES,
            [
                "ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID",
                "ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED",
                "ACQUISITION_INDEXER_CONFIG_JSON_INVALID",
                "ACQUISITION_INDEXER_CONFIG_NOT_FOUND",
                "ACQUISITION_INDEXER_MAPPING_CHANGED",
                "ACQUISITION_INDEXER_ROUTING_UNAVAILABLE",
                "ACQUISITION_INDEXER_SETTINGS_STALE",
                "ACQUISITION_INDEXER_NOT_FOUND",
                "ACQUISITION_INDEXER_ERROR_CURSOR_INVALID",
                "ACQUISITION_INDEXER_UPDATE_EMPTY",
                "ACQUISITION_SEARCH_FACET_REQUIRED",
                "ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED",
                "ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED",
                "ACQUISITION_SEARCH_FACET_UNSUPPORTED",
            ]
        );
        assert_eq!(
            ProwlarrReason::CODES,
            [
                "ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED",
                "ACQUISITION_PROWLARR_CONFIG_INVALID",
                "ACQUISITION_PROWLARR_AUTH_FAILED",
                "ACQUISITION_PROWLARR_VERSION_UNSUPPORTED",
            ]
        );
        assert_eq!(
            SeedingProfileReason::CODES,
            [
                "ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT",
                "ACQUISITION_SEEDING_PROFILE_NOT_FOUND",
            ]
        );
        assert_eq!(
            WeaverJobReason::CODES,
            [
                "ACQUISITION_WEAVER_JOB_ID_INVALID",
                "ACQUISITION_WEAVER_JOB_IDENTITY_INVALID",
            ]
        );
        assert_eq!(
            WeaverReplyReason::CODES,
            [
                "ACQUISITION_WEAVER_REPLY_UNREADABLE",
                "ACQUISITION_WEAVER_REPLY_DATA_MISSING",
                "ACQUISITION_WEAVER_REPLY_RESULT_MISSING",
                "ACQUISITION_WEAVER_REPLY_TOO_LARGE",
            ]
        );
        assert_eq!(
            WeaverUnsupportedReason::CODES,
            [
                "ACQUISITION_WEAVER_SCHEMA_SYSTEM_METRICS_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_QUEUE_ITEMS_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_ATTRIBUTE_EQUALS_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_HISTORY_ITEM_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_HISTORY_ITEMS_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_POSTED_FILE_NAMES_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_COMPLETED_FILES_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_PASSWORD_CANDIDATES_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMIT_NZB_INPUT_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMIT_INPUT_ARGUMENT_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_ACCEPTED_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_STATUS_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_MESSAGE_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_JOB_ID_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMISSION_ERROR_CODE_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_PAUSE_QUEUE_ITEM_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_RESUME_QUEUE_ITEM_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_PASSWORD_ARGUMENT_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_REPROCESS_JOB_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_DELETE_FILES_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_DELETE_FILES_VARIABLE_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_REMOVE_HISTORY_ITEMS_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_CANCEL_QUEUE_ITEM_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_PROTOCOL_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_TORRENT_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_SUBMIT_TORRENT_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_REMOVE_TORRENT_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_TORRENT_ROW_UPDATES_UNSUPPORTED",
                "ACQUISITION_WEAVER_SCHEMA_QUEUE_ITEM_IDS_UNSUPPORTED",
                "ACQUISITION_WEAVER_VERSION_UNSUPPORTED",
            ]
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in [
            ArtifactReason::CODES,
            NzbReason::CODES,
            ProxyReason::CODES,
            HttpDownloadReason::CODES,
            DownloadClientReason::CODES,
            NzbgetReason::CODES,
            IndexerReason::CODES,
            ProwlarrReason::CODES,
            SeedingProfileReason::CODES,
            WeaverJobReason::CODES,
            WeaverReplyReason::CODES,
            WeaverUnsupportedReason::CODES,
        ]
        .into_iter()
        .flatten()
        {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(code.starts_with("ACQUISITION_"), "{code}");
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'),
                "{code}"
            );
        }
    }
}
