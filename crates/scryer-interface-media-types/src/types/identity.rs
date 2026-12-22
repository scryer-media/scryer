use super::{AppPermissionValue, LibraryPermissionValue};
use async_graphql::{Enum, ID, InputObject, Json, SimpleObject};
use chrono::{DateTime, Utc};

/// Local username and password credentials with an optional TOTP code.
#[derive(InputObject)]
pub struct LoginInput {
    /// Local username to authenticate.
    pub username: String,
    /// Local password; never returned in a payload.
    pub password: String,
    /// Optional six-digit TOTP code, required only when password-login MFA is enabled.
    pub totp_code: Option<String>,
    /// Whether the returned session should persist; absent or null uses the request policy.
    pub persist_session: Option<bool>,
}

/// External media provider used for account linking or login.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ExternalAccountProviderValue {
    /// Plex provider.
    Plex,
    /// Jellyfin provider.
    Jellyfin,
    /// Emby provider.
    Emby,
    /// The single sign-on provider (OpenID Connect).
    Oidc,
}

/// Media-server provider configured by the application.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaServerProviderValue {
    /// Jellyfin server.
    Jellyfin,
    /// Plex server.
    Plex,
    /// Emby server.
    Emby,
}

/// Emby connection mode.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum EmbyConnectionModeValue {
    /// Connect directly to a local or remote Emby server.
    Local,
    /// Resolve and connect through Emby Connect.
    Connect,
}

/// Credential method for local Emby setup.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum EmbyLocalSetupMethodValue {
    /// Use an Emby API key.
    ApiKey,
    /// Use an Emby administrator username and password.
    AdminCredentials,
}

/// Reachability result for an Emby Connect address.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum EmbyConnectAddressStatusValue {
    /// Address responded successfully.
    Reachable,
    /// Address could not be reached.
    Unreachable,
    /// Address is not a valid URL.
    InvalidUrl,
    /// Address responded for a different server ID.
    ServerIdMismatch,
}

/// Emby Connect user classification.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum EmbyConnectUserTypeValue {
    /// User is linked to the server.
    LinkedUser,
    /// User is a guest.
    Guest,
    /// Provider did not classify the user.
    Unknown,
}

impl MediaServerProviderValue {
    pub fn into_domain(self) -> scryer_domain::MediaServerProvider {
        match self {
            Self::Jellyfin => scryer_domain::MediaServerProvider::Jellyfin,
            Self::Plex => scryer_domain::MediaServerProvider::Plex,
            Self::Emby => scryer_domain::MediaServerProvider::Emby,
        }
    }

    pub fn from_domain(provider: scryer_domain::MediaServerProvider) -> Self {
        match provider {
            scryer_domain::MediaServerProvider::Jellyfin => Self::Jellyfin,
            scryer_domain::MediaServerProvider::Plex => Self::Plex,
            scryer_domain::MediaServerProvider::Emby => Self::Emby,
        }
    }
}

impl ExternalAccountProviderValue {
    pub fn into_domain(self) -> scryer_domain::ExternalAccountProvider {
        match self {
            Self::Plex => scryer_domain::ExternalAccountProvider::Plex,
            Self::Jellyfin => scryer_domain::ExternalAccountProvider::Jellyfin,
            Self::Emby => scryer_domain::ExternalAccountProvider::Emby,
            Self::Oidc => scryer_domain::ExternalAccountProvider::Oidc,
        }
    }

    pub fn from_domain(provider: scryer_domain::ExternalAccountProvider) -> Self {
        match provider {
            scryer_domain::ExternalAccountProvider::Plex => Self::Plex,
            scryer_domain::ExternalAccountProvider::Jellyfin => Self::Jellyfin,
            scryer_domain::ExternalAccountProvider::Emby => Self::Emby,
            scryer_domain::ExternalAccountProvider::Oidc => Self::Oidc,
        }
    }
}

/// State of an external account link.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ExternalAccountStatusValue {
    /// Invite or link is awaiting a claim.
    PendingClaim,
    /// Link is active.
    Active,
    /// Link has been disabled.
    Disabled,
}

impl ExternalAccountStatusValue {
    pub fn from_domain(status: scryer_domain::ExternalAccountStatus) -> Self {
        match status {
            scryer_domain::ExternalAccountStatus::PendingClaim => Self::PendingClaim,
            scryer_domain::ExternalAccountStatus::Active => Self::Active,
            scryer_domain::ExternalAccountStatus::Disabled => Self::Disabled,
        }
    }
}

/// Plex credentials and the configured connection target used for login.
#[derive(InputObject)]
pub struct LoginWithPlexInput {
    /// ID of the configured Plex connection.
    pub connection_id: ID,
    /// Plex authentication token used only for login.
    pub plex_auth_token: String,
    /// Whether the returned session should persist; absent or null uses the request policy.
    pub persist_session: Option<bool>,
}

/// Jellyfin credentials and optional MFA data for login.
#[derive(InputObject)]
pub struct LoginWithJellyfinInput {
    /// ID of the configured Jellyfin connection.
    pub connection_id: ID,
    /// Jellyfin username.
    pub username: String,
    /// Jellyfin password; never returned in a payload.
    pub password: String,
    /// Optional TOTP code used when Jellyfin-login MFA is enabled.
    pub totp_code: Option<String>,
    /// Whether the returned session should persist; absent or null uses the request policy.
    pub persist_session: Option<bool>,
}

/// Emby credentials, connection mode, and optional MFA data for login.
#[derive(InputObject)]
pub struct LoginWithEmbyInput {
    /// ID of the configured Emby connection.
    pub connection_id: ID,
    /// Whether to use local Emby access or Emby Connect.
    pub mode: EmbyConnectionModeValue,
    /// Emby username.
    pub username: String,
    /// Emby password; never returned in a payload.
    pub password: String,
    /// Optional TOTP code used when Emby-login MFA is enabled.
    pub totp_code: Option<String>,
    /// Whether the returned session should persist; absent or null uses the request policy.
    pub persist_session: Option<bool>,
}

/// WebAuthn assertion response paired with a previously issued challenge.
#[derive(InputObject)]
pub struct WebauthnCompleteInput {
    /// ID of the WebAuthn challenge to complete.
    pub challenge_id: ID,
    /// Browser assertion JSON; credential material is consumed for verification and not echoed.
    pub response_json: Json<serde_json::Value>,
    /// Whether the returned session should persist; absent or null uses the request policy.
    pub persist_session: Option<bool>,
}

/// TOTP or recovery-code completion for a previously verified primary login.
#[derive(InputObject)]
pub struct LoginVerificationTotpCompleteInput {
    /// Opaque ID returned in the MFA step-up error after primary authentication.
    pub login_challenge_id: ID,
    /// Current authenticator or recovery code; never returned in a payload.
    pub code: String,
}

/// Passkey completion for a previously verified primary login.
#[derive(InputObject)]
pub struct LoginVerificationPasskeyCompleteInput {
    /// Opaque ID returned in the MFA step-up error after primary authentication.
    pub login_challenge_id: ID,
    /// ID returned by `loginVerificationPasskeyStart`.
    pub webauthn_challenge_id: ID,
    /// Browser assertion JSON; credential material is consumed for verification and not echoed.
    pub response_json: Json<serde_json::Value>,
}

/// WebAuthn registration response paired with a previously issued challenge.
#[derive(InputObject)]
pub struct WebauthnRegisterCompleteInput {
    /// ID of the WebAuthn registration challenge.
    pub challenge_id: ID,
    /// Browser registration JSON; credential material is consumed for verification and not echoed.
    pub response_json: Json<serde_json::Value>,
    /// Optional display name for the new passkey; absent or null leaves it unset.
    pub friendly_name: Option<String>,
}

/// TOTP enrollment completion request.
#[derive(InputObject)]
pub struct TotpEnrollmentCompleteInput {
    /// ID of the pending TOTP enrollment challenge.
    pub challenge_id: ID,
    /// Current TOTP code used to verify the enrollment.
    pub code: String,
}

/// TOTP verification request.
#[derive(InputObject)]
pub struct TotpVerifyInput {
    /// Current TOTP code; never returned in a payload.
    pub code: String,
}

/// Authentication mode explicitly selected during initial setup.
#[derive(async_graphql::Enum, Copy, Clone, Eq, PartialEq)]
pub enum InitialAuthenticationMode {
    /// Require a local password login for this instance.
    Password,
    /// Allow unauthenticated access after the operator explicitly acknowledges it.
    NoAuthentication,
}

/// The operator's explicit first-run authentication decision.
#[derive(InputObject)]
pub struct CompleteInitialAuthenticationInput {
    /// Authentication mode explicitly selected by the operator.
    pub mode: InitialAuthenticationMode,
    /// Administrator password; required only when selecting password authentication.
    pub password: Option<String>,
    /// Explicit acknowledgement that disabling authentication permits unauthenticated access.
    pub acknowledge_no_authentication: bool,
    /// One-time setup code authorizing the initial authentication decision.
    pub setup_code: Option<String>,
    /// Who may reach this instance. Omission leaves the listening address
    /// alone; ignored when SCRYER_BIND sets it.
    pub network_access: Option<InitialNetworkAccess>,
}

/// Who may reach a newly set up instance.
#[derive(async_graphql::Enum, Copy, Clone, Eq, PartialEq)]
pub enum InitialNetworkAccess {
    /// Listen on loopback only.
    ThisComputer,
    /// Listen on every IPv4 interface.
    OtherComputers,
}

impl InitialNetworkAccess {
    pub fn to_application(self) -> scryer_application::network_bind::InitialNetworkAccess {
        match self {
            Self::ThisComputer => {
                scryer_application::network_bind::InitialNetworkAccess::ThisComputer
            }
            Self::OtherComputers => {
                scryer_application::network_bind::InitialNetworkAccess::OtherComputers
            }
        }
    }
}

/// New password selected after signing in with an administrator-provided temporary password.
#[derive(InputObject)]
pub struct CompleteRequiredPasswordChangeInput {
    /// New password; stored securely and never returned.
    pub password: String,
}

/// TOTP enrollment and usage status without exposing the shared secret.
#[derive(SimpleObject, Clone)]
pub struct TotpStatusPayload {
    /// Whether TOTP is enabled.
    pub enabled: bool,
    /// UTC time when TOTP was enrolled, or null when never enrolled.
    pub created_at: Option<DateTime<Utc>>,
    /// UTC time when TOTP was last used, or null when unused.
    pub last_used_at: Option<DateTime<Utc>>,
    /// Number of unused recovery codes remaining.
    pub recovery_codes_remaining: i32,
}

/// One-time values returned when TOTP enrollment starts.
#[derive(SimpleObject, Clone)]
pub struct TotpEnrollmentStartPayload {
    /// ID of the short-lived enrollment challenge.
    pub challenge_id: ID,
    /// `otpauth` URI for authenticator setup; treat it as secret.
    pub otpauth_url: String,
    /// Base32 TOTP secret; returned only for enrollment and must be protected as a secret.
    pub secret_base32: String,
    /// UTC time when the enrollment challenge expires.
    pub expires_at: DateTime<Utc>,
}

/// Result of completing TOTP enrollment or regenerating recovery codes.
#[derive(SimpleObject, Clone)]
pub struct TotpEnrollmentCompletePayload {
    /// Updated TOTP status without the shared secret.
    pub status: TotpStatusPayload,
    /// Newly generated one-time recovery codes; they are not returned again.
    pub recovery_codes: Vec<String>,
}

/// WebAuthn registration or authentication challenge options.
#[derive(SimpleObject, Clone)]
pub struct WebauthnChallengePayload {
    /// ID of the short-lived WebAuthn challenge.
    pub challenge_id: ID,
    /// Browser options JSON; it contains challenge data and should not be persisted as a credential.
    pub options_json: Json<serde_json::Value>,
    /// UTC time when the challenge expires.
    pub expires_at: DateTime<Utc>,
}

/// Non-secret summary of a registered passkey.
#[derive(SimpleObject, Clone)]
pub struct PasskeySummaryPayload {
    /// ID of the passkey.
    pub id: ID,
    /// Optional user-assigned passkey name; null when none was saved.
    pub friendly_name: Option<String>,
    /// UTC time when the passkey was created.
    pub created_at: DateTime<Utc>,
    /// UTC time when the passkey was last used, or null when unused.
    pub last_used_at: Option<DateTime<Utc>>,
}

/// Acknowledgement containing the ID of a deleted passkey.
#[derive(SimpleObject, Clone)]
pub struct DeleteMyPasskeyPayload {
    /// ID of the deleted passkey.
    pub id: ID,
}

/// Non-secret summary of an OAuth grant.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OauthConnectedAppPayload")]
pub struct OAuthConnectedAppPayload {
    /// Grant ID used to revoke this authorization.
    pub grant_id: ID,
    /// OAuth client identifier.
    pub client_id: String,
    /// OAuth client display name.
    pub client_name: String,
    /// UTC time when authorization was granted.
    pub authorized_at: DateTime<Utc>,
    /// UTC time when the grant was last used, or null when unused.
    pub last_used_at: Option<DateTime<Utc>>,
}

/// Expiration choices available when creating an API key.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ApiKeyExpiryPresetValue {
    /// Expires in 30 days.
    #[graphql(name = "DAYS_30")]
    Days30,
    /// Expires in 90 days.
    #[graphql(name = "DAYS_90")]
    Days90,
    /// Expires in one year.
    #[graphql(name = "DAYS_365")]
    Days365,
    /// Does not expire automatically.
    Never,
}

/// Input for creating an API key owned by the interactive actor.
#[derive(InputObject)]
pub struct CreateMyApiKeyInput {
    /// A human-readable label to distinguish the integration.
    pub label: String,
    /// Expiration policy. Omission uses 90 days.
    pub expiry: Option<ApiKeyExpiryPresetValue>,
    /// What the key may do, chosen from what its owner holds. A key never
    /// does more than its owner can do at the time of the request. Omission
    /// gives the key no permissions.
    pub permissions: Option<ApiKeyPermissionsInput>,
    /// Whether the key may use the MCP endpoint. Omission means it may not.
    #[graphql(default)]
    pub mcp_access: bool,
}

/// The permissions an API key holds.
#[derive(InputObject)]
pub struct ApiKeyPermissionsInput {
    /// Application-wide permissions. Manage Users and Manage Permissions
    /// are never given to a key.
    pub app_permissions: Vec<AppPermissionValue>,
    /// Library permissions on every library, including libraries created
    /// later.
    pub all_libraries_permissions: Vec<LibraryPermissionValue>,
    /// Library permissions on chosen libraries.
    pub library_permissions: Vec<LibraryPermissionGrantInput>,
}

/// A change to what one of the actor's API keys may do.
#[derive(InputObject)]
pub struct UpdateMyApiKeyAccessInput {
    /// API-key record ID.
    pub id: ID,
    /// The key's new permissions. A full access key given permissions
    /// becomes limited and cannot become full again. Omission keeps the
    /// key's permissions as they are.
    pub permissions: Option<ApiKeyPermissionsInput>,
    /// Whether the key may use the MCP endpoint.
    pub mcp_access: bool,
}

/// How much of its owner's access an API key carries.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ApiKeyAccessKindValue {
    /// Everything its owner may do. Only keys made before keys held their
    /// own permissions, and keys from the development environment variable.
    Full,
    /// Only the permissions chosen for the key that its owner still holds.
    Limited,
}

/// Non-secret API-key metadata.
#[derive(SimpleObject, Clone)]
pub struct ApiKeyPayload {
    /// API-key record ID.
    pub id: ID,
    /// Human-readable label.
    pub label: String,
    /// Auditable identity used for requests made with this key.
    pub actor: String,
    /// UTC expiry time, or null when the key does not expire.
    pub expires_at: Option<DateTime<Utc>>,
    /// UTC revocation time, or null while active.
    pub revoked_at: Option<DateTime<Utc>>,
    /// UTC last successful-use time, or null when unused.
    pub last_used_at: Option<DateTime<Utc>>,
    /// UTC creation time.
    pub created_at: DateTime<Utc>,
    /// Provisioning source (`user` or `environment`).
    pub provisioning_source: String,
    /// Whether the key carries its owner's full access or only its own
    /// permissions.
    pub access_kind: ApiKeyAccessKindValue,
    /// Whether the key may use the MCP endpoint.
    pub mcp_access: bool,
    /// Application-wide permissions of a limited key; empty for a full
    /// access key.
    pub app_permissions: Vec<AppPermissionValue>,
    /// Library permissions a limited key holds on every library; empty for
    /// a full access key.
    pub all_libraries_permissions: Vec<LibraryPermissionValue>,
    /// Library permissions a limited key holds on chosen libraries.
    pub library_permissions: Vec<UserLibraryPermissionGrantPayload>,
}

/// Creation result. `apiKey` is shown once and must be stored by the caller.
#[derive(SimpleObject)]
pub struct CreateMyApiKeyPayload {
    /// Generated raw API key. This is never returned again.
    pub api_key: String,
    /// Non-secret metadata for the generated key.
    pub key: ApiKeyPayload,
}

/// What the pairing screen shows.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DevicePairingStateValue {
    /// A code another device may enter.
    Code,
    /// Too many wrong codes were entered; a new code follows the pause.
    Paused,
}

/// The pairing code on the screen of the app that runs this instance.
#[derive(SimpleObject)]
pub struct DevicePairingPayload {
    /// Whether a code is on offer or pairing is paused.
    pub state: DevicePairingStateValue,
    /// The code another device enters; null while pairing is paused.
    pub code: Option<String>,
    /// Seconds until the code runs out; ask again then for the next one.
    /// Null while pairing is paused.
    pub expires_in_seconds: Option<i32>,
    /// Seconds a fresh code lasts. Null while pairing is paused.
    pub lifetime_seconds: Option<i32>,
    /// Seconds until pairing resumes; ask again then. Null unless paused.
    pub resumes_in_seconds: Option<i32>,
    /// Addresses another device can open to reach this instance. Empty
    /// while the instance only listens to this device.
    pub addresses: Vec<String>,
}

/// The browser a device paired with.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PairedBrowserValue {
    /// Google Chrome.
    Chrome,
    /// Microsoft Edge.
    Edge,
    /// Mozilla Firefox.
    Firefox,
    /// Apple Safari.
    Safari,
    /// A browser that is none of the others.
    Other,
}

impl PairedBrowserValue {
    pub fn from_application(
        browser: scryer_application::identity::paired_devices::PairedBrowser,
    ) -> Self {
        use scryer_application::identity::paired_devices::PairedBrowser;
        match browser {
            PairedBrowser::Chrome => Self::Chrome,
            PairedBrowser::Edge => Self::Edge,
            PairedBrowser::Firefox => Self::Firefox,
            PairedBrowser::Safari => Self::Safari,
            PairedBrowser::Other => Self::Other,
        }
    }
}

/// The system a device paired from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PairedPlatformValue {
    /// An Android phone, tablet or TV.
    Android,
    /// A Chromebook.
    ChromeOs,
    /// An iPhone or iPad.
    Ios,
    /// A Linux computer.
    Linux,
    /// A Mac.
    MacOs,
    /// A Windows computer.
    Windows,
    /// A system that is none of the others.
    Other,
}

impl PairedPlatformValue {
    pub fn from_application(
        platform: scryer_application::identity::paired_devices::PairedPlatform,
    ) -> Self {
        use scryer_application::identity::paired_devices::PairedPlatform;
        match platform {
            PairedPlatform::Android => Self::Android,
            PairedPlatform::ChromeOs => Self::ChromeOs,
            PairedPlatform::Ios => Self::Ios,
            PairedPlatform::Linux => Self::Linux,
            PairedPlatform::MacOs => Self::MacOs,
            PairedPlatform::Windows => Self::Windows,
            PairedPlatform::Other => Self::Other,
        }
    }
}

/// A device paired with this instance.
#[derive(SimpleObject)]
pub struct PairedDevicePayload {
    /// Identifier of the paired device, used to remove it.
    pub id: ID,
    /// The browser the device paired with.
    pub browser: PairedBrowserValue,
    /// The system the device paired from.
    pub platform: PairedPlatformValue,
    /// When the device was paired.
    pub created_at: DateTime<Utc>,
}

impl PairedDevicePayload {
    pub fn from_application(
        device: scryer_application::identity::paired_devices::PairedDeviceRecord,
    ) -> Self {
        Self {
            id: device.id.into(),
            browser: PairedBrowserValue::from_application(device.browser),
            platform: PairedPlatformValue::from_application(device.platform),
            created_at: device.created_at,
        }
    }
}

/// The code a device read from the pairing screen.
#[derive(InputObject)]
pub struct PairDeviceInput {
    /// The six symbols; case, spaces and the dash between groups are ignored.
    pub code: String,
}

/// Result of removing a paired device.
#[derive(SimpleObject)]
pub struct RemovePairedDevicePayload {
    /// Identifier of the device the removal named.
    pub id: ID,
    /// False when no such device was paired.
    pub removed: bool,
}

/// Revocation result for a user-owned API key.
#[derive(SimpleObject)]
pub struct RevokeMyApiKeyPayload {
    /// ID of the revoked key.
    pub id: ID,
    /// Whether the active key was revoked.
    pub revoked: bool,
}

/// Result of revoking an OAuth grant.
#[derive(SimpleObject, Clone)]
pub struct RevokeMyOauthAppPayload {
    /// Grant ID targeted by the revoke request.
    pub grant_id: ID,
    /// False when the grant was already revoked or was not owned by the caller.
    pub revoked: bool,
}

/// External account link summary without provider credentials.
#[derive(SimpleObject, Clone)]
pub struct LinkedAccountPayload {
    /// ID of the linked account.
    pub id: ID,
    /// ID of the linked local user.
    pub user_id: ID,
    /// External provider.
    pub provider: ExternalAccountProviderValue,
    /// ID of the configured media-server connection.
    pub connection_id: ID,
    /// Provider-specific user ID, or null when unavailable.
    pub external_user_id: Option<String>,
    /// Provider username.
    pub username: String,
    /// Provider display name, or null when unavailable.
    pub display_name: Option<String>,
    /// Provider avatar URL, or null when unavailable.
    pub avatar_url: Option<String>,
    /// Current link status.
    pub status: ExternalAccountStatusValue,
    /// UTC verification time, or null when not verified.
    pub verified_at: Option<DateTime<Utc>>,
    /// UTC time of the last successful login, or null when unused.
    pub last_login_at: Option<DateTime<Utc>>,
    /// UTC time when the link was created.
    pub created_at: DateTime<Utc>,
    /// UTC time when the link was last changed.
    pub updated_at: DateTime<Utc>,
}

/// Permissions granted to one library for one user.
#[derive(SimpleObject, Clone)]
pub struct UserLibraryPermissionGrantPayload {
    /// ID of the library receiving the grant.
    pub library_id: ID,
    /// Permissions granted within that library.
    pub permissions: Vec<LibraryPermissionValue>,
}

#[derive(InputObject)]
/// New user account and permission grants.
pub struct CreateUserInput {
    /// Login username.
    pub username: String,
    /// Temporary password; the user must replace it after local-password sign-in.
    pub password: String,
    /// Application permissions granted to the user.
    pub app_permissions: Vec<AppPermissionValue>,
    /// Library permissions granted to the user.
    pub library_permissions: Vec<LibraryPermissionGrantInput>,
}

#[derive(InputObject)]
/// Enable or disable login for a user identity.
pub struct SetUserLoginEnabledInput {
    /// User identity to update.
    pub user_id: ID,
    /// Whether login is enabled.
    pub enabled: bool,
}

#[derive(InputObject)]
/// Password replacement for a user account. Administrator-provided passwords are temporary.
pub struct SetUserPasswordInput {
    /// User identity whose password changes.
    pub user_id: ID,
    /// New password; stored securely and never returned.
    pub password: String,
    /// Current password when required by the authorization policy.
    pub current_password: Option<String>,
}

#[derive(InputObject)]
/// Replacement application permissions for a user.
pub struct SetUserAppPermissionsInput {
    /// User identity to update.
    pub user_id: ID,
    /// Application permissions to store.
    pub permissions: Vec<AppPermissionValue>,
}

#[derive(SimpleObject, Clone)]
/// Identity returned after deleting a user.
pub struct DeleteUserPayload {
    /// Deleted user identity.
    pub id: ID,
}

#[derive(InputObject, Clone)]
/// Library permission grant for a user.
pub struct LibraryPermissionGrantInput {
    /// Library identity receiving the grant.
    pub library_id: ID,
    /// Library permissions to store.
    pub permissions: Vec<LibraryPermissionValue>,
}

#[derive(InputObject, Clone)]
/// Replacement library permission grants for a user.
pub struct SetUserLibraryPermissionsInput {
    /// User identity to update.
    pub user_id: ID,
    /// Library grants to store.
    pub grants: Vec<LibraryPermissionGrantInput>,
}

/// What the sign-in page needs to offer single sign-on.
#[derive(SimpleObject, Clone)]
pub struct SingleSignOnSignInPayload {
    /// The name the sign-in button shows.
    pub display_name: String,
}

/// One provider group name leading to one Scryer group.
#[derive(SimpleObject, Clone)]
pub struct OidcGroupMappingPayload {
    /// The group name as the provider sends it; compared exactly.
    pub provider_group: String,
    /// The Scryer group it leads to.
    pub group_id: ID,
}

/// One provider group name leading to one Scryer group.
#[derive(InputObject, Clone)]
pub struct OidcGroupMappingInput {
    /// The group name as the provider sends it; compared exactly.
    pub provider_group: String,
    /// The Scryer group it leads to.
    pub group_id: ID,
}

/// The single sign-on provider's saved settings. The client secret is
/// never returned.
#[derive(SimpleObject, Clone)]
pub struct OidcProviderPayload {
    /// Provider record identity.
    pub id: ID,
    /// The name the sign-in button shows.
    pub display_name: String,
    /// Whether the sign-in page offers the provider.
    pub enabled: bool,
    /// The provider's issuer URL.
    pub issuer: String,
    /// The client id registered at the provider.
    pub client_id: String,
    /// Whether a client secret is stored.
    pub client_secret_set: bool,
    /// Scopes asked for besides openid, profile, email and groups.
    pub extra_scopes: Vec<String>,
    /// The claim that lists the user's provider groups.
    pub groups_claim: String,
    /// A provider group a user must be in to sign in, if any.
    pub required_group: Option<String>,
    /// Whether someone with no Scryer account gets one on first sign-in.
    pub add_new_users: bool,
    /// Extra CA certificates trusted for the provider, as PEM.
    pub ca_certificate_pem: Option<String>,
    /// Whether Scryer's own second factor is also required.
    pub require_second_factor: bool,
    /// The callback address in force when the settings were saved.
    pub callback_url: String,
    /// Groups a user added on first sign-in joins.
    pub starting_group_ids: Vec<ID>,
    /// Provider groups and the Scryer groups they lead to.
    pub mappings: Vec<OidcGroupMappingPayload>,
    /// When the settings were last saved.
    pub updated_at: DateTime<Utc>,
}

/// The single sign-on settings page: the provider, if set up, and the
/// callback address to register at the provider.
#[derive(SimpleObject, Clone)]
pub struct OidcSettingsPayload {
    /// The provider, when one is set up.
    pub provider: Option<OidcProviderPayload>,
    /// The callback address from the current public URL; null while no
    /// public URL is set.
    pub callback_url: Option<String>,
    /// How many people have an identity at the provider linked: those who
    /// lose single sign-on when it is removed or its issuer changes.
    pub linked_account_count: i32,
}

/// Single sign-on provider settings to save.
#[derive(InputObject, Clone)]
pub struct SaveOidcProviderInput {
    /// The name the sign-in button shows.
    pub display_name: String,
    /// Whether the sign-in page offers the provider.
    pub enabled: bool,
    /// The provider's issuer URL: https, or http on a loopback address.
    pub issuer: String,
    /// The client id registered at the provider.
    pub client_id: String,
    /// A new client secret; omit or leave blank to keep the stored one.
    pub client_secret: Option<String>,
    /// Scopes to ask for besides openid, profile, email and groups.
    #[graphql(default)]
    pub extra_scopes: Vec<String>,
    /// The claim that lists the user's provider groups; blank means `groups`.
    pub groups_claim: Option<String>,
    /// A provider group a user must be in to sign in; blank for none.
    pub required_group: Option<String>,
    /// Whether someone with no Scryer account gets one on first sign-in.
    pub add_new_users: bool,
    /// Extra CA certificates to trust for the provider, as PEM.
    pub ca_certificate_pem: Option<String>,
    /// Whether Scryer's own second factor is also required.
    pub require_second_factor: bool,
    /// Groups a user added on first sign-in joins.
    #[graphql(default)]
    pub starting_group_ids: Vec<ID>,
}

/// What the provider test found.
#[derive(SimpleObject, Clone)]
pub struct OidcProviderTestPayload {
    /// Whether discovery and the signing keys loaded.
    pub ok: bool,
    /// The step that failed: discovery, jwks, token or userinfo.
    pub failed_step: Option<String>,
    /// The failure's reason code.
    pub reason: Option<String>,
    /// The failure, for people.
    pub message: Option<String>,
}

/// A single-use link that joins a user's provider identity to their account.
#[derive(SimpleObject, Clone)]
pub struct OidcClaimLinkPayload {
    /// The link to give the user.
    pub url: String,
    /// When the link stops working.
    pub expires_at: DateTime<Utc>,
}

/// A one-time code from the single sign-on callback, traded for a session.
#[derive(InputObject)]
pub struct CompleteOidcSignInInput {
    /// The code the callback put in the sign-in page's address fragment.
    pub code: String,
    /// Optional TOTP code, when Scryer's second factor is also required.
    pub totp_code: Option<String>,
    /// Whether the returned session should persist; absent or null uses the request policy.
    pub persist_session: Option<bool>,
}
