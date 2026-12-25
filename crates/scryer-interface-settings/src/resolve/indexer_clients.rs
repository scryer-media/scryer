use crate::indexer_clients::*;
use async_graphql::{Context, Result as GqlResult};
use scryer_application::indexer_clients::{
    IndexerClientConfiguration, IndexerClientGrant, IndexerClientProtocol, IndexerClientRecord,
    IndexerClientUseOutcome,
};
use scryer_interface_core::{
    AuthlessDefaultSession, InteractiveSession, auth_runtime_from_ctx, to_gql_error,
};
use scryer_interface_media::types::Long;

impl From<IndexerClientProtocolValue> for IndexerClientProtocol {
    fn from(value: IndexerClientProtocolValue) -> Self {
        match value {
            IndexerClientProtocolValue::Newznab => Self::Newznab,
            IndexerClientProtocolValue::Torznab => Self::Torznab,
        }
    }
}

impl From<IndexerClientProtocol> for IndexerClientProtocolValue {
    fn from(value: IndexerClientProtocol) -> Self {
        match value {
            IndexerClientProtocol::Newznab => Self::Newznab,
            IndexerClientProtocol::Torznab => Self::Torznab,
        }
    }
}

impl From<IndexerClientUseOutcome> for IndexerClientRequestOutcomeValue {
    fn from(value: IndexerClientUseOutcome) -> Self {
        match value {
            IndexerClientUseOutcome::CapsReady => Self::CapsReady,
            IndexerClientUseOutcome::SearchReady => Self::SearchReady,
            IndexerClientUseOutcome::SearchPartial => Self::SearchPartial,
            IndexerClientUseOutcome::ArtifactReady => Self::ArtifactReady,
            IndexerClientUseOutcome::Refused => Self::Refused,
            IndexerClientUseOutcome::Unavailable => Self::Unavailable,
            IndexerClientUseOutcome::Failed => Self::Failed,
        }
    }
}

/// Reads a persisted outcome code back into its outcome. A code this build
/// does not write maps to null rather than failing the whole client list.

pub(crate) fn stored_outcome(code: &str) -> Option<IndexerClientRequestOutcomeValue> {
    [
        IndexerClientUseOutcome::CapsReady,
        IndexerClientUseOutcome::SearchReady,
        IndexerClientUseOutcome::SearchPartial,
        IndexerClientUseOutcome::ArtifactReady,
        IndexerClientUseOutcome::Refused,
        IndexerClientUseOutcome::Unavailable,
        IndexerClientUseOutcome::Failed,
    ]
    .into_iter()
    .find(|outcome| outcome.code() == code)
    .map(Into::into)
}

impl From<IndexerClientConfigurationInput> for IndexerClientConfiguration {
    fn from(value: IndexerClientConfigurationInput) -> Self {
        Self {
            name: value.name,
            enabled: value.enabled,
            protocols: value.protocols.into_iter().map(Into::into).collect(),
            grants: value
                .grants
                .into_iter()
                .map(|grant| IndexerClientGrant {
                    indexer_id: grant.indexer_id.to_string(),
                    categories: grant.categories,
                })
                .collect(),
        }
    }
}

impl From<IndexerClientRecord> for IndexerClientPayload {
    fn from(value: IndexerClientRecord) -> Self {
        Self {
            id: value.id.into(),
            name: value.configuration.name,
            enabled: value.configuration.enabled,
            protocols: value
                .configuration
                .protocols
                .into_iter()
                .map(Into::into)
                .collect(),
            grants: value
                .configuration
                .grants
                .into_iter()
                .map(|grant| IndexerClientGrantPayload {
                    indexer_id: grant.indexer_id.into(),
                    categories: grant.categories,
                })
                .collect(),
            key_active: value.secret_hash.is_some(),
            revision: Long::from_u64_saturating(value.revision),
            last_used_at: value.last_used_at,
            last_outcome: value.last_outcome_code.as_deref().and_then(stored_outcome),
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

/// A signed-in session, or the default actor while form login is off for the
/// whole instance. While login is on, the default actor is the local-IP login
/// bypass and is refused. Login is read live so a change applies to the next
/// request.

pub(crate) fn management_session(ctx: &Context<'_>) -> bool {
    if ctx.data_opt::<AuthlessDefaultSession>().is_some() {
        return !auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
    }
    ctx.data_opt::<InteractiveSession>().is_some()
}

pub(crate) fn revision(value: Long) -> GqlResult<u64> {
    u64::try_from(value.0)
        .ok()
        .filter(|revision| *revision > 0)
        .ok_or_else(|| {
            to_gql_error(scryer_application::AppError::validation_refused(
                scryer_application::error_reasons::indexer_clients::CONFIGURATION_CHANGED,
                "Indexer client revision is invalid; reload it",
            ))
        })
}
