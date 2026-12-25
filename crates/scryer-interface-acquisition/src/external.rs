use async_graphql::{Enum, InputObject, SimpleObject};
use scryer_interface_media::types::Long;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
/// Download protocol advertised by an external release source.
pub enum ExternalReleaseProtocolValue {
    /// An NZB release downloaded through a Usenet client.
    Usenet,
    /// A torrent file or magnet downloaded through a BitTorrent client.
    Torrent,
}

#[derive(InputObject)]
/// Externally discovered release evaluated against the existing authorized catalog.
pub struct SubmitExternalReleaseInput {
    /// Original release name used for title, episode, and quality matching.
    pub name: String,
    /// HTTP or HTTPS download URL, or a valid torrent magnet URI.
    pub download_url: String,
    /// Protocol used to route the release to a download client.
    pub protocol: ExternalReleaseProtocolValue,
    /// Source name retained for attribution without creating an indexer configuration.
    pub source: String,
    /// Advertised nonnegative release size in bytes, when available.
    pub size_bytes: Option<Long>,
    /// Original publication time used by normal acquisition delay rules.
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Optional TVDB title identity supplied by the source.
    pub tvdb_id: Option<String>,
    /// Optional TMDB title identity supplied by the source.
    pub tmdb_id: Option<String>,
    /// Optional IMDb title identity, including its tt prefix.
    pub imdb_id: Option<String>,
    /// Release flags: freeleech, halfleech, double_upload, internal, scene, freeleech_75, freeleech_25, nuked, subtitles, golden, or approved.
    #[graphql(default)]
    pub flags: Vec<String>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
/// Result of evaluating an externally announced release.
pub enum ExternalReleaseStatusValue {
    /// A new download was submitted through normal acquisition.
    Queued,
    /// The release was persisted for later automatic acquisition evaluation.
    Held,
    /// Matching or acquisition policy refused the release.
    Rejected,
    /// The release already has an existing download; no new download was submitted.
    Duplicate,
}

#[derive(SimpleObject)]
/// Acquisition decision and durable identities associated with an external release.
pub struct ExternalReleasePayload {
    /// Whether the release queued, was held, was rejected, or already existed.
    pub status: ExternalReleaseStatusValue,
    /// Decision explanations, including delay or rejection reasons.
    pub reasons: Vec<String>,
    /// Matched authorized catalog title, when one was resolved.
    pub title_id: Option<async_graphql::ID>,
    /// New or existing canonical download identity, when applicable.
    pub download_id: Option<async_graphql::ID>,
    /// Durable pending-release identity when acquisition is delayed.
    pub pending_id: Option<async_graphql::ID>,
}
