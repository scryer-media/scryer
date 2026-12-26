//! Reasons of creating, reading and using API keys.

crate::reason_codes! {
    /// Why an API key was refused, or a change to one was.
    pub enum ApiKeyReason {
        /// Environment-seeded API keys are managed by SCRYER_DEV_API_KEYS.
        EnvironmentSeededApiKeysManagedScryerDevApiKeys => "API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS",
        /// Invalid API key.
        ValueInvalid => "API_KEY_VALUE_INVALID",
        /// API key is expired or revoked.
        ExpiredRevoked => "API_KEY_EXPIRED_REVOKED",
        /// API key owner no longer exists.
        OwnerNoLongerExists => "API_KEY_OWNER_NO_LONGER_EXISTS",
        /// API key owner is disabled.
        OwnerDisabled => "API_KEY_OWNER_DISABLED",
        /// Invalid development API key declaration.
        DevelopmentApiKeyDeclarationInvalid => "API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID",
        /// Development API key declarations must have unique lookup IDs.
        DevelopmentApiKeyDeclarationsInvalid => "API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID",
        /// Development API key owner does not exist.
        DevelopmentApiKeyOwnerDoesNotExist => "API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST",
        /// Development API key lookup ID collides with a user-managed key.
        DevelopmentApiKeyLookupIdCollidesUserManagedKey => "API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY",
        /// Development API key lookup ID has a different secret.
        DevelopmentApiKeyLookupIdDifferentSecret => "API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET",
        /// API keys are restricted to users who manage system settings.
        ApiKeysRestrictedUsersWhoManageSystemSettings => "API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS",
        /// API key label is required.
        LabelRequired => "API_KEY_LABEL_REQUIRED",
        /// API key label must not exceed 120 characters.
        LabelTooLong => "API_KEY_LABEL_TOO_LONG",
        /// API key label must not contain control characters.
        LabelControlCharacter => "API_KEY_LABEL_CONTROL_CHARACTER",
        /// A key was given a permission its owner does not hold.
        PermissionNotHeld => "API_KEY_PERMISSION_NOT_HELD",
        /// A key was given Manage Users or Manage Permissions, which no key may
        /// hold.
        PermissionNotOffered => "API_KEY_PERMISSION_NOT_OFFERED",
        /// A library named in a key's permissions does not exist.
        LibraryNotFound => "API_KEY_LIBRARY_NOT_FOUND",
        /// The owner has no unrevoked key of their own with this id.
        NotFound => "API_KEY_NOT_FOUND",
        /// The request needs a permission the key was not given, though its
        /// owner may hold it.
        OutsideKeyPermissions => "API_KEY_OUTSIDE_KEY_PERMISSIONS",
    }
}
