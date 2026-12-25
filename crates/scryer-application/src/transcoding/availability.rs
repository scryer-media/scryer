//! Whether this instance may transcode at all.
//!
//! The host that runs Scryer can turn transcoding off for the whole instance
//! with [`DISABLE_TRANSCODING_ENV`], read once at startup. Nothing saved in
//! Scryer overrides it: while it is off, no transcoding work runs, every entry
//! point that would start, resume or set up transcoding is refused with
//! [`refusal::AvailabilityReason::DisabledByEnvironment`], and everything that only reads,
//! stops or removes still works. Nothing the user has is changed by it.

use crate::{AppError, AppResult, AppUseCase};

/// The variable the host sets to turn transcoding off.
pub const DISABLE_TRANSCODING_ENV: &str = "SCRYER_DISABLE_TRANSCODING";

/// Stable names for the conditions this switch refuses on.
pub mod refusal {
    crate::reason_codes! {
        /// What the switch that turns transcoding off refuses on.
        pub enum AvailabilityReason {
            /// Transcoding is turned off for this instance by the environment of the
            /// process that runs it.
            DisabledByEnvironment => "TRANSCODE_DISABLED_BY_ENVIRONMENT",
        }
    }
}

/// The sentence a refusal carries beside its code.
const DISABLED_MESSAGE: &str = "Transcoding is turned off on this server by its host (SCRYER_DISABLE_TRANSCODING), so nothing can be transcoded, queued or set up for transcoding here.";

impl AppUseCase {
    /// Whether the host turned transcoding off for this instance.
    pub fn transcoding_disabled_by_environment(&self) -> bool {
        self.runtime.environment.transcoding_disabled_by_environment
    }

    /// Whether transcoding is on: the host did not turn it off, and it is
    /// not among the subsystems an administrator turned off in Settings →
    /// General. That switch otherwise changes only what the web app offers;
    /// what reads it here is the server work that exists only to let new
    /// workers in, which is pairing and announcing Scryer on the local
    /// network. Workers, jobs and everything already set up do not.
    pub async fn transcoding_turned_on(&self) -> AppResult<bool> {
        Ok(!self.transcoding_disabled_by_environment()
            && !self
                .hidden_subsystems()
                .await?
                .contains(&crate::Subsystem::Transcoding))
    }

    /// Refuse when the host turned transcoding off. Every entry point that
    /// starts, resumes or sets up transcoding calls this after its own
    /// permission check, so a caller without permission still gets that
    /// refusal first.
    pub(crate) fn ensure_transcoding_allowed(&self) -> AppResult<()> {
        if self.transcoding_disabled_by_environment() {
            return Err(transcoding_disabled_refusal());
        }
        Ok(())
    }
}

/// The refusal for an entry point that cannot run while the host turned
/// transcoding off.
pub(crate) fn transcoding_disabled_refusal() -> AppError {
    AppError::validation_refused(
        refusal::AvailabilityReason::DisabledByEnvironment.code(),
        DISABLED_MESSAGE,
    )
}
