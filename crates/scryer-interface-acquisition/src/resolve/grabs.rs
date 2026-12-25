use crate::grabs::*;
use graphql_turbo::Result as GqlResult;
use scryer_application::{AppUseCase, GrabJobOutcome, GrabJobReport};
use scryer_domain::User;
use scryer_interface_core::to_gql_error;
use scryer_interface_media::types::*;

/// Queue a release of an interactive search that has no catalog title behind it.

pub async fn queue_unlinked_release(
    app: &AppUseCase,
    actor: &User,
    input: QueueUnlinkedReleaseInput,
) -> GqlResult<QueueUnlinkedReleasePayload> {
    let QueueUnlinkedReleaseInput {
        search_id,
        download_url,
        download_client_id,
        category,
    } = input;
    let outcome = app
        .queue_unlinked_release_with_category(
            actor,
            search_id.as_ref(),
            &download_url,
            download_client_id.as_ref(),
            category,
        )
        .await
        .map_err(to_gql_error)?;
    Ok(QueueUnlinkedReleasePayload {
        download_id: outcome.download_id,
        client_name: outcome.client_name,
        source_title: outcome.source_title,
    })
}

pub(crate) async fn run_grab(
    app: &AppUseCase,
    actor: &User,
    input: StartGrabInput,
) -> GqlResult<GrabJobResultPayload> {
    Ok(match input {
        StartGrabInput::Existing(input) => GrabJobResultPayload {
            queued: Some(crate::resolve::queue_existing_title_download(app, actor, input).await?),
            ..Default::default()
        },
        StartGrabInput::Replacement(input) => GrabJobResultPayload {
            queued: Some(crate::resolve::queue_replacement_release(app, actor, input).await?),
            ..Default::default()
        },
        StartGrabInput::IndexerSearchAssignment(grab) => GrabJobResultPayload {
            queued: Some(
                crate::resolve::queue_indexer_search_assignment(
                    app,
                    actor,
                    grab.input,
                    grab.routing,
                    grab.replacement,
                )
                .await?,
            ),
            ..Default::default()
        },
        StartGrabInput::Unlinked(input) => GrabJobResultPayload {
            unlinked: Some(queue_unlinked_release(app, actor, input).await?),
            ..Default::default()
        },
        StartGrabInput::Standby(grab) => GrabJobResultPayload {
            standby: Some(
                crate::resolve::queue_standby_release(
                    app,
                    actor,
                    grab.id,
                    grab.choice,
                    grab.confirmed,
                )
                .await?,
            ),
            ..Default::default()
        },
        StartGrabInput::Pending(id) => GrabJobResultPayload {
            pending: Some(crate::resolve::force_grab_pending_release(app, actor, id).await?),
            ..Default::default()
        },
    })
}

/// What the job run records for a finished grab.

pub(crate) fn grab_job_report(result: &GqlResult<GrabJobResultPayload>) -> GrabJobReport {
    let payload = match result {
        Ok(payload) => payload,
        Err(error) => {
            let reason = error
                .extensions()
                .get("reason")
                .and_then(|reason| match reason {
                    graphql_turbo::Value::String(reason) => Some(reason.clone()),
                    _ => None,
                });
            return GrabJobReport {
                outcome: GrabJobOutcome::Failed,
                reason,
                summary_text: None,
                error_text: Some(error.message.clone()),
            };
        }
    };
    let conflict = payload
        .queued
        .as_ref()
        .is_some_and(|queued| queued.status == QueueDownloadResultStatusValue::Conflict)
        || payload
            .standby
            .as_ref()
            .is_some_and(|standby| !standby.grabbed && !standby.conflicts.is_empty());
    if conflict {
        return GrabJobReport {
            outcome: GrabJobOutcome::Conflict,
            reason: None,
            summary_text: Some(
                "Not queued: other downloads of this title are running.".to_string(),
            ),
            error_text: None,
        };
    }
    let not_queued = payload
        .standby
        .as_ref()
        .is_some_and(|standby| !standby.grabbed)
        || payload
            .pending
            .as_ref()
            .is_some_and(|pending| !pending.grabbed);
    if not_queued {
        return GrabJobReport {
            outcome: GrabJobOutcome::NotQueued,
            reason: None,
            summary_text: Some("Nothing was sent to the download client.".to_string()),
            error_text: None,
        };
    }
    let source_title = payload
        .queued
        .as_ref()
        .and_then(|queued| queued.source_title.as_deref())
        .or(payload
            .unlinked
            .as_ref()
            .map(|unlinked| unlinked.source_title.as_str()));
    GrabJobReport {
        outcome: GrabJobOutcome::Queued,
        reason: None,
        summary_text: Some(match source_title {
            Some(source_title) => format!("Sent {source_title} to the download client."),
            None => "Sent the release to the download client.".to_string(),
        }),
        error_text: None,
    }
}

#[cfg(test)]
mod tests {
    use graphql_turbo::{ErrorExtensions, ID};

    use super::*;

    #[test]
    fn a_refusal_reports_its_reason_code_apart_from_its_sentence() {
        let refusal = graphql_turbo::Error::new("validation: the source is gone").extend_with(
            |_, extensions| {
                extensions.set("code", "VALIDATION_ERROR");
                extensions.set("reason", "EXAMPLE_SOURCE_GONE");
            },
        );

        let report = grab_job_report(&Err(refusal));

        assert_eq!(report.outcome, GrabJobOutcome::Failed);
        assert_eq!(report.reason.as_deref(), Some("EXAMPLE_SOURCE_GONE"));
        assert_eq!(
            report.error_text.as_deref(),
            Some("validation: the source is gone")
        );
    }

    fn example_conflict() -> QueueDownloadConflictPayload {
        QueueDownloadConflictPayload {
            title_id: ID::from("title-1"),
            title_name: "Example Title".to_string(),
            download_client_id: None,
            download_client_type: "example".to_string(),
            download_client_item_id: "item-1".to_string(),
            source_title: None,
            source_kind: None,
            scope: QueueDownloadScopePayload::episode(ID::from("episode-1")),
            state: None,
            replaceable: true,
        }
    }

    #[test]
    fn a_standby_grab_that_lists_conflicts_is_not_reported_as_queued() {
        let report = grab_job_report(&Ok(GrabJobResultPayload {
            standby: Some(QueueStandbyReleasePayload {
                grabbed: false,
                conflicts: vec![example_conflict()],
                cancelled: Vec::new(),
                cancel_failed: Vec::new(),
            }),
            ..Default::default()
        }));

        assert_eq!(report.outcome, GrabJobOutcome::Conflict);
        assert_eq!(report.error_text, None);
    }

    #[test]
    fn a_standby_grab_with_nothing_queued_and_no_conflicts_is_not_a_conflict() {
        let report = grab_job_report(&Ok(GrabJobResultPayload {
            standby: Some(QueueStandbyReleasePayload {
                grabbed: false,
                conflicts: Vec::new(),
                cancelled: Vec::new(),
                cancel_failed: Vec::new(),
            }),
            ..Default::default()
        }));

        assert_eq!(report.outcome, GrabJobOutcome::NotQueued);
        assert_eq!(report.error_text, None);
    }

    #[test]
    fn a_pending_release_that_was_not_grabbed_is_not_reported_as_queued() {
        let report = grab_job_report(&Ok(GrabJobResultPayload {
            pending: Some(ForceGrabPendingReleasePayload {
                id: ID::from("pending-1"),
                grabbed: false,
            }),
            ..Default::default()
        }));

        assert_eq!(report.outcome, GrabJobOutcome::NotQueued);
        assert_eq!(report.error_text, None);
    }

    #[test]
    fn a_pending_release_that_was_grabbed_is_reported_as_queued() {
        let report = grab_job_report(&Ok(GrabJobResultPayload {
            pending: Some(ForceGrabPendingReleasePayload {
                id: ID::from("pending-1"),
                grabbed: true,
            }),
            ..Default::default()
        }));

        assert_eq!(report.outcome, GrabJobOutcome::Queued);
    }

    #[test]
    fn an_accepted_grab_names_the_release() {
        let report = grab_job_report(&Ok(GrabJobResultPayload {
            unlinked: Some(QueueUnlinkedReleasePayload {
                download_id: "download-1".to_string(),
                client_name: "Example Client".to_string(),
                source_title: "Example.Release.1080p".to_string(),
            }),
            ..Default::default()
        }));

        assert_eq!(report.outcome, GrabJobOutcome::Queued);
        assert_eq!(
            report.summary_text.as_deref(),
            Some("Sent Example.Release.1080p to the download client.")
        );
    }
}
