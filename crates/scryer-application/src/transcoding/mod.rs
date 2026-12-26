//! Transcoding: the pause switch and the weekly windows transcoding is
//! allowed to run in, the remote workers, and the transcode jobs.

pub mod availability;
pub mod compare;
pub mod content;
pub mod driven;
pub mod jobs;
pub mod local_network;
pub mod record;
pub mod refusal;
pub mod schedule;
mod settings;
pub mod tuning;
pub mod worker_logs;
pub mod worker_schedule;
pub mod workers;

// Executors other than workers, and storage mappings for all of them.
pub mod executors;
pub mod local_ffmpeg;
pub mod local_worker;
pub mod ssh_hosts;
pub mod ssh_workers;
pub mod started_workers;
pub mod storage_mappings;
pub mod threads;
pub mod trials;

pub use settings::{
    TRANSCODE_PAUSED_KEY, TRANSCODE_SCHEDULE_KEY, TranscodeSettings, TranscodeSettingsState,
};
