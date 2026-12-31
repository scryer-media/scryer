use aws_lc_rs::hmac;
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64_simd::URL_SAFE_NO_PAD;
use chrono::{Duration, Utc};
use scryer_domain::{ActorCapability, Id, User};
use std::collections::HashSet;

pub(crate) mod reasons;

use crate::{
    ApiKeyAccess, ApiKeyProvisioningSource, ApiKeyRecord, AppError, AppResult, AppUseCase,
};

pub const API_KEY_PREFIX: &str = "ska";
const API_KEY_LOOKUP_BYTES: usize = 16;
const API_KEY_SECRET_BYTES: usize = 32;
const API_KEY_LABEL_MAX_LENGTH: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiKeyExpiryPreset {
    Days30,
    Days90,
    Days365,
    Never,
}

impl ApiKeyExpiryPreset {
    pub fn expires_at(self) -> Option<chrono::DateTime<Utc>> {
        match self {
            Self::Days30 => Some(Utc::now() + Duration::days(30)),
            Self::Days90 => Some(Utc::now() + Duration::days(90)),
            Self::Days365 => Some(Utc::now() + Duration::days(365)),
            Self::Never => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateApiKey {
    pub label: String,
    pub expiry: ApiKeyExpiryPreset,
    /// What the key may do, from what its owner holds. Every new key is
    /// limited to its own set.
    pub permissions: scryer_domain::PermissionSet,
    /// Whether the key may use the MCP endpoint.
    pub mcp_access: bool,
}

impl CreateApiKey {
    /// A key given everything a key may hold, as the "select everything"
    /// choice does: every application permission except those never on a
    /// key, every library permission on every library, and MCP use. It still
    /// holds no more than its owner.
    pub fn with_everything_offered(label: impl Into<String>, expiry: ApiKeyExpiryPreset) -> Self {
        use scryer_domain::{AppPermissionMask, LibraryPermission, LibraryPermissionMask};
        Self {
            label: label.into(),
            expiry,
            permissions: scryer_domain::PermissionSet {
                app: AppPermissionMask::from_bits_retain(
                    AppPermissionMask::ALL.bits() & !crate::identity::never_on_a_key().bits(),
                ),
                all_libraries: LibraryPermissionMask::from_permissions([
                    LibraryPermission::View,
                    LibraryPermission::ManageTitles,
                    LibraryPermission::ResolveImports,
                    LibraryPermission::ManageLibrary,
                    LibraryPermission::Request,
                    LibraryPermission::AutoApproveRequests,
                    LibraryPermission::ManageSubtitles,
                ]),
                libraries: Default::default(),
            },
            mcp_access: true,
        }
    }

    /// A key given everything `owner` holds now, with MCP use.
    pub fn with_everything_held(
        label: impl Into<String>,
        expiry: ApiKeyExpiryPreset,
        owner: &scryer_domain::User,
    ) -> Self {
        Self {
            label: label.into(),
            expiry,
            permissions: crate::identity::everything_held_by(owner),
            mcp_access: true,
        }
    }
}

/// A change to what one of the owner's keys may do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateApiKeyAccess {
    pub id: String,
    /// The key's new set. A full access key given one becomes limited, and
    /// stays limited. `None` keeps the key's access as it is.
    pub permissions: Option<scryer_domain::PermissionSet>,
    pub mcp_access: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiKeySummary {
    pub id: String,
    pub label: String,
    pub expires_at: Option<chrono::DateTime<Utc>>,
    pub revoked_at: Option<chrono::DateTime<Utc>>,
    pub last_used_at: Option<chrono::DateTime<Utc>>,
    pub created_at: chrono::DateTime<Utc>,
    pub provisioning_source: ApiKeyProvisioningSource,
    pub access: ApiKeyAccess,
    pub mcp_access: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedApiKey {
    pub api_key: ApiKeySummary,
    pub raw_key: String,
}

#[derive(Clone, Debug)]
pub struct ApiKeyAuthentication {
    pub user: User,
    pub key_id: String,
    pub key_label: String,
    pub access: crate::ApiKeyAccess,
    pub mcp_access: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevelopmentApiKeySeed {
    pub username: String,
    pub label: String,
    pub raw_key: String,
    pub expires_at: Option<chrono::DateTime<Utc>>,
}

impl AppUseCase {
    pub async fn list_api_keys(&self, actor: &User) -> AppResult<Vec<ApiKeySummary>> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        self.services
            .identity
            .oauth
            .list_api_keys(&actor.id)
            .await?
            .into_iter()
            .map(api_key_summary)
            .collect()
    }

    pub async fn create_api_key(
        &self,
        actor: &User,
        input: CreateApiKey,
    ) -> AppResult<CreatedApiKey> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        self.ensure_api_key_owner_is_eligible(actor).await?;
        let label = validate_api_key_label(input.label)?;
        let permissions = self
            .checked_key_permissions(actor, input.permissions)
            .await?;
        let (lookup_id, secret) = generate_api_key_material()?;
        let now = Utc::now();
        let record = ApiKeyRecord {
            id: Id::new().0,
            user_id: actor.id.clone(),
            lookup_id: lookup_id.clone(),
            secret_hash: self.api_key_hash(&lookup_id, &secret),
            label,
            expires_at: input.expiry.expires_at(),
            revoked_at: None,
            last_used_at: None,
            created_at: now,
            provisioning_source: ApiKeyProvisioningSource::User,
            access: ApiKeyAccess::Limited(permissions),
            mcp_access: input.mcp_access,
        };
        let record = self.services.identity.oauth.create_api_key(record).await?;
        Ok(CreatedApiKey {
            api_key: api_key_summary(record)?,
            raw_key: format!("{API_KEY_PREFIX}_{lookup_id}.{secret}"),
        })
    }

    /// Change what one of the actor's own keys may do. A key made from the
    /// development environment variable is managed there and refused.
    pub async fn update_api_key_access(
        &self,
        actor: &User,
        input: UpdateApiKeyAccess,
    ) -> AppResult<ApiKeySummary> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        let keys = self
            .services
            .identity
            .oauth
            .list_api_keys(&actor.id)
            .await?;
        let Some(current) = keys.into_iter().find(|key| key.id == input.id) else {
            return Err(api_key_not_found());
        };
        if current.provisioning_source == ApiKeyProvisioningSource::Environment {
            return Err(AppError::validation_refused(
                crate::ApiKeyReason::EnvironmentSeededApiKeysManagedScryerDevApiKeys,
                "environment-seeded API keys are managed by SCRYER_DEV_API_KEYS",
            ));
        }
        let access = match input.permissions {
            Some(permissions) => {
                ApiKeyAccess::Limited(self.checked_key_permissions(actor, permissions).await?)
            }
            None => current.access,
        };
        let record = self
            .services
            .identity
            .oauth
            .set_api_key_access(&input.id, &actor.id, access, input.mcp_access)
            .await?
            .ok_or_else(api_key_not_found)?;
        api_key_summary(record)
    }

    pub async fn revoke_api_key(&self, actor: &User, id: &str) -> AppResult<bool> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        let keys = self
            .services
            .identity
            .oauth
            .list_api_keys(&actor.id)
            .await?;
        if keys.iter().any(|key| {
            key.id == id && key.provisioning_source == ApiKeyProvisioningSource::Environment
        }) {
            return Err(AppError::validation_refused(
                crate::ApiKeyReason::EnvironmentSeededApiKeysManagedScryerDevApiKeys,
                "environment-seeded API keys are managed by SCRYER_DEV_API_KEYS",
            ));
        }
        self.services
            .identity
            .oauth
            .revoke_api_key(id, &actor.id, Utc::now())
            .await
    }

    pub async fn sync_development_api_keys(
        &self,
        seeds: Vec<DevelopmentApiKeySeed>,
    ) -> AppResult<()> {
        let now = Utc::now();
        let mut declared_lookup_ids = HashSet::with_capacity(seeds.len());
        let mut records = Vec::with_capacity(seeds.len());

        for seed in seeds {
            let (lookup_id, secret) = parse_api_key(&seed.raw_key).ok_or_else(|| {
                AppError::validation_refused(
                    crate::ApiKeyReason::DevelopmentApiKeyDeclarationInvalid,
                    "invalid development API key declaration",
                )
            })?;
            if !declared_lookup_ids.insert(lookup_id.clone()) {
                return Err(AppError::validation_refused(
                    crate::ApiKeyReason::DevelopmentApiKeyDeclarationsInvalid,
                    "development API key declarations must have unique lookup IDs",
                ));
            }
            let label = validate_api_key_label(seed.label)?;
            let user = self
                .services
                .identity
                .users
                .get_by_username(&seed.username)
                .await?
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::ApiKeyReason::DevelopmentApiKeyOwnerDoesNotExist,
                        "development API key owner does not exist",
                    )
                })?;
            let secret_hash = self.api_key_hash(&lookup_id, &secret);
            let record = match self
                .services
                .identity
                .oauth
                .get_api_key_by_lookup_id(&lookup_id)
                .await?
            {
                Some(existing)
                    if existing.provisioning_source != ApiKeyProvisioningSource::Environment =>
                {
                    return Err(AppError::validation_refused(
                        crate::ApiKeyReason::DevelopmentApiKeyLookupIdCollidesUserManagedKey,
                        "development API key lookup ID collides with a user-managed key",
                    ));
                }
                Some(existing) if existing.secret_hash != secret_hash => {
                    return Err(AppError::validation_refused(
                        crate::ApiKeyReason::DevelopmentApiKeyLookupIdDifferentSecret,
                        "development API key lookup ID has a different secret",
                    ));
                }
                Some(existing) => ApiKeyRecord {
                    id: existing.id,
                    user_id: user.id,
                    lookup_id,
                    secret_hash,
                    label,
                    expires_at: seed.expires_at,
                    revoked_at: None,
                    last_used_at: existing.last_used_at,
                    created_at: existing.created_at,
                    provisioning_source: ApiKeyProvisioningSource::Environment,
                    access: ApiKeyAccess::Full,
                    mcp_access: true,
                },
                None => ApiKeyRecord {
                    id: Id::new().0,
                    user_id: user.id,
                    lookup_id,
                    secret_hash,
                    label,
                    expires_at: seed.expires_at,
                    revoked_at: None,
                    last_used_at: None,
                    created_at: now,
                    provisioning_source: ApiKeyProvisioningSource::Environment,
                    access: ApiKeyAccess::Full,
                    mcp_access: true,
                },
            };
            records.push(record);
        }

        let existing = self
            .services
            .identity
            .oauth
            .list_environment_api_keys()
            .await?;
        for record in &records {
            self.services
                .identity
                .oauth
                .upsert_environment_api_key(record.clone())
                .await?;
        }
        for record in existing {
            if !declared_lookup_ids.contains(&record.lookup_id) {
                self.services
                    .identity
                    .oauth
                    .revoke_api_key(&record.id, &record.user_id, now)
                    .await?;
            }
        }
        Ok(())
    }

    pub async fn ensure_api_key_owner_is_eligible(&self, actor: &User) -> AppResult<()> {
        if self
            .security_settings()
            .await?
            .api_keys_restrict_to_system_settings_users
            && !actor
                .authorization
                .has_app_permission(scryer_domain::AppPermission::ManageSystemSettings)
        {
            return Err(AppError::unauthorized_reason(
                crate::ApiKeyReason::ApiKeysRestrictedUsersWhoManageSystemSettings,
                "API keys are restricted to users who manage system settings",
            ));
        }
        Ok(())
    }

    pub async fn can_create_api_key(&self, actor: &User) -> AppResult<bool> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        let settings = self.security_settings().await?;
        Ok(!settings.api_keys_restrict_to_system_settings_users
            || actor
                .authorization
                .has_app_permission(scryer_domain::AppPermission::ManageSystemSettings))
    }

    fn api_key_hash(&self, lookup_id: &str, secret: &str) -> String {
        hash_key_material(&self.auth.jwt_signing_salt, "api-key", lookup_id, secret)
    }
}

fn api_key_summary(record: ApiKeyRecord) -> AppResult<ApiKeySummary> {
    Ok(ApiKeySummary {
        id: record.id,
        label: record.label,
        expires_at: record.expires_at,
        revoked_at: record.revoked_at,
        last_used_at: record.last_used_at,
        created_at: record.created_at,
        provisioning_source: record.provisioning_source,
        access: record.access,
        mcp_access: record.mcp_access,
    })
}

fn api_key_not_found() -> AppError {
    AppError::validation_refused(
        crate::ApiKeyReason::NotFound,
        "you have no active API key with this id",
    )
}

pub fn parse_api_key(raw_key: &str) -> Option<(String, String)> {
    parse_key_material(raw_key, API_KEY_PREFIX)
}

pub(crate) fn parse_key_material(raw_key: &str, prefix: &str) -> Option<(String, String)> {
    let value = raw_key.strip_prefix(&format!("{prefix}_"))?;
    let (lookup_id, secret) = value.split_once('.')?;
    if lookup_id.is_empty() || secret.is_empty() || secret.contains('.') {
        return None;
    }
    let lookup_bytes = URL_SAFE_NO_PAD.decode_to_vec(lookup_id).ok()?;
    let secret_bytes = URL_SAFE_NO_PAD.decode_to_vec(secret).ok()?;
    (lookup_bytes.len() == API_KEY_LOOKUP_BYTES && secret_bytes.len() == API_KEY_SECRET_BYTES)
        .then(|| (lookup_id.to_string(), secret.to_string()))
}

// HMAC-SHA256 API-key material is a documented signing contract; see helpers.rs.
#[allow(clippy::disallowed_methods)]
pub(crate) fn hash_key_material(salt: &str, domain: &str, lookup_id: &str, secret: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, salt.as_bytes());
    URL_SAFE_NO_PAD.encode_to_string(
        hmac::sign(&key, format!("{domain}:{lookup_id}:{secret}").as_bytes()).as_ref(),
    )
}

// HMAC-SHA256 API-key material is a documented signing contract; see helpers.rs.
#[allow(clippy::disallowed_methods)]
pub(crate) fn verify_key_material(
    salt: &str,
    domain: &str,
    lookup_id: &str,
    secret: &str,
    stored: &str,
) -> bool {
    let Ok(tag) = URL_SAFE_NO_PAD.decode_to_vec(stored) else {
        return false;
    };
    hmac::verify(
        &hmac::Key::new(hmac::HMAC_SHA256, salt.as_bytes()),
        format!("{domain}:{lookup_id}:{secret}").as_bytes(),
        &tag,
    )
    .is_ok()
}

pub(crate) fn generate_api_key_material() -> AppResult<(String, String)> {
    let random = SystemRandom::new();
    let mut lookup = [0_u8; API_KEY_LOOKUP_BYTES];
    let mut secret = [0_u8; API_KEY_SECRET_BYTES];
    random
        .fill(&mut lookup)
        .map_err(|_| AppError::Repository("failed to generate API key lookup ID".into()))?;
    random
        .fill(&mut secret)
        .map_err(|_| AppError::Repository("failed to generate API key secret".into()))?;
    Ok((
        URL_SAFE_NO_PAD.encode_to_string(lookup),
        URL_SAFE_NO_PAD.encode_to_string(secret),
    ))
}

fn validate_api_key_label(label: String) -> AppResult<String> {
    let label = label.trim().to_string();
    if label.is_empty() {
        return Err(AppError::validation_refused(
            crate::ApiKeyReason::LabelRequired,
            "API key label is required",
        ));
    }
    if label.len() > API_KEY_LABEL_MAX_LENGTH {
        return Err(AppError::validation_refused(
            crate::ApiKeyReason::LabelTooLong,
            format!("API key label must not exceed {API_KEY_LABEL_MAX_LENGTH} characters"),
        ));
    }
    if label.chars().any(char::is_control) {
        return Err(AppError::validation_refused(
            crate::ApiKeyReason::LabelControlCharacter,
            "API key label must not contain control characters",
        ));
    }
    Ok(label)
}

#[cfg(all(test, unit_test_group = "3"))]
mod tests {
    use std::collections::HashSet;

    use base64_simd::URL_SAFE_NO_PAD;

    use super::{
        API_KEY_LOOKUP_BYTES, API_KEY_PREFIX, API_KEY_SECRET_BYTES, generate_api_key_material,
        parse_api_key, validate_api_key_label,
    };

    #[test]
    fn generated_material_is_parseable_and_unique() {
        let mut lookup_ids = HashSet::new();
        let mut secrets = HashSet::new();

        for _ in 0..128 {
            let (lookup_id, secret) = generate_api_key_material().expect("generate API key");
            assert!(lookup_ids.insert(lookup_id.clone()));
            assert!(secrets.insert(secret.clone()));
            assert_eq!(
                parse_api_key(&format!("{API_KEY_PREFIX}_{lookup_id}.{secret}")),
                Some((lookup_id, secret))
            );
        }
    }

    #[test]
    fn parser_requires_exact_lookup_and_secret_lengths() {
        let lookup = URL_SAFE_NO_PAD.encode_to_string([0_u8; API_KEY_LOOKUP_BYTES]);
        let secret = URL_SAFE_NO_PAD.encode_to_string([0_u8; API_KEY_SECRET_BYTES]);
        assert!(parse_api_key(&format!("{API_KEY_PREFIX}_{lookup}.{secret}")).is_some());
        assert!(parse_api_key(&format!("{API_KEY_PREFIX}_{lookup}.short")).is_none());
        assert!(parse_api_key("ska_invalid").is_none());
    }

    #[test]
    fn parser_accepts_only_unpadded_url_safe_base64() {
        let lookup = URL_SAFE_NO_PAD.encode_to_string([0xfb_u8; API_KEY_LOOKUP_BYTES]);
        let secret = URL_SAFE_NO_PAD.encode_to_string([0xfb_u8; API_KEY_SECRET_BYTES]);
        assert!(lookup.contains('-') && secret.contains('-'));
        let parse = |lookup: &str| parse_api_key(&format!("{API_KEY_PREFIX}_{lookup}.{secret}"));
        assert!(parse(&lookup).is_some());

        // The last character holds two bits of the key and four that must be
        // zero, so another character there names the same key and is refused.
        let mut trailing_bits = lookup.clone();
        assert_eq!(trailing_bits.pop(), Some('w'));
        trailing_bits.push('x');
        for refused in [
            format!("{lookup}=="),
            lookup.replace('-', "+"),
            lookup.replacen('-', "!", 1),
            format!("{lookup} "),
            trailing_bits,
            String::new(),
        ] {
            assert!(parse(&refused).is_none(), "{refused:?}");
        }
    }

    #[test]
    fn labels_cannot_inject_control_characters_into_audit_identity() {
        assert!(validate_api_key_label("agent\nkey".into()).is_err());
        assert_eq!(
            validate_api_key_label("  local agent  ".into()).unwrap(),
            "local agent"
        );
    }
}

#[cfg(all(test, unit_test_group = "3"))]
mod credential_salt_tests {
    use super::*;

    // Stored with the derivation in use before sessions got their own salt:
    // HMAC-SHA256 keyed by the credential salt the test fixture carries.
    const LOOKUP_ID: &str = "AQEBAQEBAQEBAQEBAQEBAQ";
    const SECRET: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI";
    const STORED_API_KEY_HASH: &str = "QP8-5Tg7MGTmUselmmpPLylUqrvINDsF6L69crc73_g";
    const STORED_OAUTH_TOKEN_HASH: &str =
        "07b7cf041ba6d12d98a65c0cc7e5ec6fe1f7798ce1aa738ab22aa7d782dbd47d";

    #[test]
    fn credentials_hashed_before_the_session_salt_split_still_verify() {
        let (app, _) = crate::lib_tests::bootstrap();
        assert_ne!(app.auth.jwt_signing_salt, app.auth.session_signing_salt);

        assert_eq!(app.api_key_hash(LOOKUP_ID, SECRET), STORED_API_KEY_HASH);
        assert!(verify_key_material(
            &app.auth.jwt_signing_salt,
            "api-key",
            LOOKUP_ID,
            SECRET,
            STORED_API_KEY_HASH,
        ));
        assert_eq!(
            app.oauth_token_hash("access", "token-value"),
            STORED_OAUTH_TOKEN_HASH
        );
    }
}
