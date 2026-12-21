//! What a subtitle sync aligns against, shared by the sync engine and its
//! stand-in for builds without media analysis.

use std::path::PathBuf;

/// A subtitle the sync engine aligns against instead of, or after, the audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncReference {
    /// Another subtitle file of the same video.
    File(PathBuf),
    /// The video's own text subtitle track: the `ordinal`-th subtitle track
    /// of a Matroska file, counted from 0.
    Embedded { ordinal: usize },
}

/// The audio track to align against, as the catalog describes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncAudioTrack {
    pub language: String,
    pub codec: Option<String>,
    pub profile: Option<String>,
}

/// Everything a sync aligns against beyond the subtitle itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncTargets {
    pub reference: Option<SyncReference>,
    /// `None` lets the engine take the default audio track.
    pub audio: Option<SyncAudioTrack>,
}

/// A sync that was worked out but not written: the result, and the
/// re-timed subtitle when the engine produced one.
#[derive(Debug, Clone)]
pub struct SyncPreview {
    pub result: super::sync::SyncResult,
    pub rewritten: Option<Vec<u8>>,
}
