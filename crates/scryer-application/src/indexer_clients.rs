//! Indexer clients have their own key family and never authenticate as users.

use crate::api_keys::{
    generate_api_key_material, hash_key_material, parse_key_material, verify_key_material,
};
use crate::{AppError, AppResult, AppUseCase};
use scryer_domain::User;

crate::reason_codes! {
    /// Every reason a request from an indexer client, or about one, can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum IndexerClientReason {
        /// Client management requires an authenticated interactive session.
        InteractiveSessionRequired => "INDEXER_CLIENTS_INTERACTIVE_SESSION_REQUIRED",
        /// The acting user does not hold every application permission.
        AllPermissionsRequired => "INDEXER_CLIENTS_ALL_PERMISSIONS_REQUIRED",
        /// A client whose key was revoked cannot be enabled until a key is rotated in.
        EnableRequiresKey => "INDEXER_CLIENTS_ENABLE_REQUIRES_KEY",
        /// The submitted client key is malformed or does not verify.
        KeyInvalid => "INDEXER_CLIENTS_KEY_INVALID",
        /// The client repository is unavailable in this runtime.
        Unavailable => "INDEXER_CLIENTS_UNAVAILABLE",
        /// A management target no longer exists.
        NotFound => "INDEXER_CLIENTS_NOT_FOUND",
        /// A concurrent management mutation changed the expected revision.
        ConfigurationChanged => "INDEXER_CLIENTS_CONFIGURATION_CHANGED",
        /// A label is empty, too long, or contains a control character.
        NameInvalid => "INDEXER_CLIENTS_NAME_INVALID",
        /// A grant is duplicated, missing, targets a manager, or has an invalid category.
        GrantInvalid => "INDEXER_CLIENTS_GRANT_INVALID",
        /// The persistent revision counter cannot advance further.
        RevisionExhausted => "INDEXER_CLIENTS_REVISION_EXHAUSTED",
        /// This client is not granted the requested compatibility protocol.
        ProtocolForbidden => "INDEXER_CLIENTS_PROTOCOL_FORBIDDEN",
        /// No granted source can honor the complete operation and parameter set.
        SearchUnsupported => "INDEXER_CLIENTS_SEARCH_UNSUPPORTED",
        /// A compatibility request contains a non-numeric category identifier.
        CategoryInvalid => "INDEXER_CLIENTS_CATEGORY_INVALID",
        /// Source configuration changed while a page was being produced.
        SourceChanged => "INDEXER_CLIENTS_SOURCE_CHANGED",
        /// Compatibility parameters cannot be parsed without changing their meaning.
        RequestInvalid => "INDEXER_CLIENTS_REQUEST_INVALID",
        /// More than one credential transport supplied different key values.
        CredentialsAmbiguous => "INDEXER_CLIENTS_CREDENTIALS_AMBIGUOUS",
        /// The retrieval reference is malformed, unauthenticated or no longer authorized.
        ReferenceInvalid => "INDEXER_CLIENTS_REFERENCE_INVALID",
    }
}

pub const INDEXER_CLIENT_KEY_PREFIX: &str = "sck";
const KEY_DOMAIN: &str = "indexer-client-key";

mod model;
pub use model::*;
mod management;
pub(crate) use management::invalid_key as invalid_indexer_client_key;
pub use management::{AuthenticatedIndexerClient, CreatedIndexerClient};
mod search;
pub use scryer_plugin_sdk::PluginNabOperation as IndexerClientSearchOperation;
pub use search::IndexerClientSearchRequest;
mod artifact;
mod caps;
pub use artifact::IndexerClientArtifactReference;
pub mod usage;
pub use usage::IndexerClientUseOutcome;

#[cfg(all(test, unit_test_group = "5"))]
mod authentication_tests;

pub struct IssuedIndexerClientKey {
    pub lookup_id: String,
    pub secret_hash: String,
    /// Returned once to the operator, never stored in the client record.
    pub raw_key: String,
}

impl std::fmt::Debug for IssuedIndexerClientKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("IssuedIndexerClientKey")
            .finish_non_exhaustive()
    }
}

pub fn issue_indexer_client_key(signing_salt: &str) -> AppResult<IssuedIndexerClientKey> {
    let (lookup_id, secret) = generate_api_key_material()?;
    Ok(IssuedIndexerClientKey {
        secret_hash: hash_key_material(signing_salt, KEY_DOMAIN, &lookup_id, &secret),
        raw_key: format!("{INDEXER_CLIENT_KEY_PREFIX}_{lookup_id}.{secret}"),
        lookup_id,
    })
}

/// Only the lookup portion is exposed before verification; no user resolution
/// or personal-key fallback participates in this authentication family.
pub fn indexer_client_key_lookup(raw_key: &str) -> Option<String> {
    parse_key_material(raw_key, INDEXER_CLIENT_KEY_PREFIX).map(|(lookup, _)| lookup)
}

pub fn verify_indexer_client_key(signing_salt: &str, raw_key: &str, stored_hash: &str) -> bool {
    let Some((lookup, secret)) = parse_key_material(raw_key, INDEXER_CLIENT_KEY_PREFIX) else {
        return false;
    };
    verify_key_material(signing_salt, KEY_DOMAIN, &lookup, &secret, stored_hash)
}

impl AppUseCase {
    /// Key changes are a step-up action and use the same step-up as personal
    /// API keys: a user with MFA set up must verify, a user without it is not
    /// asked to enroll.
    pub async fn require_indexer_client_key_management(
        &self,
        actor: &User,
        management_session: bool,
        step_up_verified_until: Option<i64>,
    ) -> AppResult<()> {
        self.require_indexer_client_management_session(actor, management_session)
            .await?;
        self.require_api_key_mfa_step_up(actor, step_up_verified_until)
            .await
    }

    /// The interface derives `management_session` from trusted request
    /// context, never from a mutation input.
    pub async fn require_indexer_client_management_session(
        &self,
        actor: &User,
        management_session: bool,
    ) -> AppResult<()> {
        if !management_session {
            return Err(AppError::unauthorized_reason(
                IndexerClientReason::InteractiveSessionRequired,
                "Sign in to manage indexer clients; the local network login bypass and API keys cannot manage them",
            ));
        }
        if !crate::authorization::holds_every_app_permission(
            &self.authorization_for_actor(actor).await?,
        ) {
            return Err(AppError::unauthorized_reason(
                IndexerClientReason::AllPermissionsRequired,
                "Every application permission is required for indexer client management",
            ));
        }
        Ok(())
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use scryer_domain::AppPermissionMask;

    #[tokio::test]
    async fn client_management_rejects_bypass_and_any_missing_permission() {
        let (app, mut actor) = crate::lib_tests::bootstrap();
        actor.authorization.loaded = true;
        actor.authorization.app = AppPermissionMask::ALL;
        let bypass = app
            .require_indexer_client_key_management(&actor, false, Some(i64::MAX))
            .await
            .unwrap_err();
        assert_eq!(
            IndexerClientReason::of(&bypass),
            Some(IndexerClientReason::InteractiveSessionRequired)
        );
        for permission in scryer_domain::AppPermission::ALL {
            actor.authorization.app = AppPermissionMask::from_bits_retain(
                AppPermissionMask::ALL.bits()
                    & !AppPermissionMask::from_permission(*permission).bits(),
            );
            let denied = app
                .require_indexer_client_key_management(&actor, true, Some(i64::MAX))
                .await
                .unwrap_err();
            assert_eq!(
                IndexerClientReason::of(&denied),
                Some(IndexerClientReason::AllPermissionsRequired)
            );
        }
        actor.authorization.app = AppPermissionMask::ALL;
        assert!(
            app.require_indexer_client_key_management(&actor, true, None)
                .await
                .is_ok()
        );
    }

    #[test]
    fn client_keys_are_separate_from_personal_keys_and_domains() {
        let issued = issue_indexer_client_key("fixture-signing-salt").unwrap();
        assert!(crate::parse_api_key(&issued.raw_key).is_none());
        assert_eq!(
            indexer_client_key_lookup(&issued.raw_key).as_deref(),
            Some(issued.lookup_id.as_str())
        );
        assert!(verify_indexer_client_key(
            "fixture-signing-salt",
            &issued.raw_key,
            &issued.secret_hash
        ));
        assert!(!verify_indexer_client_key(
            "other-salt",
            &issued.raw_key,
            &issued.secret_hash
        ));
        let (_, secret) = parse_key_material(&issued.raw_key, INDEXER_CLIENT_KEY_PREFIX).unwrap();
        let personal_hash = hash_key_material(
            "fixture-signing-salt",
            "api-key",
            &issued.lookup_id,
            &secret,
        );
        assert!(!verify_indexer_client_key(
            "fixture-signing-salt",
            &issued.raw_key,
            &personal_hash
        ));
        let personal_key = format!("ska_{}.{}", issued.lookup_id, secret);
        assert!(crate::parse_api_key(&personal_key).is_some());
        assert!(indexer_client_key_lookup(&personal_key).is_none());
        assert!(!verify_indexer_client_key(
            "fixture-signing-salt",
            &personal_key,
            &issued.secret_hash
        ));
        let debug = format!("{issued:?}");
        assert!(!debug.contains(&secret) && !debug.contains(&issued.raw_key));
    }

    #[test]
    fn malformed_or_tampered_client_keys_do_not_verify() {
        let first = issue_indexer_client_key("fixture-signing-salt").unwrap();
        let second = issue_indexer_client_key("fixture-signing-salt").unwrap();
        assert!(!verify_indexer_client_key(
            "fixture-signing-salt",
            &second.raw_key,
            &first.secret_hash
        ));
        for key in ["", "sck_", "sck_x.y", "Bearer sck_x.y", "sck_x.y.z"] {
            assert!(indexer_client_key_lookup(key).is_none());
            assert!(!verify_indexer_client_key(
                "fixture-signing-salt",
                key,
                &first.secret_hash
            ));
        }
        assert!(!verify_indexer_client_key(
            "fixture-signing-salt",
            &first.raw_key,
            "invalid-hash"
        ));
    }
}
