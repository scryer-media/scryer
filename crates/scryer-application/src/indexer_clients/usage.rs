use super::{AppError, AppUseCase, AuthenticatedIndexerClient};

crate::reason_codes! {
    /// How an authenticated indexer client request ended.
    pub enum IndexerClientUseOutcome {
        /// A caps response was prepared for an authenticated client.
        CapsReady => "INDEXER_CLIENTS_CAPS_READY",
        /// A search page was prepared without an unavailable or pending source.
        SearchReady => "INDEXER_CLIENTS_SEARCH_READY",
        /// A search page was prepared with pending or unavailable sources.
        SearchPartial => "INDEXER_CLIENTS_SEARCH_PARTIAL",
        /// An authorized artifact was fetched and revalidated for delivery.
        ArtifactReady => "INDEXER_CLIENTS_ARTIFACT_READY",
        /// An authenticated request was refused by its current authorization or input.
        Refused => "INDEXER_CLIENTS_REQUEST_REFUSED",
        /// An authenticated request could not currently be served.
        Unavailable => "INDEXER_CLIENTS_REQUEST_UNAVAILABLE",
        /// An authenticated request failed before preparing a response.
        Failed => "INDEXER_CLIENTS_REQUEST_FAILED",
    }
}

impl IndexerClientUseOutcome {
    pub fn from_error(error: &AppError) -> Self {
        match error {
            AppError::Unauthorized(_)
            | AppError::UnauthorizedReason { .. }
            | AppError::Validation(_)
            | AppError::ValidationRefused { .. } => Self::Refused,
            AppError::TemporaryUnavailable { .. } | AppError::NewznabQuotaExceeded { .. } => {
                Self::Unavailable
            }
            _ => Self::Failed,
        }
    }
}

impl AppUseCase {
    /// Status describes application response preparation, not transport delivery.
    /// Await the existing writer directly: reporting never spawns an unbounded
    /// task queue and cannot turn an otherwise valid response into a failure.
    pub async fn record_indexer_client_use(
        &self,
        authenticated: &AuthenticatedIndexerClient,
        outcome: IndexerClientUseOutcome,
    ) {
        let result = async {
            self.indexer_client_repository()?
                .record_use(
                    &authenticated.client.id,
                    authenticated.client.revision,
                    self.runtime.environment.now(),
                    outcome.code(),
                )
                .await
        }
        .await;
        if let Err(error) = result {
            tracing::warn!(client_id = %authenticated.client.id, %error, "could not record indexer client use");
        }
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn usage_codes_are_distinct_and_area_prefixed() {
        let codes = IndexerClientUseOutcome::CODES;
        assert_eq!(
            codes.iter().copied().collect::<HashSet<_>>().len(),
            codes.len()
        );
        assert!(codes.iter().all(|code| {
            code.starts_with("INDEXER_CLIENTS_")
                && code
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
        }));
    }

    #[test]
    fn outcome_classification_uses_typed_errors_only() {
        assert_eq!(
            IndexerClientUseOutcome::from_error(&AppError::Repository(
                IndexerClientUseOutcome::Refused.code().into()
            )),
            IndexerClientUseOutcome::Failed,
        );
        assert_eq!(
            IndexerClientUseOutcome::from_error(&AppError::temporary_unavailable(
                "any wording",
                None
            )),
            IndexerClientUseOutcome::Unavailable,
        );
        assert_eq!(
            IndexerClientUseOutcome::from_error(&AppError::unauthorized_reason(
                crate::IndexerClientReason::ProtocolForbidden,
                "any wording"
            )),
            IndexerClientUseOutcome::Refused,
        );
    }
}
