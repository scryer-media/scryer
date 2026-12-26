use crate::wanted::*;
use graphql_turbo::{ID, Result as GqlResult};
use scryer_application::{AppUseCase, WantedSearchOutcome};
use scryer_domain::User;
use scryer_interface_core::to_gql_error;
use scryer_interface_media::types::*;

/// Shared builder for the media-request approval search outcome. The convergence
/// cutover removed the per-item `trigger*WantedSearch` mutations (the convergence
/// cursor and `triggerAcquisitionSearch` own search now), but the media-request
/// approval flow still reports its post-approval search via this payload.

pub(crate) fn wanted_search_payload(outcome: WantedSearchOutcome) -> WantedSearchPayload {
    WantedSearchPayload {
        queued_count: outcome.queued_count as i32,
        skipped_in_progress_count: outcome.skipped_in_progress_count as i32,
    }
}

/// Queue a saved standby candidate, confirming title-wide conflicts first.

pub(crate) async fn queue_standby_release(
    app: &AppUseCase,
    actor: &User,
    id: ID,
    choice: StandbyQueueChoiceValue,
    confirmed: Vec<StandbyConflictIdentityInput>,
) -> GqlResult<QueueStandbyReleasePayload> {
    let choice = match choice {
        StandbyQueueChoiceValue::Check => scryer_application::StandbyQueueChoice::Check,
        StandbyQueueChoiceValue::Queue => scryer_application::StandbyQueueChoice::Queue,
        StandbyQueueChoiceValue::CancelAndQueue => {
            scryer_application::StandbyQueueChoice::CancelAndQueue
        }
    };
    let confirmed = confirmed
        .into_iter()
        .map(|item| {
            scryer_application::ClientJobLocator::new(
                item.client_id.as_ref().map(|id| id.as_str()),
                item.client_type,
                item.item_id,
            )
        })
        .collect::<Vec<_>>();
    let outcome = app
        .queue_standby_release(actor, id.as_str(), choice, &confirmed)
        .await
        .map_err(to_gql_error)?;
    Ok(QueueStandbyReleasePayload {
        grabbed: outcome.grabbed,
        conflicts: outcome
            .conflicts
            .into_iter()
            .map(crate::resolve::queue_download_conflict_payload)
            .collect(),
        cancelled: outcome
            .cancelled
            .into_iter()
            .map(crate::resolve::queue_download_conflict_payload)
            .collect(),
        cancel_failed: outcome
            .cancel_failed
            .into_iter()
            .map(crate::resolve::queue_download_conflict_payload)
            .collect(),
    })
}

/// Grab a pending release now.

pub(crate) async fn force_grab_pending_release(
    app: &AppUseCase,
    actor: &User,
    id: ID,
) -> GqlResult<ForceGrabPendingReleasePayload> {
    let id = id.to_string();
    let grabbed = app
        .force_grab_pending_release(actor, &id)
        .await
        .map_err(to_gql_error)?;
    Ok(ForceGrabPendingReleasePayload {
        id: ID::from(id),
        grabbed,
    })
}
