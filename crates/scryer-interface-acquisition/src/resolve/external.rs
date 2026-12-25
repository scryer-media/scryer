use crate::external::*;
use scryer_application::{
    ExternalReleaseInput, ExternalReleaseOutcome, ExternalReleaseProtocol, ExternalReleaseStatus,
    IndexerResponseAttributes,
};

impl SubmitExternalReleaseInput {
    pub fn into_application(self) -> graphql_turbo::Result<ExternalReleaseInput> {
        Ok(ExternalReleaseInput {
            name: self.name,
            download_url: self.download_url,
            protocol: match self.protocol {
                ExternalReleaseProtocolValue::Usenet => ExternalReleaseProtocol::Usenet,
                ExternalReleaseProtocolValue::Torrent => ExternalReleaseProtocol::Torrent,
            },
            source: self.source,
            size_bytes: self.size_bytes.map(i64::from),
            published_at: self.published_at,
            external_ids: IndexerResponseAttributes {
                tvdb_id: self.tvdb_id,
                tmdb_id: self.tmdb_id,
                imdb_id: self.imdb_id,
                categories: vec![],
                ..Default::default()
            },
            flags: self.flags,
        })
    }
}

impl From<ExternalReleaseOutcome> for ExternalReleasePayload {
    fn from(value: ExternalReleaseOutcome) -> Self {
        Self {
            status: match value.status {
                ExternalReleaseStatus::Queued => ExternalReleaseStatusValue::Queued,
                ExternalReleaseStatus::Held => ExternalReleaseStatusValue::Held,
                ExternalReleaseStatus::Rejected => ExternalReleaseStatusValue::Rejected,
                ExternalReleaseStatus::Duplicate => ExternalReleaseStatusValue::Duplicate,
            },
            reasons: value.reasons,
            title_id: value.title_id.map(Into::into),
            download_id: value.download_id.map(Into::into),
            pending_id: value.pending_id.map(Into::into),
        }
    }
}
