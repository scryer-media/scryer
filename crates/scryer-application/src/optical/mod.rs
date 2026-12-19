//! Optical import policy and navigation inspection.

mod access;
#[cfg(feature = "runtime-media-analysis")]
mod episodes;
pub mod folder;
#[cfg(feature = "runtime-media-analysis")]
mod inspection;
pub mod inventory;
mod keys;
#[cfg(feature = "runtime-media-analysis")]
mod navigation;
mod placement;
mod read;
mod records;
pub mod refusal;
pub mod settings;
#[cfg(feature = "runtime-media-analysis")]
pub mod titles;

use std::time::Duration;

pub use access::{
    OpticalDiscTitlePage, OpticalImportPage, OpticalImportsFilter, OpticalWorkerReading,
    OpticalWorkerView, optical_attention_facts, optical_readers_tried,
};
pub use keys::{OpticalKeyFileView, valid_key_file_name};
pub use scryer_domain::{OpticalReadReport, OpticalReaderKind, OpticalReaderTried};

/// The import records of read discs name this as their source system and
/// their download client type.
pub const OPTICAL_SOURCE_SYSTEM: &str = "optical";

/// What every navigation job's id starts with, followed by a UUID.
pub const NAVIGATION_JOB_PREFIX: &str = "optical-nav-";

/// How long a navigation pass may run, from the grant to its last upload.
/// The only bound on it: the link waits for the worker without one.
pub const NAVIGATION_DEADLINE: Duration = Duration::from_secs(600);

/// An optical import whose state changed, with what decides who may see
/// it: the library it imports into, or before that its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalImportChanged {
    pub id: String,
    pub library_id: Option<String>,
    pub created_by: String,
}

/// A fresh navigation job id.
pub fn navigation_job_id() -> String {
    format!("{NAVIGATION_JOB_PREFIX}{}", uuid::Uuid::new_v4())
}

/// Whether `job_id` names a navigation job: [`NAVIGATION_JOB_PREFIX`] and a
/// UUID.
pub fn is_navigation_job(job_id: &str) -> bool {
    job_id
        .strip_prefix(NAVIGATION_JOB_PREFIX)
        .is_some_and(|rest| uuid::Uuid::try_parse(rest).is_ok())
}

#[cfg(test)]
mod tests {
    #[test]
    fn navigation_job_ids_are_recognised_exactly() {
        assert!(super::is_navigation_job(&super::navigation_job_id()));
        assert!(!super::is_navigation_job("optical-nav-"));
        assert!(!super::is_navigation_job("optical-nav-../job"));
        assert!(!super::is_navigation_job(&uuid::Uuid::new_v4().to_string()));
    }
}

#[cfg(feature = "runtime-media-analysis")]
pub use navigation::{NavigationProbe, probe_navigation_blocking};
