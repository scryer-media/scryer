//! Grabs that run in the background.
//!
//! A grab waits on the indexer to hand over the release and on the download
//! client to accept it, and either can take a long time. `startGrab` records a
//! job and returns at once; the grab itself is the same code the synchronous
//! mutations run, and its payload or refusal is read back with `grabJobResult`
//! once the job has finished.

use crate::resolve::*;
use async_graphql::{Context, ID, InputObject, Object, OneofObject, Result as GqlResult};

use scryer_interface_media::grab_results::remember_grab_result;
use scryer_interface_media::types::*;

use crate::wanted::{StandbyConflictIdentityInput, StandbyQueueChoiceValue};

#[derive(Default)]
pub struct GrabMutations;

/// A signed candidate queued with an operator-selected client and category.
#[derive(InputObject)]
pub struct GrabIndexerSearchAssignmentInput {
    /// Signed candidate token and submission options; the token supplies the release identity.
    pub input: QueueDownloadInput,
    /// Operator-selected client and optional category override.
    pub routing: IndexerGrabSelectionInput,
    /// Whether this release replaces existing owned media.
    pub replacement: bool,
}

/// A saved standby candidate to queue.
#[derive(InputObject)]
pub struct GrabStandbyReleaseInput {
    /// The saved standby candidate to queue.
    pub id: ID,
    /// What to do about downloads of this title that are already running.
    #[graphql(default_with = "StandbyQueueChoiceValue::Check")]
    pub choice: StandbyQueueChoiceValue,
    /// The conflicts the operator saw and confirmed; any other running download is listed again instead.
    #[graphql(default)]
    pub confirmed: Vec<StandbyConflictIdentityInput>,
}

/// The grab to run. Each choice takes what the matching synchronous mutation takes.
#[derive(OneofObject)]
pub enum StartGrabInput {
    /// As `queueExistingTitleDownload`.
    Existing(QueueDownloadInput),
    /// As `queueReplacementRelease`.
    Replacement(QueueDownloadInput),
    /// As `queueIndexerSearchAssignment`.
    IndexerSearchAssignment(GrabIndexerSearchAssignmentInput),
    /// As `queueUnlinkedRelease`.
    Unlinked(QueueUnlinkedReleaseInput),
    /// As `queueStandbyRelease`.
    Standby(GrabStandbyReleaseInput),
    /// As `forceGrabPendingRelease`: the pending-release identity to grab.
    Pending(ID),
}

impl StartGrabInput {
    fn kind(&self) -> &'static str {
        match self {
            Self::Existing(_) => "existing",
            Self::Replacement(_) => "replacement",
            Self::IndexerSearchAssignment(_) => "indexer_search_assignment",
            Self::Unlinked(_) => "unlinked",
            Self::Standby(_) => "standby",
            Self::Pending(_) => "pending",
        }
    }
}

#[Object]
impl GrabMutations {
    /// Start a grab in the background and return its job at once.
    /// The grab runs exactly as the matching synchronous mutation does, and
    /// `grabJobResult` returns that mutation's payload or error once the job
    /// has finished.
    async fn start_grab(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The one grab to run.")] input: StartGrabInput,
    ) -> GqlResult<StartGrabPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let kind = input.kind();
        let job_app = app.clone();
        let job_actor = actor.clone();
        let run = app
            .start_grab_job(&actor, kind, move |run_id| async move {
                let result = run_grab(&job_app, &job_actor, input).await;
                let report = grab_job_report(&result);
                // Held before the job run is finished, so the outcome is there
                // to read as soon as the operator is told the grab is over.
                remember_grab_result(&run_id, &job_actor.id, result);
                report
            })
            .await
            .map_err(to_gql_error)?;
        Ok(StartGrabPayload {
            job_run: scryer_interface_media::mappers::from_job_run(run),
        })
    }
}
