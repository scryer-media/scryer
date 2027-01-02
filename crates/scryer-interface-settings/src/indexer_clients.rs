use crate::resolve::*;
use graphql_turbo::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};

use scryer_interface_media::types::Long;

/// Compatibility protocol an indexer client may use.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub(crate) enum IndexerClientProtocolValue {
    /// Newznab feeds for Usenet releases.
    Newznab,
    /// Torznab feeds for torrent releases.
    Torznab,
}

/// How Scryer finished preparing the most recent request from an indexer client.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub(crate) enum IndexerClientRequestOutcomeValue {
    /// A capabilities response was prepared.
    CapsReady,
    /// A search page was prepared with every granted source answering.
    SearchReady,
    /// A search page was prepared while some sources were pending or unavailable.
    SearchPartial,
    /// An authorized download was fetched and revalidated for delivery.
    ArtifactReady,
    /// The request was refused by the client's current authorization or input.
    Refused,
    /// The request could not be served for now.
    Unavailable,
    /// The request failed before a response was prepared.
    Failed,
}

#[derive(InputObject)]
/// Explicit access to one existing source, including a managed child.
pub(crate) struct IndexerClientGrantInput {
    /// Existing indexer configuration identity.
    pub(crate) indexer_id: ID,
    /// Null permits all source categories; an empty list permits none.
    pub(crate) categories: Option<Vec<String>>,
}

#[derive(InputObject)]
/// Operator configuration for a client sharing Scryer's existing indexers.
pub(crate) struct IndexerClientConfigurationInput {
    /// Operator-visible client name.
    pub(crate) name: String,
    /// Whether this client may authenticate.
    pub(crate) enabled: bool,
    /// Compatibility protocols this key is allowed to access.
    pub(crate) protocols: Vec<IndexerClientProtocolValue>,
    /// Explicit source and category grants; an empty list grants no sources.
    pub(crate) grants: Vec<IndexerClientGrantInput>,
}

#[derive(SimpleObject)]
/// Effective access to one existing indexer.
pub(crate) struct IndexerClientGrantPayload {
    /// Existing indexer configuration identity.
    pub(crate) indexer_id: ID,
    /// Null permits all categories; an empty list permits none.
    pub(crate) categories: Option<Vec<String>>,
}

/// Management record for an indexer client. This projection intentionally has
/// no lookup identifier or key verification material.
#[derive(SimpleObject)]
pub(crate) struct IndexerClientPayload {
    /// Stable client identity.
    pub(crate) id: ID,
    /// Operator-visible name.
    pub(crate) name: String,
    /// Whether this client may authenticate.
    pub(crate) enabled: bool,
    /// Allowed compatibility protocols.
    pub(crate) protocols: Vec<IndexerClientProtocolValue>,
    /// Explicit source and category grants.
    pub(crate) grants: Vec<IndexerClientGrantPayload>,
    /// Whether the client has a key that has not been revoked.
    pub(crate) key_active: bool,
    /// Current client revision required by update, rotate and revoke.
    pub(crate) revision: Long,
    /// When the most recent request from this client was recorded, or null if never.
    pub(crate) last_used_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Outcome of the most recently recorded request, or null if none was recorded.
    pub(crate) last_outcome: Option<IndexerClientRequestOutcomeValue>,
    /// When this client was created.
    pub(crate) created_at: chrono::DateTime<chrono::Utc>,
    /// When its configuration or key last changed.
    pub(crate) updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(SimpleObject)]
/// A newly issued client key and its public management record.
struct IssuedIndexerClientKeyPayload {
    /// Current client configuration without key verification material.
    client: IndexerClientPayload,
    /// Returned once. Scryer does not persist this secret.
    api_key: String,
}

#[derive(Default)]
pub struct IndexerClientQueries;

#[Object]
impl IndexerClientQueries {
    /// List indexer clients. Client administration is available only to fully
    /// privileged interactive sessions.
    async fn indexer_clients(&self, ctx: &Context<'_>) -> GqlResult<Vec<IndexerClientPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_indexer_clients(&actor, management_session(ctx))
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(Into::into)
            .collect())
    }
}

#[derive(Default)]
pub struct IndexerClientMutations;

#[Object]
impl IndexerClientMutations {
    /// Create an indexer client and reveal its key once; requires fresh MFA.
    async fn create_indexer_client(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Name, protocols and explicit source/category grants.")]
        input: IndexerClientConfigurationInput,
    ) -> GqlResult<IssuedIndexerClientKeyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let issued = app
            .create_indexer_client(
                &actor,
                management_session(ctx),
                mfa_verification_from_ctx(ctx).step_up_verified_until,
                input.into(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(IssuedIndexerClientKeyPayload {
            client: issued.client.into(),
            api_key: issued.raw_key,
        })
    }

    /// Replace a client's configuration if its revision is still current; requires fresh MFA.
    async fn update_indexer_client(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Client identity to update.")] id: ID,
        #[graphql(desc = "Revision observed when opening the client for editing.")]
        expected_revision: Long,
        #[graphql(desc = "Complete replacement configuration and grants.")]
        input: IndexerClientConfigurationInput,
    ) -> GqlResult<IndexerClientPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_indexer_client(
            &actor,
            management_session(ctx),
            mfa_verification_from_ctx(ctx).step_up_verified_until,
            id.as_str(),
            revision(expected_revision)?,
            input.into(),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// Invalidate the previous key and reveal a new key once; requires fresh MFA.
    async fn rotate_indexer_client_key(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Client whose key is rotated.")] id: ID,
        #[graphql(desc = "Current client revision.")] expected_revision: Long,
    ) -> GqlResult<IssuedIndexerClientKeyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let issued = app
            .rotate_indexer_client_key(
                &actor,
                management_session(ctx),
                mfa_verification_from_ctx(ctx).step_up_verified_until,
                id.as_str(),
                revision(expected_revision)?,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(IssuedIndexerClientKeyPayload {
            client: issued.client.into(),
            api_key: issued.raw_key,
        })
    }

    /// Revoke a client's key and derived retrieval access; requires fresh MFA.
    async fn revoke_indexer_client_key(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Client whose key is revoked.")] id: ID,
        #[graphql(desc = "Current client revision.")] expected_revision: Long,
    ) -> GqlResult<IndexerClientPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.revoke_indexer_client_key(
            &actor,
            management_session(ctx),
            mfa_verification_from_ctx(ctx).step_up_verified_until,
            id.as_str(),
            revision(expected_revision)?,
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_recorded_outcome_code_reads_back_as_its_outcome() {
        for recorded in scryer_application::indexer_clients::IndexerClientUseOutcome::ALL {
            let code = recorded.code();
            let outcome = stored_outcome(code).expect("recorded code maps to an outcome");
            let expected = match recorded {
                scryer_application::indexer_clients::IndexerClientUseOutcome::CapsReady => {
                    IndexerClientRequestOutcomeValue::CapsReady
                }
                scryer_application::indexer_clients::IndexerClientUseOutcome::SearchReady => {
                    IndexerClientRequestOutcomeValue::SearchReady
                }
                scryer_application::indexer_clients::IndexerClientUseOutcome::SearchPartial => {
                    IndexerClientRequestOutcomeValue::SearchPartial
                }
                scryer_application::indexer_clients::IndexerClientUseOutcome::ArtifactReady => {
                    IndexerClientRequestOutcomeValue::ArtifactReady
                }
                scryer_application::indexer_clients::IndexerClientUseOutcome::Refused => {
                    IndexerClientRequestOutcomeValue::Refused
                }
                scryer_application::indexer_clients::IndexerClientUseOutcome::Unavailable => {
                    IndexerClientRequestOutcomeValue::Unavailable
                }
                scryer_application::indexer_clients::IndexerClientUseOutcome::Failed => {
                    IndexerClientRequestOutcomeValue::Failed
                }
            };
            assert!(outcome == expected, "{code} read back as the wrong outcome");
        }
    }

    #[test]
    fn an_unrecognized_stored_outcome_code_reads_as_no_outcome() {
        assert!(stored_outcome("SYNTHETIC_UNKNOWN_OUTCOME").is_none());
    }
}
