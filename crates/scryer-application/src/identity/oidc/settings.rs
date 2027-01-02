//! The provider's settings: reading, saving with a discovery check, the
//! Test button, group mappings and removal.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::SystemTime;

use chrono::Utc;
use scryer_domain::{AppPermission, Id, User};
use scryer_media_auth::oidc::claims::{GroupsClaimName, MAX_GROUP_LEN};
use scryer_media_auth::oidc::{OidcProvider, ProviderSettings};
use scryer_media_auth::{Endpoint, Error as OAuthError, Secret};
use scryer_outbound_http::OAuthTransport;

use super::flows::{CachedProvider, OidcClient};
use super::{
    MAX_OIDC_DISPLAY_NAME_CHARS, MAX_OIDC_GROUP_ITEMS, OidcGroupMapping, OidcProviderRecord,
    protocol_refusal, refusal,
};
use crate::identity::{AccessChange, GuardRefusals};
use crate::{AppError, AppResult, AppUseCase};

/// The path of the callback, under the instance's base path.
pub const CALLBACK_PATH: &str = "/auth/oidc/callback";
/// The most extra scopes one provider asks for.
const MAX_EXTRA_SCOPES: usize = 32;
/// The longest client id or scope accepted.
const MAX_CLIENT_TEXT_LEN: usize = 512;
/// The largest CA bundle accepted, in bytes.
const MAX_CA_PEM_BYTES: usize = 256 * 1024;

/// The provider's settings as an administrator saves them.
#[derive(Clone, Default)]
pub struct OidcProviderInput {
    pub display_name: String,
    pub enabled: bool,
    pub issuer: String,
    pub client_id: String,
    /// `None` or blank keeps the stored secret.
    pub client_secret: Option<String>,
    pub extra_scopes: Vec<String>,
    /// `None` or blank means `groups`.
    pub groups_claim: Option<String>,
    pub required_group: Option<String>,
    pub add_new_users: bool,
    pub ca_certificate_pem: Option<String>,
    pub require_second_factor: bool,
    pub starting_group_ids: Vec<String>,
}

/// What the Test button found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OidcProviderTest {
    pub ok: bool,
    /// The document that failed to load or check, when one did.
    pub failed_step: Option<Endpoint>,
    pub reason: Option<scryer_media_auth::Reason>,
    pub message: Option<String>,
}

/// What the sign-in page needs to offer single sign-on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OidcSignInOption {
    pub display_name: String,
}

fn has_control(value: &str) -> bool {
    value.chars().any(char::is_control)
}

fn check_display_name(value: &str) -> AppResult<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > MAX_OIDC_DISPLAY_NAME_CHARS || has_control(value)
    {
        return Err(AppError::validation_refused(
            refusal::OidcRefusal::DisplayNameInvalid,
            format!(
                "the display name must be 1 to {MAX_OIDC_DISPLAY_NAME_CHARS} characters without control characters"
            ),
        ));
    }
    Ok(value.to_string())
}

fn check_client_id(value: &str) -> AppResult<String> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > MAX_CLIENT_TEXT_LEN
        || value.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(protocol_refusal(&OAuthError::ClientIdInvalid));
    }
    Ok(value.to_string())
}

/// RFC 6749 section 3.3: printable ASCII without space, `"` or `\`.
fn check_scopes(values: &[String]) -> AppResult<Vec<String>> {
    let mut scopes = Vec::new();
    for scope in values.iter().map(|scope| scope.trim()) {
        if scope.is_empty() {
            continue;
        }
        if scope.len() > MAX_CLIENT_TEXT_LEN
            || !scope
                .bytes()
                .all(|byte| (0x21..=0x7e).contains(&byte) && byte != b'"' && byte != b'\\')
        {
            return Err(protocol_refusal(&OAuthError::ScopeInvalid));
        }
        if !["openid", "profile", "email", "groups"].contains(&scope)
            && !scopes.iter().any(|kept| kept == scope)
        {
            scopes.push(scope.to_string());
        }
    }
    if scopes.len() > MAX_EXTRA_SCOPES {
        return Err(protocol_refusal(&OAuthError::ScopeInvalid));
    }
    Ok(scopes)
}

fn check_provider_group(value: &str, reason: refusal::OidcRefusal) -> AppResult<String> {
    if value.trim().is_empty() || value.len() > MAX_GROUP_LEN || has_control(value) {
        return Err(AppError::validation_refused(
            reason,
            format!("a provider group name must be 1 to {MAX_GROUP_LEN} bytes"),
        ));
    }
    Ok(value.to_string())
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

/// The transport to a provider whose certificates may come from a private CA.
fn provider_transport(ca_certificate_pem: Option<&str>) -> AppResult<OAuthTransport> {
    OAuthTransport::with_extra_ca(ca_certificate_pem, scryer_media_auth::http::DEFAULT_TIMEOUT)
        .map_err(|error| protocol_refusal(&error))
}

/// Builds the protocol client for these settings.
pub(crate) fn build_client(record: &OidcProviderRecord) -> AppResult<OidcClient> {
    let http = provider_transport(record.ca_certificate_pem.as_deref())?;
    scryer_media_auth::client::parse_redirect_uri(&record.callback_url)
        .map_err(|error| protocol_refusal(&error))?;
    let groups_claim =
        GroupsClaimName::new(&record.groups_claim).map_err(|error| protocol_refusal(&error))?;
    let provider = OidcProvider::new(ProviderSettings {
        issuer: record.issuer.clone(),
        client_id: record.client_id.clone(),
        client_secret: Secret::new(record.client_secret.clone()),
        extra_scopes: record.extra_scopes.clone(),
        groups_claim,
    })
    .map_err(|error| protocol_refusal(&error))?;
    Ok(OidcClient { provider, http })
}

/// Every group the provider's settings give people, with the provider group
/// it comes from; a starting group comes from none.
fn led_to_groups(provider: &OidcProviderRecord) -> BTreeSet<(Option<&str>, &str)> {
    provider
        .mappings
        .iter()
        .map(|mapping| {
            (
                Some(mapping.provider_group.as_str()),
                mapping.group_id.as_str(),
            )
        })
        .chain(
            provider
                .starting_group_ids
                .iter()
                .map(|group_id| (None, group_id.as_str())),
        )
        .collect()
}

/// Whether saving `record` over `existing` lets in people the provider kept
/// out before, or takes who they are from somewhere else: sign-in or adding
/// new users turned on, the required group cleared or changed, another client
/// or another groups claim.
fn widens_admission(existing: &OidcProviderRecord, record: &OidcProviderRecord) -> bool {
    (record.enabled && !existing.enabled)
        || (record.add_new_users && !existing.add_new_users)
        || (existing.required_group.is_some() && record.required_group != existing.required_group)
        || record.client_id != existing.client_id
        || record.groups_claim != existing.groups_claim
}

impl AppUseCase {
    /// The address this instance is reached at: the public URL's origin and
    /// the base path. Single sign-on needs it.
    pub(crate) fn oidc_app_base_url(&self) -> AppResult<String> {
        let origin = self
            .public_url_runtime()
            .snapshot()
            .origin()
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OidcRefusal::PublicUrlRequired,
                    "single sign-on needs the public URL; set it in Settings → General",
                )
            })?;
        let base_path = self.public_url_runtime().addressing().base_path.clone();
        Ok(format!("{origin}{}", base_path.trim_end_matches('/')))
    }

    /// The callback address the provider must allow, from the current
    /// public URL. `None` while no public URL is set.
    pub fn oidc_callback_url(&self) -> Option<String> {
        self.oidc_app_base_url()
            .ok()
            .map(|base| format!("{base}{CALLBACK_PATH}"))
    }

    /// The provider's settings, for an administrator.
    pub async fn oidc_provider(&self, actor: &User) -> AppResult<Option<OidcProviderRecord>> {
        self.require_app_permission(actor, AppPermission::ManageUsers)
            .await?;
        self.services.identity.oidc.get_provider().await
    }

    /// Whether the sign-in page offers single sign-on, and under which name.
    pub async fn oidc_sign_in_option(&self) -> AppResult<Option<OidcSignInOption>> {
        Ok(self
            .services
            .identity
            .oidc
            .get_provider()
            .await?
            .filter(|provider| provider.enabled)
            .map(|provider| OidcSignInOption {
                display_name: provider.display_name,
            }))
    }

    async fn require_oidc_editor(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageUsers)
            .await?;
        self.require_app_permission(actor, AppPermission::ManagePermissions)
            .await
    }

    /// Check and save the provider's settings. The provider's discovery
    /// document and keys must load with them, so a provider that cannot be
    /// reached is not saved.
    ///
    /// A new issuer is a different set of people: the links and the
    /// memberships the provider set are removed first, under the
    /// administrator guard, and a refusal there refuses the save. The actor
    /// must hold everything each person losing a link or a membership holds.
    pub async fn save_oidc_provider(
        &self,
        actor: &User,
        input: OidcProviderInput,
        form_login_enabled: bool,
    ) -> AppResult<OidcProviderRecord> {
        self.require_oidc_editor(actor).await?;
        let existing = self.services.identity.oidc.get_provider().await?;
        let record = self.checked_oidc_record(input).await?;
        let new_issuer = existing.as_ref().is_some_and(|existing| {
            existing.id == record.id
                && super::sign_in::link_issuer(existing) != super::sign_in::link_issuer(&record)
        });
        self.require_may_lead_to_groups(actor, existing.as_ref(), &record, new_issuer)
            .await?;
        let client = build_client(&record)?;
        client
            .provider
            .check(&client.http, SystemTime::now())
            .await
            .map_err(|error| protocol_refusal(&error))?;
        if new_issuer {
            self.apply_access_change(
                Some(actor),
                AccessChange::ChangeOidcIssuer {
                    provider_id: record.id.clone(),
                    issuer: record.issuer.clone(),
                },
                GuardRefusals::groups(),
                form_login_enabled,
            )
            .await?;
        }
        self.services.identity.oidc.save_provider(&record).await?;
        self.runtime.security.oidc.forget_provider();
        Ok(record)
    }

    /// Refuses settings that would start giving people a group carrying
    /// more than the actor holds. Groups the provider already led to stay
    /// as they are, unless the settings start admitting other people: with a
    /// new issuer or a wider admission every group counts.
    async fn require_may_lead_to_groups(
        &self,
        actor: &User,
        existing: Option<&OidcProviderRecord>,
        record: &OidcProviderRecord,
        new_issuer: bool,
    ) -> AppResult<()> {
        let kept: BTreeSet<(Option<&str>, &str)> = existing
            .filter(|existing| !new_issuer && !widens_admission(existing, record))
            .map(led_to_groups)
            .unwrap_or_default();
        let added: BTreeSet<String> = led_to_groups(record)
            .difference(&kept)
            .map(|(_, group_id)| (*group_id).to_string())
            .collect();
        self.require_may_grant_groups(actor, &added.into_iter().collect::<Vec<_>>())
            .await
    }

    /// The provider these settings describe, checked, with the stored
    /// secret when the input leaves it blank. Nothing is saved.
    async fn checked_oidc_record(&self, input: OidcProviderInput) -> AppResult<OidcProviderRecord> {
        let existing = self.services.identity.oidc.get_provider().await?;
        let display_name = check_display_name(&input.display_name)?;
        scryer_media_auth::oidc::metadata::parse_issuer(&input.issuer)
            .map_err(|error| protocol_refusal(&error))?;
        let issuer = input.issuer.trim().to_string();
        let client_id = check_client_id(&input.client_id)?;
        let client_secret = match blank_to_none(input.client_secret) {
            Some(secret) => secret,
            None => existing
                .as_ref()
                .map(|provider| provider.client_secret.clone())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        refusal::OidcRefusal::ClientSecretRequired,
                        "a client secret is required",
                    )
                })?,
        };
        if client_secret.len() > 4 * MAX_CLIENT_TEXT_LEN || has_control(&client_secret) {
            return Err(protocol_refusal(&OAuthError::ClientSecretInvalid));
        }
        let extra_scopes = check_scopes(&input.extra_scopes)?;
        let groups_claim = blank_to_none(input.groups_claim)
            .map(|name| name.trim().to_string())
            .unwrap_or_else(|| GroupsClaimName::DEFAULT.to_string());
        GroupsClaimName::new(&groups_claim).map_err(|error| protocol_refusal(&error))?;
        let required_group = blank_to_none(input.required_group)
            .map(|group| check_provider_group(&group, refusal::OidcRefusal::RequiredGroupInvalid))
            .transpose()?;
        let ca_certificate_pem = blank_to_none(input.ca_certificate_pem);
        if let Some(pem) = ca_certificate_pem.as_deref() {
            if pem.len() > MAX_CA_PEM_BYTES {
                return Err(protocol_refusal(&OAuthError::CaCertificateInvalid));
            }
            provider_transport(Some(pem))?;
        }
        let starting_group_ids: Vec<String> = input
            .starting_group_ids
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        self.require_groups_exist(&starting_group_ids).await?;
        let callback_url = self.oidc_callback_url().ok_or_else(|| {
            AppError::validation_refused(
                refusal::OidcRefusal::PublicUrlRequired,
                "single sign-on needs the public URL; set it in Settings → General",
            )
        })?;

        let now = Utc::now();
        let record = OidcProviderRecord {
            id: existing
                .as_ref()
                .map_or_else(|| Id::new().0, |provider| provider.id.clone()),
            display_name,
            enabled: input.enabled,
            issuer,
            client_id,
            client_secret,
            extra_scopes,
            groups_claim,
            required_group,
            add_new_users: input.add_new_users,
            ca_certificate_pem,
            require_second_factor: input.require_second_factor,
            callback_url,
            starting_group_ids,
            mappings: existing
                .as_ref()
                .map(|provider| provider.mappings.clone())
                .unwrap_or_default(),
            created_at: existing
                .as_ref()
                .map_or(now, |provider| provider.created_at),
            updated_at: now,
        };
        Ok(record)
    }

    /// Load the discovery document and keys of the provider these settings
    /// describe, without saving them, and say which step failed. A blank
    /// client secret uses the stored one.
    pub async fn test_oidc_provider(
        &self,
        actor: &User,
        input: OidcProviderInput,
    ) -> AppResult<OidcProviderTest> {
        self.require_oidc_editor(actor).await?;
        let provider = self.checked_oidc_record(input).await?;
        let client = build_client(&provider)?;
        let checked = client.provider.check(&client.http, SystemTime::now()).await;
        Ok(match checked {
            Ok(_) => OidcProviderTest {
                ok: true,
                failed_step: None,
                reason: None,
                message: None,
            },
            Err(error) => OidcProviderTest {
                ok: false,
                failed_step: error.endpoint(),
                reason: Some(error.reason()),
                message: Some(error.to_string()),
            },
        })
    }

    async fn require_groups_exist(&self, group_ids: &[String]) -> AppResult<()> {
        if group_ids.len() > MAX_OIDC_GROUP_ITEMS {
            return Err(AppError::validation_refused(
                crate::identity::refusal::GroupRefusal::TooManyItems,
                format!("at most {MAX_OIDC_GROUP_ITEMS} groups can be named"),
            ));
        }
        let found: BTreeSet<String> = self
            .services
            .identity
            .access
            .groups_by_ids(group_ids)
            .await?
            .into_iter()
            .map(|group| group.id)
            .collect();
        if let Some(missing) = group_ids.iter().find(|id| !found.contains(*id)) {
            return Err(AppError::not_found_reason(
                crate::identity::refusal::GroupRefusal::NotFound,
                format!("group {missing}"),
            ));
        }
        Ok(())
    }

    /// Add one mapping to the provider's mappings. Adding one that exists
    /// changes nothing.
    pub async fn add_oidc_group_mapping(
        &self,
        actor: &User,
        mapping: OidcGroupMapping,
        form_login_enabled: bool,
    ) -> AppResult<OidcProviderRecord> {
        let mut mappings = self.oidc_mappings_for_edit(actor).await?;
        mappings.push(mapping);
        self.set_oidc_group_mappings(actor, mappings, form_login_enabled)
            .await
    }

    /// Remove one mapping. Memberships only it supplied are removed now.
    /// Removing one that does not exist changes nothing.
    pub async fn remove_oidc_group_mapping(
        &self,
        actor: &User,
        mapping: &OidcGroupMapping,
        form_login_enabled: bool,
    ) -> AppResult<OidcProviderRecord> {
        let mut mappings = self.oidc_mappings_for_edit(actor).await?;
        mappings.retain(|kept| kept != mapping);
        self.set_oidc_group_mappings(actor, mappings, form_login_enabled)
            .await
    }

    async fn oidc_mappings_for_edit(&self, actor: &User) -> AppResult<Vec<OidcGroupMapping>> {
        self.require_oidc_editor(actor).await?;
        let provider = self
            .services
            .identity
            .oidc
            .get_provider()
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OidcRefusal::ProviderNotConfigured,
                    "no single sign-on provider is set up",
                )
            })?;
        Ok(provider.mappings)
    }

    /// Replace the provider's group mappings. Memberships the provider set
    /// in a group no mapping leads to any more are removed now; the rest
    /// change at each person's next sign-in. The actor must hold everything
    /// each person losing a membership now holds.
    pub async fn set_oidc_group_mappings(
        &self,
        actor: &User,
        mappings: Vec<OidcGroupMapping>,
        form_login_enabled: bool,
    ) -> AppResult<OidcProviderRecord> {
        self.require_oidc_editor(actor).await?;
        let provider = self
            .services
            .identity
            .oidc
            .get_provider()
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OidcRefusal::ProviderNotConfigured,
                    "no single sign-on provider is set up",
                )
            })?;
        if mappings.len() > MAX_OIDC_GROUP_ITEMS {
            return Err(AppError::validation_refused(
                crate::identity::refusal::GroupRefusal::TooManyItems,
                format!("at most {MAX_OIDC_GROUP_ITEMS} mappings can be saved"),
            ));
        }
        let mut checked = BTreeSet::new();
        for mapping in mappings {
            checked.insert(OidcGroupMapping {
                provider_group: check_provider_group(
                    &mapping.provider_group,
                    refusal::OidcRefusal::GroupMappingInvalid,
                )?,
                group_id: mapping.group_id,
            });
        }
        let mappings: Vec<OidcGroupMapping> = checked.into_iter().collect();
        let group_ids: Vec<String> = mappings
            .iter()
            .map(|mapping| mapping.group_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        self.require_groups_exist(&group_ids).await?;
        let provider_with_mappings = OidcProviderRecord {
            mappings: mappings.clone(),
            ..provider.clone()
        };
        self.require_may_lead_to_groups(actor, Some(&provider), &provider_with_mappings, false)
            .await?;
        self.apply_access_change(
            Some(actor),
            AccessChange::SetOidcGroupMappings {
                provider_id: provider.id.clone(),
                mappings,
            },
            GuardRefusals::groups(),
            form_login_enabled,
        )
        .await?;
        Ok(provider_with_mappings)
    }

    /// How many accounts are linked to an identity at the provider: the
    /// people who lose single sign-on when it is removed or its issuer
    /// changes.
    pub async fn oidc_linked_account_count(&self, actor: &User) -> AppResult<i64> {
        self.require_app_permission(actor, AppPermission::ManageUsers)
            .await?;
        match self.services.identity.oidc.get_provider().await? {
            Some(provider) => {
                self.services
                    .identity
                    .oidc
                    .count_linked_accounts(&provider.id)
                    .await
            }
            None => Ok(0),
        }
    }

    /// Remove the provider with its links, mappings and the memberships it
    /// set. Manual memberships stay. The actor must hold everything each
    /// person losing a link or a membership holds.
    pub async fn delete_oidc_provider(
        &self,
        actor: &User,
        form_login_enabled: bool,
    ) -> AppResult<()> {
        self.require_oidc_editor(actor).await?;
        let Some(provider) = self.services.identity.oidc.get_provider().await? else {
            return Ok(());
        };
        self.apply_access_change(
            Some(actor),
            AccessChange::DeleteOidcProvider {
                provider_id: provider.id,
            },
            GuardRefusals::groups(),
            form_login_enabled,
        )
        .await?;
        self.runtime.security.oidc.forget_provider();
        Ok(())
    }

    /// The enabled provider and its protocol client, built once per
    /// settings version.
    pub(crate) async fn oidc_client(&self) -> AppResult<(OidcProviderRecord, Arc<OidcClient>)> {
        let provider = self
            .services
            .identity
            .oidc
            .get_provider()
            .await?
            .filter(|provider| provider.enabled)
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OidcRefusal::ProviderNotConfigured,
                    "single sign-on is not set up",
                )
            })?;
        let version = provider.version();
        if let Some(cached) = self.runtime.security.oidc.cached_provider(&version) {
            return Ok((provider, Arc::clone(&cached.client)));
        }
        let client = Arc::new(build_client(&provider)?);
        self.runtime
            .security
            .oidc
            .cache_provider(Arc::new(CachedProvider {
                version,
                client: Arc::clone(&client),
            }));
        Ok((provider, client))
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn extra_scopes_drop_blanks_duplicates_and_the_ones_always_asked_for() {
        let scopes = check_scopes(&[
            " offline_access ".into(),
            "".into(),
            "openid".into(),
            "offline_access".into(),
            "groups".into(),
        ])
        .unwrap();
        assert_eq!(scopes, vec!["offline_access".to_string()]);
        assert!(check_scopes(&["has space".into()]).is_err());
        assert!(check_scopes(&["quote\"".into()]).is_err());
    }

    #[test]
    fn a_provider_group_name_keeps_its_exact_text() {
        assert_eq!(
            check_provider_group(" Admins", refusal::OidcRefusal::GroupMappingInvalid).unwrap(),
            " Admins"
        );
        assert!(check_provider_group("   ", refusal::OidcRefusal::GroupMappingInvalid).is_err());
        assert!(
            check_provider_group(
                &"x".repeat(MAX_GROUP_LEN + 1),
                refusal::OidcRefusal::GroupMappingInvalid
            )
            .is_err()
        );
    }
}
