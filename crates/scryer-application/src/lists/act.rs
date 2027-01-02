//! Act: turn one candidate into a library add, a request, or a Discover row.
//!
//! The engine never writes titles or requests itself. Every effect goes
//! through [`ListActions`], whose production implementation calls the
//! existing use cases (title creation, wanted search, request submission,
//! monitoring, tagging, events), so a list add is exactly an operator add with the
//! same checks. There is no removal operation on this port: lists never
//! delete a title.

use async_trait::async_trait;
use scryer_domain::{
    ListMembershipState, ListMode, ListOnLeave, ListRoute, ListSubscription, ListSyncRunOutcome,
};

use super::fetch::ListFailure;
use super::resolve::ResolvedItem;
use crate::{AdultTitles, AppError, AppResult};

/// A title the add action settled on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddedTitle {
    pub title_id: String,
    /// False when an existing title was reused: the list did not add it, so
    /// the on-leave step must never act on it.
    pub created: bool,
}

/// The effects the sync engine may cause.
#[async_trait]
pub trait ListActions: Send + Sync {
    async fn owner_is_enabled(&self, _subscription: &ListSubscription) -> AppResult<bool> {
        Ok(true)
    }
    /// Whether the subscription's owner is shown adult titles, which is the only
    /// way a sync may add or request one. An owner who no longer exists is not.
    async fn owner_adult_titles(&self, subscription: &ListSubscription) -> AppResult<AdultTitles>;
    async fn lock_account(
        &self,
        _subscription: &ListSubscription,
    ) -> Option<tokio::sync::OwnedMutexGuard<()>> {
        None
    }
    /// Production refreshes and saves rotated token material before fetching.
    /// `guard` is the account lock the caller holds. A renewal may carry it
    /// into a task that outlives a cancelled caller, and puts it back when it
    /// finishes.
    async fn prepare_account(
        &self,
        account: scryer_domain::UserListAccount,
        _guard: &mut Option<tokio::sync::OwnedMutexGuard<()>>,
    ) -> AppResult<scryer_domain::UserListAccount> {
        Ok(account)
    }
    /// Create the title in the route's library with the route's monitoring.
    async fn add_title(
        &self,
        subscription: &ListSubscription,
        route: &ListRoute,
        item: &ResolvedItem,
    ) -> AppResult<AddedTitle>;

    /// Whether the subscription's owner may manage titles in the route's
    /// library. Manage Titles shadows Request, so such an owner's Request
    /// list adds its titles instead of requesting them.
    async fn owner_manages_titles(
        &self,
        subscription: &ListSubscription,
        route: &ListRoute,
    ) -> AppResult<bool>;

    /// Submit a media request owned by the subscription's owner. `hold` asks
    /// for a request that waits for review whatever the owner's grants and
    /// the request rules would allow. Returns the request id.
    async fn submit_request(
        &self,
        subscription: &ListSubscription,
        route: &ListRoute,
        item: &ResolvedItem,
        hold: bool,
    ) -> AppResult<String>;

    /// Stage the request metadata of items about to be passed to
    /// [`Self::submit_request`], in batched gateway reads rather than one or
    /// two per request. An optimisation only: a submit stages whatever this
    /// left unstaged, so doing nothing is always correct.
    async fn stage_requests(
        &self,
        _subscription: &ListSubscription,
        _items: &[(&ListRoute, &ResolvedItem)],
    ) {
    }

    async fn set_title_monitored(&self, title_id: &str, monitored: bool) -> AppResult<()>;

    async fn tag_title(&self, title_id: &str, tag: &str) -> AppResult<()>;

    async fn set_departed_title_monitored(
        &self,
        _subscription: &ListSubscription,
        title_id: &str,
        monitored: bool,
    ) -> AppResult<()> {
        self.set_title_monitored(title_id, monitored).await
    }

    async fn tag_departed_title(
        &self,
        _subscription: &ListSubscription,
        title_id: &str,
        tag: &str,
    ) -> AppResult<()> {
        self.tag_title(title_id, tag).await
    }

    /// Whether the title is still in the library. Only read after an
    /// on-leave action failed, to tell a title that is gone from a failure
    /// worth retrying.
    async fn title_exists(&self, title_id: &str) -> AppResult<bool>;

    /// The ids among `title_ids` whose titles are still in the library, in
    /// one read where the implementation can. An error answers for the whole
    /// batch.
    async fn titles_present(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashSet<String>> {
        let mut present = std::collections::HashSet::new();
        for title_id in title_ids {
            if self.title_exists(title_id).await? {
                present.insert(title_id.clone());
            }
        }
        Ok(present)
    }

    /// Record that a title the list added has left it, and which on-leave
    /// action ran. For `Log` this record is the whole action.
    async fn record_departure(
        &self,
        subscription: &ListSubscription,
        title_id: &str,
        action: ListOnLeave,
    ) -> AppResult<()>;

    /// Tell the operator a sync failed. Called once when a subscription
    /// starts failing or its failure changes, not on every failed retry.
    async fn record_sync_failure(
        &self,
        subscription: &ListSubscription,
        failure: &ListFailure,
    ) -> AppResult<()>;

    /// Say that a sync of the subscription ended and its run is recorded.
    /// Called for every run, after its result is stored, so a page showing
    /// the list can read it again.
    async fn record_sync_finished(
        &self,
        subscription: &ListSubscription,
        outcome: ListSyncRunOutcome,
    ) -> AppResult<()>;
}

/// What acting on one candidate settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActOutcome {
    pub state: ListMembershipState,
    pub title_id: Option<String>,
    pub request_id: Option<String>,
    pub added_by_list: bool,
    pub reason: Option<String>,
}

impl ActOutcome {
    fn state(state: ListMembershipState) -> Self {
        Self {
            state,
            title_id: None,
            request_id: None,
            added_by_list: false,
            reason: None,
        }
    }
}

/// Act on one candidate according to the subscription's mode. A failure is
/// recorded on the outcome and never aborts the sync. A passing failure
/// leaves the item `Pending`, tried again next sync; a refusal settles it as
/// `Rejected` (see [`failed_action_state`]); and it is `BlockedPermission`
/// when the owner may not add or request into the routed library.
///
/// `hold_requests` makes a request the Request mode submits wait for review,
/// as a personal list does for a member whose list policy needs approval.
pub async fn act_on_candidate(
    actions: &dyn ListActions,
    subscription: &ListSubscription,
    item: &ResolvedItem,
    hold_requests: bool,
) -> ActOutcome {
    let Some(route) = item
        .kind
        .clone()
        .and_then(|kind| subscription.route_for(kind))
    else {
        // Evaluation filters routeless kinds first; this is only reachable if
        // the routes changed underneath the evaluation.
        return ActOutcome {
            reason: Some(
                super::evaluate::ItemFilterReason::NoRoute
                    .code()
                    .to_string(),
            ),
            ..ActOutcome::state(ListMembershipState::Filtered)
        };
    };

    // Re-check the owner's current grants on every item. A revoked grant
    // falls back to the normal request policy.
    let mode = match subscription.mode {
        ListMode::Add if subscription.is_personal() => {
            match actions.owner_manages_titles(subscription, route).await {
                Ok(true) => subscription.mode,
                Ok(false) => ListMode::Request,
                Err(error) => {
                    return ActOutcome {
                        reason: Some(action_failure_reason(&error).code().to_string()),
                        ..ActOutcome::state(failed_action_state(&error))
                    };
                }
            }
        }
        mode => mode,
    };
    let result = match mode {
        ListMode::Add => add_outcome(actions, subscription, route, item).await,
        // Hold parks every item for review, whoever owns the list.
        ListMode::Hold => actions
            .submit_request(subscription, route, item, true)
            .await
            .map(|request_id| ActOutcome {
                request_id: Some(request_id),
                ..ActOutcome::state(ListMembershipState::Held)
            }),
        ListMode::Request => {
            // Manage Titles shadows Request: an owner who may add the title
            // themselves gets it added with the route's monitoring, rather
            // than a request that only they could approve.
            match actions.owner_manages_titles(subscription, route).await {
                Ok(true) => add_outcome(actions, subscription, route, item).await,
                Ok(false) => actions
                    .submit_request(subscription, route, item, hold_requests)
                    .await
                    .map(|request_id| ActOutcome {
                        request_id: Some(request_id),
                        ..ActOutcome::state(ListMembershipState::Requested)
                    }),
                Err(error) => Err(error),
            }
        }
        ListMode::Discover => Ok(ActOutcome::state(ListMembershipState::Discover)),
    };

    result.unwrap_or_else(|error| ActOutcome {
        reason: Some(action_failure_reason(&error).code().to_string()),
        ..ActOutcome::state(failed_action_state(&error))
    })
}

/// Stage, in batched gateway reads, the request metadata of the candidates
/// [`act_on_candidate`] is about to submit as requests. Candidates that will
/// be added or only discovered are skipped, since nothing reads staged
/// metadata for them. The owner's grants are read once per routed library
/// here; `act_on_candidate` still checks them again per item.
pub async fn stage_candidate_requests(
    actions: &dyn ListActions,
    subscription: &ListSubscription,
    candidates: &[&ResolvedItem],
) {
    let mut requests_by_library: std::collections::HashMap<String, bool> =
        std::collections::HashMap::new();
    let mut to_stage = Vec::new();
    for item in candidates {
        let Some(route) = item
            .kind
            .clone()
            .and_then(|kind| subscription.route_for(kind))
        else {
            continue;
        };
        let requests = match requests_by_library.get(&route.library_id) {
            Some(requests) => *requests,
            None => {
                let requests = match subscription.mode {
                    ListMode::Hold => true,
                    ListMode::Discover => false,
                    ListMode::Add if !subscription.is_personal() => false,
                    ListMode::Add | ListMode::Request => matches!(
                        actions.owner_manages_titles(subscription, route).await,
                        Ok(false)
                    ),
                };
                requests_by_library.insert(route.library_id.clone(), requests);
                requests
            }
        };
        if requests {
            to_stage.push((route, *item));
        }
    }
    if !to_stage.is_empty() {
        actions.stage_requests(subscription, &to_stage).await;
    }
}

/// Where a failed action leaves its item.
///
/// A refusal (the add or request is invalid, or something it names does not
/// exist) comes back the same way however often the same item is tried, so
/// it settles as `Rejected` rather than `Pending`. A `Pending` item makes
/// every sync read the whole list again to retry it; a settled one does not.
/// Evaluation reopens it once the item or the list's settings change. Every
/// other failure (network, rate limit, gateway or storage trouble) may pass,
/// so the item stays `Pending` and is retried next sync.
fn failed_action_state(error: &AppError) -> ListMembershipState {
    match error {
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => {
            ListMembershipState::BlockedPermission
        }
        AppError::Validation(_)
        | AppError::ValidationRefused { .. }
        | AppError::ValidationRefusedWithCount { .. }
        | AppError::NotFound(_)
        | AppError::NotFoundReason { .. } => ListMembershipState::Rejected,
        _ => ListMembershipState::Pending,
    }
}

crate::reason_codes! {
    /// Why an action on a list item failed. Stored on the membership row.
    enum ListActionFailure {
        /// The list's owner may not do it.
        NotPermitted => "not_permitted",
        /// The action was refused as invalid.
        Refused => "rejected",
        /// Something the action needs does not exist.
        NotFound => "not_found",
        /// The action failed for a reason that may pass.
        Failed => "action_failed",
    }
}

/// Add the candidate's title to the route's library. A title the library
/// already held is `InLibrary`, and the list did not add it.
async fn add_outcome(
    actions: &dyn ListActions,
    subscription: &ListSubscription,
    route: &ListRoute,
    item: &ResolvedItem,
) -> AppResult<ActOutcome> {
    let added = actions.add_title(subscription, route, item).await?;
    Ok(if added.created {
        ActOutcome {
            title_id: Some(added.title_id),
            added_by_list: item.series_movie.is_none(),
            ..ActOutcome::state(ListMembershipState::Added)
        }
    } else {
        ActOutcome {
            title_id: Some(added.title_id),
            ..ActOutcome::state(ListMembershipState::InLibrary)
        }
    })
}

/// A short, stable reason for a failed action. The error text is not copied:
/// it can name the title, and the membership row is shown to the list's
/// viewers.
fn action_failure_reason(error: &AppError) -> ListActionFailure {
    match error {
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => {
            ListActionFailure::NotPermitted
        }
        AppError::Validation(_)
        | AppError::ValidationRefused { .. }
        | AppError::ValidationRefusedWithCount { .. } => ListActionFailure::Refused,
        AppError::NotFound(_) | AppError::NotFoundReason { .. } => ListActionFailure::NotFound,
        _ => ListActionFailure::Failed,
    }
}

/// Whether a membership reason records an action this engine tried and was
/// refused, as opposed to a reviewer rejecting the request it made.
pub(super) fn is_refused_action_reason(reason: &str) -> bool {
    match ListActionFailure::parse(reason) {
        Some(ListActionFailure::Refused | ListActionFailure::NotFound) => true,
        Some(ListActionFailure::NotPermitted | ListActionFailure::Failed) | None => false,
    }
}
