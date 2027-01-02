//! Stable names for the conditions a request about a media server connection is
//! refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason a media server refusal can name. Clients key translations
    /// on the codes, so adding, renaming, or removing one must be deliberate.
    pub enum MediaServerReason {
        /// Media server base URL is required.
        BaseUrlRequired => "MEDIA_SERVER_BASE_URL_REQUIRED",
        /// Media server base URL must be an HTTP or HTTPS URL.
        BaseUrlInvalid => "MEDIA_SERVER_BASE_URL_INVALID",
        /// Media server base URL must not include a query or fragment.
        BaseUrlQueryOrFragment => "MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT",
        /// Media server external URL must be an HTTP or HTTPS URL.
        ExternalUrlInvalid => "MEDIA_SERVER_EXTERNAL_URL_INVALID",
        /// Media server external URL must not include credentials.
        ExternalUrlCredentialsForbidden => "MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN",
        /// Media server external URL must not include a query or fragment.
        ExternalUrlQueryOrFragment => "MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT",
        /// Media server path mappings must have unique source paths.
        PathMappingsInvalid => "MEDIA_SERVER_PATH_MAPPINGS_INVALID",
        /// The Silo API address is not an HTTP or HTTPS URL without credentials,
        /// query or fragment.
        SiloApiUrlInvalid => "MEDIA_SERVER_SILO_API_URL_INVALID",
        /// The Silo API address did not answer as Silo's native v2 API.
        SiloNotDetected => "MEDIA_SERVER_SILO_NOT_DETECTED",
        /// Plex did not return any accessible servers for that account.
        PlexDidNotReturnAnyAccessibleServersAccount => "MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT",
        /// The selected Plex server was not returned by Plex discovery.
        SelectedPlexServerNotReturnedPlexDiscovery => "MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY",
        /// Select a Plex server before saving this connection.
        SelectPlexServerBeforeSavingConnection => "MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION",
        /// Sign in with Plex before selecting a Plex server.
        SignPlexBeforeSelectingPlexServer => "MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER",
        /// Media server connection id is required.
        ConnectionIdRequired => "MEDIA_SERVER_CONNECTION_ID_REQUIRED",
        /// Media server connection was not found.
        ConnectionNotFound => "MEDIA_SERVER_CONNECTION_NOT_FOUND",
        /// Cannot change provider for a connection with linked accounts.
        CannotChangeProviderConnectionLinkedAccounts => "MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS",
        /// An enabled Emby connection must retain a verified API key.
        EnabledEmbyConnectionMustRetainVerifiedApiKey => "MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY",
        /// Changing an Emby server URL requires a stored API key.
        ChangingEmbyServerUrlRequiresStoredApiKey => "MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY",
        /// Emby Connect login requires a verified server identity.
        EmbyConnectLoginRequiresVerifiedServerIdentity => "MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY",
        /// Media server connection is referenced by linked accounts; disable it instead.
        ConnectionReferencedLinkedAccounts => "MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS",
        /// Media server connection is referenced by notification channels; disable it instead.
        ConnectionReferencedNotificationChannels => "MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS",
        /// Emby connection test requires a saved integration API key.
        EmbyConnectionTestRequiresSavedIntegrationApiKey => "MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY",
        /// Discover and select a Plex server before enabling login, linking, or auto-add.
        DiscoverSelectPlexServerBeforeEnablingLoginLinkingAutoAdd => "MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD",
        /// Sign in with Plex to test this connection.
        SignPlexTestConnection => "MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION",
        /// Plex account does not have access to the selected server.
        PlexAccountDoesNotAccessSelectedServer => "MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER",
        /// Emby connection requires a verified integration API key.
        EmbyConnectionRequiresVerifiedIntegrationApiKey => "MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY",
        /// Emby server identity does not match the saved connection.
        EmbyServerIdentityDoesNotMatchSavedConnection => "MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION",
        /// Episode was not found.
        EpisodeNotFound => "MEDIA_SERVER_EPISODE_NOT_FOUND",
        /// Jellyfin user listing requires a Jellyfin connection.
        JellyfinUserListingRequiresJellyfinConnection => "MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION",
        /// Jellyfin user listing requires a saved API key; save an API key to load Jellyfin users.
        JellyfinUserListingRequiresSavedApiKey => "MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY",
        /// Choose either a Jellyfin API key or Jellyfin admin login credentials, not both.
        ChooseEitherJellyfinApiKeyJellyfinAdminLoginCredentialsNotBoth => "MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH",
        /// Both Jellyfin admin username and password are required.
        BothJellyfinAdminUsernamePasswordRequired => "MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED",
        /// Emby Connect test requires an Emby connection.
        EmbyConnectTestRequiresEmbyConnection => "MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION",
        /// Emby Connect sign-in is disabled for this connection.
        EmbyConnectSignDisabledConnection => "MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION",
        /// Emby connection has no verified server identity.
        EmbyConnectionNoVerifiedServerIdentity => "MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY",
        /// Emby user listing requires an Emby connection.
        EmbyUserListingRequiresEmbyConnection => "MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION",
        /// Emby user listing requires a saved integration API key.
        EmbyUserListingRequiresSavedIntegrationApiKey => "MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY",
        /// Choosing an account from the server's list needs a Jellyfin or Emby
        /// connection; Plex accounts are linked by signing in with Plex.
        AccountListingRequiresJellyfinOrEmbyConnection => "MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION",
        /// Emby avatar was not found.
        EmbyAvatarNotFound => "MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND",
        /// Local Emby setup does not accept Emby Connect credentials.
        LocalEmbySetupDoesNotAcceptEmbyConnectCredentials => "MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS",
        /// Choose either an Emby API key or local administrator credentials, not both.
        ChooseEitherEmbyApiKeyLocalAdministratorCredentialsNotBoth => "MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH",
        /// Emby API key is required.
        EmbyApiKeyRequired => "MEDIA_SERVER_EMBY_API_KEY_REQUIRED",
        /// Both Emby administrator username and password are required.
        BothEmbyAdministratorUsernamePasswordRequired => "MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED",
        /// Emby Connect setup does not accept a pasted API key or local administrator credentials.
        EmbyConnectLocalCredentialsForbidden => "MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN",
        /// Emby Connect username or email is required.
        EmbyConnectUsernameEmailRequired => "MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED",
        /// Emby Connect password is required.
        EmbyConnectPasswordRequired => "MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED",
        /// Select an Emby Connect server.
        SelectEmbyConnectServer => "MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER",
        /// Selected Emby Connect server identity does not match the reachable server.
        SelectedEmbyConnectServerIdentityDoesNotMatchReachableServer => "MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER",
    }
}
