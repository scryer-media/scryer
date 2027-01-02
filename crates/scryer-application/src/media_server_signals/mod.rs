//! Media-server watch signals.
//!
//! A provider-neutral store of *who watched what*, kept alongside
//! [`crate::media_servers`] rather than inside it: connections are
//! configuration, signals are observations, and only the observations are
//! policy input.
//!
//! # Shape
//!
//! * [`sync`] — the scheduled sweep: connections → participants → adapter read
//!   → mapping → atomic per-participant replace → per-connection state.
//! * [`mapping`] — pure provider-item → Scryer-subject resolution.
//!
//! The provider HTTP details are not here at all. They live behind
//! [`crate::ports::MediaServerSignalSource`], which is implemented once in
//! infrastructure and dispatches on the connection's provider, so this module
//! never learns what a Jellyfin URL looks like.
//!
//! # Scope of this wave
//!
//! Jellyfin, Emby, and Plex; movies and episodes only, no show-level rollups,
//! and no consent surface: played state is read with the connection's stored
//! admin credential, which counts as `server_admin` visibility.
//! Each provider is an adapter arm, not a redesign.
//!
//! * [`watched_identities`] — what each viewer finished, by metadata-source
//!   id, for titles Scryer does not hold.
//! * [`reasons`] — the stable codes stored beside an incomplete sweep's
//!   sentence.
//!
//! # What is not here
//!
//! No lifecycle-rule facts and no GraphQL. The signals are collected and
//! stored here; the fact-snapshot builder that turns them into rule facts lives
//! in [`crate::lifecycle_rules::facts`] and reaches them only through the two
//! batched, title-keyed reads on
//! [`crate::ports::MediaServerSignalRepository`].

pub mod mapping;
pub mod reasons;
pub mod sync;
pub mod watched_identities;

pub use mapping::{
    EpisodeExternalIdIndex, EpisodeNumberIndex, MappedSignalSubject, SIGNAL_EXTERNAL_ID_SOURCES,
    ScryerLibraryPaths, TitleExternalIdIndex, is_foreign_item, resolve_episode,
    resolve_episode_by_external_id, resolve_subject, resolve_subject_with_episode_ids,
    resolve_title,
};
pub use sync::{
    MediaServerSignalSyncReport, MediaServerSignalSyncStatus, SIGNAL_SYNC_PROVIDERS,
    log_signal_sync_report, new_signal_id, signal_sync_summary,
};
pub use watched_identities::{
    StoredWatchedIdentity, WATCHED_IDENTITY_RETENTION_DAYS, WatchedDiscoveryIdentities,
    WatchedIdentity, WatchedIdentityKey, WatchedIdentitySource, WatchedMediaKind,
    changed_watched_identities, watched_identities,
};
