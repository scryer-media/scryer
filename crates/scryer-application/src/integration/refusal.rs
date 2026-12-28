//! Stable names for the conditions a request about an integration is refused
//! on: indexers, download clients, proxies, seeding profiles and the downloads
//! they track.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason an integration refusal can name. Clients key translations
    /// on the codes, so adding, renaming, or removing one must be deliberate.
    pub enum IntegrationReason {
        /// Indexer provider is unavailable.
        IndexerProviderUnavailable => "INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE",
        /// Plugin returned invalid config fields.
        PluginReturnedInvalidConfigFields => "INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS",
        /// Indexer settings changed during validation; reload and test again.
        IndexerSettingsChangedDuringValidation => "INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION",
        /// No indexer management client is available for this provider type.
        NoIndexerManagementClientAvailableProviderType => "INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE",
        /// No indexer provider is available for this provider type.
        NoIndexerProviderAvailableProviderType => "INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE",
        /// Indexer connection test did not return a valid Newznab caps document.
        IndexerConnectionTestDidNotReturnValidNewznabCapsDocument => "INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT",
        /// API key appears to be a masked placeholder — enter the real key.
        ApiKeyAppearsMaskedPlaceholderEnterRealKey => "INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY",
        /// Proxy configuration was not found.
        ProxyConfigurationNotFound => "INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND",
        /// Proxy is disabled for this indexer.
        ProxyDisabledIndexer => "INTEGRATION_PROXY_DISABLED_INDEXER",
        /// Prowlarr indexers cannot use challenge solvers; Prowlarr owns challenge handling.
        ProwlarrIndexersCannotUseChallengeSolvers => "INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS",
        /// This provider type does not support managed child sync.
        ProviderTypeDoesNotSupportManagedChildSync => "INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC",
        /// Indexer connection test failed.
        IndexerConnectionTestFailed => "INTEGRATION_INDEXER_CONNECTION_TEST_FAILED",
        /// A built-in download client's connection test failed in a way the client did not classify.
        DownloadClientConnectionTestFailed => "INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED",
        /// A folder named in a download client's settings, which its plugin needs
        /// to reach, is not an absolute path to a folder Scryer can open. The
        /// refusal names the setting and the folder as facts.
        DownloadClientFolderUnreachable => "INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE",
        /// A folder a download client's plugin may only read lies inside a folder
        /// of the same client it may write, so it would be writable after all.
        /// The refusal names the read-only setting and its folder as facts.
        DownloadClientReadOnlyFolderInsideWritable => "INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE",
        /// A folder a download client's plugin may write lies inside another folder
        /// of the same client it may write, so the plugin could replace it with a
        /// link to somewhere else. The refusal names the inner setting and its
        /// folder as facts.
        DownloadClientWritableFolderInsideWritable => "INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE",
        /// A folder named in a download client's settings is a link, or is reached
        /// through one, so what the plugin would be given can change without the
        /// setting changing. The refusal names the setting, the folder and the
        /// link as facts.
        DownloadClientFolderBehindLink => "INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK",
        /// Base URL must use http or https.
        BaseUrlInvalid => "INTEGRATION_BASE_URL_INVALID",
        /// Base URL must include a host.
        BaseUrlHostRequired => "INTEGRATION_BASE_URL_HOST_REQUIRED",
        /// Base URL must not include embedded credentials.
        BaseUrlCredentialsForbidden => "INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN",
        /// Download submission was not found.
        DownloadSubmissionNotFound => "INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND",
        /// This download client does not support password retries.
        DownloadClientDoesNotSupportPasswordRetries => "INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES",
        /// Password retry requires an exact download client.
        PasswordRetryRequiresExactDownloadClient => "INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT",
        /// Download is no longer available for manual import.
        DownloadUnavailable => "INTEGRATION_DOWNLOAD_UNAVAILABLE",
        /// Seeding profile id is required.
        SeedingProfileIdRequired => "INTEGRATION_SEEDING_PROFILE_ID_REQUIRED",
        /// At least one seeding profile field must be provided.
        SeedingProfileFieldRequired => "INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED",
        /// Seeding profile was not found.
        SeedingProfileNotFound => "INTEGRATION_SEEDING_PROFILE_NOT_FOUND",
        /// The seeding profile is still assigned to an indexer or download client.
        SeedingProfileStillAssigned => "INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED",
        /// Indexer id is required.
        IndexerIdRequired => "INTEGRATION_INDEXER_ID_REQUIRED",
        /// Indexer config was not found.
        IndexerConfigNotFound => "INTEGRATION_INDEXER_CONFIG_NOT_FOUND",
        /// Prowlarr management parents cannot be assigned a seeding profile.
        ProwlarrManagementParentsCannotAssignedSeedingProfile => "INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE",
        /// The indexer provider does not declare a supported protocol family.
        IndexerProviderDoesNotDeclareSupportedProtocolFamily => "INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY",
        /// This indexer does not support torrents, so a seeding profile cannot be assigned to it.
        IndexerDoesNotSupportTorrentsSoSeedingProfileCannotAssigned => "INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED",
        /// Minimum seeders floor cannot be negative.
        MinimumSeedersFloorCannotNegative => "INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE",
        /// You do not have access to this library.
        LibraryAccessDenied => "INTEGRATION_LIBRARY_ACCESS_DENIED",
        /// Client type is required.
        ClientTypeRequired => "INTEGRATION_CLIENT_TYPE_REQUIRED",
        /// This download client type is not supported.
        DownloadClientTypeUnsupported => "INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED",
        /// You do not have permission to perform this action.
        ActionPermissionDenied => "INTEGRATION_ACTION_PERMISSION_DENIED",
        /// Client id is required.
        ClientIdRequired => "INTEGRATION_CLIENT_ID_REQUIRED",
        /// Proxy config id is required.
        ProxyConfigIdRequired => "INTEGRATION_PROXY_CONFIG_ID_REQUIRED",
        /// Proxy is disabled for this download client.
        ProxyDisabledDownloadClient => "INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT",
        /// Download client name is required.
        DownloadClientNameRequired => "INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED",
        /// At least one download client field must be provided.
        DownloadClientFieldRequired => "INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED",
        /// Client name cannot be empty.
        ClientNameRequired => "INTEGRATION_CLIENT_NAME_REQUIRED",
        /// Download client config was not found.
        DownloadClientConfigNotFound => "INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND",
        /// Manual import selection is unavailable; reopen the import dialog.
        ManualImportSelectionUnavailable => "INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE",
        /// Manual import selection title is unavailable.
        ManualImportSelectionTitleUnavailable => "INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE",
        /// Manual import title does not match the Scryer submission that grabbed this download.
        ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload => "INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD",
        /// Manual import files are no longer available.
        ManualImportFilesUnavailable => "INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE",
        /// Manual import selection changed; reopen the import dialog.
        ManualImportSelectionChanged => "INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED",
        /// Another manual import of the same download is queued or runs with other choices, so this one was not queued.
        ManualImportOtherPickQueued => "INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED",
        /// Manual import candidate is unavailable.
        ManualImportCandidateUnavailable => "INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE",
        /// Download client item id is required.
        DownloadClientItemIdRequired => "INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED",
        /// This download is not in a state that can be imported by hand right now.
        DownloadNotStateImportedHandRightNow => "INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW",
        /// Stored proxy protocol does not match its provider.
        StoredProxyProtocolDoesNotMatchProvider => "INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER",
        /// At least one proxy field must be provided.
        ProxyFieldRequired => "INTEGRATION_PROXY_FIELD_REQUIRED",
        /// Proxy config was not found.
        ProxyConfigNotFound => "INTEGRATION_PROXY_CONFIG_NOT_FOUND",
        /// The proxy is assigned to enabled indexers.
        ProxyConfigAssignedEnabledIndexerS => "INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S",
        /// The proxy is assigned to enabled download clients.
        ProxyConfigAssignedEnabledDownloadClientS => "INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S",
        /// Proxy config is assigned to one or more indexers.
        ProxyConfigAssignedOneMoreIndexers => "INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS",
        /// Proxy config is assigned to one or more download clients.
        ProxyConfigAssignedOneMoreDownloadClients => "INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS",
        /// A solver's reach-through names another challenge solver; only a
        /// transport proxy or tunnel can carry a solver's traffic.
        ProxyReachThroughIsSolver => "INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER",
        /// A solver's reach-through names the solver itself.
        ProxyReachThroughSelf => "INTEGRATION_PROXY_REACH_THROUGH_SELF",
        /// A solver's reach-through names a proxy config that does not exist.
        ProxyReachThroughNotFound => "INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND",
        /// A solver's reach-through names a disabled proxy config.
        ProxyReachThroughDisabled => "INTEGRATION_PROXY_REACH_THROUGH_DISABLED",
        /// A reach-through was set on a proxy config that is not a challenge solver.
        ProxyReachThroughRequiresSolver => "INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER",
        /// The proxy config is how one or more challenge solvers are reached, so
        /// it cannot be deleted, or disabled while any of them is enabled.
        ProxyConfigReachedThroughBySolvers => "INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS",
        /// The proxy config is how one or more SSH transcode hosts are reached, so
        /// it cannot be deleted.
        ProxyConfigUsedByTranscodeSshHosts => "INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS",
        /// The proxy config is how one or more enabled SSH transcode hosts are
        /// reached, so it cannot be disabled.
        ProxyConfigUsedByEnabledTranscodeSshHosts => "INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS",
        /// Only SSH tunnel proxies pin a host key.
        OnlySshTunnelProxiesPinHostKey => "INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY",
        /// WireGuard tunnels have no host key to reset.
        WireguardTunnelsNoHostKeyReset => "INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET",
        /// Enable this proxy before testing its outbound route.
        EnableProxyBeforeTestingOutboundRoute => "INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE",
        /// Assign an indexer to test HTTP/3 CONNECT through its destination.
        AssignIndexerTestHttp3ConnectThroughDestination => "INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION",
        /// Test URL must use HTTP or HTTPS and contain no credentials.
        TestUrlInvalid => "INTEGRATION_TEST_URL_INVALID",
        /// Proxy name is required.
        ProxyNameRequired => "INTEGRATION_PROXY_NAME_REQUIRED",
        /// Proxy base URL is required.
        ProxyBaseUrlRequired => "INTEGRATION_PROXY_BASE_URL_REQUIRED",
        /// Proxy base URL must include a port.
        ProxyBaseUrlInvalid => "INTEGRATION_PROXY_BASE_URL_INVALID",
        /// Proxy base URL must include a host.
        ProxyBaseUrlHostRequired => "INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED",
        /// Proxy base URL must not embed credentials; use the username and password fields.
        ProxyUrlCredentialsForbidden => "INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN",
        /// HTTP/3 CONNECT endpoint must be https://host[:port] without a path, query or fragment.
        Http3ConnectEndpointInvalid => "INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID",
        /// HTTP/3 CONNECT requires an https endpoint.
        Http3ConnectRequiresHttpsEndpoint => "INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT",
        /// SSH tunnel base URL must use ssh.
        SshTunnelBaseUrlInvalid => "INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID",
        /// WireGuard base URL must use wireguard.
        WireguardBaseUrlInvalid => "INTEGRATION_WIREGUARD_BASE_URL_INVALID",
        /// HTTP proxy base URL must use http or https.
        HttpProxyBaseUrlInvalid => "INTEGRATION_HTTP_PROXY_BASE_URL_INVALID",
        /// SOCKS4 proxy base URL must use socks4 or socks4a.
        Socks4ProxyBaseUrlInvalid => "INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID",
        /// SOCKS5 proxy base URL must use socks5 or socks5h.
        Socks5ProxyBaseUrlInvalid => "INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID",
        /// Proxies of this type do not use a challenge-solver protocol.
        ProxiesDoNotUseChallengeSolverProtocol => "INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL",
        /// Challenge-solver proxies do not accept a username or password.
        ChallengeSolverProxiesDoNotAcceptUsernamePassword => "INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD",
        /// SOCKS4 proxies do not carry credentials; use SOCKS5 for an authenticated proxy.
        Socks4ProxiesDoNotCarryCredentials => "INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS",
        /// Proxy password requires a username.
        ProxyPasswordRequiresUsername => "INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME",
        /// Private key must be a PEM block beginning with -----BEGIN and ending with -----.
        PrivateKeyInvalid => "INTEGRATION_PRIVATE_KEY_INVALID",
        /// Only WireGuard tunnels take a peer public key, preshared key, tunnel addresses, DNS servers, MTU or keepalive.
        WireguardFieldsWrongTunnelKind => "INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND",
        /// Only SSH tunnels take a private key passphrase.
        OnlySshTunnelsTakePrivateKeyPassphrase => "INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE",
        /// Only tunnels take a private key.
        OnlyTunnelsTakePrivateKey => "INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY",
        /// SSH tunnels require a username.
        SshTunnelsRequireUsername => "INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME",
        /// SSH tunnels do not accept passwords; use an Ed25519 or ML-DSA private key.
        SshTunnelsDoNotAcceptPasswords => "INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS",
        /// SSH tunnels require a private key, Ed25519 or ML-DSA. The name predates
        /// ML-DSA and stays, as the code is released.
        SshTunnelsRequireEd25519PrivateKey => "INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY",
        /// WireGuard tunnels authenticate with keys, not a username or password.
        WireguardTunnelsAuthenticateKeysNotUsernamePassword => "INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD",
        /// WireGuard tunnels require a private key; WireGuard keys are 32 bytes of base64, exactly as `wg genkey` prints them (44 characters ending in `=`).
        WireguardTunnelsRequirePrivateKey => "INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY",
        /// WireGuard tunnels require the peer's public key from the `[Peer]` section.
        WireguardTunnelsRequirePeerSPublicKeyPeerSection => "INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION",
        /// WireGuard tunnels require at least one interface address; copy the `Address` line from the WireGuard configuration (for example `10.6.0.2/32`).
        WireguardAddressRequired => "INTEGRATION_WIREGUARD_ADDRESS_REQUIRED",
        /// A DNS entry is not a DNS server address; the `DNS` line takes IP addresses.
        NotDnsServerAddress => "INTEGRATION_NOT_DNS_SERVER_ADDRESS",
        /// The tunnel MTU is outside the allowed range.
        TunnelMtuOutOfRange => "INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE",
        /// Socks5h:// and socks4a:// resolve names at the proxy; use socks5:// or socks4:// to resolve them locally.
        Socks5hSocks4aResolveNamesProxy => "INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY",
        /// Remote DNS applies only to SOCKS proxies.
        RemoteDnsAppliesOnlySocksProxies => "INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES",
        /// Proxy timeout must be between 1 and 120 seconds.
        ProxyTimeoutOutOfRange => "INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE",
        /// The download is already resolved; nothing to ignore.
        DownloadAlreadyResolved => "INTEGRATION_DOWNLOAD_ALREADY_RESOLVED",
        /// Manual failure cleanup requires verified grab history for this download.
        DownloadNotGrabbed => "INTEGRATION_DOWNLOAD_NOT_GRABBED",
        /// Only blocked imports can be dismissed, and only dismissed imports can be resumed.
        ImportTrackingStateNotEligible => "INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE",
        /// The client item named in a dismiss or resume request now belongs to another download.
        ImportTrackingDownloadChanged => "INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED",
        /// The download was already imported, failed or ignored, so its warning cannot change.
        ImportTrackingAlreadyResolved => "INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED",
        /// Tracked download was not found.
        TrackedDownloadNotFound => "INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND",
        /// This tracked download is busy processing.
        TrackedDownloadBusyProcessing => "INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING",
        /// The tracked download is not in a state that can be ignored: only a
        /// download whose import is blocked or failed can be.
        TrackedDownloadNotIgnorable => "INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE",
        /// The tracked download's automatic import is not waiting out a retry
        /// backoff, so there is no waiting attempt to run now.
        TrackedDownloadNotWaitingForImportRetry => "INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY",
        /// Max queries per minute must be at least 1, or empty for no budget.
        MaxQueriesPerMinuteOutOfRange => "INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE",
        /// Max queries per minute is set on each managed indexer, not on the indexer that syncs them.
        MaxQueriesPerMinuteSetEachManagedIndexerNotIndexerSyncsThem => "INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM",
        /// Indexer config_json must be a JSON object.
        IndexerConfigJsonInvalid => "INTEGRATION_INDEXER_CONFIG_JSON_INVALID",
        /// Indexer provider declares multiple connection_url config fields.
        IndexerProviderDeclaresMultipleConnectionUrlConfigFields => "INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS",
        /// Indexer connection URL is required.
        IndexerConnectionUrlRequired => "INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED",
        /// A required field is empty.
        FieldRequired => "INTEGRATION_FIELD_REQUIRED",
        /// This indexer provider type is not supported.
        IndexerProviderTypeUnsupported => "INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED",
        /// Indexer name cannot be empty.
        IndexerNameRequired => "INTEGRATION_INDEXER_NAME_REQUIRED",
        /// Provider type cannot be empty.
        ProviderTypeRequired => "INTEGRATION_PROVIDER_TYPE_REQUIRED",
        /// Indexer config id is required.
        IndexerConfigIdRequired => "INTEGRATION_INDEXER_CONFIG_ID_REQUIRED",
        /// At least one indexer field must be provided.
        IndexerFieldRequired => "INTEGRATION_INDEXER_FIELD_REQUIRED",
        /// Managed child indexers are controlled by their parent sync and cannot be edited directly.
        ManagedChildIndexersControlledTheirParentSyncCannotEditedDirectly => "INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY",
        /// Managed indexers cannot use a proxy; the managing application owns challenge solving.
        ManagedIndexersCannotUseProxy => "INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY",
        /// A mapped download client no longer exists.
        MappedDownloadClientNoLongerExists => "INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS",
        /// Managed child indexers are controlled by their parent sync.
        ManagedChildIndexersControlledTheirParentSync => "INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC",
        /// Managed child indexers cannot be synced directly.
        ManagedChildIndexersCannotSyncedDirectly => "INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY",
        /// Managed child indexer requires a parent.
        ManagedChildIndexerRequiresParent => "INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT",
        /// Managed child indexer requires a child key.
        ManagedChildIndexerRequiresChildKey => "INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY",
        /// Prowlarr management parents cannot be mapped to a download client.
        ProwlarrManagementParentsCannotMappedDownloadClient => "INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT",
        /// The download client does not support every protocol family the indexer requires.
        DownloadClientDoesNotSupportAllProtocolFamiliesRequiredIndexer => "INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER",
        /// A managed child routing scope is not supported.
        ManagedChildRoutingScopeUnsupported => "INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED",
        /// Managed child routing lists the same scope more than once.
        ManagedChildRoutingContainsDuplicateScope => "INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE",
        /// Managed child plan entries require child_key.
        ManagedChildPlanEntriesRequireChildKey => "INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY",
        /// The managed child plan lists the same child key more than once.
        ManagedChildPlanContainsDuplicateChildKey => "INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY",
        /// A managed child requires a name.
        ManagedChildRequiresName => "INTEGRATION_MANAGED_CHILD_REQUIRES_NAME",
        /// A managed child requires a provider type.
        ManagedChildRequiresProviderType => "INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE",
        /// This download is already being processed.
        DownloadAlreadyBeingProcessed => "INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED",
        /// Held sources could not be settled.
        HeldSourcesCouldNotSettled => "INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED",
        /// The indexer configuration is invalid.
        IndexerConfigInvalid => "INTEGRATION_INDEXER_CONFIG_INVALID",
        /// The indexer could not be reached.
        IndexerConnectionUnreachable => "INTEGRATION_INDEXER_CONNECTION_UNREACHABLE",
        /// The indexer rejected the request.
        IndexerRequestRejected => "INTEGRATION_INDEXER_REQUEST_REJECTED",
        /// The download client configuration is invalid.
        DownloadClientConfigInvalid => "INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID",
        /// The proxy credentials are invalid.
        ProxyCredentialsInvalid => "INTEGRATION_PROXY_CREDENTIALS_INVALID",
        /// The SSH private key could not be read.
        SshPrivateKeyInvalid => "INTEGRATION_SSH_PRIVATE_KEY_INVALID",
        /// The WireGuard keys are invalid.
        WireguardKeysInvalid => "INTEGRATION_WIREGUARD_KEYS_INVALID",
        /// The WireGuard interface address is invalid.
        WireguardAddressInvalid => "INTEGRATION_WIREGUARD_ADDRESS_INVALID",
        /// The seeding profile is invalid.
        SeedingProfileInvalid => "INTEGRATION_SEEDING_PROFILE_INVALID",
        /// The download client cannot be asked to delete a download's files.
        DownloadFilesDeleteUnsupported => "INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED",
        /// The download's files are, or may be, the library's own files.
        DownloadFilesMayBeLibraryFiles => "INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES",
        /// An import is still using the download's files.
        DownloadFilesInUse => "INTEGRATION_DOWNLOAD_FILES_IN_USE",
    }
}
