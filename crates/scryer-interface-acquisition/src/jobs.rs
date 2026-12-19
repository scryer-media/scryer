use async_graphql::{Context, ID, Object, Result as GqlResult};
use scryer_application::AppError;

use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::mappers::from_job_run;
use scryer_interface_media::types::{IntoApplication, JobKeyValue, JobRunPayload};

#[derive(Default)]
pub struct JobMutations;

#[Object]
impl JobMutations {
    /// Start the configured background job, or a scheduled script when the key is
    /// `CUSTOM_JOB`, and return its accepted run snapshot.
    async fn trigger_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Job key identifying the server-side job to start.")] job_key: JobKeyValue,
        #[graphql(
            desc = "Scheduled script to run; required with `CUSTOM_JOB` and rejected with any other key."
        )]
        custom_job_id: Option<ID>,
    ) -> GqlResult<JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = match (job_key, custom_job_id) {
            (JobKeyValue::CustomJob, Some(custom_job_id)) => {
                app.trigger_custom_job(&actor, custom_job_id.as_str()).await
            }
            (JobKeyValue::CustomJob, None) => Err(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_CUSTOM_JOB_ID_REQUIRED,
                "customJobId is required for CUSTOM_JOB",
            )),
            (_, Some(_)) => Err(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_CUSTOM_JOB_ID_UNEXPECTED,
                "customJobId is only accepted with CUSTOM_JOB",
            )),
            (job_key, None) => app.trigger_job(&actor, job_key.into_application()).await,
        }
        .map_err(to_gql_error)?;
        Ok(from_job_run(run))
    }

    /// Ask an active run to stop. The run moves to `CANCELLING` and ends when its
    /// work reaches a safe point. Allowed for the run's owner and for users who
    /// manage system settings.
    async fn cancel_job_run(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Id of the active run.")] id: ID,
    ) -> GqlResult<JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = app
            .cancel_job_run(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(from_job_run(run))
    }

    /// Pause an active run whose controls say it can be paused. Allowed for the
    /// run's owner and for users who manage system settings.
    async fn pause_job_run(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Id of the active run.")] id: ID,
    ) -> GqlResult<JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = app
            .pause_job_run(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(from_job_run(run))
    }

    /// Resume a paused run. Allowed for the run's owner and for users who manage
    /// system settings.
    async fn resume_job_run(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Id of the paused run.")] id: ID,
    ) -> GqlResult<JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = app
            .resume_job_run(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(from_job_run(run))
    }

    /// Dismiss failed runs, so `failedJobRuns` leaves them out; they stay in the
    /// job history. A system settings manager may dismiss any, anyone else their
    /// own. Other ids change nothing. Returns how many runs were dismissed.
    async fn dismiss_failed_job_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Ids of the failed runs.")] ids: Vec<ID>,
    ) -> GqlResult<i32> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let ids: Vec<String> = ids.into_iter().map(|id| id.to_string()).collect();
        let dismissed = app
            .dismiss_failed_job_runs(&actor, &ids)
            .await
            .map_err(to_gql_error)?;
        Ok(i32::try_from(dismissed).unwrap_or(i32::MAX))
    }
}
