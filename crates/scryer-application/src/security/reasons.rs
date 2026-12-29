//! Stable names for the conditions sign-in, sessions, user management,
//! linked accounts and backups refuse on.
//!
//! Each one travels beside the English sentence as `extensions.reason`. A
//! name states the condition, never the wording, and is API once released:
//! reword a sentence freely, but do not rename or reuse its code.

crate::reason_codes! {
    /// Every reason the security area can name. Clients key translations on
    /// the codes, so adding, renaming, or removing one must be deliberate.
    pub enum SecurityReason {
        /// The search results expired. Search again.
        ReleaseTokenExpired => "RELEASE_TOKEN_EXPIRED",
        /// The release selection could not be verified. Search again.
        ReleaseTokenInvalid => "RELEASE_TOKEN_INVALID",
        /// This account is already linked to another user.
        ExternalAccountLinkedElsewhere => "EXTERNAL_ACCOUNT_LINKED_ELSEWHERE",
        /// This account is linked to another provider identity.
        ExternalAccountIdentityMismatch => "EXTERNAL_ACCOUNT_IDENTITY_MISMATCH",
        /// This sign-in connection is not configured for external sign-in.
        ConnectionNotConfigured => "SECURITY_CONNECTION_NOT_CONFIGURED",
        /// This sign-in connection is disabled.
        ConnectionDisabled => "SECURITY_CONNECTION_DISABLED",
        /// This sign-in provider is not enabled for this use.
        NotEnabled => "SECURITY_NOT_ENABLED",
        /// Plex server discovery is required before using Plex for auth.
        PlexServerDiscoveryRequiredBeforeUsingPlexAuth => "SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH",
        /// Verified external identity provider did not match the requested provider.
        VerifiedExternalIdentityProviderDidNotMatchRequestedProvider => "SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER",
        /// Verified external identity connection did not match the requested connection.
        VerifiedExternalIdentityConnectionDidNotMatchRequestedConnection => "SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION",
        /// User was not found.
        UserNotFound => "SECURITY_USER_NOT_FOUND",
        /// Jellyfin invites require selecting a Jellyfin user from the picker.
        JellyfinInvitesRequireSelectingJellyfinUserPicker => "SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER",
        /// Jellyfin invites require a saved Jellyfin API key so Scryer can resolve the immutable user id.
        JellyfinInviteApiKeyRequired => "SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED",
        /// Selected Jellyfin user was not found on the configured server.
        SelectedJellyfinUserNotFoundConfiguredServer => "SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER",
        /// Jellyfin account is already linked or invited.
        JellyfinAccountAlreadyLinkedInvited => "SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED",
        /// Plex invites require selecting a Plex user from the picker.
        PlexInvitesRequireSelectingPlexUserPicker => "SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER",
        /// Plex invites require a saved Plex token so Scryer can resolve the immutable user id.
        PlexInviteTokenRequired => "SECURITY_PLEX_INVITE_TOKEN_REQUIRED",
        /// Selected Plex user was not found on the configured account.
        SelectedPlexUserNotFoundConfiguredAccount => "SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT",
        /// Plex account is already linked or invited.
        PlexAccountAlreadyLinkedInvited => "SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED",
        /// Emby invites require selecting an Emby user from the picker.
        EmbyInvitesRequireSelectingEmbyUserPicker => "SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER",
        /// Emby invites require a saved integration API key.
        EmbyInvitesRequireSavedIntegrationApiKey => "SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY",
        /// Selected Emby user was not found on the configured server.
        SelectedEmbyUserNotFoundConfiguredServer => "SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER",
        /// Emby account is already linked or invited.
        EmbyAccountAlreadyLinkedInvited => "SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED",
        /// Emby sign-in failed.
        EmbySignFailed => "SECURITY_EMBY_SIGN_FAILED",
        /// Emby connection has no verified server identity.
        EmbyConnectionNoVerifiedServerIdentity => "SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY",
        /// Emby Connect sign-in is disabled for this connection.
        EmbyConnectSignDisabledConnection => "SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION",
        /// External account is disabled and must be repaired by an administrator.
        ExternalAccountDisabledInvalid => "SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID",
        /// Jellyfin user ID is invalid.
        JellyfinUserIdInvalid => "SECURITY_JELLYFIN_USER_ID_INVALID",
        /// OAuth grant is not eligible for Jellyfin linking.
        OauthGrantUnavailable => "SECURITY_OAUTH_GRANT_UNAVAILABLE",
        /// OAuth client is unavailable.
        OauthClientUnavailable => "SECURITY_OAUTH_CLIENT_UNAVAILABLE",
        /// Jellyfin connection is unavailable.
        JellyfinConnectionUnavailable => "SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE",
        /// Jellyfin connection authorization changed.
        JellyfinConnectionAuthorizationChanged => "SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED",
        /// Jellyfin user verification failed.
        JellyfinUserVerificationFailed => "SECURITY_JELLYFIN_USER_VERIFICATION_FAILED",
        /// Jellyfin link authorization changed.
        JellyfinLinkAuthorizationChanged => "SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED",
        /// Invalid Jellyfin credentials.
        JellyfinCredentialsInvalid => "SECURITY_JELLYFIN_CREDENTIALS_INVALID",
        /// External account is not invited.
        ExternalAccountNotInvited => "SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED",
        /// Credentials unavailable.
        CredentialsUnavailable => "SECURITY_CREDENTIALS_UNAVAILABLE",
        /// External account is disabled.
        ExternalAccountDisabled => "SECURITY_EXTERNAL_ACCOUNT_DISABLED",
        /// Could not allocate a Scryer username for the external account.
        CouldNotAllocateScryerUsernameExternalAccount => "SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT",
        /// External account was not found.
        ExternalAccountNotFound => "SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND",
        /// Cannot unlink the last external login without a local password or passkey.
        LastExternalLoginRemovalForbidden => "SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN",
        /// Password is required.
        PasswordRequired => "SECURITY_PASSWORD_REQUIRED",
        /// Release candidate expired; search again.
        ReleaseCandidateExpired => "SECURITY_RELEASE_CANDIDATE_EXPIRED",
        /// Password must be at least the configured minimum length.
        PasswordOutOfRange => "SECURITY_PASSWORD_OUT_OF_RANGE",
        /// Invalid v2 password hash.
        V2PasswordHashInvalid => "SECURITY_V2_PASSWORD_HASH_INVALID",
        /// Unsupported password hash version.
        PasswordHashVersionUnsupported => "SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED",
        /// Unknown actor capability claim.
        ActorCapabilityClaimUnknown => "SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN",
        /// Token subject no longer exists.
        TokenSubjectNoLongerExists => "SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS",
        /// Session duration must be between 1 and 365 days.
        SessionDurationOutOfRange => "SECURITY_SESSION_DURATION_OUT_OF_RANGE",
        /// Authentication session was invalidated.
        AuthenticationSessionInvalidated => "SECURITY_AUTHENTICATION_SESSION_INVALIDATED",
        /// Cannot resolve the backup download signing key for this user.
        CannotResolveBackupDownloadSigningKeyActor => "SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR",
        /// Cannot resolve the release candidate signing key for this user.
        CannotResolveReleaseCandidateSigningKeyActor => "SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR",
        /// Release candidate token missing episode scope id.
        ReleaseCandidateTokenMissingEpisodeScopeId => "SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID",
        /// Release candidate token missing episode-set scope id.
        ReleaseCandidateTokenMissingEpisodeSetScopeId => "SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID",
        /// Release candidate token has empty episode-set scope.
        ReleaseCandidateTokenEmptyEpisodeSetScope => "SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE",
        /// Release candidate token missing collection scope id.
        ReleaseCandidateTokenMissingCollectionScopeId => "SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID",
        /// Release candidate token missing series movie scope id.
        ReleaseCandidateTokenMissingSeriesMovieScopeId => "SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID",
        /// Release candidate token has unknown scope.
        ReleaseCandidateTokenUnknownScope => "SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE",
        /// Release candidate token requires a source hint.
        ReleaseCandidateTokenRequiresSourceHint => "SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT",
        /// Release candidate token requires a source title.
        ReleaseCandidateTokenRequiresSourceTitle => "SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE",
        /// Release candidate token scope does not match request.
        ReleaseCandidateTokenScopeDoesNotMatchRequest => "SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST",
        /// Malformed backup download token.
        MalformedBackupDownloadToken => "SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN",
        /// Backup download token subject is empty.
        BackupDownloadTokenSubjectEmpty => "SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY",
        /// Invalid backup download token.
        BackupDownloadTokenInvalid => "SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID",
        /// Invalid backup download token kind.
        BackupDownloadTokenKindInvalid => "SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID",
        /// Backup download token subject does not match actor.
        BackupDownloadTokenSubjectDoesNotMatchActor => "SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR",
        /// Backup download token filename does not match request.
        BackupDownloadTokenFilenameDoesNotMatchRequest => "SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST",
        /// Unknown backup download subject.
        BackupDownloadSubjectUnknown => "SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN",
        /// Invalid release candidate token kind.
        ReleaseCandidateTokenKindInvalid => "SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID",
        /// Release candidate token subject does not match actor.
        ReleaseCandidateTokenSubjectDoesNotMatchActor => "SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR",
        /// Release candidate token title does not match request.
        ReleaseCandidateTokenTitleDoesNotMatchRequest => "SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST",
        /// The release reports fewer seeders than the minimum for this indexer.
        ReleaseReportsSeedersBelowMinimumIndexer => "SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER",
        /// Malformed token.
        MalformedToken => "SECURITY_MALFORMED_TOKEN",
        /// Unknown token subject.
        TokenSubjectUnknown => "SECURITY_TOKEN_SUBJECT_UNKNOWN",
        /// Invalid token.
        TokenInvalid => "SECURITY_TOKEN_INVALID",
        /// Invalid OAuth token claims.
        OauthTokenClaimsInvalid => "SECURITY_OAUTH_TOKEN_CLAIMS_INVALID",
        /// OAuth tokens cannot carry app permissions.
        OauthTokensCannotCarryAppPermissions => "SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS",
        /// Invalid password-change enrollment token claims.
        PasswordChangeEnrollmentTokenClaimsInvalid => "SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID",
        /// OAuth tokens cannot carry actor capabilities.
        OauthTokensCannotCarryActorCapabilities => "SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES",
        /// Restricted authentication tokens cannot carry actor capabilities.
        RestrictedAuthenticationTokensCannotCarryActorCapabilities => "SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES",
        /// Username is required.
        UsernameRequired => "SECURITY_USERNAME_REQUIRED",
        /// Invalid credentials.
        CredentialsInvalid => "SECURITY_CREDENTIALS_INVALID",
        /// Current password is required for reauthentication.
        CurrentPasswordRequiredReauthentication => "SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION",
        /// Password reauthentication is unavailable for this account.
        PasswordReauthenticationUnavailableAccount => "SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT",
        /// Invalid current password.
        CurrentPasswordInvalid => "SECURITY_CURRENT_PASSWORD_INVALID",
        /// TOTP is already enabled.
        TotpAlreadyEnabled => "SECURITY_TOTP_ALREADY_ENABLED",
        /// Totp challenge was not found.
        TotpChallengeNotFound => "SECURITY_TOTP_CHALLENGE_NOT_FOUND",
        /// TOTP enrollment challenge has expired.
        TotpEnrollmentChallengeExpired => "SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED",
        /// Backup password is required for full backups.
        BackupPasswordRequiredFullBackups => "SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS",
        /// Backup export requires a configured encryption master key.
        BackupExportRequiresConfiguredEncryptionMasterKey => "SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY",
        /// A manual backup is already running.
        ManualBackupAlreadyRunning => "SECURITY_MANUAL_BACKUP_ALREADY_RUNNING",
        /// Invalid backup filename.
        BackupFilenameInvalid => "SECURITY_BACKUP_FILENAME_INVALID",
        /// Backup metadata was not found.
        BackupMetadataNotFound => "SECURITY_BACKUP_METADATA_NOT_FOUND",
        /// Backup bundle is still being created.
        BackupBundleStillBeingCreated => "SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED",
        /// Backup bundle was not found.
        BackupBundleNotFound => "SECURITY_BACKUP_BUNDLE_NOT_FOUND",
        /// Failed to resolve the configured local backup time.
        FailedResolveConfiguredLocalBackupTime => "SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME",
        /// Failed to compute next backup day.
        FailedComputeNextBackupDay => "SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY",
        /// Backup encryption metadata is invalid.
        BackupEncryptionMetadataInvalid => "SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID",
        /// Encrypted backup payload is truncated or invalid.
        EncryptedBackupPayloadTruncatedInvalid => "SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID",
        /// Failed to decrypt backup bundle: wrong password or corrupted data.
        FailedDecryptBackupBundle => "SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE",
        /// The backup's tables do not match what this version of Scryer can restore.
        BackupBundleTableSetDoesNotMatchCurrentRestoreCatalog => "SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG",
        /// Backup export requires a non-empty password.
        BackupExportRequiresNonEmptyPassword => "SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD",
        /// This backup bundle is encrypted and requires a password.
        BackupBundleEncryptedRequiresPassword => "SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD",
        /// A backup payload has more entries than a backup bundle holds.
        BackupBundleTooManyEntries => "SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES",
        /// A backup payload holds an entry that is not a regular file or directory.
        BackupBundleEntryTypeUnsupported => "SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED",
        /// Unpacking a backup would leave too little free space for restore scratch.
        BackupBundleScratchSpaceLow => "SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW",
        /// Login verification challenge is unavailable.
        LoginVerificationChallengeUnavailable => "SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE",
        /// Login verification challenge has expired.
        LoginVerificationChallengeExpired => "SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED",
        /// Requested login verification factor is unavailable.
        RequestedLoginVerificationFactorUnavailable => "SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE",
        /// Login verification user is unavailable.
        LoginVerificationUserUnavailable => "SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE",
        /// Login verification challenge was invalidated.
        LoginVerificationChallengeInvalidated => "SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED",
        /// Login verification challenge was already used.
        LoginVerificationChallengeAlreadyUsed => "SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED",
        /// Passkey authentication is not configured.
        PasskeyAuthenticationNotConfigured => "SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED",
        /// Passkey authentication is unavailable while form login is disabled.
        PasskeyAuthenticationUnavailableWhileFormLoginDisabled => "SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED",
        /// Failed to start passkey registration.
        FailedStartPasskeyRegistration => "SECURITY_FAILED_START_PASSKEY_REGISTRATION",
        /// Passkey challenge was not found.
        PasskeyChallengeNotFound => "SECURITY_PASSKEY_CHALLENGE_NOT_FOUND",
        /// Passkey challenge does not belong to the current user.
        PasskeyChallengeDoesNotBelongCurrentUser => "SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER",
        /// Passkey challenge is not a registration ceremony.
        PasskeyChallengeNotRegistrationCeremony => "SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY",
        /// Passkey challenge has an unexpected registration purpose.
        PasskeyChallengeUnexpectedRegistrationPurpose => "SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE",
        /// Passkey challenge has expired.
        PasskeyChallengeExpired => "SECURITY_PASSKEY_CHALLENGE_EXPIRED",
        /// Invalid passkey registration response payload.
        PasskeyRegistrationResponsePayloadInvalid => "SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID",
        /// Passkey challenge stored an authentication ceremony.
        PasskeyChallengeStoredAuthenticationCeremony => "SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY",
        /// Failed to finish passkey registration.
        FailedFinishPasskeyRegistration => "SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION",
        /// A passkey with this credential id is already registered.
        PasskeyCredentialIdAlreadyRegistered => "SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED",
        /// Passkey reauthentication is unavailable for this account.
        PasskeyReauthenticationUnavailableAccount => "SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT",
        /// Failed to start passkey authentication.
        FailedStartPasskeyAuthentication => "SECURITY_FAILED_START_PASSKEY_AUTHENTICATION",
        /// Failed to start discoverable passkey authentication.
        FailedStartDiscoverablePasskeyAuthentication => "SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION",
        /// Passkey reauthentication challenge belongs to another user.
        PasskeyReauthenticationChallengeBelongsAnotherUser => "SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER",
        /// Passkey challenge is not an authentication ceremony.
        PasskeyChallengeNotAuthenticationCeremony => "SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY",
        /// Passkey challenge has an unexpected authentication purpose.
        PasskeyChallengeUnexpectedAuthenticationPurpose => "SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE",
        /// Passkey challenge does not belong to this login verification.
        PasskeyChallengeDoesNotBelongLoginVerification => "SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION",
        /// Passkey challenge is not actor-bound.
        PasskeyChallengeNotActorBound => "SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND",
        /// Passkey challenge session has been invalidated.
        PasskeyChallengeSessionInvalidated => "SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED",
        /// Invalid passkey authentication response payload.
        PasskeyAuthenticationResponsePayloadInvalid => "SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID",
        /// Passkey challenge stored a registration ceremony.
        PasskeyChallengeStoredRegistrationCeremony => "SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY",
        /// Passkey credential was not found.
        PasskeyCredentialNotFound => "SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND",
        /// Passkey credential does not belong to the challenge user.
        PasskeyCredentialDoesNotBelongChallengeUser => "SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER",
        /// Failed to finish passkey authentication.
        FailedFinishPasskeyAuthentication => "SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION",
        /// Passkey credential changed during authentication.
        PasskeyCredentialChangedDuringAuthentication => "SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION",
        /// Failed to identify discoverable passkey authentication.
        FailedIdentifyDiscoverablePasskeyAuthentication => "SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION",
        /// Discoverable passkey credential was not found.
        DiscoverablePasskeyCredentialNotFound => "SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND",
        /// Discoverable passkey credential does not belong to the resolved user.
        DiscoverablePasskeyCredentialDoesNotBelongResolvedUser => "SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER",
        /// Failed to finish discoverable passkey authentication.
        FailedFinishDiscoverablePasskeyAuthentication => "SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION",
        /// Discoverable passkey credential changed during authentication.
        DiscoverablePasskeyCredentialChangedDuringAuthentication => "SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION",
        /// Passkey factor is no longer available.
        PasskeyFactorUnavailable => "SECURITY_PASSKEY_FACTOR_UNAVAILABLE",
        /// Passkey credential does not belong to this login verification.
        PasskeyCredentialDoesNotBelongLoginVerification => "SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION",
        /// Anonymous is reserved for authless audit attribution.
        AnonymousReservedAuthlessAuditAttribution => "SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION",
        /// The username recovery-admin is reserved for instance recovery.
        ReservedInstanceRecovery => "SECURITY_RESERVED_INSTANCE_RECOVERY",
        /// Admin username is required.
        AdminUsernameRequired => "SECURITY_ADMIN_USERNAME_REQUIRED",
        /// Admin password is required.
        AdminPasswordRequired => "SECURITY_ADMIN_PASSWORD_REQUIRED",
        /// Admin is disabled by SCRYER_DISABLE_DEFAULT_ADMIN; remove that setting and restart before using the default administrator.
        AdminDisabledScryerDisableDefaultAdmin => "SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN",
        /// SCRYER_ADMIN_USERNAME must name a non-reserved local administrator.
        ScryerAdminUsernameMustNameNonReservedLocalAdministrator => "SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR",
        /// SCRYER_ADMIN_PASSWORD_RESET requires SCRYER_ADMIN_PASSWORD or SCRYER_ADMIN_PASSWORD_FILE.
        AdminResetPasswordRequired => "SECURITY_ADMIN_RESET_PASSWORD_REQUIRED",
        /// Cannot provision or select admin while SCRYER_DISABLE_DEFAULT_ADMIN is true.
        CannotProvisionSelectAdminWhileScryerDisableDefaultAdminTrue => "SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE",
        /// SCRYER_ADMIN_USERNAME conflicts with an existing username; use its exact stored spelling.
        ScryerAdminUsernameConflictsExistingUsername => "SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME",
        /// Selected bootstrap account must already be an enabled local full administrator; use recovery for lockouts.
        SelectedBootstrapAccountMustAlreadyEnabledLocalFullAdministrator => "SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR",
        /// New bootstrap administrator requires SCRYER_ADMIN_PASSWORD or SCRYER_ADMIN_PASSWORD_FILE.
        BootstrapAdminPasswordRequired => "SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED",
        /// SCRYER_DISABLE_DEFAULT_ADMIN requires another enabled local full administrator with a usable password.
        AlternativeLocalAdminRequired => "SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED",
        /// Bootstrap administrator has no usable credentials.
        BootstrapAdministratorNoUsableCredentials => "SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS",
        /// Cannot disable admin without another usable administrator.
        CannotDisableAdminWithoutAnotherUsableAdministrator => "SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR",
        /// Recovery admin user is externally managed and cannot be repaired for local login.
        RecoveryAdminUserExternallyManagedCannotRepairedLocalLogin => "SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN",
        /// Cannot create admin while SCRYER_DISABLE_DEFAULT_ADMIN is true.
        CannotCreateAdminWhileScryerDisableDefaultAdminTrue => "SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE",
        /// This user already exists.
        UserAlreadyExists => "SECURITY_USER_ALREADY_EXISTS",
        /// Externally managed users cannot set a Scryer password.
        ExternallyManagedUsersCannotSetScryerPassword => "SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD",
        /// Account has no password set.
        AccountNoPasswordSet => "SECURITY_ACCOUNT_NO_PASSWORD_SET",
        /// Current password is incorrect.
        CurrentPasswordIncorrect => "SECURITY_CURRENT_PASSWORD_INCORRECT",
        /// Current password is required.
        CurrentPasswordRequired => "SECURITY_CURRENT_PASSWORD_REQUIRED",
        /// Use change_own_password to update your own password.
        UseChangeOwnPasswordUpdateOwnPassword => "SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD",
        /// New password must differ from the temporary password.
        NewPasswordMustDifferTemporaryPassword => "SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD",
        /// Cannot remove your own user-management or permission-management access.
        CannotRemoveOwnUserManagementPermissionManagementAccess => "SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS",
        /// Cannot demote the last full administrator.
        CannotDemoteLastFullAdministrator => "SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR",
        /// Cannot change login status for the current user.
        CannotChangeLoginStatusCurrentUser => "SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER",
        /// Recovery-admin login is managed by the environment.
        RecoveryAdminLoginManagedEnvironment => "SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT",
        /// Cannot disable the last usable full administrator.
        CannotDisableLastUsableFullAdministrator => "SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR",
        /// Cannot delete current user.
        CannotDeleteCurrentUser => "SECURITY_CANNOT_DELETE_CURRENT_USER",
        /// Cannot delete the default admin; disable its login instead.
        CannotDeleteDefaultAdmin => "SECURITY_CANNOT_DELETE_DEFAULT_ADMIN",
        /// Cannot delete the last full administrator.
        CannotDeleteLastFullAdministrator => "SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR",
        /// Cannot reset your own authentication factors.
        CannotResetOwnAuthenticationFactors => "SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS",
        /// The user holds permissions the caller does not hold.
        TargetOutranksActor => "SECURITY_TARGET_OUTRANKS_ACTOR",
        /// The change would grant a permission the caller does not hold.
        GrantExceedsActor => "SECURITY_GRANT_EXCEEDS_ACTOR",
        /// Encrypted backup header is truncated.
        EncryptedBackupHeaderTruncated => "SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED",
        /// This encrypted backup version is not supported.
        EncryptedBackupVersionUnsupported => "SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED",
        /// Encrypted backup metadata header is truncated.
        EncryptedBackupMetadataHeaderTruncated => "SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED",
        /// Encrypted backup metadata is truncated.
        EncryptedBackupMetadataTruncated => "SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED",
        /// Failed to derive backup encryption key from password.
        FailedDeriveBackupEncryptionKeyPassword => "SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD",
        /// Encrypted backup payload length is invalid.
        EncryptedBackupPayloadLengthInvalid => "SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID",
        /// Encrypted backup payload length is truncated.
        EncryptedBackupPayloadLengthTruncated => "SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED",
        /// Backup manifest missing.
        BackupManifestMissing => "SECURITY_BACKUP_MANIFEST_MISSING",
        /// Backup manifest is invalid.
        BackupManifestInvalid => "SECURITY_BACKUP_MANIFEST_INVALID",
        /// Backup secrets payload missing.
        BackupSecretsPayloadMissing => "SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING",
        /// Backup secrets payload is invalid.
        BackupSecretsPayloadInvalid => "SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID",
        /// The prepared backup directory contains an unsupported entry.
        PreparedBackupDirectoryContainsUnsupportedEntry => "SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY",
        /// This backup format version is not supported.
        BackupFormatVersionUnsupported => "SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED",
        /// Backup part path must be a regular file.
        BackupPartPathInvalid => "SECURITY_BACKUP_PART_PATH_INVALID",
        /// Backup part path escapes the bundle root.
        BackupPartPathEscapesBundleRoot => "SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT",
        /// Backup part path is unreadable.
        BackupPartPathUnreadable => "SECURITY_BACKUP_PART_PATH_UNREADABLE",
        /// A backup checksum does not match.
        BackupChecksumMismatch => "SECURITY_BACKUP_CHECKSUM_MISMATCH",
        /// The backup checksum manifest is incomplete.
        BackupChecksumManifestIncomplete => "SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE",
        /// The backup could not be created.
        BackupCreationFailed => "SECURITY_BACKUP_CREATION_FAILED",
        /// The backup bundle is invalid.
        BackupBundleInvalid => "SECURITY_BACKUP_BUNDLE_INVALID",
        /// The external account could not be linked.
        ExternalAccountLinkFailed => "EXTERNAL_ACCOUNT_LINK_FAILED",
    }
}
