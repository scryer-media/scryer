use crate::downloads::*;
use graphql_turbo::Result as GqlResult;
use scryer_application::{
    AppError, AppUseCase, QueueDownloadOutcome, SubmissionConflictPolicy, SubmissionScopeConflict,
};
use scryer_domain::User;
use scryer_interface_core::to_gql_error;
use scryer_interface_media::mappers;
use scryer_interface_media::types::*;

pub(crate) async fn queue_item_payload_for_action(
    app: &AppUseCase,
    actor: &User,
    client_id: Option<&str>,
    client_type: Option<&str>,
    download_client_item_id: &str,
) -> GqlResult<Option<DownloadQueueItemPayload>> {
    let item = app
        .find_download_queue_item(actor, client_id, client_type, download_client_item_id)
        .await
        .map_err(to_gql_error)?;
    Ok(item.map(mappers::from_download_queue_item))
}

pub(crate) fn queued_manual_import_action_payload(
    queued: scryer_application::QueuedManualImport,
) -> DownloadQueueActionPayload {
    download_queue_action_payload(DownloadQueueActionParts {
        kind: DownloadQueueActionKindValue::QueuedManualImport,
        download_client_item_id: queued.source_identity.item_id,
        client_id: queued.source_identity.client_id,
        client_type: Some(queued.source_identity.client_type),
        import_id: Some(queued.import_id),
        command_id: None,
        removed: false,
        queue_item: None,
    })
}

pub(crate) fn queue_download_conflict_payload(
    conflict: SubmissionScopeConflict,
) -> QueueDownloadConflictPayload {
    QueueDownloadConflictPayload {
        title_id: conflict.title_id.into(),
        title_name: conflict.title_name,
        download_client_id: conflict.download_client_id.map(Into::into),
        download_client_type: conflict.download_client_type,
        download_client_item_id: conflict.download_client_item_id,
        source_title: conflict.source_title,
        source_kind: conflict
            .source_kind
            .map(DownloadSourceKindValue::from_application),
        scope: mappers::from_submission_scope(conflict.scope),
        state: conflict.state.map(DownloadQueueStateValue::from_domain),
        replaceable: conflict.replaceable,
    }
}

/// Queue a signed candidate with an operator-selected client and category.

pub(crate) async fn queue_indexer_search_assignment(
    app: &AppUseCase,
    actor: &User,
    input: QueueDownloadInput,
    routing: IndexerGrabSelectionInput,
    replacement: bool,
) -> GqlResult<QueueDownloadPayload> {
    let QueueDownloadInput {
        title_id,
        candidate_token,
        size_bytes,
        scope: _,
        replace_in_progress,
        purpose,
        override_movie_availability: _,
    } = input;
    let title_id = title_id.to_string();
    let outcome = app
        .queue_indexer_search_assignment(
            actor,
            &title_id,
            &candidate_token,
            size_bytes.map(i64::from),
            SubmissionConflictPolicy::from_replace_flag(replace_in_progress.unwrap_or(false)),
            replacement,
            // The operator chose this search result and its client, as on the
            // plain queue path, so it is queued as their grab.
            purpose
                .unwrap_or(QueueDownloadPurposeValue::Standard)
                .into_application(),
            scryer_application::IndexerGrabSelection {
                client_id: routing.client_id.to_string(),
                category: routing.category,
            },
        )
        .await
        .map_err(to_gql_error)?;
    let title = app
        .get_title_for_download_actions(actor, &title_id)
        .await
        .map_err(to_gql_error)?
        .ok_or_else(|| {
            to_gql_error(AppError::not_found_reason(
                scryer_interface_core::refusal::InterfaceReason::TitleNotFound,
                format!("title {title_id}"),
            ))
        })?;

    Ok(match outcome {
        QueueDownloadOutcome::Queued(queued) => QueueDownloadPayload {
            status: QueueDownloadResultStatusValue::Queued,
            job_id: Some(queued.job_id.into()),
            title_id: title.id.into(),
            title_name: title.name,
            source_title: queued.queued_release.source_title,
            source_kind: queued
                .queued_release
                .source_kind
                .map(DownloadSourceKindValue::from_application),
            conflict: None,
        },
        QueueDownloadOutcome::Conflict(conflict) => QueueDownloadPayload {
            status: QueueDownloadResultStatusValue::Conflict,
            job_id: None,
            title_id: title.id.into(),
            title_name: title.name,
            source_title: None,
            source_kind: None,
            conflict: Some(queue_download_conflict_payload(conflict)),
        },
    })
}

/// Queue a signed candidate for an existing title.

pub(crate) async fn queue_existing_title_download(
    app: &AppUseCase,
    actor: &User,
    input: QueueDownloadInput,
) -> GqlResult<QueueDownloadPayload> {
    let QueueDownloadInput {
        title_id,
        candidate_token,
        size_bytes,
        scope,
        replace_in_progress,
        purpose,
        override_movie_availability: _,
    } = input;
    let title_id = title_id.to_string();
    let outcome = app
        .queue_existing_title_download_from_candidate_token_with_purpose(
            actor,
            &title_id,
            &candidate_token,
            scope.into_application(),
            SubmissionConflictPolicy::from_replace_flag(replace_in_progress.unwrap_or(false)),
            purpose.map_or_default(|value| value.into_application()),
            size_bytes.map(i64::from),
        )
        .await
        .map_err(to_gql_error)?;
    let title = app
        .get_title_for_download_actions(actor, &title_id)
        .await
        .map_err(to_gql_error)?
        .ok_or_else(|| {
            to_gql_error(AppError::not_found_reason(
                scryer_interface_core::refusal::InterfaceReason::TitleNotFound,
                format!("title {title_id}"),
            ))
        })?;

    Ok(match outcome {
        QueueDownloadOutcome::Queued(queued) => QueueDownloadPayload {
            status: QueueDownloadResultStatusValue::Queued,
            job_id: Some(queued.job_id.into()),
            title_id: title.id.into(),
            title_name: title.name,
            source_title: queued.queued_release.source_title,
            source_kind: queued
                .queued_release
                .source_kind
                .map(DownloadSourceKindValue::from_application),
            conflict: None,
        },
        QueueDownloadOutcome::Conflict(conflict) => QueueDownloadPayload {
            status: QueueDownloadResultStatusValue::Conflict,
            job_id: None,
            title_id: title.id.into(),
            title_name: title.name,
            source_title: None,
            source_kind: None,
            conflict: Some(queue_download_conflict_payload(conflict)),
        },
    })
}

/// Queue an operator-chosen release to replace the existing primary file.

pub(crate) async fn queue_replacement_release(
    app: &AppUseCase,
    actor: &User,
    input: QueueDownloadInput,
) -> GqlResult<QueueDownloadPayload> {
    let QueueDownloadInput {
        title_id,
        candidate_token,
        size_bytes,
        scope: _,
        replace_in_progress,
        purpose: _,
        override_movie_availability: _,
    } = input;
    let title_id = title_id.to_string();
    let outcome = app
        .queue_replacement_release_from_candidate_token(
            actor,
            &title_id,
            &candidate_token,
            SubmissionConflictPolicy::from_replace_flag(replace_in_progress.unwrap_or(true)),
            size_bytes.map(i64::from),
        )
        .await
        .map_err(to_gql_error)?;
    let title = app
        .get_title_for_download_actions(actor, &title_id)
        .await
        .map_err(to_gql_error)?
        .ok_or_else(|| {
            to_gql_error(AppError::not_found_reason(
                scryer_interface_core::refusal::InterfaceReason::TitleNotFound,
                format!("title {title_id}"),
            ))
        })?;

    Ok(match outcome {
        QueueDownloadOutcome::Queued(queued) => QueueDownloadPayload {
            status: QueueDownloadResultStatusValue::Queued,
            job_id: Some(queued.job_id.into()),
            title_id: title.id.into(),
            title_name: title.name,
            source_title: queued.queued_release.source_title,
            source_kind: queued
                .queued_release
                .source_kind
                .map(DownloadSourceKindValue::from_application),
            conflict: None,
        },
        QueueDownloadOutcome::Conflict(conflict) => QueueDownloadPayload {
            status: QueueDownloadResultStatusValue::Conflict,
            job_id: None,
            title_id: title.id.into(),
            title_name: title.name,
            source_title: None,
            source_kind: None,
            conflict: Some(queue_download_conflict_payload(conflict)),
        },
    })
}
