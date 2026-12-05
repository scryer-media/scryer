//! Transcoding settings: the pause switch and the weekly windows transcoding
//! is allowed to run in. Nothing runs a transcode yet; the settings are
//! stored and the allowance is reported for display.

pub mod refusal;
pub mod schedule;
mod settings;
pub mod worker_logs;
pub mod workers;

pub use settings::{
    TRANSCODE_PAUSED_KEY, TRANSCODE_SCHEDULE_KEY, TranscodeSettings, TranscodeSettingsState,
    UpdateTranscodeSettings,
};
