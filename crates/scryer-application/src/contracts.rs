use super::*;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SubmissionScope {
    Episode { episode_id: String },
    EpisodeSet { episode_ids: Vec<String> },
    SeriesMovie { series_movie_link_id: String },
    Collection { collection_id: String },
    Title,
    Orphan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DownloadSubmissionPurpose {
    #[default]
    Standard,
    AdditionalFile,
    /// A release an operator chose directly (interactive Queue or a redeemed
    /// download token). It still runs import guards, but a guard failure is
    /// held for manual import instead of burning the release.
    OperatorQueued,
    /// A release an operator grabbed without a title, matched to one only
    /// at import. It is an operator grab like `OperatorQueued`, but nobody
    /// chose it for the title it lands on, whatever title the row records
    /// later.
    OperatorUnlinked,
    /// A manually-queued release chosen by the operator to replace the existing
    /// primary file. On import it bypasses the required-audio gate (like a manual
    /// file-pick) and forces the upgrade/replace path regardless of score, so a
    /// known-correct lower-scored release can replace a mis-scored one.
    ManualReplacement,
}

impl DownloadSubmissionPurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::AdditionalFile => "additional_file",
            Self::OperatorQueued => "operator_queued",
            Self::OperatorUnlinked => "operator_unlinked",
            Self::ManualReplacement => "manual_replacement",
        }
    }

    pub fn from_label(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "additional_file" => Self::AdditionalFile,
            "operator_queued" => Self::OperatorQueued,
            "operator_unlinked" => Self::OperatorUnlinked,
            "manual_replacement" => Self::ManualReplacement,
            _ => Self::Standard,
        }
    }

    pub fn is_additional_file(self) -> bool {
        self == Self::AdditionalFile
    }

    /// A manual operator-chosen replacement for the primary file.
    pub fn is_manual_replacement(self) -> bool {
        self == Self::ManualReplacement
    }

    /// A release selected by an operator rather than a convergence lane,
    /// with or without a title.
    pub fn is_operator_queued(self) -> bool {
        matches!(self, Self::OperatorQueued | Self::OperatorUnlinked)
    }

    /// An operator grab made without a title.
    pub fn is_operator_unlinked(self) -> bool {
        self == Self::OperatorUnlinked
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MediaFileRole {
    #[default]
    Primary,
    Additional,
}

impl MediaFileRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Additional => "additional",
        }
    }

    pub fn from_label(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "additional" => Self::Additional,
            _ => Self::Primary,
        }
    }

    pub fn is_primary(self) -> bool {
        self == Self::Primary
    }

    pub fn is_additional(self) -> bool {
        self == Self::Additional
    }
}

impl SubmissionScope {
    pub fn from_persisted(
        title_id: &str,
        episode_id: Option<String>,
        collection_id: Option<String>,
        series_movie_link_id: Option<String>,
        episode_set_ids: Option<Vec<String>>,
    ) -> Self {
        if let Some(mut episode_ids) = episode_set_ids {
            episode_ids.retain(|episode_id| !episode_id.trim().is_empty());
            episode_ids.sort();
            episode_ids.dedup();
            if !episode_ids.is_empty() {
                return Self::EpisodeSet { episode_ids };
            }
        }

        if let Some(episode_id) = episode_id {
            return Self::Episode { episode_id };
        }

        if let Some(series_movie_link_id) = series_movie_link_id {
            return Self::SeriesMovie {
                series_movie_link_id,
            };
        }

        if let Some(collection_id) = collection_id {
            return Self::Collection { collection_id };
        }

        if title_id.trim().is_empty() {
            Self::Orphan
        } else {
            Self::Title
        }
    }

    pub fn episode_id(&self) -> Option<&str> {
        match self {
            Self::Episode { episode_id } => Some(episode_id.as_str()),
            _ => None,
        }
    }

    pub fn collection_id(&self) -> Option<&str> {
        match self {
            Self::Collection { collection_id } => Some(collection_id.as_str()),
            _ => None,
        }
    }

    pub fn series_movie_link_id(&self) -> Option<&str> {
        match self {
            Self::SeriesMovie {
                series_movie_link_id,
            } => Some(series_movie_link_id.as_str()),
            _ => None,
        }
    }

    pub fn persisted_episode_id(&self) -> Option<&str> {
        self.episode_id()
    }

    pub fn persisted_collection_id(&self) -> Option<&str> {
        self.collection_id()
    }

    pub fn persisted_series_movie_link_id(&self) -> Option<&str> {
        self.series_movie_link_id()
    }

    pub fn episode_ids(&self) -> Option<&[String]> {
        match self {
            Self::EpisodeSet { episode_ids } => Some(episode_ids.as_slice()),
            Self::Episode { episode_id } => Some(std::slice::from_ref(episode_id)),
            _ => None,
        }
    }
}

/// The facet a download was recorded with, read from its stored text once.
///
/// The text is kept when it names no facet this version knows, so it is stored
/// back as it was and a version that knows it reads it again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RecordedFacet {
    /// No facet was recorded.
    #[default]
    Missing,
    Known(MediaFacet),
    /// Text that is not the stored form of a facet this version knows. It
    /// stands for no facet: nothing may take it for one it resembles.
    Unreadable(String),
}

impl RecordedFacet {
    pub fn from_stored(text: Option<String>) -> Self {
        let Some(text) = text else {
            return Self::Missing;
        };
        match MediaFacet::parse(&text) {
            // Only the exact stored form reads as the facet, so storing it
            // back changes nothing.
            Some(facet) if facet.as_str() == text => Self::Known(facet),
            Some(_) | None => Self::Unreadable(text),
        }
    }

    /// The text this is stored as, `None` when no facet was recorded.
    pub fn as_stored(&self) -> Option<&str> {
        match self {
            Self::Missing => None,
            Self::Known(facet) => Some(facet.as_str()),
            Self::Unreadable(text) => Some(text),
        }
    }

    pub fn to_stored(&self) -> Option<String> {
        self.as_stored().map(str::to_string)
    }

    /// Whether this is a movie. A download whose facet is missing or cannot
    /// be read is not taken for one.
    pub fn is_movie(&self) -> bool {
        match self {
            Self::Known(facet) => {
                crate::facet_definition(facet).metadata_entity == crate::MetadataEntity::Movie
            }
            Self::Missing | Self::Unreadable(_) => false,
        }
    }
}

impl From<&MediaFacet> for RecordedFacet {
    fn from(facet: &MediaFacet) -> Self {
        Self::Known(facet.clone())
    }
}

#[derive(Clone, Debug)]
pub struct DownloadSubmission {
    /// Canonical identity allocated immediately before this client mutation.
    pub download_id: scryer_domain::download_identity::DownloadId,
    pub title_id: String,
    pub facet: String,
    pub download_client_id: Option<String>,
    pub download_client_type: String,
    pub download_client_item_id: String,
    pub source_hint: Option<String>,
    pub source_provider_id: Option<String>,
    pub source_provider_name: Option<String>,
    pub source_kind: Option<DownloadSourceKind>,
    pub source_title: Option<String>,
    /// BitTorrent v1 infohash the indexer announced at grab time.
    ///
    /// The blocklist keys a failed torrent on its infohash rather than its
    /// name, because content identity is the same wherever the torrent came
    /// from. The failure path resolves that key off the submission, so the hint
    /// has to be persisted here — `seed_info_hash` only exists when a seeding
    /// profile applied. `None` for usenet and for rows written before the
    /// column, which blocklist by release name instead.
    pub info_hash: Option<String>,
    /// The size the indexer announced for this release, when it announced one.
    ///
    /// D18 scores an in-flight submission as a pseudo-incumbent, and size is a
    /// term in that score. Without it the queued release carries no size term
    /// while the candidate beside it does, so any candidate in a larger size
    /// band reads as an upgrade over an identical release already downloading.
    /// `None` on rows written before the column existed; a size-less queued
    /// release is then compared size-less, which is the honest reading.
    pub release_size_bytes: Option<i64>,
    /// The indexer listing facts the grab decision read, frozen as an opaque
    /// JSON snapshot.
    ///
    /// Import-time scoring and the re-derived incumbent bar must score the
    /// release on the same published date, votes, password flag, languages and
    /// plugin extras the grab saw. None of that is recoverable from the release
    /// title, and the indexer may report different values later, so it is
    /// frozen here. `None` on rows written before the column existed and on
    /// adopted downloads, which had no listing.
    pub release_listing_json: Option<String>,
    pub request_signature: Option<String>,
    pub purpose: DownloadSubmissionPurpose,
    pub scope: SubmissionScope,
    /// The quality profile the release was grabbed for; the main one unless
    /// the grab searched an added quality profile.
    pub profile_slot: ProfileSlot,
}

/// A grab intent no client job has bound yet, with the moment it was
/// recorded. The cleanup that releases such intents needs `submitted_at` to
/// judge whether a client's bounded history window reaches back far enough
/// to prove the job absent. `None` when the stored timestamp does not parse,
/// which proves nothing.
#[derive(Clone, Debug)]
pub struct UnconfirmedDownloadSubmission {
    pub submission: DownloadSubmission,
    pub submitted_at: Option<DateTime<Utc>>,
}

impl DownloadSubmission {
    /// Is this the tracker's observation stub rather than a Scryer submission?
    ///
    /// `TrackedDownloadService` persists an orphan, title-less row with no
    /// release metadata for an admitted client job Scryer did not submit, so its
    /// tracked state survives a restart. Exactly that shape ("an empty
    /// `title_id` and no source metadata") is a tracking stub, not a
    /// submission: recording it must leave the job's canonical download a
    /// `foreign_observation`. Any release metadata — an interactive orphan grab —
    /// or an assigned title makes the row a real submission.
    pub fn is_observation_stub(&self) -> bool {
        matches!(self.scope, SubmissionScope::Orphan)
            && self.title_id.trim().is_empty()
            && self.source_hint.is_none()
            && self.source_provider_id.is_none()
            && self.source_provider_name.is_none()
            && self.source_kind.is_none()
            && self.source_title.is_none()
            && self.info_hash.is_none()
            && self.release_size_bytes.is_none()
            && self.release_listing_json.is_none()
            && self.request_signature.is_none()
    }

    /// The `facet` of a submission recorded without one.
    pub const NO_FACET: &'static str = "";

    /// The facet this submission was recorded with. Blank text records none.
    pub fn recorded_facet(&self) -> RecordedFacet {
        RecordedFacet::from_stored(
            Some(self.facet.clone()).filter(|facet| !facet.trim().is_empty()),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadSubmissionActorSnapshot {
    pub kind: scryer_domain::DomainEventActorKind,
    pub user_id: Option<String>,
    pub display_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DownloadSubmissionIdentity {
    pub download_id: Option<String>,
}

/// Seeding goals as resolved at grab time and frozen onto the download
/// submission row. Persisting the resolution (rather than re-deriving it from
/// history at poll time, the way Sonarr does) means a torrent keeps the goals
/// it was grabbed under even if the profile is later edited or unassigned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PersistedSeedGoals {
    pub seeding_profile_id: Option<String>,
    pub seed_goal_ratio: Option<f64>,
    pub seed_goal_seconds: Option<i64>,
    pub never_remove: bool,
    pub goal_met_action: Option<scryer_domain::SeedGoalMetAction>,
    /// Whether Scryer keeps managing this torrent after import. Defaults to
    /// `Park`, so a grab with no profile — and any row written before the
    /// column existed — keeps the fail-closed behaviour.
    pub post_import_tracking: scryer_domain::PostImportTracking,
    pub resolution_source: SeedGoalResolutionSource,
    /// Info hash the client accepted, lowercased. Lets the Tier-B evaluator
    /// look a goal up straight off an observed torrent.
    pub info_hash: Option<String>,
}

impl PersistedSeedGoals {
    pub fn has_goals(&self) -> bool {
        self.seed_goal_ratio.is_some() || self.seed_goal_seconds.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonicalDownloadIdentityDisposition {
    /// The grab is recorded under the id it asked for.
    Requested,
    /// The client job belongs to an earlier submission, which keeps it; the
    /// grab recorded nothing.
    AdoptedExisting {
        download_id: scryer_domain::download_identity::DownloadId,
    },
    /// The client job had been observed before its grab was recorded, and no
    /// submission owned it. The grab is recorded under the id the observation
    /// gave it, and the intent under the requested id is withdrawn.
    ClaimedObserved {
        download_id: scryer_domain::download_identity::DownloadId,
    },
}

impl CanonicalDownloadIdentityDisposition {
    /// The id the grab's own submission is recorded under; the requested one
    /// when it was recorded there or not at all.
    pub fn recorded_download_id(
        self,
        requested: scryer_domain::download_identity::DownloadId,
    ) -> scryer_domain::download_identity::DownloadId {
        match self {
            Self::Requested | Self::AdoptedExisting { .. } => requested,
            Self::ClaimedObserved { download_id } => download_id,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ClientJobLocator {
    pub client_id: Option<String>,
    pub client_type: String,
    pub item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedManualImport {
    pub import_id: String,
    pub source_identity: ClientJobLocator,
}

impl ClientJobLocator {
    pub fn new(
        client_id: Option<&str>,
        client_type: impl AsRef<str>,
        item_id: impl AsRef<str>,
    ) -> Self {
        let client_id = client_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        Self {
            client_id,
            client_type: client_type.as_ref().trim().to_ascii_lowercase(),
            item_id: item_id.as_ref().trim().to_string(),
        }
    }

    pub fn for_import_artifact(
        client_id: Option<&str>,
        client_type: impl AsRef<str>,
        item_id: impl AsRef<str>,
    ) -> Self {
        let mut identity = Self::new(client_id, client_type, item_id);
        identity.client_id = identity.client_id.map(|value| value.to_ascii_lowercase());
        identity
    }

    pub fn from_submission(submission: &DownloadSubmission) -> Self {
        Self::new(
            submission.download_client_id.as_deref(),
            &submission.download_client_type,
            &submission.download_client_item_id,
        )
    }

    pub fn has_client_id(&self) -> bool {
        self.client_id.is_some()
    }

    pub fn client_id_or_empty(&self) -> &str {
        self.client_id.as_deref().unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadOrigin {
    ScryerSubmission,
    ForeignObservation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadRecord {
    pub id: scryer_domain::download_identity::DownloadId,
    pub origin: DownloadOrigin,
    pub created_at: DateTime<Utc>,
    pub first_observed_at: Option<DateTime<Utc>>,
    pub last_observed_at: Option<DateTime<Utc>>,
    /// When this canonical identity was finished, and the marker the product
    /// treats as "this download is done with".
    ///
    /// Set exactly where a download reaches an end state Scryer decided on: a
    /// completed queue or history delete, a removal from the client, an import,
    /// a failure, or the deletion of the client config that owned it. It is
    /// never set merely because a binding was ended — a binding can end while
    /// the job itself is still live in a client that Scryer has lost sight of.
    ///
    /// The observation resolver reads it to tell those two apart: a token whose
    /// binding is ended resolves to
    /// [`ObservationResolution::BindingAlreadyEnded`] when the download is
    /// terminal, and is rebound onto the observing client when it is not.
    pub terminal_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadClientBindingRecord {
    pub download_id: scryer_domain::download_identity::DownloadId,
    pub client_config_id: Option<String>,
    pub client_type_snapshot: Option<String>,
    pub client_name_snapshot: Option<String>,
    pub native_item_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
}

/// One finished download, read from the durable registry/submission rows rather
/// than from a client's live list.
///
/// Download history was projected only from the live tracked-download snapshot,
/// so a client that evicts finished jobs from its own list (rTorrent does)
/// erased history entries for downloads Scryer had already imported. These rows
/// are the persisted side of that projection: the canonical download, its
/// terminal tracked state, and the submission columns a history row is built
/// from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalDownloadHistoryRow {
    pub download_id: scryer_domain::download_identity::DownloadId,
    pub origin: DownloadOrigin,
    /// The persisted [`scryer_domain::TrackedDownloadState`] string. Only
    /// terminal states are returned.
    pub tracked_state: String,
    pub tracked_reason: Option<String>,
    pub tracked_detail: Option<String>,
    pub title_id: Option<String>,
    pub episode_id: Option<String>,
    pub facet: Option<String>,
    pub source_title: Option<String>,
    pub client_id: Option<String>,
    pub client_type: Option<String>,
    pub client_name: Option<String>,
    pub download_client_item_id: Option<String>,
    pub source_provider_name: Option<String>,
    pub size_bytes: Option<i64>,
    pub submitted_at: Option<DateTime<Utc>>,
    /// When the row last changed state; the history sort value.
    pub last_state_at: Option<DateTime<Utc>>,
}

/// One observed client job, keyed by the configured-client/native-item locator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedClientJob {
    pub locator: ClientJobLocator,
    pub wire_token: Option<String>,
    pub observed_name: Option<String>,
    pub observed_at: DateTime<Utc>,
}

/// Canonical identity selected for an observed client job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObservationResolution {
    Resolved {
        download_id: scryer_domain::download_identity::DownloadId,
        newly_foreign: bool,
        attached: bool,
    },
    /// A Scryer-minted token whose binding had been ended, re-activated onto
    /// the client that is reporting it now.
    ///
    /// Sonarr keys a tracked download on the client's download id alone and
    /// overwrites the client on every observation
    /// (`TrackedDownloadService.TrackDownload`, `_cache.Set(downloadId, …)`),
    /// so a job that reappears under a re-added client is simply tracked again.
    /// Scryer's binding is a durable row rather than a cache entry, so the
    /// equivalent is this: the same canonical download, re-pointed at the
    /// observed client config and native item. Only a *terminal* download
    /// (see [`DownloadRecord::terminal_at`]) refuses, as Sonarr's terminal
    /// history states do.
    Rebound {
        download_id: scryer_domain::download_identity::DownloadId,
    },
    Conflict {
        token_id: scryer_domain::download_identity::DownloadId,
        binding_download_id: scryer_domain::download_identity::DownloadId,
    },
    BindingAlreadyEnded,
}

#[derive(Clone, Debug)]
pub struct SuccessfulGrabCommit {
    pub wanted_item_id: String,
    pub covered_wanted_item_ids: Vec<String>,
    pub grabbed_release: String,
    pub last_search_at: Option<String>,
    pub grabbed_pending_release_id: Option<String>,
    pub grabbed_at: Option<String>,
}

/// Per-file import outcome history for completion verification across passes.
#[derive(Clone, Debug)]
pub struct ImportArtifact {
    pub id: String,
    pub source_client_id: Option<String>,
    pub source_system: String,
    pub source_ref: String,
    pub import_id: Option<String>,
    /// The source path relative to the download folder, when it lies there.
    pub relative_path: Option<String>,
    /// Where the source sat in the owned archive workspace it was imported
    /// from, when it came out of one: the workspace directory name, then the
    /// path inside it (`<workspace>/out/...`), so it identifies the workspace
    /// as well as the file.
    pub workspace_relative_path: Option<String>,
    pub normalized_file_name: String,
    pub media_kind: String,
    pub title_id: Option<String>,
    pub episode_id: Option<String>,
    pub season_number: Option<i32>,
    pub episode_number: Option<i32>,
    pub result: String,
    pub reason_code: Option<String>,
    pub imported_media_file_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl ImportArtifact {
    pub fn source_identity(&self) -> ClientJobLocator {
        ClientJobLocator::for_import_artifact(
            self.source_client_id.as_deref(),
            &self.source_system,
            &self.source_ref,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedNzbRef {
    pub password_candidates: DownloadPasswordCandidates,
    pub id: String,
    pub compressed_path: PathBuf,
    pub raw_size_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct PendingStagedNzb {
    pub id: String,
    pub compressed_path: PathBuf,
    pub partial_path: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct IndexerConfigUpdate {
    pub id: String,
    pub name: Option<String>,
    pub provider_type: Option<String>,
    pub derived_base_url: Option<String>,
    pub rate_limit_seconds: Option<i64>,
    pub rate_limit_burst: Option<i64>,
    /// Omission keeps the stored budget, `Some(None)` clears it.
    pub max_queries_per_minute: Option<Option<i64>>,
    /// Omission keeps the stored monthly request limit; `Some(None)` clears it.
    pub max_requests_per_month: Option<Option<i64>>,
    /// Omission keeps the stored monthly grab limit; `Some(None)` clears it.
    pub max_grabs_per_month: Option<Option<i64>>,
    /// Omission keeps the stored daily request limit; `Some(None)` clears it.
    pub max_requests_per_day: Option<Option<i64>>,
    /// Omission keeps the stored daily grab limit; `Some(None)` clears it.
    pub max_grabs_per_day: Option<Option<i64>>,
    pub is_enabled: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub enable_auto_search: Option<bool>,
    pub proxy_config_id: Option<Option<String>>,
    pub download_client_id: Option<Option<String>>,
    pub seeding_profile_id: Option<Option<String>>,
    pub managed_parent_config_id: Option<Option<String>>,
    pub managed_child_key: Option<Option<String>>,
    pub managed_metadata_json: Option<Option<String>>,
    pub caps_snapshot_json: Option<Option<String>>,
    pub config_json: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NewProxyConfig {
    pub name: String,
    pub provider_type: scryer_domain::ProxyProviderType,
    /// Only meaningful for challenge-solver providers; supplying one for a
    /// transport provider is rejected rather than silently dropped. `None` on
    /// a solver provider takes the single protocol Scryer speaks.
    pub protocol: Option<scryer_domain::ChallengeSolverProtocol>,
    pub base_url: String,
    pub request_timeout_seconds: Option<u32>,
    pub is_enabled: bool,
    /// Plaintext proxy credentials. Persisted encrypted at rest.
    pub username: Option<String>,
    pub password: Option<String>,
    /// SOCKS5 only: resolve destination hostnames at the proxy (`socks5h`).
    pub remote_dns: Option<bool>,
    /// Tunnel providers only: PEM-encoded private key, pasted by the operator
    /// and persisted encrypted at rest.
    pub private_key: Option<String>,
    /// Passphrase for `private_key`, when the key has one.
    pub private_key_passphrase: Option<String>,
    /// WireGuard only: the peer's base64 public key. Required for that
    /// provider and rejected for every other one. Not a secret — it is stored
    /// and read back in the clear.
    pub peer_public_key: Option<String>,
    /// WireGuard only: the optional symmetric preshared key, write-only like
    /// the private key.
    pub preshared_key: Option<String>,
    /// WireGuard only: the `[Interface] Address` entries. At least one is
    /// required for that provider.
    pub tunnel_addresses: Option<Vec<String>>,
    /// WireGuard only: the `[Interface] DNS` entries. May be empty.
    pub tunnel_dns_servers: Option<Vec<String>>,
    /// WireGuard only: tunnel MTU. `None` takes the engine's default.
    pub tunnel_mtu: Option<u16>,
    /// WireGuard only: `PersistentKeepalive`. `None` takes the engine's
    /// default; `Some(0)` switches it off.
    pub tunnel_keepalive_seconds: Option<u16>,
    /// Challenge solvers only: the id of an enabled transport proxy or tunnel
    /// to reach the solver through. `None` reaches it directly.
    pub reach_through_proxy_config_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ProxyConfigUpdate {
    pub id: String,
    pub name: Option<String>,
    pub base_url: Option<String>,
    pub request_timeout_seconds: Option<u32>,
    pub is_enabled: Option<bool>,
    /// Write-only credentials, following the codebase's nested-`Option`
    /// patch convention: outer `None` leaves the stored secret untouched,
    /// `Some(None)` clears it, `Some(Some(value))` replaces it.
    pub username: Option<Option<String>>,
    pub password: Option<Option<String>>,
    pub remote_dns: Option<bool>,
    /// Tunnel key material, same write-only tri-state as the credentials.
    pub private_key: Option<Option<String>>,
    pub private_key_passphrase: Option<Option<String>>,
    /// WireGuard peer public key. A plain `Option` rather than the tri-state,
    /// because this one is not a secret and not optional: a WireGuard tunnel
    /// without it cannot exist, so there is no "clear it" to express. Omission
    /// keeps the stored value.
    pub peer_public_key: Option<String>,
    /// WireGuard preshared key, write-only tri-state: it really is optional,
    /// so clearing it is a thing an operator can mean.
    pub preshared_key: Option<Option<String>>,
    /// WireGuard interface addresses. Omission keeps the stored list; an empty
    /// vector clears it (and is then refused by validation for a WireGuard
    /// row, which needs at least one).
    pub tunnel_addresses: Option<Vec<String>>,
    /// WireGuard resolvers. Omission keeps the stored list; an empty vector
    /// clears it, which is legal — a tunnel may address destinations by IP.
    pub tunnel_dns_servers: Option<Vec<String>>,
    /// WireGuard MTU and keepalive, tri-state: omission keeps the stored
    /// value, `Some(None)` restores the engine's default.
    pub tunnel_mtu: Option<Option<u16>>,
    pub tunnel_keepalive_seconds: Option<Option<u16>>,
    /// Challenge solvers only, tri-state: omission keeps the stored route,
    /// `Some(None)` reaches the solver directly again, `Some(Some(id))` names
    /// the transport proxy or tunnel to reach it through.
    pub reach_through_proxy_config_id: Option<Option<String>>,
}

impl ProxyConfigUpdate {
    pub fn has_changes(&self) -> bool {
        self.name.is_some()
            || self.base_url.is_some()
            || self.request_timeout_seconds.is_some()
            || self.is_enabled.is_some()
            || self.username.is_some()
            || self.password.is_some()
            || self.remote_dns.is_some()
            || self.private_key.is_some()
            || self.private_key_passphrase.is_some()
            || self.peer_public_key.is_some()
            || self.preshared_key.is_some()
            || self.tunnel_addresses.is_some()
            || self.tunnel_dns_servers.is_some()
            || self.tunnel_mtu.is_some()
            || self.tunnel_keepalive_seconds.is_some()
            || self.reach_through_proxy_config_id.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProxyTestResult {
    pub ok: bool,
    pub status: scryer_domain::ProxyHealthStatus,
    pub message: Option<String>,
    pub duration_ms: Option<u64>,
    pub observed_ip: Option<String>,
    pub http_status: Option<u16>,
}

impl IndexerConfigUpdate {
    pub fn has_changes(&self) -> bool {
        self.name.is_some()
            || self.provider_type.is_some()
            || self.derived_base_url.is_some()
            || self.rate_limit_seconds.is_some()
            || self.rate_limit_burst.is_some()
            || self.max_queries_per_minute.is_some()
            || self.max_requests_per_month.is_some()
            || self.max_grabs_per_month.is_some()
            || self.max_requests_per_day.is_some()
            || self.max_grabs_per_day.is_some()
            || self.is_enabled.is_some()
            || self.enable_interactive_search.is_some()
            || self.enable_auto_search.is_some()
            || self.proxy_config_id.is_some()
            || self.download_client_id.is_some()
            || self.seeding_profile_id.is_some()
            || self.managed_parent_config_id.is_some()
            || self.managed_child_key.is_some()
            || self.managed_metadata_json.is_some()
            || self.caps_snapshot_json.is_some()
            || self.config_json.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct NewSeedingProfile {
    pub name: String,
    pub ratio: Option<f64>,
    pub seed_time_minutes: Option<i64>,
    pub season_pack_mode: scryer_domain::SeasonPackSeedMode,
    pub season_pack_ratio: Option<f64>,
    pub season_pack_seed_time_minutes: Option<i64>,
    pub honor_tracker_minimums: bool,
    pub goal_met_action: scryer_domain::SeedGoalMetAction,
    pub never_remove: bool,
    pub minimum_seeders: Option<i32>,
    pub post_import_tracking: scryer_domain::PostImportTracking,
}

/// Patch for a stored seeding profile. Nullable goals use the
/// `Option<Option<_>>` convention: `None` preserves, `Some(None)` clears.
#[derive(Clone, Debug, Default)]
pub struct SeedingProfileUpdate {
    pub id: String,
    pub name: Option<String>,
    pub ratio: Option<Option<f64>>,
    pub seed_time_minutes: Option<Option<i64>>,
    pub season_pack_mode: Option<scryer_domain::SeasonPackSeedMode>,
    pub season_pack_ratio: Option<Option<f64>>,
    pub season_pack_seed_time_minutes: Option<Option<i64>>,
    pub honor_tracker_minimums: Option<bool>,
    pub goal_met_action: Option<scryer_domain::SeedGoalMetAction>,
    pub never_remove: Option<bool>,
    pub minimum_seeders: Option<Option<i32>>,
    pub post_import_tracking: Option<scryer_domain::PostImportTracking>,
}

impl SeedingProfileUpdate {
    pub fn has_changes(&self) -> bool {
        self.name.is_some()
            || self.ratio.is_some()
            || self.seed_time_minutes.is_some()
            || self.season_pack_mode.is_some()
            || self.season_pack_ratio.is_some()
            || self.season_pack_seed_time_minutes.is_some()
            || self.honor_tracker_minimums.is_some()
            || self.goal_met_action.is_some()
            || self.never_remove.is_some()
            || self.minimum_seeders.is_some()
            || self.post_import_tracking.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct DownloadClientConfigUpdate {
    pub id: String,
    pub name: Option<String>,
    pub client_type: Option<String>,
    pub config_json: Option<String>,
    pub is_enabled: Option<bool>,
    /// Proxy assignment, using the same nested-`Option` patch convention as
    /// `IndexerConfigUpdate::proxy_config_id`: outer `None` leaves the stored
    /// assignment alone, `Some(None)` clears it, `Some(Some(id))` sets it.
    pub proxy_config_id: Option<Option<String>>,
}

impl DownloadClientConfigUpdate {
    pub fn has_changes(&self) -> bool {
        self.name.is_some()
            || self.client_type.is_some()
            || self.config_json.is_some()
            || self.is_enabled.is_some()
            || self.proxy_config_id.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct SubtitleProviderConfigUpdate {
    pub id: String,
    pub name: Option<String>,
    pub provider_type: Option<String>,
    pub config_json: Option<String>,
    pub enabled_facets: Option<scryer_domain::StoredFacets>,
    pub is_enabled: Option<bool>,
    pub last_health_status: Option<String>,
    pub last_error: Option<Option<String>>,
    pub last_error_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    pub disabled_until: Option<Option<chrono::DateTime<chrono::Utc>>>,
}

impl SubtitleProviderConfigUpdate {
    pub fn has_changes(&self) -> bool {
        self.name.is_some()
            || self.provider_type.is_some()
            || self.config_json.is_some()
            || self.enabled_facets.is_some()
            || self.is_enabled.is_some()
            || self.last_health_status.is_some()
            || self.last_error.is_some()
            || self.last_error_at.is_some()
            || self.disabled_until.is_some()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubtitleProviderValidationResult {
    pub status: String,
    pub message: Option<String>,
    pub retry_after_seconds: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexerValidationResult {
    pub status: String,
    pub message: Option<String>,
    pub retry_after_seconds: Option<i64>,
    /// Stable reason code for a status other than `valid`, when the provider
    /// has one a client can act on or translate.
    pub reason: Option<crate::reason_codes::CarriedReason>,
    /// The server version a successful probe reported, for display.
    pub server_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedIndexerRoutingScope {
    pub scope_id: String,
    pub categories: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedIndexerChildPlan {
    pub child_key: String,
    pub name: String,
    pub provider_type: String,
    pub config_json: String,
    pub is_enabled: bool,
    pub enable_interactive_search: bool,
    pub enable_auto_search: bool,
    pub managed_metadata_json: Option<String>,
    pub caps_snapshot_json: Option<String>,
    pub routing_scopes: Vec<ManagedIndexerRoutingScope>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexerSyncPlan {
    pub children: Vec<ManagedIndexerChildPlan>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexerConfigSyncResult {
    pub parent_config_id: String,
    pub created_ids: Vec<String>,
    pub updated_ids: Vec<String>,
    pub deleted_ids: Vec<String>,
    /// Whether anything an operator can see changed: an indexer added,
    /// removed or altered, or its routing.
    pub changed: bool,
}

/// What one sync of every enabled Prowlarr parent did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProwlarrSyncReport {
    pub synced: u32,
    /// Synced parents whose sync changed something.
    pub changed: u32,
    /// One line per parent that failed.
    pub failures: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleGenerationInput {
    pub media_kind: String,
    pub facet: Option<String>,
    pub input_path: PathBuf,
    pub mime_type: String,
    pub duration_seconds: i64,
    pub size_bytes: i64,
    pub checksum: String,
    pub languages: Vec<String>,
    /// Set when `input_path` is a staged image subtitle stream rather than a
    /// media file. Its directory is a private scratch directory, which is
    /// what the generator is given.
    pub image: Option<SubtitleGenerationImage>,
}

/// A staged image subtitle stream handed to a generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleGenerationImage {
    pub codec: crate::subtitles::image_input::ImageSubtitleCodec,
    /// The codec's header file, in the same directory as the stream.
    pub header_path: Option<PathBuf>,
    pub header_size_bytes: Option<i64>,
    pub track_language: Option<String>,
    pub track_title: Option<String>,
    pub forced: bool,
    pub hearing_impaired: bool,
}

/// A text subtitle to repair with a plugin's cleanup rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleCleanupInput {
    pub content: ArtifactBytes,
    /// The subtitle format, for example `srt`.
    pub format: String,
    /// A code as subtitle search uses it (`eng`, `fra`).
    pub language: String,
    pub source: SubtitleCleanupOrigin,
}

/// Where a subtitle handed to cleanup came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitleCleanupOrigin {
    Ocr,
    Download,
}

/// A repaired subtitle and how many replacements were made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleCleanupOutput {
    pub content: Vec<u8>,
    pub format: String,
    pub changes: u64,
}

/// An installed plugin that generates subtitles from image subtitle streams.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageSubtitleGenerator {
    pub provider_type: String,
    pub codecs: Vec<crate::subtitles::image_input::ImageSubtitleCodec>,
    /// Languages its resources serve, in subtitle search codes. Empty when
    /// it declares no language-bound resources, so it takes any language.
    pub languages: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueuedReleaseSelection {
    pub indexer_id: Option<String>,
    pub source_hint: Option<String>,
    pub source_kind: Option<DownloadSourceKind>,
    pub source_title: Option<String>,
    pub source_password: Option<String>,
    /// BitTorrent v1 info hash supplied by the indexer, when available.
    pub info_hash_hint: Option<String>,
    /// Indexer-announced release size, preserved for queued pseudo-incumbent scoring.
    pub size_bytes: Option<i64>,
    /// Indexer-reported seeder count at the moment the candidate was offered.
    ///
    /// Carried so redemption can re-judge admission without trusting the
    /// caller: the client never supplies this, it only round-trips inside the
    /// signed token.
    pub seeders: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandbyQueueChoice {
    Check,
    Queue,
    CancelAndQueue,
}

#[derive(Clone, Debug, Default)]
pub struct StandbyQueueOutcome {
    pub grabbed: bool,
    /// Live downloads that still need the operator's choice.
    pub conflicts: Vec<SubmissionScopeConflict>,
    /// Conflicts whose client accepted the cancel request; their local rows
    /// are gone. Cancellation is best effort: a client may still finish a job
    /// it was already post-processing.
    pub cancelled: Vec<SubmissionScopeConflict>,
    /// Conflicts whose cancel request the client refused or could not take.
    /// They keep running and stay tracked; the release was queued anyway.
    pub cancel_failed: Vec<SubmissionScopeConflict>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmissionConflictPolicy {
    Abort,
    Skip,
    ReplaceEarly,
}

impl SubmissionConflictPolicy {
    pub fn from_replace_flag(replace_in_progress: bool) -> Self {
        if replace_in_progress {
            Self::ReplaceEarly
        } else {
            Self::Abort
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmissionScopeConflict {
    pub title_id: String,
    pub title_name: String,
    pub download_client_id: Option<String>,
    pub download_client_type: String,
    pub download_client_item_id: String,
    pub source_title: Option<String>,
    pub source_kind: Option<DownloadSourceKind>,
    pub scope: SubmissionScope,
    pub state: Option<DownloadQueueState>,
    pub replaceable: bool,
    /// The quality profile the conflicting download was made for.
    pub profile_slot: scryer_domain::ProfileSlot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedDownloadResult {
    pub job_id: String,
    pub queued_release: QueuedReleaseSelection,
    pub reused_existing: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueueDownloadOutcome {
    Queued(QueuedDownloadResult),
    Conflict(SubmissionScopeConflict),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WantedSearchOutcome {
    pub queued_count: usize,
    pub skipped_in_progress_count: usize,
    pub conflict: Option<SubmissionScopeConflict>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectionUpdate {
    pub collection_type: Option<CollectionType>,
    pub collection_index: Option<String>,
    pub label: Option<String>,
    pub ordered_path: Option<String>,
    pub clear_ordered_path: bool,
    pub first_episode_number: Option<String>,
    pub last_episode_number: Option<String>,
    pub monitored: Option<bool>,
}

impl CollectionUpdate {
    pub fn has_changes(&self) -> bool {
        self.collection_type.is_some()
            || self.collection_index.is_some()
            || self.label.is_some()
            || self.ordered_path.is_some()
            || self.clear_ordered_path
            || self.first_episode_number.is_some()
            || self.last_episode_number.is_some()
            || self.monitored.is_some()
    }

    pub fn has_non_monitor_changes(&self) -> bool {
        self.collection_type.is_some()
            || self.collection_index.is_some()
            || self.label.is_some()
            || self.ordered_path.is_some()
            || self.clear_ordered_path
            || self.first_episode_number.is_some()
            || self.last_episode_number.is_some()
    }
}

/// Every `Option<Option<_>>` field shares one convention: `None` leaves the
/// stored value alone, `Some(value)` rewrites it, and `Some(None)` clears it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeUpdate {
    pub episode_type: Option<scryer_domain::EpisodeType>,
    pub episode_number: Option<String>,
    pub season_number: Option<String>,
    pub episode_label: Option<Option<String>>,
    pub title: Option<Option<String>>,
    pub air_date: Option<Option<String>>,
    pub duration_seconds: Option<i64>,
    pub has_multi_audio: Option<bool>,
    pub has_subtitle: Option<bool>,
    pub is_filler: Option<bool>,
    pub is_recap: Option<bool>,
    pub monitored: Option<bool>,
    pub collection_id: Option<String>,
    pub overview: Option<Option<String>>,
    pub tvdb_id: Option<Option<String>>,
    pub tmdb_id: Option<Option<String>>,
    pub image_url: Option<String>,
    pub clear_image_url: bool,
    /// The raw upstream absolute number.
    pub absolute_number: Option<Option<String>>,
    pub contiguous_absolute_number: Option<Option<i32>>,
}

impl EpisodeUpdate {
    pub fn has_changes(&self) -> bool {
        self.monitored.is_some() || self.has_non_monitor_changes()
    }

    pub fn has_non_monitor_changes(&self) -> bool {
        self.episode_type.is_some()
            || self.episode_number.is_some()
            || self.season_number.is_some()
            || self.episode_label.is_some()
            || self.title.is_some()
            || self.air_date.is_some()
            || self.duration_seconds.is_some()
            || self.has_multi_audio.is_some()
            || self.has_subtitle.is_some()
            || self.is_filler.is_some()
            || self.is_recap.is_some()
            || self.collection_id.is_some()
            || self.overview.is_some()
            || self.tvdb_id.is_some()
            || self.tmdb_id.is_some()
            || self.image_url.is_some()
            || self.clear_image_url
            || self.absolute_number.is_some()
            || self.contiguous_absolute_number.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum NotificationScopeIdUpdate {
    #[default]
    NoChange,
    Clear,
    Set(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteExecutionConfirmation {
    pub preview_fingerprint: String,
    pub typed_confirmation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AcquisitionScopeStatesQuery {
    pub statuses: Vec<String>,
    pub media_types: Vec<String>,
    pub title_id: Option<String>,
    pub library_ids: Vec<String>,
    pub title_search: Option<String>,
    pub latest_decision_codes: Vec<String>,
    /// Only scopes eligible for title-mismatch recovery: wanted, with at
    /// least one release decision, and every decision a title mismatch.
    /// The same rule sets `AcquisitionScopeState::mismatch_recovery_eligible`.
    pub mismatch_recovery_eligible_only: bool,
    pub limit: i64,
    pub offset: i64,
    /// The caller reads no total, so it is not counted and comes back as 0.
    /// Only the use case's paged read looks at it; a store ignores it.
    pub skip_total: bool,
    /// Whether each scope's latest release decision comes back with its
    /// recorded explanation.
    pub explanation: ExplanationRead,
}

/// Which scope an acquisition state row is about, without the rest of the row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcquisitionScopeCoordinates {
    pub title_id: String,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    /// The quality profile the row is kept under.
    pub profile_slot: scryer_domain::ProfileSlot,
}

/// The acquisition state rows of one title in one status, counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcquisitionScopeStatusTally {
    pub status: AcquisitionScopeStatus,
    pub count: i64,
    /// How many of these rows are eligible for title-mismatch recovery.
    pub mismatch_recovery_eligible: i64,
    /// The newest `last_search_at` among these rows.
    pub latest_search_at: Option<String>,
}

/// One scope under a title, as the acquisition state row for it is keyed.
/// Each arm matches at most one row of the title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcquisitionScopeKey<'a> {
    Episode(&'a str),
    /// The collection's own row. Episode rows carry their collection id too,
    /// so they never match this arm.
    Collection(&'a str),
    SeriesMovieLink(&'a str),
    /// The title's own row: no episode, collection or series-movie link.
    Title,
}

impl<'a> AcquisitionScopeKey<'a> {
    /// The key `state`'s own row is stored under. The episode identity wins,
    /// then the collection, then the series-movie link, then the bare title.
    pub fn of(state: &'a AcquisitionScopeState) -> Self {
        if let Some(episode_id) = state.episode_id.as_deref() {
            Self::Episode(episode_id)
        } else if let Some(collection_id) = state.collection_id.as_deref() {
            Self::Collection(collection_id)
        } else if let Some(link_id) = state.series_movie_link_id.as_deref() {
            Self::SeriesMovieLink(link_id)
        } else {
            Self::Title
        }
    }

    /// Whether `state` is this scope's row, given it belongs to the title.
    pub fn matches(&self, state: &AcquisitionScopeState) -> bool {
        match *self {
            Self::Episode(episode_id) => state.episode_id.as_deref() == Some(episode_id),
            Self::Collection(collection_id) => {
                state.episode_id.is_none() && state.collection_id.as_deref() == Some(collection_id)
            }
            Self::SeriesMovieLink(link_id) => {
                state.series_movie_link_id.as_deref() == Some(link_id)
            }
            Self::Title => {
                state.episode_id.is_none()
                    && state.collection_id.is_none()
                    && state.series_movie_link_id.is_none()
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReleaseDecisionsQuery {
    pub wanted_item_id: Option<String>,
    pub title_id: Option<String>,
    pub limit: i64,
    pub offset: i64,
    /// The caller reads no total, so it is not counted and comes back as 0.
    pub skip_total: bool,
    /// Whether the decisions come back with their recorded explanations.
    pub explanation: ExplanationRead,
}

/// Whether a read of release decisions loads and decodes each decision's
/// recorded explanation. A skipped explanation reads as `None`; every other
/// field of the decision is the same either way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExplanationRead {
    /// The explanation is read and decoded with the decision.
    #[default]
    Read,
    /// The explanation is left in storage.
    Skip,
}

/// Ordering for a paged pending-releases read. Preserves the historic per-call
/// order: the root pending-releases view sorted by `delay_until ASC` while the
/// per-wanted-item view sorted by `release_score DESC`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PendingReleasePageSort {
    #[default]
    DelayUntilAsc,
    ReleaseScoreDesc,
}

/// Storage-level filter for a single page of `waiting` pending releases plus the
/// matching total count. `library_ids` scopes rows to titles in those libraries
/// (empty means no library filter — the caller has already authorized the
/// scope, e.g. a single wanted item). `statuses` narrows within the `waiting`
/// base set to preserve the historic in-memory status filter semantics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PendingReleasesPageQuery {
    pub library_ids: Vec<String>,
    pub title_id: Option<String>,
    pub wanted_item_id: Option<String>,
    pub statuses: Vec<String>,
    pub limit: i64,
    pub offset: i64,
    pub sort: PendingReleasePageSort,
}

/// Parsed media properties from media analysis — application-layer DTO.
/// One audio stream of the stored summary, built by `media::analysis_summary`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AudioStreamDetail {
    pub codec: Option<String>,
    pub profile: Option<String>,
    pub channels: Option<i32>,
    pub language: Option<String>,
    pub name: Option<String>,
    pub bitrate_kbps: Option<i32>,
}

/// One subtitle stream of the stored summary, built by `media::analysis_summary`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubtitleStreamDetail {
    pub codec: Option<String>,
    pub language: Option<String>,
    pub name: Option<String>,
    pub forced: bool,
    pub default: bool,
    /// The container marks the stream as commentary.
    #[serde(default)]
    pub commentary: bool,
    /// The container marks the stream for viewers with hearing impairments.
    #[serde(default)]
    pub hearing_impaired: bool,
}

/// Scryer's stored media summary: the parser's details plus the flat fields
/// `media::analysis_summary` derives from them.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MediaFileAnalysis {
    pub details: scryer_media_types::AnalysisDetails,
    pub video_codec: Option<crate::release_parser::VideoCodec>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub video_bitrate_kbps: Option<i32>,
    pub video_bit_depth: Option<i32>,
    pub video_hdr_format: Option<String>,
    /// Dolby Vision profile and BL-compatibility id. Serialized with the rest of
    /// the analysis, so rows written before these existed simply read as `None`
    /// rather than needing a migration.
    #[serde(default)]
    pub dovi_profile: Option<u8>,
    #[serde(default)]
    pub dovi_bl_compat_id: Option<u8>,
    pub video_frame_rate: Option<String>,
    pub video_profile: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_profile: Option<String>,
    pub audio_channels: Option<i32>,
    pub audio_bitrate_kbps: Option<i32>,
    pub audio_languages: Vec<String>,
    pub audio_streams: Vec<AudioStreamDetail>,
    pub subtitle_languages: Vec<String>,
    pub subtitle_codecs: Vec<String>,
    pub subtitle_streams: Vec<SubtitleStreamDetail>,
    pub has_multiaudio: bool,
    pub duration_seconds: Option<i32>,
    pub num_chapters: Option<i32>,
    pub container_format: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MediaAnalysisLabels {
    pub resolution: Option<String>,
    pub video_codec: Option<crate::release_parser::VideoCodec>,
    pub audio_codec: Option<String>,
    pub audio_channels: Option<String>,
}

impl MediaFileAnalysis {
    pub fn derived_labels(&self) -> MediaAnalysisLabels {
        let labels = crate::media::release_labels::resolve_release_labels_from_analysis(
            self.video_width,
            self.video_height,
            self.video_codec.as_ref(),
            self.audio_codec.as_deref(),
            self.audio_profile.as_deref(),
            self.audio_channels,
            &self.audio_streams,
            &self.details,
        );
        MediaAnalysisLabels {
            resolution: labels.quality,
            video_codec: self.video_codec,
            audio_codec: labels.audio_codec,
            audio_channels: labels.audio_channels,
        }
    }
}

#[derive(Clone, Debug)]
pub enum MediaAnalysisOutcome {
    Valid(Box<MediaFileAnalysis>),
    /// Parsed metadata whose completeness cannot support automatic acceptance.
    Inconclusive(Box<MediaFileAnalysis>),
    /// The container was read in full and holds no video stream.
    NoVideo,
    Invalid(String),
    /// The file could not be read just now, which says nothing about it.
    Unreadable(crate::MediaSourceUnreadable),
}

impl MediaAnalysisOutcome {
    /// The sentence recorded for a file that holds no video stream.
    pub const NO_VIDEO_MESSAGE: &'static str = "file is not a valid video";
}

/// The Arr application that supplied an exact-file match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrFileOrigin {
    #[default]
    Sonarr,
    Radarr,
}

/// Revision of the matched file's release, normalized to the release parser's
/// numbering (zero denotes the original release).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ArrReleaseRevision {
    pub version: i32,
    pub reported_version: Option<i32>,
    pub real: Option<i32>,
    pub is_proper: bool,
    pub is_repack: bool,
}

impl ArrReleaseRevision {
    /// A PROPER or REPACK claim in the name. Anime `v2` has its own parser
    /// semantics and should never be recorded as an Arr PROPER claim.
    pub(crate) fn has_explicit_named_revision(parsed: &crate::ParsedReleaseMetadata) -> bool {
        parsed.revision > 0
            && parsed.normalized_tokens.iter().any(|token| {
                let token = token.to_ascii_uppercase();
                token == "RERIP"
                    || ["PROPER", "REPACK"].into_iter().any(|marker| {
                        token.strip_prefix(marker).is_some_and(|suffix| {
                            suffix.is_empty()
                                || (suffix.bytes().all(|byte| byte.is_ascii_digit())
                                    && suffix.parse::<i32>().is_ok_and(|version| version > 0))
                        })
                    })
            })
    }
}

/// Sonarr's description of the release that delivered an episode file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrFileReleaseType {
    Unknown,
    SingleEpisode,
    MultiEpisode,
    SeasonPack,
    MultiSeasonPack,
}

/// Supplemental facts for one matched Arr library file. Media properties here
/// describe what Arr reported. Scryer's measurements are stored independently.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ArrFileEvidence {
    pub origin: ArrFileOrigin,
    pub scene_name: Option<String>,
    pub grabbed_release_title: Option<String>,
    pub original_file_name: Option<String>,
    pub date_added: Option<chrono::DateTime<chrono::Utc>>,
    pub indexer_flags: Option<i64>,
    pub release_type: Option<ArrFileReleaseType>,
    pub release_group: Option<String>,
    pub edition: Option<String>,
    pub quality: Option<String>,
    pub source: Option<crate::release_parser::ReleaseSource>,
    pub is_remux: Option<bool>,
    pub revision: Option<ArrReleaseRevision>,
    pub atmos: Option<bool>,
    pub media: MediaFileAnalysis,
}

impl ArrFileEvidence {
    pub(crate) fn direct_release_names(&self) -> impl Iterator<Item = &str> {
        let original = self.original_file_name.as_deref().and_then(|name| {
            let path = std::path::Path::new(name);
            if scryer_domain::is_video_file(path) {
                path.file_stem()?.to_str()
            } else {
                Some(name)
            }
        });
        [self.scene_name.as_deref(), original].into_iter().flatten()
    }

    pub(crate) fn usable_release_parse(parsed: &crate::ParsedReleaseMetadata) -> bool {
        use crate::release_parser::ParseDisposition;

        match parsed.disposition {
            ParseDisposition::Parsed => {
                parsed.source.is_some()
                    || parsed.quality.is_some()
                    || parsed.video_codec.is_some()
                    || parsed.audio.is_some()
                    || (parsed.release_group.is_some()
                        && (parsed.year.is_some() || parsed.episode.is_some()))
            }
            // An ambiguous episode span can still carry clear technical facts.
            // The matched Arr associations determine which episodes use it.
            ParseDisposition::Ambiguous => {
                parsed.source.is_some()
                    && parsed.quality.is_some()
                    && (parsed.episode.is_some() || parsed.release_group.is_some())
            }
            ParseDisposition::Unparseable => false,
        }
    }

    pub(crate) fn preferred_member_release(&self) -> Option<crate::ParsedReleaseMetadata> {
        let mut names = self
            .direct_release_names()
            .map(crate::release_parser::parse_release_metadata);
        let first = names.next()?;
        let rank = |parsed: &crate::ParsedReleaseMetadata| {
            let usable = Self::usable_release_parse(parsed);
            (
                usable,
                usable && (self.release_group.is_some() || parsed.release_group.is_some()),
            )
        };
        let first_rank = rank(&first);
        if first_rank == (true, true) {
            return Some(first);
        }
        names
            .next()
            .filter(|other| rank(other) > first_rank)
            .or(Some(first))
    }

    /// Whether this match supplied any file or release evidence beyond its origin.
    pub fn has_facts(&self) -> bool {
        let media = &self.media;
        self.scene_name.is_some()
            || self.grabbed_release_title.is_some()
            || self.original_file_name.is_some()
            || self.date_added.is_some()
            || self.indexer_flags.is_some()
            || self.release_type.is_some()
            || self.release_group.is_some()
            || self.edition.is_some()
            || self.quality.is_some()
            || self.source.is_some()
            || self.is_remux.is_some()
            || self.revision.is_some()
            || self.atmos.is_some()
            || media.video_codec.is_some()
            || media.video_width.is_some()
            || media.video_height.is_some()
            || media.video_bitrate_kbps.is_some()
            || media.video_bit_depth.is_some()
            || media.video_hdr_format.is_some()
            || media.dovi_profile.is_some()
            || media.dovi_bl_compat_id.is_some()
            || media.video_frame_rate.is_some()
            || media.video_profile.is_some()
            || media.audio_codec.is_some()
            || media.audio_profile.is_some()
            || media.audio_channels.is_some()
            || media.audio_bitrate_kbps.is_some()
            || !media.audio_languages.is_empty()
            || !media.audio_streams.is_empty()
            || !media.subtitle_languages.is_empty()
            || !media.subtitle_codecs.is_empty()
            || !media.subtitle_streams.is_empty()
            || media.has_multiaudio
            || media.duration_seconds.is_some()
            || media.num_chapters.is_some()
            || media.container_format.is_some()
    }
}

/// Input for inserting a media file record with rich metadata.
#[derive(Clone, Debug, Default)]
pub struct InsertMediaFileInput {
    pub title_id: String,
    pub file_path: String,
    pub size_bytes: i64,
    /// The announced size the import scored this file on, when it did
    /// (`canonical_scoring::persisted_announced_size_bytes`); `None` otherwise.
    pub announced_size_bytes: Option<i64>,
    pub role: MediaFileRole,
    /// The quality profile the file is filed under; the main one by default.
    /// An existing row at the same path keeps the profile it already has.
    pub profile_slot: ProfileSlot,
    pub source_signature_scheme: Option<String>,
    pub source_signature_value: Option<String>,
    pub quality_label: Option<String>,
    pub scene_name: Option<String>,
    pub release_group: Option<String>,
    pub source_type: Option<String>,
    pub resolution: Option<String>,
    pub video_codec_parsed: Option<crate::release_parser::VideoCodec>,
    pub audio_codec_parsed: Option<String>,
    pub audio_channels_parsed: Option<String>,
    pub acquisition_score: Option<i32>,
    pub scoring_log: Option<String>,
    pub indexer_source: Option<String>,
    pub grabbed_release_title: Option<String>,
    pub grabbed_at: Option<String>,
    pub edition: Option<String>,
    pub original_file_path: Option<String>,
    pub release_hash: Option<String>,
    /// The frozen indexer listing snapshot the grab read, carried from the
    /// submission so later scoring reads the same values. `None` otherwise.
    pub release_listing_json: Option<String>,
    pub arr_file_evidence: Option<Box<ArrFileEvidence>>,
    /// What the file was made from, written with the row in the same
    /// transaction under the row's id (its `media_file_id` is ignored). A
    /// reused row that already has a source keeps it.
    pub produced_from: Option<crate::MediaFileSource>,
}

impl InsertMediaFileInput {
    /// Attach evidence for an exact match while keeping the established row
    /// fields populated for consumers that read release labels directly.
    #[must_use]
    pub fn with_arr_file_evidence(mut self, mut evidence: ArrFileEvidence) -> Self {
        let member = evidence.preferred_member_release();
        let parsed = if member
            .as_ref()
            .is_some_and(ArrFileEvidence::usable_release_parse)
        {
            member
        } else {
            evidence
                .grabbed_release_title
                .as_deref()
                .map(crate::release_parser::parse_release_metadata)
                .or(member)
        };
        let parsed = parsed.as_ref();
        if let Some(parsed) =
            parsed.filter(|parsed| ArrReleaseRevision::has_explicit_named_revision(parsed))
            && evidence
                .revision
                .is_none_or(|revision| revision.version == 0)
        {
            let revision = evidence.revision.get_or_insert_default();
            revision.version = parsed.revision;
            revision.is_proper = parsed.is_proper_upload && !parsed.is_repack;
            revision.is_repack = parsed.is_repack;
        }
        self.scene_name = evidence.scene_name.clone().or(self.scene_name);
        self.grabbed_release_title = evidence
            .grabbed_release_title
            .clone()
            .or(self.grabbed_release_title);
        self.release_group = evidence
            .release_group
            .clone()
            .or_else(|| parsed.and_then(|parsed| parsed.release_group.clone()))
            .or(self.release_group);
        self.edition = evidence
            .edition
            .clone()
            .or_else(|| parsed.and_then(|parsed| parsed.edition.clone()))
            .or(self.edition);
        let quality = evidence
            .quality
            .clone()
            .or_else(|| parsed.and_then(|parsed| parsed.quality.clone()));
        self.quality_label = quality.clone().or(self.quality_label);
        let labels = evidence.media.derived_labels();
        self.resolution = labels.resolution.or(quality).or(self.resolution);
        self.video_codec_parsed = labels
            .video_codec
            .or_else(|| parsed.and_then(|parsed| parsed.video_codec))
            .or(self.video_codec_parsed);
        evidence.source = evidence
            .source
            .or_else(|| parsed.and_then(|parsed| parsed.source));
        evidence.is_remux = evidence
            .is_remux
            .or_else(|| parsed.filter(|parsed| parsed.is_remux).map(|_| true));
        self.source_type = match evidence.is_remux {
            Some(true) => Some("Remux".to_string()),
            _ => evidence.source.map(|source| source.to_string()),
        }
        .or(self.source_type);
        self.arr_file_evidence = Some(Box::new(evidence));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaFileCatalogDisposition {
    Created,
    Reused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimedMediaFile {
    pub media_file_id: String,
    pub disposition: MediaFileCatalogDisposition,
}

/// One stored link of a media file to an episode, exactly as the row held it,
/// so a reassignment that has to be undone can put it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEpisodeLinkRecord {
    pub file_id: String,
    pub episode_id: String,
    pub role: MediaFileRole,
    /// Always the linked file's own quality profile.
    pub profile_slot: ProfileSlot,
    pub is_filler: bool,
}

/// An operator's request to make `episode_ids` the episodes one file serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeFileReassignRequest {
    pub file_id: String,
    pub title_id: String,
    /// Sorted and deduplicated, never empty.
    pub episode_ids: Vec<String>,
    /// Keep another file that is primary for a target episode as an additional
    /// file of it instead of refusing.
    pub replace: bool,
}

/// What a reassignment changed, in enough detail to undo it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeFileReassignment {
    pub file_id: String,
    /// The file's own links before the reassignment.
    pub previous_links: Vec<FileEpisodeLinkRecord>,
    /// The file's links now: primary for every target episode.
    pub episode_ids: Vec<String>,
    /// Other files' links that were primary for a target episode and are now
    /// additional, as they were before.
    pub demoted_links: Vec<FileEpisodeLinkRecord>,
}

impl EpisodeFileReassignment {
    /// Episodes the file served before, sorted.
    pub fn previous_episode_ids(&self) -> Vec<String> {
        let mut ids = self
            .previous_links
            .iter()
            .map(|link| link.episode_id.clone())
            .collect::<Vec<_>>();
        ids.sort();
        ids.dedup();
        ids
    }

    /// Files that lost the primary role on a target episode, sorted.
    pub fn demoted_file_ids(&self) -> Vec<String> {
        let mut ids = self
            .demoted_links
            .iter()
            .map(|link| link.file_id.clone())
            .collect::<Vec<_>>();
        ids.sort();
        ids.dedup();
        ids
    }
}

/// What a request to reassign one file's episodes did. Every variant but
/// `Reassigned` wrote nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EpisodeFileReassignOutcome {
    Reassigned(EpisodeFileReassignment),
    /// The file does not exist, or belongs to another title.
    FileNotFound,
    /// The file serves a series movie, which is not an episode link.
    SeriesMovieFile,
    /// A target episode is not one of the title's episodes.
    EpisodeOutsideTitle {
        episode_id: String,
    },
    /// Another file is primary for a target episode and `replace` was false.
    PrimaryConflict {
        episode_id: String,
        file_id: String,
    },
}

/// What a request to replace one file's episode links did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpisodeLinkReplacement {
    /// The file's links are now exactly the requested set.
    Replaced,
    /// The file no longer looked the way the caller read it: its links
    /// differed from the expected set, it had gained an import source path, or
    /// it had been linked to a series movie. Nothing was written.
    Skipped,
}

/// An operator's request to keep one media file under another quality
/// profile of its title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFileProfileMoveRequest {
    pub file_id: String,
    pub title_id: String,
    /// The quality profile the caller read the file under. A file kept under
    /// another one by now is not moved.
    pub from_profile_slot: ProfileSlot,
    pub to_profile_slot: ProfileSlot,
}

/// What a move to another quality profile changed, in enough detail to undo
/// it. Only the moved file's own rows change: no other file is promoted or
/// demoted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFileProfileMove {
    pub file_id: String,
    pub from_profile_slot: ProfileSlot,
    pub to_profile_slot: ProfileSlot,
    /// The file's own role before the move.
    pub previous_role: MediaFileRole,
    /// The file's own role now. A file that serves episodes keeps its own
    /// role; its episode links carry the role that counts.
    pub role: MediaFileRole,
    /// The file's episode links before the move.
    pub previous_links: Vec<FileEpisodeLinkRecord>,
    /// The file's episode links now, under the new quality profile.
    pub links: Vec<FileEpisodeLinkRecord>,
    /// The series movies the file serves; their links carry no quality
    /// profile and are left as they are.
    pub series_movie_link_ids: Vec<String>,
}

impl MediaFileProfileMove {
    /// Whether the file serves as a primary file under the quality profile it
    /// left.
    pub fn was_primary(&self) -> bool {
        if self.previous_links.is_empty() {
            self.previous_role.is_primary()
        } else {
            self.previous_links
                .iter()
                .any(|link| link.role.is_primary())
        }
    }

    /// Whether the file serves as a primary file under its new quality
    /// profile.
    pub fn is_primary(&self) -> bool {
        if self.links.is_empty() {
            self.role.is_primary()
        } else {
            self.links.iter().any(|link| link.role.is_primary())
        }
    }
}

/// What undoing a move to another quality profile put back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MediaFileProfileRestore {
    /// The file, or one of its episode links, came back additional rather
    /// than primary: the quality profile it left gained a primary file for
    /// that scope while it was away.
    pub returned_as_additional: bool,
}

/// What a request to move one file to another quality profile did. Every
/// variant but `Moved` wrote nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaFileProfileMoveOutcome {
    Moved(MediaFileProfileMove),
    /// The file is gone, belongs to another title, or is no longer kept under
    /// the quality profile the caller read it under.
    Stale,
}

#[derive(Clone, Debug, Default)]
pub struct TitleHistoryFilter {
    pub event_types: Option<Vec<TitleHistoryEventType>>,
    pub title_ids: Option<Vec<String>>,
    pub library_ids: Option<Vec<String>>,
    pub title_search: Option<String>,
    pub download_id: Option<String>,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    /// Keep events whose time falls in this day range, counted in the
    /// viewer's days from the application clock; `None` keeps every time.
    pub occurred: Option<TitleHistoryOccurred>,
    /// Who started the event, any-of. Empty keeps every actor kind.
    pub actor_kinds: Vec<scryer_domain::DomainEventActorKind>,
    /// Actor kinds to drop.
    pub exclude_actor_kinds: Vec<scryer_domain::DomainEventActorKind>,
    /// Conditions on each event's title, the ones the catalog takes. Any
    /// condition keeps only events of a catalog title that passes it.
    pub title: crate::TitleCatalogFilter,
    pub group_by_event: bool,
    pub limit: usize,
    pub offset: usize,
}

/// A day range on a history event's time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleHistoryOccurred {
    pub range: TitleCatalogDateRange,
    /// Keep the events outside the range instead.
    pub negate: bool,
    /// Minutes the viewer's clock is ahead of UTC. Days, today included,
    /// start at the viewer's midnight; 0 counts UTC days.
    pub utc_offset_minutes: i32,
}

/// The history conditions a store applies, with relative days already
/// resolved to instants. A read-side view only: nothing recorded or retained
/// changes with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleHistoryConditions {
    /// First instant kept, inclusive.
    pub occurred_from: Option<DateTime<Utc>>,
    /// First instant past the range, exclusive.
    pub occurred_until: Option<DateTime<Utc>>,
    /// Keep the events outside `occurred_from..occurred_until` instead.
    pub occurred_negate: bool,
    pub actor_kinds: Vec<scryer_domain::DomainEventActorKind>,
    pub exclude_actor_kinds: Vec<scryer_domain::DomainEventActorKind>,
}

impl TitleHistoryConditions {
    /// The store conditions of `filter`, with its day range read in the
    /// viewer's days as of `now`.
    pub fn from_filter(filter: &TitleHistoryFilter, now: DateTime<Utc>) -> Self {
        let mut conditions = Self {
            actor_kinds: filter.actor_kinds.clone(),
            exclude_actor_kinds: filter.exclude_actor_kinds.clone(),
            ..Self::default()
        };
        if let Some(occurred) = &filter.occurred {
            // An offset past a day is not a clock; it reads as UTC.
            let offset =
                chrono::FixedOffset::east_opt(occurred.utc_offset_minutes.saturating_mul(60))
                    .unwrap_or(chrono::FixedOffset::east_opt(0).expect("UTC is an offset"));
            let today = now.with_timezone(&offset).date_naive();
            let (first, last) = occurred.range.bounds(today);
            let start_of = |day: chrono::NaiveDate| {
                day.and_time(chrono::NaiveTime::MIN)
                    .and_local_timezone(offset)
                    .single()
                    .map(|start| start.with_timezone(&Utc))
            };
            conditions.occurred_from = first.and_then(start_of);
            conditions.occurred_until = last.and_then(|day| day.succ_opt()).and_then(start_of);
            conditions.occurred_negate = occurred.negate;
        }
        conditions
    }

    /// Whether an event at `occurred_at` by `actor_kind` passes. A record
    /// whose time cannot be read passes no time range and every negated one.
    pub fn matches(
        &self,
        occurred_at: &str,
        actor_kind: Option<scryer_domain::DomainEventActorKind>,
    ) -> bool {
        let actor_kind = actor_kind.unwrap_or(scryer_domain::DomainEventActorKind::System);
        if !self.actor_kinds.is_empty() && !self.actor_kinds.contains(&actor_kind) {
            return false;
        }
        if self.exclude_actor_kinds.contains(&actor_kind) {
            return false;
        }
        if self.occurred_from.is_none() && self.occurred_until.is_none() {
            return true;
        }
        let inside = DateTime::parse_from_rfc3339(occurred_at)
            .map(|at| at.with_timezone(&Utc))
            .is_ok_and(|at| {
                self.occurred_from.is_none_or(|from| at >= from)
                    && self.occurred_until.is_none_or(|until| at < until)
            });
        inside != self.occurred_negate
    }
}

/// One page of title history. It carries no count of the matching records:
/// `has_more` says whether any follow this page.
#[derive(Clone, Debug)]
pub struct TitleHistoryPage {
    pub records: Vec<TitleHistoryRecord>,
    pub has_more: bool,
}

/// Title-history event counts for one trailing time window, aggregated in SQL.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivityWindowCounts {
    pub grabbed: i64,
    pub upgraded: i64,
    pub imported: i64,
    pub import_failed: i64,
    pub download_failed: i64,
}

/// A trailing activity window paired with the window immediately before it, so
/// callers can render a count and its period-over-period delta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DashboardActivityStats {
    pub current: ActivityWindowCounts,
    pub previous: ActivityWindowCounts,
}

/// One library root folder together with the filesystem usage of the volume
/// backing it. Usage is `None` when the filesystem could not be inspected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageRootUsage {
    /// The root folder's own id, which titles record as their root.
    pub root_id: String,
    pub path: String,
    pub library_id: String,
    pub library_name: String,
    pub facet: MediaFacet,
    pub used_bytes: Option<i64>,
    pub total_bytes: Option<i64>,
    /// Why the figures may be another disk's, when the root lies on a share
    /// known to answer that way.
    pub capacity_caveat: Option<crate::CapacityCaveat>,
}

/// A release to block for a title.
///
/// `release_name` is required: acquisition's title guard means a grabbed
/// release always had a name that resolved to its title, so a caller that
/// cannot name the release has nothing to block.
#[derive(Clone, Debug)]
pub struct NewBlocklistEntry {
    pub title_id: String,
    pub release_name: String,
    /// The indexer the release failed on. Empty blocks it on every indexer --
    /// correct when the caller has no stable indexer identity to record.
    pub indexer_id: String,
    /// The torrent's infohash when known; keys the block indexer-independently.
    pub info_hash: Option<String>,
    pub reason: Option<String>,
}

/// A bad-file report to record.
#[derive(Clone, Debug)]
pub struct NewMediaIssue {
    pub library_id: String,
    pub title_id: String,
    pub media_file_id: String,
    pub file_path_snapshot: String,
    pub file_version: String,
    pub content: scryer_domain::BlocklistContentIdentity,
    pub reporter_user_id: String,
    pub reason: scryer_domain::MediaIssueReason,
    pub details: Option<String>,
    pub remediation: scryer_domain::MediaIssueRemediation,
    pub affected_episode_ids: Vec<String>,
    pub affected_series_movie_link_ids: Vec<String>,
}

/// Mark a reported file bad.
pub struct ConfirmMediaIssue<'a> {
    pub issue_id: &'a str,
    /// `None` when a rule confirmed the report.
    pub reviewer_user_id: Option<&'a str>,
    /// A copy of the limit of the API key that confirmed the report.
    pub reviewer_limit: Option<&'a scryer_domain::PermissionSet>,
    /// What the confirmation authorizes.
    pub remediation: scryer_domain::MediaIssueRemediation,
    pub title_id: &'a str,
    pub content: &'a scryer_domain::BlocklistContentIdentity,
    /// The grab the file came from, when known. Its entry gains the content
    /// identity instead of a second entry being written.
    pub release: Option<&'a NewBlocklistEntry>,
    pub reason: &'a str,
    /// Whether the import gate refuses this content for the title. False for
    /// a wrong-content report, whose content may be right elsewhere.
    pub blocks_imports: bool,
    pub recycle_fingerprint: Option<&'a str>,
    /// The title's files whose content matches. Each is stamped.
    pub matching_media_file_ids: &'a [String],
}

/// A report whose bad-file mark was taken off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnmarkedMediaIssue {
    pub issue_id: String,
    pub library_id: String,
    pub title_id: String,
}

/// An operator-confirmed recycle to resume after a restart.
#[derive(Clone, Debug)]
pub struct MediaIssueRecycleIntent {
    pub issue_id: String,
    pub actor_id: String,
    /// The stored copy of the confirming API key's limit, if any.
    pub actor_limit: Option<scryer_domain::PermissionSet>,
    pub preview_fingerprint: String,
}

/// The key of one blocklist row, as a search-time exclusion reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocklistMatch {
    /// Empty blocks the name on every indexer.
    pub indexer_id: String,
    pub normalized_release_name: String,
    pub info_hash: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchMode {
    Interactive,
    Auto,
}

/// Per-indexer routing entry resolved from the `indexer.routing:<scope>` setting.
#[derive(Clone, Debug)]
pub struct IndexerRoutingEntry {
    pub enabled: bool,
    pub categories: Vec<String>,
    pub priority: i64,
}

/// Per-indexer routing plan for a given facet scope.
/// When `Some`, indexers not in the map use default behavior; indexers
/// with `enabled: false` are skipped entirely for this scope.
#[derive(Clone, Debug)]
pub struct IndexerRoutingPlan {
    pub entries: std::collections::HashMap<String, IndexerRoutingEntry>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexerSearchEligibility {
    Eligible,
    ExcludedBySearchRestriction,
    DisabledForScope,
}

pub fn indexer_search_eligibility(
    routing: Option<&IndexerRoutingPlan>,
    search_restriction: Option<&std::collections::HashSet<String>>,
    indexer_id: &str,
) -> IndexerSearchEligibility {
    if search_restriction.is_some_and(|allowed| !allowed.contains(indexer_id)) {
        return IndexerSearchEligibility::ExcludedBySearchRestriction;
    }
    if routing
        .and_then(|plan| plan.entries.get(indexer_id))
        .is_some_and(|entry| !entry.enabled)
    {
        return IndexerSearchEligibility::DisabledForScope;
    }
    IndexerSearchEligibility::Eligible
}

#[derive(Clone)]
pub struct DownloadClientAddRequest {
    pub title: Title,
    /// The facet this grab was searched and validated as, when it differs
    /// from the owning title's facet — a series-movie grab is movie-faceted
    /// while `title` is the owning series. Category gates must compare
    /// against this; `None` means the owner facet is the search facet.
    pub search_facet: Option<MediaFacet>,
    pub purpose: DownloadSubmissionPurpose,
    /// Canonical identity allocated before submitting this concrete mutation.
    pub download_id: Option<scryer_domain::download_identity::DownloadId>,
    pub source_hint: Option<String>,
    pub staged_nzb: Option<StagedNzbRef>,
    pub resolved_download_artifact: Option<ResolvedDownloadArtifact>,
    pub source_kind: Option<DownloadSourceKind>,
    pub source_title: Option<String>,
    pub source_password: Option<String>,
    pub category: Option<String>,
    pub queue_priority: Option<String>,
    pub download_directory: Option<String>,
    pub release_title: Option<String>,
    pub indexer_name: Option<String>,
    pub indexer_id: Option<String>,
    pub info_hash_hint: Option<String>,
    pub seed_goal_ratio: Option<f64>,
    pub seed_goal_seconds: Option<i64>,
    /// The resolved seeding profile never lets the torrent be removed. Set by
    /// the router beside the goals; `false` when no profile resolved. Host
    /// side only: it is not sent to plugin download clients.
    pub seed_never_remove: bool,
    /// Tracker-declared minimums carried by the release (`minimum_seed_ratio` /
    /// `minimum_seed_time_minutes` and the season-pack twins in the indexer
    /// `extra` map). The grab-time resolver clamps profile goals up to these
    /// when the profile honors tracker minimums; `None` means the release
    /// carried none, or the construction site has no release object.
    pub tracker_min_seed_ratio: Option<f64>,
    pub tracker_min_seed_time_minutes: Option<i64>,
    pub season_pack_seed_ratio: Option<f64>,
    pub season_pack_seed_time_minutes: Option<i64>,
    pub is_recent: Option<bool>,
    pub season_pack: Option<bool>,
    /// Download client the operator picked for this one grab.
    ///
    /// The router normally derives the client from the indexer mapping and the
    /// title's routing scope; an unlinked interactive grab (D8/D16) has no
    /// title to route by, so the operator names the client instead and it wins
    /// over both. `None` everywhere else, which leaves routing untouched.
    pub pinned_download_client_id: Option<String>,
    /// The complete HTTP-family source block for an `HttpResource` grab:
    /// the resolved release, the host selection derived from the quality
    /// profile and language settings, and the output policy. Built at
    /// submission; `None` for every other protocol family.
    pub http: Option<scryer_plugin_sdk::PluginHttpDownloadSource>,
}

impl std::fmt::Debug for DownloadClientAddRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadClientAddRequest")
            .field("download_id", &self.download_id)
            .field("source_kind", &self.source_kind)
            .field("password_candidates", &self.password_candidates())
            .finish_non_exhaustive()
    }
}

impl DownloadClientAddRequest {
    // Torrent labels commonly use "localized / original / season", not the
    // legacy NZB "name / password" convention. Keep explicit password markers.
    fn allow_slash_password(&self) -> bool {
        !matches!(
            self.source_kind,
            Some(DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri)
        ) && !matches!(
            self.resolved_download_artifact,
            Some(
                ResolvedDownloadArtifact::TorrentFile { .. }
                    | ResolvedDownloadArtifact::Magnet { .. }
            )
        )
    }

    pub fn source_title_without_password(&self) -> Option<String> {
        self.source_title.as_deref().map(|name| {
            crate::import::archive_passwords::release_name_without_password_with_slash(
                name,
                self.allow_slash_password(),
            )
            .to_string()
        })
    }

    pub fn release_title_without_password(&self) -> Option<String> {
        self.release_title.as_deref().map(|name| {
            crate::import::archive_passwords::release_name_without_password_with_slash(
                name,
                self.allow_slash_password(),
            )
            .to_string()
        })
    }

    /// Release-specific candidates only. Plugin-wide settings never enter this path.
    pub fn password_candidates(&self) -> DownloadPasswordCandidates {
        let mut candidates = self
            .staged_nzb
            .as_ref()
            .map_or_default(|staged| staged.password_candidates.clone());
        if let Some(ResolvedDownloadArtifact::Nzb {
            password_candidates,
            ..
        }) = &self.resolved_download_artifact
        {
            candidates.extend(password_candidates.iter().map(String::as_str));
        }
        if let Some(password) = self
            .source_password
            .as_deref()
            .filter(|password| !crate::helpers::is_password_protection_marker(password))
        {
            candidates.push(password);
        }
        for name in [self.source_title.as_deref(), self.release_title.as_deref()]
            .into_iter()
            .flatten()
        {
            if let Some(password) =
                crate::import::archive_passwords::release_name_password_with_slash(
                    name,
                    self.allow_slash_password(),
                )
            {
                candidates.push(&password);
            }
        }
        candidates
    }

    pub fn from_legacy(
        title: &Title,
        source_hint: Option<String>,
        source_kind: Option<DownloadSourceKind>,
        source_title: Option<String>,
        source_password: Option<String>,
        category: Option<String>,
    ) -> Self {
        Self {
            title: title.clone(),
            search_facet: None,
            purpose: DownloadSubmissionPurpose::Standard,
            download_id: None,
            source_hint,
            staged_nzb: None,
            resolved_download_artifact: None,
            source_kind,
            source_title,
            source_password,
            category,
            queue_priority: None,
            download_directory: None,
            release_title: None,
            indexer_name: None,
            indexer_id: None,
            info_hash_hint: None,
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
            http: None,
        }
    }
}

/// The bytes of a resolved torrent or NZB. Submission, routing and client
/// failover each keep their own request, so a clone shares the one buffer.
pub type ArtifactBytes = bytes::Bytes;

#[derive(Clone)]
pub enum ResolvedDownloadArtifact {
    Nzb {
        password_candidates: DownloadPasswordCandidates,
        bytes: ArtifactBytes,
        file_name: Option<String>,
        content_type: Option<String>,
    },
    Magnet {
        uri: String,
        info_hash_hint: Option<String>,
    },
    TorrentFile {
        bytes: ArtifactBytes,
        file_name: Option<String>,
        content_type: Option<String>,
        info_hash_hint: Option<String>,
    },
}

impl std::fmt::Debug for ResolvedDownloadArtifact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Nzb {
                bytes,
                password_candidates,
                ..
            } => f
                .debug_struct("Nzb")
                .field("byte_count", &bytes.len())
                .field("password_candidates", password_candidates)
                .finish_non_exhaustive(),
            Self::Magnet { .. } => f.debug_struct("Magnet").finish_non_exhaustive(),
            Self::TorrentFile { bytes, .. } => f
                .debug_struct("TorrentFile")
                .field("byte_count", &bytes.len())
                .finish_non_exhaustive(),
        }
    }
}

/// Whether a single remote retry was acknowledged; uncertain dispatches require reconciliation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DownloadClientRetryOutcome {
    Accepted { item_id: String },
    Refused,
    Uncertain,
}

/// Ordered literal secrets; persistence owners must encrypt their serialization.
#[derive(Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct DownloadPasswordCandidates(Vec<String>);

impl std::fmt::Debug for DownloadPasswordCandidates {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadPasswordCandidates")
            .field("count", &self.0.len())
            .finish()
    }
}

impl DownloadPasswordCandidates {
    pub fn push(&mut self, value: &str) {
        if !value.is_empty() && !self.0.iter().any(|existing| existing == value) {
            self.0.push(value.to_string());
        }
    }
    pub fn extend<'a>(&mut self, values: impl IntoIterator<Item = &'a str>) {
        for value in values {
            self.push(value);
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.iter()
    }
    pub fn first(&self) -> Option<&str> {
        self.0.first().map(String::as_str)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The indexer-owned context used to turn a release source into a submission
/// artifact.  It deliberately carries no download-client selection: the same
/// resolved bytes or magnet may be submitted to more than one client when a
/// client fails over.
#[derive(Clone, Debug)]
pub struct IndexerArtifactResolutionRequest {
    pub indexer_id: Option<String>,
    pub source_url: String,
    pub source_kind: Option<DownloadSourceKind>,
    pub info_hash_hint: Option<String>,
    pub title_id: Option<String>,
    pub search_facet: Option<MediaFacet>,
    pub cancellation: tokio_util::sync::CancellationToken,
}

/// A prepared indexer source.  NZBs remain staged rather than being copied
/// into an in-memory resolver result, so one acquisition attempt owns a
/// bounded, cleanable file across download-client failover.
pub trait IndexerArtifactLease: Send + Sync {
    fn staged_nzb(&self) -> &StagedNzbRef;
}

pub enum PreparedIndexerArtifact {
    /// Held by the canonical acquisition operation until a download client
    /// accepts or rejects the staged source.
    StagedNzb(Box<dyn IndexerArtifactLease>),
    Resolved(ResolvedDownloadArtifact),
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DownloadClientStatus {
    pub version: Option<String>,
    pub is_localhost: Option<bool>,
    pub remote_output_roots: Vec<String>,
    pub removes_completed_downloads: Option<bool>,
    pub sorting_mode: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct DownloadClientMarkImportedRequest {
    pub client_item_id: String,
    pub info_hash: Option<String>,
    pub title_id: Option<String>,
    pub title_name: Option<String>,
    pub category: Option<String>,
    pub imported_path: Option<String>,
    pub download_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerDownloadClientMappingCatalog {
    pub clients: Vec<IndexerDownloadClientMappingClient>,
    pub indexers: Vec<IndexerDownloadClientMappingIndexer>,
    pub provider_compatibility: Vec<IndexerDownloadClientProviderCompatibility>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerDownloadClientMappingClient {
    pub id: String,
    pub name: String,
    pub client_type: String,
    pub is_enabled: bool,
    pub health_status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerDownloadClientMappingIndexer {
    pub id: String,
    pub name: String,
    pub download_client_id: Option<String>,
    pub protocol_families: Vec<String>,
    pub supports_mapping: bool,
    pub compatible_client_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerDownloadClientProviderCompatibility {
    pub provider_type: String,
    pub protocol_families: Vec<String>,
    pub supports_mapping: bool,
    pub compatible_client_ids: Vec<String>,
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use std::{
        collections::{HashMap, HashSet},
        fs,
        path::Path,
    };

    use super::{
        ClientJobLocator, IndexerRoutingEntry, IndexerRoutingPlan, IndexerSearchEligibility,
        MediaFacet, RecordedFacet, indexer_search_eligibility,
    };

    fn orphan_stub_submission() -> super::DownloadSubmission {
        super::DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: String::new(),
            facet: String::new(),
            download_client_id: Some("client-a".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "job-a".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: None,
            info_hash: None,
            release_size_bytes: None,
            release_listing_json: None,
            request_signature: None,
            purpose: super::DownloadSubmissionPurpose::Standard,
            scope: super::SubmissionScope::Orphan,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn a_submission_recorded_without_a_facet_names_none() {
        let mut submission = orphan_stub_submission();
        assert_eq!(submission.recorded_facet(), RecordedFacet::Missing);
        submission.facet = "series".to_string();
        assert_eq!(
            submission.recorded_facet(),
            RecordedFacet::Known(MediaFacet::Series)
        );
    }

    #[test]
    fn a_recorded_facet_reads_only_its_exact_text_and_keeps_any_other() {
        for (text, facet) in [
            ("movie", MediaFacet::Movie),
            ("series", MediaFacet::Series),
            ("anime", MediaFacet::Anime),
        ] {
            let recorded = RecordedFacet::from_stored(Some(text.to_string()));
            assert_eq!(recorded.is_movie(), facet == MediaFacet::Movie, "{text}");
            assert_eq!(recorded, RecordedFacet::from(&facet));
            assert_eq!(recorded.as_stored(), Some(text));
        }

        let missing = RecordedFacet::from_stored(None);
        assert_eq!(missing, RecordedFacet::Missing);
        assert_eq!(missing.as_stored(), None);
        assert!(!missing.is_movie());

        for text in ["audiobook", "", " ", "Movie", " movie", "tv"] {
            let recorded = RecordedFacet::from_stored(Some(text.to_string()));
            assert_eq!(recorded, RecordedFacet::Unreadable(text.to_string()));
            assert_eq!(recorded.as_stored(), Some(text));
            assert_eq!(recorded.to_stored().as_deref(), Some(text));
            assert!(!recorded.is_movie(), "{text:?} is not taken for a movie");
        }
    }

    #[test]
    fn a_submission_of_an_unknown_facet_keeps_its_text() {
        let submission = super::DownloadSubmission {
            facet: "audiobook".to_string(),
            ..orphan_stub_submission()
        };
        assert_eq!(
            submission.recorded_facet(),
            RecordedFacet::Unreadable("audiobook".to_string())
        );
        assert_eq!(submission.recorded_facet().as_stored(), Some("audiobook"));
    }

    #[test]
    fn a_submission_carrying_only_a_listing_snapshot_is_not_an_observation_stub() {
        assert!(orphan_stub_submission().is_observation_stub());
        let with_listing = super::DownloadSubmission {
            release_listing_json: Some(r#"{"votes":{"up":1}}"#.to_string()),
            ..orphan_stub_submission()
        };
        assert!(!with_listing.is_observation_stub());
    }

    fn routing_entry(enabled: bool) -> IndexerRoutingEntry {
        IndexerRoutingEntry {
            enabled,
            categories: Vec::new(),
            priority: 0,
        }
    }

    #[test]
    fn search_restriction_is_distinct_from_scope_routing() {
        let plan = IndexerRoutingPlan {
            entries: HashMap::from([
                ("world".to_string(), routing_entry(true)),
                ("c411".to_string(), routing_entry(true)),
                ("parent".to_string(), routing_entry(false)),
            ]),
        };
        let c411_only = HashSet::from(["c411".to_string()]);

        assert_eq!(
            indexer_search_eligibility(Some(&plan), Some(&c411_only), "c411"),
            IndexerSearchEligibility::Eligible
        );
        assert_eq!(
            indexer_search_eligibility(Some(&plan), Some(&c411_only), "world"),
            IndexerSearchEligibility::ExcludedBySearchRestriction
        );
        assert_eq!(
            indexer_search_eligibility(Some(&plan), Some(&c411_only), "parent"),
            IndexerSearchEligibility::ExcludedBySearchRestriction
        );
        assert!(plan.entries["world"].enabled);
        assert!(plan.entries["c411"].enabled);
        assert!(!plan.entries["parent"].enabled);
    }

    #[test]
    fn selected_scope_disabled_and_default_routed_indexers_are_distinct() {
        let disabled_plan = IndexerRoutingPlan {
            entries: HashMap::from([("parent".to_string(), routing_entry(false))]),
        };
        let parent_only = HashSet::from(["parent".to_string()]);
        assert_eq!(
            indexer_search_eligibility(Some(&disabled_plan), Some(&parent_only), "parent"),
            IndexerSearchEligibility::DisabledForScope
        );
        let default_plan = IndexerRoutingPlan {
            entries: HashMap::new(),
        };
        let new_indexer_only = HashSet::from(["new-indexer".to_string()]);
        assert_eq!(
            indexer_search_eligibility(Some(&default_plan), Some(&new_indexer_only), "new-indexer"),
            IndexerSearchEligibility::Eligible
        );
    }

    #[test]
    fn client_job_locator_new_normalizes_locator_values() {
        let client_config_id = Some("  config-1  ");
        let client_type = "  SABnzbd  ";
        let native_item_id = "  nzo-123  ";

        let locator = ClientJobLocator::new(client_config_id, client_type, native_item_id);
        assert_eq!(locator.client_id.as_deref(), Some("config-1"));
        assert_eq!(locator.client_type, "sabnzbd");
        assert_eq!(locator.item_id, "nzo-123");

        assert_eq!(
            ClientJobLocator::new(Some("  \t "), " NZBGet ", " 10010 ").client_id,
            None
        );
    }

    #[test]
    fn canonical_download_identity_source_guard() {
        // Keep all forbidden patterns here; add future retired identity machinery to this list.
        let forbidden = [
            (
                "global identity-state key selection",
                "download_identity_state_",
                "is_global",
            ),
            ("retired source identity type", "Download", "SourceIdentity"),
            (
                "tuple submission conflict target",
                "ON CONFLICT(",
                "download_client_id",
            ),
        ];
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("application crate lives below the workspace root");
        let mut files = fs::read_dir(workspace_root.join("crates"))
            .expect("crates directory should be readable")
            .map(|entry| {
                entry
                    .expect("crate directory entry should be readable")
                    .path()
                    .join("src")
            })
            .filter(|path| path.is_dir())
            .collect::<Vec<_>>();
        while let Some(path) = files.pop() {
            for entry in fs::read_dir(&path).expect("source tree should be readable") {
                let entry = entry.expect("source tree entry should be readable");
                let path = entry.path();
                if path.is_dir() {
                    files.push(path);
                    continue;
                }
                if path.extension().is_none_or(|extension| extension != "rs")
                    || path.file_name().is_some_and(|name| name == "migrations.rs")
                    || path
                        .components()
                        .any(|component| component.as_os_str() == "migrations")
                {
                    continue;
                }
                let source = fs::read_to_string(&path).expect("Rust source should be readable");
                for (description, first, second) in forbidden {
                    let pattern = format!("{first}{second}");
                    assert!(
                        !source.contains(&pattern),
                        "{description} reappeared in {}",
                        path.display()
                    );
                }
            }
        }
    }
}
