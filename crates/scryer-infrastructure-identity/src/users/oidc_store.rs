//! The single sign-on provider's settings and claim links. Group mappings
//! are written through the access store, because changing them changes
//! memberships.

use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::AppResult;
use scryer_application::identity::oidc::{
    OidcClaimLink, OidcGroupMapping, OidcProviderRecord, OidcRepository,
};

use crate::EncryptionKey;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};
use crate::settings::crypto::{current_encryption_key, decrypt_value, encrypt_value};

/// Extra scopes are stored space separated, as they are sent.
fn join_scopes(scopes: &[String]) -> String {
    scopes.join(" ")
}

fn split_scopes(stored: &str) -> Vec<String> {
    stored.split_whitespace().map(str::to_string).collect()
}

#[derive(Clone)]
pub struct OidcStore {
    datastore: StoreDatastore,
    encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
}

impl OidcStore {
    pub fn new(
        datastore: StoreDatastore,
        encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    ) -> Self {
        Self {
            datastore,
            encryption_key,
        }
    }
}

fn claim_link(row: &SqlRow) -> AppResult<OidcClaimLink> {
    Ok(OidcClaimLink {
        id: row.text("id")?,
        provider_id: row.text("provider_id")?,
        user_id: row.text("user_id")?,
        token_hash: row.text("token_hash")?,
        created_at: row.timestamp("created_at")?,
        expires_at: row.timestamp("expires_at")?,
    })
}

#[async_trait]
impl OidcRepository for OidcStore {
    async fn get_provider(&self) -> AppResult<Option<OidcProviderRecord>> {
        let exec = self.datastore.read_exec();
        let Some(row) = SqlRuntime::fetch_optional(
            exec,
            "SELECT id, display_name, enabled, issuer, client_id, client_secret,
                    extra_scopes, groups_claim, required_group, add_new_users,
                    ca_certificate_pem, require_second_factor, callback_url,
                    created_at, updated_at
               FROM oidc_providers",
            &[],
        )
        .await?
        else {
            return Ok(None);
        };
        let id = row.text("id")?;
        let encryption_key = current_encryption_key(&self.encryption_key)?;
        let starting_group_ids = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT group_id FROM oidc_provider_starting_groups
              WHERE provider_id = {} ORDER BY group_id",
            &[SqlArg::Text(id.clone())],
        )
        .await?
        .iter()
        .map(|row| row.text("group_id"))
        .collect::<AppResult<Vec<_>>>()?;
        let mappings = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT provider_group, group_id FROM oidc_group_mappings
              WHERE provider_id = {} ORDER BY provider_group, group_id",
            &[SqlArg::Text(id.clone())],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(OidcGroupMapping {
                provider_group: row.text("provider_group")?,
                group_id: row.text("group_id")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
        Ok(Some(OidcProviderRecord {
            id,
            display_name: row.text("display_name")?,
            enabled: row.bool("enabled")?,
            issuer: row.text("issuer")?,
            client_id: row.text("client_id")?,
            client_secret: decrypt_value(
                encryption_key.as_ref(),
                row.text("client_secret")?,
                "single sign-on client secret",
                true,
            )?,
            extra_scopes: split_scopes(&row.text("extra_scopes")?),
            groups_claim: row.text("groups_claim")?,
            required_group: row.opt_text("required_group")?,
            add_new_users: row.bool("add_new_users")?,
            ca_certificate_pem: row.opt_text("ca_certificate_pem")?,
            require_second_factor: row.bool("require_second_factor")?,
            callback_url: row.text("callback_url")?,
            starting_group_ids,
            mappings,
            created_at: row.timestamp("created_at")?,
            updated_at: row.timestamp("updated_at")?,
        }))
    }

    async fn save_provider(&self, provider: &OidcProviderRecord) -> AppResult<()> {
        let encryption_key = current_encryption_key(&self.encryption_key)?;
        let secret = encrypt_value(
            encryption_key.as_ref(),
            &provider.client_secret,
            "single sign-on client secret",
            false,
        )?;
        let provider = provider.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "save_oidc_provider", move |tx| {
            let provider = provider.clone();
            let secret = secret.clone();
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO oidc_providers
                        (id, display_name, enabled, issuer, client_id, client_secret,
                         extra_scopes, groups_claim, required_group, add_new_users,
                         ca_certificate_pem, require_second_factor, callback_url,
                         created_at, updated_at)
                     VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
                     ON CONFLICT (id) DO UPDATE SET
                        display_name = excluded.display_name,
                        enabled = excluded.enabled,
                        issuer = excluded.issuer,
                        client_id = excluded.client_id,
                        client_secret = excluded.client_secret,
                        extra_scopes = excluded.extra_scopes,
                        groups_claim = excluded.groups_claim,
                        required_group = excluded.required_group,
                        add_new_users = excluded.add_new_users,
                        ca_certificate_pem = excluded.ca_certificate_pem,
                        require_second_factor = excluded.require_second_factor,
                        callback_url = excluded.callback_url,
                        updated_at = excluded.updated_at",
                    &[
                        SqlArg::Text(provider.id.clone()),
                        SqlArg::Text(provider.display_name.clone()),
                        SqlArg::Bool(provider.enabled),
                        SqlArg::Text(provider.issuer.clone()),
                        SqlArg::Text(provider.client_id.clone()),
                        SqlArg::Text(secret),
                        SqlArg::Text(join_scopes(&provider.extra_scopes)),
                        SqlArg::Text(provider.groups_claim.clone()),
                        SqlArg::OptText(provider.required_group.clone()),
                        SqlArg::Bool(provider.add_new_users),
                        SqlArg::OptText(provider.ca_certificate_pem.clone()),
                        SqlArg::Bool(provider.require_second_factor),
                        SqlArg::Text(provider.callback_url.clone()),
                        SqlArg::Timestamp(provider.created_at),
                        SqlArg::Timestamp(provider.updated_at),
                    ],
                )
                .await?;
                tx.execute(
                    "DELETE FROM oidc_provider_starting_groups WHERE provider_id = {}",
                    &[SqlArg::Text(provider.id.clone())],
                )
                .await?;
                let rows = provider
                    .starting_group_ids
                    .iter()
                    .map(|group_id| {
                        vec![
                            SqlArg::Text(provider.id.clone()),
                            SqlArg::Text(group_id.clone()),
                        ]
                    })
                    .collect();
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO oidc_provider_starting_groups (provider_id, group_id)",
                    2,
                    rows,
                    "ON CONFLICT DO NOTHING",
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn create_claim_link(&self, link: &OidcClaimLink, now: DateTime<Utc>) -> AppResult<()> {
        let link = link.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "create_oidc_claim_link", move |tx| {
            let link = link.clone();
            Box::pin(async move {
                tx.execute(
                    "DELETE FROM oidc_claim_links WHERE expires_at <= {}",
                    &[SqlArg::Timestamp(now)],
                )
                .await?;
                tx.execute(
                    "DELETE FROM oidc_claim_links WHERE user_id = {}",
                    &[SqlArg::Text(link.user_id.clone())],
                )
                .await?;
                tx.execute(
                    "INSERT INTO oidc_claim_links
                        (id, provider_id, user_id, token_hash, created_at, expires_at)
                     VALUES ({}, {}, {}, {}, {}, {})",
                    &[
                        SqlArg::Text(link.id.clone()),
                        SqlArg::Text(link.provider_id.clone()),
                        SqlArg::Text(link.user_id.clone()),
                        SqlArg::Text(link.token_hash.clone()),
                        SqlArg::Timestamp(link.created_at),
                        SqlArg::Timestamp(link.expires_at),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn count_linked_accounts(&self, provider_id: &str) -> AppResult<i64> {
        // Served by the index on (oidc_provider_id, oidc_issuer, subject).
        Ok(SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS total FROM user_external_accounts WHERE oidc_provider_id = {}",
            &[SqlArg::Text(provider_id.to_string())],
        )
        .await?
        .map(|row| row.i64("total"))
        .transpose()?
        .unwrap_or(0))
    }

    async fn get_claim_link(
        &self,
        token_hash: &str,
        now: DateTime<Utc>,
    ) -> AppResult<Option<OidcClaimLink>> {
        let link = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, provider_id, user_id, token_hash, created_at, expires_at
               FROM oidc_claim_links WHERE token_hash = {}",
            &[SqlArg::Text(token_hash.to_string())],
        )
        .await?
        .map(|row| claim_link(&row))
        .transpose()?;
        Ok(link.filter(|link| link.expires_at > now))
    }

    async fn take_claim_link(
        &self,
        token_hash: &str,
        now: DateTime<Utc>,
    ) -> AppResult<Option<OidcClaimLink>> {
        let token_hash = token_hash.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "take_oidc_claim_link", move |tx| {
            let token_hash = token_hash.clone();
            Box::pin(async move {
                let link = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT id, provider_id, user_id, token_hash, created_at, expires_at
                       FROM oidc_claim_links WHERE token_hash = {}",
                    &[SqlArg::Text(token_hash)],
                )
                .await?
                .map(|row| claim_link(&row))
                .transpose()?;
                let Some(link) = link else {
                    return Ok(None);
                };
                tx.execute(
                    "DELETE FROM oidc_claim_links WHERE id = {}",
                    &[SqlArg::Text(link.id.clone())],
                )
                .await?;
                Ok((link.expires_at > now).then_some(link))
            })
        })
        .await
    }
}
