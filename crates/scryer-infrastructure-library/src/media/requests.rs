use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS, MediaRequestCounts,
    MediaRequestFingerprintSummary, MediaRequestOrder, MediaRequestQualityProfileReferenceCounts,
    MediaRequestQuery, MediaRequestRepository, MediaRequestRequesterSummary,
    MediaRequestResolution, MediaRequestResolutionResult, MediaRequestSubmissionResult,
    MediaRequestUpdateResult, NewMediaRequest, StagedMediaRequestMetadata, TitleRequesters,
};
use scryer_domain::{
    ExternalId, MediaFacet, MediaRequest, MediaRequestOrigin, MediaRequestRequester,
    MediaRequestStatus, MonitorSelection, NewDomainEvent, User,
};

use crate::media::monitor_selections::{
    OWNER_KIND_MEDIA_REQUEST, load_monitor_selection, load_monitor_selections_for_owners,
    replace_monitor_selection_tx,
};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};
use crate::storage::sql::json::{canonical_json_text, json_text_or};
use crate::workflow::stores::append_domain_event_tx;

/// Staged records removed per transaction at most; one bind each.
/// Staging keys bound per read, far under both dialects' bind limits.
const STAGED_METADATA_READ_CHUNK: usize = 500;

const STAGED_METADATA_DELETE_CHUNK: usize = 500;

#[derive(Clone)]
pub struct MediaRequestStore {
    datastore: StoreDatastore,
}

impl MediaRequestStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl MediaRequestRepository for MediaRequestStore {
    async fn count_quality_profile_references(
        &self,
        profile_id: &str,
    ) -> AppResult<MediaRequestQualityProfileReferenceCounts> {
        let profile_id = profile_id.trim();
        if profile_id.is_empty() {
            return Ok(MediaRequestQualityProfileReferenceCounts::default());
        }
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS pending_requested_count
               FROM media_requests
              WHERE status = 'pending'
                AND LOWER(requested_quality_profile_id) = LOWER({})",
            &[SqlArg::Text(profile_id.to_string())],
        )
        .await?;
        let Some(row) = row else {
            return Ok(MediaRequestQualityProfileReferenceCounts::default());
        };
        Ok(MediaRequestQualityProfileReferenceCounts {
            pending_requested: row.i64("pending_requested_count")?.max(0) as u64,
        })
    }

    async fn submit(
        &self,
        request: NewMediaRequest,
        requester: &User,
        submitted_event: NewDomainEvent,
    ) -> AppResult<MediaRequestSubmissionResult> {
        let requester = requester.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "submit_media_request", move |tx| {
            let request = request.clone();
            let requester = requester.clone();
            let submitted_event = submitted_event.clone();
            Box::pin(async move {
                let now = Utc::now();
                insert_media_request_tx(tx, &request, now).await?;
                insert_media_request_external_ids_tx(
                    tx,
                    &request.id,
                    &request.library_id,
                    &request.external_ids,
                    now,
                )
                .await?;
                insert_media_request_requester_tx(tx, &request.id, &requester.id, now).await?;
                replace_monitor_selection_tx(
                    tx,
                    OWNER_KIND_MEDIA_REQUEST,
                    &request.id,
                    request.requested_monitor_selection.as_ref(),
                )
                .await?;
                let event = append_domain_event_tx(tx, submitted_event).await?;

                let request = load_media_request_tx(tx, &request.id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::error_reasons::MediaRequestReason::NotFound,
                            format!("media request {}", request.id),
                        )
                    })?;
                Ok(MediaRequestSubmissionResult { request, event })
            })
        })
        .await
    }

    /// Two reads rather than a UNION: the submitter and the additional
    /// requesters live in different tables with different orderings, and
    /// merging them in Rust keeps the SQL dialect-neutral instead of relying on
    /// SQLite and Postgres agreeing on how a UNION orders mixed timestamp
    /// columns.
    async fn requester_user_ids_by_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, TitleRequesters>> {
        let mut by_title: std::collections::HashMap<String, TitleRequesters> =
            std::collections::HashMap::new();
        if title_ids.is_empty() {
            return Ok(by_title);
        }

        let placeholders = std::iter::repeat_n("{}", title_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let args: Vec<SqlArg> = title_ids.iter().cloned().map(SqlArg::Text).collect();

        // The submitter comes first for every request, so a title with a
        // request is a key here even when it has no extra requester rows.
        // Rows arrive oldest first, so the first one per title carries the
        // time the title was first requested.
        let submitters = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT created_title_id, created_by_user_id, created_at
                   FROM media_requests
                  WHERE created_title_id IN ({placeholders})
                    AND identity_fingerprint NOT LIKE 'list-movie:%'
                  ORDER BY created_at ASC, id ASC"
            ),
            &args,
        )
        .await?;
        for row in &submitters {
            let user_id = row.text("created_by_user_id")?;
            match by_title.entry(row.text("created_title_id")?) {
                std::collections::hash_map::Entry::Occupied(mut entry) => {
                    entry.get_mut().user_ids.push(user_id);
                }
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(TitleRequesters {
                        user_ids: vec![user_id],
                        first_requested_at: row.timestamp("created_at")?,
                    });
                }
            }
        }

        let requesters = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT mr.created_title_id AS created_title_id, mrr.user_id
                   FROM media_request_requesters mrr
                   JOIN media_requests mr ON mr.id = mrr.request_id
                  WHERE mr.created_title_id IN ({placeholders})
                    AND mr.identity_fingerprint NOT LIKE 'list-movie:%'
                  ORDER BY mrr.requested_at ASC, mrr.user_id ASC"
            ),
            &args,
        )
        .await?;
        for row in &requesters {
            // Every joined request is also a submitter row above, so its
            // title is already a key.
            if let Some(entry) = by_title.get_mut(&row.text("created_title_id")?) {
                entry.user_ids.push(row.text("user_id")?);
            }
        }

        for entry in by_title.values_mut() {
            let mut seen = std::collections::HashSet::new();
            entry
                .user_ids
                .retain(|user_id| seen.insert(user_id.clone()));
        }
        Ok(by_title)
    }

    async fn request_origins_by_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, MediaRequestOrigin>> {
        let mut by_title = std::collections::HashMap::new();
        if title_ids.is_empty() {
            return Ok(by_title);
        }
        let placeholders = std::iter::repeat_n("{}", title_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let args: Vec<SqlArg> = title_ids.iter().cloned().map(SqlArg::Text).collect();
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT created_title_id, origin_kind, origin_subscription_id
                   FROM media_requests
                  WHERE created_title_id IN ({placeholders})
                    AND identity_fingerprint NOT LIKE 'list-movie:%'
                  ORDER BY created_at ASC, id ASC"
            ),
            &args,
        )
        .await?;
        for row in &rows {
            let origin = MediaRequestOrigin::from_parts(
                &row.text("origin_kind")?,
                row.opt_text("origin_subscription_id")?,
            );
            by_title
                .entry(row.text("created_title_id")?)
                .or_insert(origin);
        }
        Ok(by_title)
    }

    async fn get(&self, request_id: &str) -> AppResult<Option<MediaRequest>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT {REQUEST_COLUMNS}
                   FROM media_requests
                  WHERE id = {{}}"
            ),
            &[SqlArg::Text(request_id.to_string())],
        )
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        if !facet_readable(&row)? {
            return Ok(None);
        }

        let mut request = row_to_media_request(&row)?;
        request.external_ids =
            load_media_request_external_ids(self.datastore.read_exec(), &request.id).await?;
        request.requesters =
            load_media_request_requesters(self.datastore.read_exec(), &request.id).await?;
        request.requested_monitor_selection = load_monitor_selection(
            self.datastore.read_exec(),
            OWNER_KIND_MEDIA_REQUEST,
            &request.id,
        )
        .await?;
        Ok(Some(request))
    }

    async fn approve_with_title(
        &self,
        request: &MediaRequest,
        title: scryer_domain::Title,
        options: scryer_application::TitleOptionsPatch,
        profile_choices: scryer_application::ApprovalProfileChoices,
        resolution: MediaRequestResolution,
        added_event: NewDomainEvent,
    ) -> AppResult<(
        scryer_application::CreateTitleOutcome,
        MediaRequestResolutionResult,
        Option<scryer_domain::DomainEvent>,
    )> {
        let request = request.clone();
        let scope = crate::media::titles::store::TitleFolderWriteScope::open();
        let proof = scope.proof();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "approve_request_with_title",
            move |tx| {
                let (request, title, options, profile_choices, resolution, added_event, proof) = (
                    request.clone(),
                    title.clone(),
                    options.clone(),
                    profile_choices.clone(),
                    resolution.clone(),
                    added_event.clone(),
                    proof.clone(),
                );
                Box::pin(async move {
                    let movie_only = request.is_list_series_movie();
                    let created = if movie_only {
                        let selection =
                            request
                                .requested_monitor_selection
                                .as_ref()
                                .ok_or_else(|| {
                                    AppError::validation_refused(
                                        crate::error_reasons::ListStoreReason::MovieSelectionMissing,
                                        "list movie selection is missing",
                                    )
                                })?;
                        crate::media::titles::store::create_or_get_title_preserving_options_tx(
                            tx, &proof, &title, selection,
                        )
                        .await?
                    } else {
                        crate::media::titles::store::create_or_get_title_tx(
                            tx, &proof, &title, &options,
                        )
                        .await?
                    };
                    // The application guards this identity. A concurrent creation
                    // with another id must retry under the correct title guard.
                    if created.title.id != title.id {
                        return Err(AppError::validation_refused(
                            crate::error_reasons::MediaRequestReason::ApprovalTitleChanged,
                            "request title changed during approval; retry",
                        ));
                    }
                    let advanced = created
                        .title
                        .options
                        .effective_monitor_type()
                        .uses_selection();
                    if !movie_only && (!advanced || options.monitor_selection.is_some()) {
                        let requested = if advanced {
                            options.monitor_selection.clone().flatten()
                        } else {
                            None
                        };
                        // A title already in the library keeps what it
                        // monitors: the approval adds its picks to the stored
                        // ones instead of replacing them.
                        let selection = if advanced && created.reused_existing {
                            let stored = load_monitor_selection(
                                SqlExec::Tx(tx),
                                crate::media::monitor_selections::OWNER_KIND_TITLE,
                                &title.id,
                            )
                            .await?;
                            match (stored, requested) {
                                (Some(stored), Some(requested)) => {
                                    Some(stored.union(&requested))
                                }
                                (stored, requested) => stored.or(requested),
                            }
                        } else {
                            requested
                        };
                        replace_monitor_selection_tx(
                            tx,
                            crate::media::monitor_selections::OWNER_KIND_TITLE,
                            &title.id,
                            selection.as_ref(),
                        )
                        .await?;
                    }
                    // A title already in the library keeps its own quality
                    // profile choices: a request never edits it.
                    if !created.reused_existing {
                        let switched_off = match profile_choices {
                            scryer_application::ApprovalProfileChoices::SwitchedOff(keys) => keys,
                            scryer_application::ApprovalProfileChoices::RequestRules => {
                                rule_switched_off_profiles_tx(tx, &request.id).await?
                            }
                        };
                        crate::media::libraries::profile_slot_store::insert_switched_off_profiles_tx(
                            tx,
                            &created.title.id,
                            &created.title.library_id,
                            &switched_off,
                        )
                        .await?;
                    }
                    let event = if created.reused_existing {
                        None
                    } else {
                        Some(append_domain_event_tx(tx, added_event).await?)
                    };
                    let result = resolve_pending_overlapping_tx(tx, &request, resolution).await?;
                    if result.updated == 0 {
                        return Err(AppError::validation_refused(
                            crate::error_reasons::MediaRequestReason::NotPending,
                            "request is no longer pending",
                        ));
                    }
                    Ok((created, result, event))
                })
            },
        )
        .await;
        drop(scope);
        result
    }

    async fn resolve_pending_overlapping(
        &self,
        request: &MediaRequest,
        resolution: MediaRequestResolution,
    ) -> AppResult<MediaRequestResolutionResult> {
        let request = request.clone();
        let resolution = resolution.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "resolve_pending_media_request_group",
            move |tx| {
                let request = request.clone();
                let resolution = resolution.clone();
                Box::pin(
                    async move { resolve_pending_overlapping_tx(tx, &request, resolution).await },
                )
            },
        )
        .await
    }

    async fn resolve_pending(
        &self,
        request_id: &str,
        resolution: MediaRequestResolution,
    ) -> AppResult<MediaRequestResolutionResult> {
        let request_id = request_id.to_string();
        let resolution = resolution.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "resolve_pending_media_request",
            move |tx| {
                let request_id = request_id.clone();
                let resolution = resolution.clone();
                Box::pin(async move { resolve_pending_tx(tx, &request_id, resolution).await })
            },
        )
        .await
    }

    async fn update_pending_request_preferences(
        &self,
        request_id: &str,
        requested_quality_profile_id: String,
        requested_quality_profile_name: String,
        requested_monitor_type: Option<String>,
        requested_monitor_selection: Option<MonitorSelection>,
        requested_required_audio_languages: Option<Vec<String>>,
        requested_preferred_audio_languages: Option<Vec<String>>,
        requested_lease_days: Option<i64>,
        updated_event: NewDomainEvent,
    ) -> AppResult<MediaRequestUpdateResult> {
        let request_id = request_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_pending_media_request_preferences",
            move |tx| {
                let request_id = request_id.clone();
                let requested_quality_profile_id = requested_quality_profile_id.clone();
                let requested_quality_profile_name = requested_quality_profile_name.clone();
                let requested_monitor_type = requested_monitor_type.clone();
                let requested_monitor_selection = requested_monitor_selection.clone();
                let requested_required_audio_languages = requested_required_audio_languages.clone();
                let requested_preferred_audio_languages =
                    requested_preferred_audio_languages.clone();
                let updated_event = updated_event.clone();
                Box::pin(async move {
                    update_pending_request_preferences_tx(
                        tx,
                        &request_id,
                        requested_quality_profile_id,
                        requested_quality_profile_name,
                        requested_monitor_type,
                        requested_monitor_selection,
                        requested_required_audio_languages,
                        requested_preferred_audio_languages,
                        requested_lease_days,
                        updated_event,
                    )
                    .await
                })
            },
        )
        .await
    }

    async fn reopen_rejected(
        &self,
        request_id: &str,
        reopened_event: NewDomainEvent,
    ) -> AppResult<MediaRequestUpdateResult> {
        let request_id = request_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "reopen_rejected_media_request",
            move |tx| {
                let request_id = request_id.clone();
                let reopened_event = reopened_event.clone();
                Box::pin(async move {
                    let rows = tx
                        .execute(
                            "UPDATE media_requests
                            SET status = {},
                                resolved_by_user_id = NULL,
                                resolved_at = NULL,
                                created_title_id = NULL,
                                approved_quality_profile_id = NULL,
                                approved_quality_profile_name = NULL,
                                approved_lease_days = NULL,
                                updated_at = {}
                          WHERE id = {} AND status = {}",
                            &[
                                SqlArg::Text(MediaRequestStatus::Pending.as_str().to_string()),
                                SqlArg::Timestamp(Utc::now()),
                                SqlArg::Text(request_id.clone()),
                                SqlArg::Text(MediaRequestStatus::Rejected.as_str().to_string()),
                            ],
                        )
                        .await?;
                    if rows == 0 {
                        return Err(AppError::validation_refused(
                            crate::error_reasons::MediaRequestReason::NotDismissed,
                            "only a dismissed media request can be reopened",
                        ));
                    }
                    let event = append_domain_event_tx(tx, reopened_event).await?;
                    let request =
                        load_media_request_tx(tx, &request_id)
                            .await?
                            .ok_or_else(|| {
                                AppError::not_found_reason(
                                    crate::error_reasons::MediaRequestReason::NotFound,
                                    format!("media request {request_id}"),
                                )
                            })?;
                    Ok(MediaRequestUpdateResult { request, event })
                })
            },
        )
        .await
    }

    async fn count_pending_by_facet(
        &self,
        library_ids: &[String],
    ) -> AppResult<MediaRequestCounts> {
        if library_ids.is_empty() {
            return Ok(MediaRequestCounts::default());
        }

        let placeholders = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT facet, COUNT(DISTINCT library_id || ':' || identity_fingerprint) AS count
               FROM media_requests
              WHERE status = {{}} AND library_id IN ({placeholders})
              GROUP BY facet"
        );
        let mut args = vec![SqlArg::Text(
            MediaRequestStatus::Pending.as_str().to_string(),
        )];
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut counts = MediaRequestCounts::default();
        for row in rows {
            let facet_raw = row.text("facet")?;
            let count = row.i64("count")?;
            match MediaFacet::parse(&facet_raw) {
                Some(MediaFacet::Movie) => counts.movie = count,
                Some(MediaFacet::Series) => counts.series = count,
                Some(MediaFacet::Anime) => counts.anime = count,
                // A request whose facet cannot be read is in no count.
                None => {}
            }
        }
        Ok(counts)
    }

    async fn count_pending_by_library_and_facet(
        &self,
        library_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, MediaRequestCounts>> {
        let mut by_library = library_ids
            .iter()
            .map(|library_id| (library_id.clone(), MediaRequestCounts::default()))
            .collect::<std::collections::HashMap<_, _>>();
        for chunk in library_ids.chunks(MEDIA_REQUEST_ID_CHUNK) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            // Grouping by library too: the distinct key already carries it, so
            // each group counts what the single-library read counts.
            let sql = format!(
                "SELECT library_id, facet,
                        COUNT(DISTINCT library_id || ':' || identity_fingerprint) AS count
                   FROM media_requests
                  WHERE status = {{}} AND library_id IN ({placeholders})
                  GROUP BY library_id, facet"
            );
            let mut args = vec![SqlArg::Text(
                MediaRequestStatus::Pending.as_str().to_string(),
            )];
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let library_id = row.text("library_id")?;
                let facet_raw = row.text("facet")?;
                let count = row.i64("count")?;
                let counts = by_library.entry(library_id).or_default();
                match MediaFacet::parse(&facet_raw) {
                    Some(MediaFacet::Movie) => counts.movie = count,
                    Some(MediaFacet::Series) => counts.series = count,
                    Some(MediaFacet::Anime) => counts.anime = count,
                    // A request whose facet cannot be read is in no count.
                    None => {}
                }
            }
        }
        Ok(by_library)
    }

    async fn request_ids_for_title_identity(
        &self,
        library_id: &str,
        external_ids: &[ExternalId],
    ) -> AppResult<Option<Vec<String>>> {
        if external_ids.is_empty() {
            return Ok(Some(Vec::new()));
        }
        // A request's sources are stored trimmed and lowercase, so lowering
        // the title's source compares them without regard to case and still
        // reads only the matching entries of the lookup index.
        let mut clauses = Vec::with_capacity(external_ids.len());
        let mut args = vec![SqlArg::Text(library_id.to_string())];
        for external_id in external_ids {
            clauses.push("(source = {} AND external_id = {})");
            args.push(SqlArg::Text(external_id.source.to_ascii_lowercase()));
            args.push(SqlArg::Text(external_id.value.clone()));
        }
        args.push(SqlArg::I64(MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS as i64 + 1));
        let sql = format!(
            "SELECT DISTINCT request_id
               FROM media_request_external_ids
              WHERE library_id = {{}}
                AND ({})
              LIMIT {{}}",
            clauses.join(" OR ")
        );
        let ids = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("request_id"))
            .collect::<AppResult<Vec<_>>>()?;
        Ok((ids.len() <= MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS).then_some(ids))
    }

    async fn list(&self, query: MediaRequestQuery) -> AppResult<Vec<MediaRequest>> {
        if matches!(&query.library_ids, Some(library_ids) if library_ids.is_empty()) {
            return Ok(Vec::new());
        }

        let (sql, args) = build_media_request_list_sql(&query);
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut requests = rows
            .iter()
            .map(row_to_media_request)
            .collect::<AppResult<Vec<_>>>()?;
        // One query per chunk of the page rather than one per request.
        let owner_ids = requests
            .iter()
            .map(|request| request.id.clone())
            .collect::<Vec<_>>();
        let mut external_ids =
            load_media_request_external_ids_for_requests(&self.datastore, &owner_ids).await?;
        let mut requesters =
            load_media_request_requesters_for_requests(&self.datastore, &owner_ids).await?;
        let mut selections = std::collections::HashMap::new();
        for chunk in owner_ids.chunks(MEDIA_REQUEST_ID_CHUNK) {
            selections.extend(
                load_monitor_selections_for_owners(
                    self.datastore.read_exec(),
                    OWNER_KIND_MEDIA_REQUEST,
                    chunk,
                )
                .await?,
            );
        }
        for request in &mut requests {
            request.external_ids = external_ids.remove(&request.id).unwrap_or_default();
            request.requesters = requesters.remove(&request.id).unwrap_or_default();
            request.requested_monitor_selection = selections.remove(&request.id);
        }
        Ok(requests)
    }

    /// Counts submissions, not joins: `created_by_user_id` is who asked, and a
    /// user who seconded someone else's request did not ask for it.
    async fn count_for_requester(
        &self,
        user_id: &str,
        status: Option<MediaRequestStatus>,
        since: Option<chrono::DateTime<Utc>>,
        excluding_request_id: Option<&str>,
    ) -> AppResult<u64> {
        let mut sql = String::from(
            "SELECT COUNT(*) AS request_count
               FROM media_requests
              WHERE created_by_user_id = {}",
        );
        let mut args = vec![SqlArg::Text(user_id.to_string())];
        if let Some(request_id) = excluding_request_id {
            sql.push_str(" AND id <> {}");
            args.push(SqlArg::Text(request_id.to_string()));
        }
        if let Some(status) = status {
            sql.push_str(" AND status = {}");
            args.push(SqlArg::Text(status.as_str().to_string()));
        }
        if let Some(since) = since {
            sql.push_str(" AND created_at >= {}");
            args.push(SqlArg::Timestamp(since));
        }
        let row = SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &args).await?;
        let Some(row) = row else {
            return Ok(0);
        };
        Ok(row.i64("request_count")?.max(0) as u64)
    }

    /// Every status, every requester: the identity-history facts ask what has
    /// been asked for this title before, and a previous denial is exactly the
    /// row a status filter would hide.
    async fn history_for_fingerprint(
        &self,
        identity_fingerprint: &str,
    ) -> AppResult<Vec<MediaRequest>> {
        let sql = format!(
            "SELECT {REQUEST_COLUMNS}
               FROM media_requests
              WHERE identity_fingerprint = {{}}
                AND {READABLE_FACET_SQL}
              ORDER BY created_at DESC, id DESC"
        );
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(identity_fingerprint.to_string())],
        )
        .await?;
        let mut requests = rows
            .iter()
            .map(row_to_media_request)
            .collect::<AppResult<Vec<_>>>()?;
        let request_ids = requests
            .iter()
            .map(|request| request.id.clone())
            .collect::<Vec<_>>();
        let mut external_ids =
            load_media_request_external_ids_for_requests(&self.datastore, &request_ids).await?;
        for request in &mut requests {
            request.external_ids = external_ids.remove(&request.id).unwrap_or_default();
        }
        Ok(requests)
    }

    /// One statement. The outer aggregate walks the identity's requests through
    /// `idx_media_requests_fingerprint_created`; the people subquery adds the
    /// joined co-requesters through the `media_request_requesters` primary key.
    async fn fingerprint_history_summary(
        &self,
        identity_fingerprint: &str,
        requester_user_id: &str,
        excluding_request_id: Option<&str>,
    ) -> AppResult<MediaRequestFingerprintSummary> {
        let excluding_outer = if excluding_request_id.is_some() {
            " AND id <> {}"
        } else {
            ""
        };
        let excluding_inner = if excluding_request_id.is_some() {
            " AND r.id <> {}"
        } else {
            ""
        };
        let sql = format!(
            "SELECT COUNT(*) AS request_count,
                    COALESCE(SUM(CASE WHEN status = {{}} THEN 1 ELSE 0 END), 0) AS rejected_count,
                    COALESCE(SUM(CASE WHEN status = {{}} THEN 1 ELSE 0 END), 0) AS approved_count,
                    COALESCE(SUM(CASE WHEN status = {{}} AND created_by_user_id <> {{}}
                                      THEN 1 ELSE 0 END), 0) AS other_pending_count,
                    (SELECT COUNT(*) FROM (
                        SELECT r.created_by_user_id AS user_id
                          FROM media_requests r
                         WHERE r.identity_fingerprint = {{}}{excluding_inner}
                        UNION
                        SELECT q.user_id AS user_id
                          FROM media_requests r
                          JOIN media_request_requesters q ON q.request_id = r.id
                         WHERE r.identity_fingerprint = {{}}{excluding_inner}
                    ) people WHERE people.user_id <> {{}}) AS other_requester_count
               FROM media_requests
              WHERE identity_fingerprint = {{}}{excluding_outer}"
        );
        let fingerprint = SqlArg::Text(identity_fingerprint.to_string());
        let requester = SqlArg::Text(requester_user_id.to_string());
        let excluding = excluding_request_id.map(|id| SqlArg::Text(id.to_string()));
        let mut args = vec![
            SqlArg::Text(MediaRequestStatus::Rejected.as_str().to_string()),
            SqlArg::Text(MediaRequestStatus::Approved.as_str().to_string()),
            SqlArg::Text(MediaRequestStatus::Pending.as_str().to_string()),
            requester.clone(),
        ];
        for _ in 0..2 {
            args.push(fingerprint.clone());
            args.extend(excluding.clone());
        }
        args.push(requester);
        args.push(fingerprint);
        args.extend(excluding);
        let Some(row) = SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &args).await?
        else {
            return Ok(MediaRequestFingerprintSummary::default());
        };
        let count = |column: &str| row.i64(column).map(|value| value.max(0) as u64);
        Ok(MediaRequestFingerprintSummary {
            request_count: count("request_count")?,
            any_rejected: count("rejected_count")? > 0,
            any_approved: count("approved_count")? > 0,
            other_requester_count: count("other_requester_count")?,
            pending_by_other_requester: count("other_pending_count")? > 0,
        })
    }

    /// Served by `idx_media_requests_requester_created` on the request side
    /// and the titles primary key on the join.
    async fn count_created_titles_in_library_for_requester(
        &self,
        user_id: &str,
        library_id: &str,
    ) -> AppResult<u64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(DISTINCT t.id) AS title_count
               FROM media_requests r
               JOIN titles t ON t.id = r.created_title_id
              WHERE r.created_by_user_id = {}
                AND t.library_id = {}",
            &[
                SqlArg::Text(user_id.to_string()),
                SqlArg::Text(library_id.to_string()),
            ],
        )
        .await?;
        Ok(row
            .map(|row| row.i64("title_count"))
            .transpose()?
            .unwrap_or(0)
            .max(0) as u64)
    }

    /// One statement over the requester's own submissions, served by
    /// `idx_media_requests_requester_created`. Each conditional sum repeats
    /// the filter of the matching `count_for_requester` call, and the latest
    /// creation time is the row `latest_request_at_for_user` orders first.
    async fn requester_history_summary(
        &self,
        user_id: &str,
        since: chrono::DateTime<Utc>,
        excluding_request_id: Option<&str>,
    ) -> AppResult<MediaRequestRequesterSummary> {
        let excluding = if excluding_request_id.is_some() {
            " AND id <> {}"
        } else {
            ""
        };
        let sql = format!(
            "SELECT COALESCE(SUM(CASE WHEN status = {{}} THEN 1 ELSE 0 END), 0) AS pending_count,
                    COALESCE(SUM(CASE WHEN status = {{}} AND created_at >= {{}}
                                      THEN 1 ELSE 0 END), 0) AS approved_since_count,
                    COALESCE(SUM(CASE WHEN status = {{}} AND created_at >= {{}}
                                      THEN 1 ELSE 0 END), 0) AS rejected_since_count,
                    COALESCE(SUM(CASE WHEN status = {{}} THEN 1 ELSE 0 END), 0) AS approved_count,
                    MAX(created_at) AS latest_created_at
               FROM media_requests
              WHERE created_by_user_id = {{}}{excluding}"
        );
        let status = |status: MediaRequestStatus| SqlArg::Text(status.as_str().to_string());
        let mut args = vec![
            status(MediaRequestStatus::Pending),
            status(MediaRequestStatus::Approved),
            SqlArg::Timestamp(since),
            status(MediaRequestStatus::Rejected),
            SqlArg::Timestamp(since),
            status(MediaRequestStatus::Approved),
            SqlArg::Text(user_id.to_string()),
        ];
        if let Some(request_id) = excluding_request_id {
            args.push(SqlArg::Text(request_id.to_string()));
        }
        let Some(row) = SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &args).await?
        else {
            return Ok(MediaRequestRequesterSummary::default());
        };
        let count = |column: &str| row.i64(column).map(|value| value.max(0) as u64);
        Ok(MediaRequestRequesterSummary {
            pending_count: count("pending_count")?,
            approved_since_count: count("approved_since_count")?,
            rejected_since_count: count("rejected_since_count")?,
            approved_count: count("approved_count")?,
            latest_request_at: row.opt_timestamp("latest_created_at")?,
        })
    }

    async fn staged_metadata(
        &self,
        staging_key: &str,
    ) -> AppResult<Option<StagedMediaRequestMetadata>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT staging_key, payload_json, staged_at
               FROM media_request_staged_metadata
              WHERE staging_key = {}",
            &[SqlArg::Text(staging_key.to_string())],
        )
        .await?;
        row.map(|row| {
            Ok(StagedMediaRequestMetadata {
                staging_key: row.text("staging_key")?,
                payload_json: row.text("payload_json")?,
                staged_at: row.timestamp("staged_at")?,
            })
        })
        .transpose()
    }

    async fn stage_metadata(&self, record: &StagedMediaRequestMetadata) -> AppResult<()> {
        let args = vec![
            SqlArg::Text(record.staging_key.clone()),
            SqlArg::Text(record.payload_json.clone()),
            SqlArg::Timestamp(record.staged_at),
        ];
        SqlRuntime::run_in_transaction(&self.datastore, "stage_media_request_metadata", move |tx| {
            let args = args.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO media_request_staged_metadata
                         (staging_key, payload_json, staged_at)
                     VALUES ({}, {}, {})
                     ON CONFLICT (staging_key) DO UPDATE SET
                         payload_json = excluded.payload_json,
                         staged_at = excluded.staged_at",
                    &args,
                )
                .await
                .map(|_| ())
            })
        })
        .await
    }

    async fn staged_metadata_many(
        &self,
        staging_keys: &[String],
    ) -> AppResult<Vec<StagedMediaRequestMetadata>> {
        let mut records = Vec::with_capacity(staging_keys.len());
        for chunk in staging_keys.chunks(STAGED_METADATA_READ_CHUNK) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "SELECT staging_key, payload_json, staged_at
                   FROM media_request_staged_metadata
                  WHERE staging_key IN ({placeholders})"
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                records.push(StagedMediaRequestMetadata {
                    staging_key: row.text("staging_key")?,
                    payload_json: row.text("payload_json")?,
                    staged_at: row.timestamp("staged_at")?,
                });
            }
        }
        Ok(records)
    }

    async fn stage_metadata_many(&self, records: &[StagedMediaRequestMetadata]) -> AppResult<()> {
        if records.is_empty() {
            return Ok(());
        }
        let rows: Vec<Vec<SqlArg>> = records
            .iter()
            .map(|record| {
                vec![
                    SqlArg::Text(record.staging_key.clone()),
                    SqlArg::Text(record.payload_json.clone()),
                    SqlArg::Timestamp(record.staged_at),
                ]
            })
            .collect();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "stage_media_request_metadata_batch",
            move |tx| {
                let rows = rows.clone();
                Box::pin(async move {
                    for args in &rows {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "INSERT INTO media_request_staged_metadata
                                 (staging_key, payload_json, staged_at)
                             VALUES ({}, {}, {})
                             ON CONFLICT (staging_key) DO UPDATE SET
                                 payload_json = excluded.payload_json,
                                 staged_at = excluded.staged_at",
                            args,
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    /// The select is served by `idx_media_request_staged_metadata_staged_at`,
    /// so a pass with nothing old enough reads the index and writes nothing.
    async fn delete_staged_metadata_before(
        &self,
        cutoff: chrono::DateTime<Utc>,
        limit: usize,
    ) -> AppResult<usize> {
        let limit = limit.min(STAGED_METADATA_DELETE_CHUNK);
        if limit == 0 {
            return Ok(0);
        }
        let keys: Vec<String> = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT staging_key FROM media_request_staged_metadata
              WHERE staged_at < {}
              ORDER BY staged_at
              LIMIT {}",
            &[SqlArg::Timestamp(cutoff), SqlArg::I64(limit as i64)],
        )
        .await?
        .iter()
        .map(|row| row.text("staging_key"))
        .collect::<AppResult<_>>()?;
        if keys.is_empty() {
            return Ok(0);
        }
        let placeholders = std::iter::repeat_n("{}", keys.len())
            .collect::<Vec<_>>()
            .join(", ");
        // The cutoff is repeated so a record staged again since the select
        // is kept.
        let sql = format!(
            "DELETE FROM media_request_staged_metadata
              WHERE staging_key IN ({placeholders}) AND staged_at < {{}}"
        );
        let mut args: Vec<SqlArg> = keys.into_iter().map(SqlArg::Text).collect();
        args.push(SqlArg::Timestamp(cutoff));
        let removed = SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_staged_media_request_metadata",
            move |tx| {
                let args = args.clone();
                let sql = sql.clone();
                Box::pin(async move { SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await })
            },
        )
        .await?;
        Ok(removed as usize)
    }

    async fn latest_request_at_for_user(
        &self,
        user_id: &str,
        excluding_request_id: Option<&str>,
    ) -> AppResult<Option<chrono::DateTime<Utc>>> {
        let mut sql =
            String::from("SELECT created_at FROM media_requests WHERE created_by_user_id = {}");
        let mut args = vec![SqlArg::Text(user_id.to_string())];
        if let Some(request_id) = excluding_request_id {
            sql.push_str(" AND id <> {}");
            args.push(SqlArg::Text(request_id.to_string()));
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT 1");
        let row = SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &args).await?;
        row.map(|row| row.timestamp("created_at")).transpose()
    }

    async fn record_decision_on_request(
        &self,
        request_id: &str,
        decision_id: Option<&str>,
        rule_set_ids: &[String],
        tags: &[String],
        switched_off_profiles: &[scryer_domain::ProfileSlot],
    ) -> AppResult<()> {
        let switched_off_profiles = switched_off_profiles
            .iter()
            .map(|key| key.as_str().to_string())
            .collect::<Vec<_>>();
        SqlRuntime::execute_write(
            &self.datastore,
            "record_media_request_decision",
            "UPDATE media_requests
                SET decision_id = {},
                    decided_by_rule_set_ids = {},
                    policy_tags_json = {},
                    rule_switched_off_profiles_json = {},
                    updated_at = {}
              WHERE id = {}",
            vec![
                SqlArg::OptText(decision_id.map(str::to_string)),
                SqlArg::Text(json_array_text(rule_set_ids)?),
                SqlArg::Text(json_array_text(tags)?),
                SqlArg::Text(json_array_text(&switched_off_profiles)?),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(request_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn rewrite_pending_policy_tag(
        &self,
        label: &str,
        replacement: Option<&str>,
    ) -> AppResult<u64> {
        // The rewrite happens in Rust rather than in SQL: `policy_tags_json` is
        // a JSON array whose element functions differ between SQLite and
        // Postgres, and the pending set is small by construction — it is the
        // approver's queue.
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, policy_tags_json
               FROM media_requests
              WHERE status = 'pending'",
            &[],
        )
        .await?;

        let mut changed = 0_u64;
        for row in rows {
            let id = row.text("id")?;
            let tags = parse_json_array(&row, "policy_tags_json")?;
            if !tags.iter().any(|tag| tag == label) {
                continue;
            }
            let mut next: Vec<String> = tags.into_iter().filter(|tag| tag != label).collect();
            if let Some(replacement) = replacement
                && !next.iter().any(|tag| tag == replacement)
            {
                next.push(replacement.to_string());
            }
            SqlRuntime::execute_write(
                &self.datastore,
                "rewrite_media_request_policy_tag",
                "UPDATE media_requests
                    SET policy_tags_json = {},
                        updated_at = {}
                  WHERE id = {}
                    AND status = 'pending'",
                vec![
                    SqlArg::Text(json_array_text(&next)?),
                    SqlArg::Timestamp(Utc::now()),
                    SqlArg::Text(id),
                ],
            )
            .await?;
            changed += 1;
        }
        Ok(changed)
    }
}

/// Every read of `media_requests` selects the same column list, so the policy
/// columns 0223 added cannot be picked up by one path and missed by another.
const REQUEST_COLUMNS: &str = "id, library_id, facet, status, identity_fingerprint, title,
        sort_title, slug, poster_url, background_url, year, overview, runtime_minutes, language,
        content_status, rating_summary_json,
        requested_quality_profile_id, requested_quality_profile_name, requested_monitor_type,
        requested_required_audio_languages_json, requested_preferred_audio_languages_json,
        resolved_by_user_id, resolved_at, created_title_id,
        approved_quality_profile_id, approved_quality_profile_name,
        requested_lease_days, approved_lease_days, decision_id, decided_by_rule_set_ids,
        policy_tags_json, metadata_snapshot_json, origin_kind, origin_subscription_id,
        created_by_user_id, created_at, updated_at";

/// The added quality profiles the request rules switched off for
/// `request_id`, as stamped on its row. A key that no longer parses is left
/// out: it names no quality profile a library adds.
async fn rule_switched_off_profiles_tx(
    tx: &mut SqlTx<'_>,
    request_id: &str,
) -> AppResult<Vec<scryer_domain::ProfileSlot>> {
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT rule_switched_off_profiles_json FROM media_requests WHERE id = {}",
        &[SqlArg::Text(request_id.to_string())],
    )
    .await?
    else {
        return Ok(Vec::new());
    };
    Ok(parse_json_array(&row, "rule_switched_off_profiles_json")?
        .iter()
        .filter_map(|key| scryer_domain::ProfileSlot::parse_added(key))
        .collect())
}

async fn insert_media_request_tx(
    tx: &mut SqlTx<'_>,
    request: &NewMediaRequest,
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    let rating_summary_json =
        scryer_codec::json::to_string(&request.rating_summary).map_err(|error| {
            AppError::Repository(format!("serialize media request rating summary: {error}"))
        })?;
    // The column is NOT NULL with a `{}` default; an empty snapshot string from
    // a caller that captured nothing must land as that same empty object rather
    // than as invalid JSON.
    let metadata_snapshot_json = if request.metadata_snapshot_json.trim().is_empty() {
        "{}".to_string()
    } else {
        request.metadata_snapshot_json.clone()
    };
    tx.execute(
        "INSERT INTO media_requests (
            id, library_id, facet, status, identity_fingerprint, title, sort_title, slug,
            poster_url, background_url, year, overview, runtime_minutes, language, content_status,
            rating_summary_json,
            requested_quality_profile_id, requested_quality_profile_name,
            requested_monitor_type,
            requested_required_audio_languages_json, requested_preferred_audio_languages_json,
            requested_lease_days, metadata_snapshot_json,
            origin_kind, origin_subscription_id,
            created_by_user_id, created_at, updated_at
        ) VALUES (
            {}, {}, {}, {}, {}, {}, {}, {},
            {}, {}, {}, {}, {}, {}, {},
            {},
            {}, {}, {},
            {}, {},
            {}, {},
            {}, {},
            {}, {}, {}
        )",
        &[
            SqlArg::Text(request.id.clone()),
            SqlArg::Text(request.library_id.clone()),
            SqlArg::Text(request.facet.as_str().to_string()),
            SqlArg::Text(MediaRequestStatus::Pending.as_str().to_string()),
            SqlArg::Text(request.identity_fingerprint.clone()),
            SqlArg::Text(request.title.clone()),
            SqlArg::OptText(request.sort_title.clone()),
            SqlArg::OptText(request.slug.clone()),
            SqlArg::OptText(request.poster_url.clone()),
            SqlArg::OptText(request.background_url.clone()),
            SqlArg::OptI32(request.year),
            SqlArg::OptText(request.overview.clone()),
            SqlArg::OptI32(request.runtime_minutes),
            SqlArg::OptText(request.language.clone()),
            SqlArg::OptText(request.content_status.clone()),
            SqlArg::Text(rating_summary_json),
            SqlArg::OptText(request.requested_quality_profile_id.clone()),
            SqlArg::OptText(request.requested_quality_profile_name.clone()),
            SqlArg::OptText(request.requested_monitor_type.clone()),
            SqlArg::OptText(audio_languages_json(
                request.requested_required_audio_languages.as_deref(),
            )?),
            SqlArg::OptText(audio_languages_json(
                request.requested_preferred_audio_languages.as_deref(),
            )?),
            SqlArg::OptI64(request.requested_lease_days),
            SqlArg::Text(metadata_snapshot_json),
            SqlArg::Text(request.origin.as_str().to_string()),
            SqlArg::OptText(request.origin.subscription_id().map(str::to_string)),
            SqlArg::Text(request.created_by_user_id.clone()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    Ok(())
}

async fn insert_media_request_external_ids_tx(
    tx: &mut SqlTx<'_>,
    request_id: &str,
    library_id: &str,
    external_ids: &[ExternalId],
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    for external_id in external_ids {
        tx.execute(
            "INSERT INTO media_request_external_ids (
                request_id, library_id, source, external_id, created_at
            ) VALUES ({}, {}, {}, {}, {})
            ON CONFLICT (request_id, source, external_id) DO NOTHING",
            &[
                SqlArg::Text(request_id.to_string()),
                SqlArg::Text(library_id.to_string()),
                SqlArg::Text(external_id.source.clone()),
                SqlArg::Text(external_id.value.clone()),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }
    Ok(())
}

async fn insert_media_request_requester_tx(
    tx: &mut SqlTx<'_>,
    request_id: &str,
    user_id: &str,
    requested_at: chrono::DateTime<Utc>,
) -> AppResult<bool> {
    let rows = tx
        .execute(
            "INSERT INTO media_request_requesters (request_id, user_id, requested_at)
             VALUES ({}, {}, {})
             ON CONFLICT (request_id, user_id) DO NOTHING",
            &[
                SqlArg::Text(request_id.to_string()),
                SqlArg::Text(user_id.to_string()),
                SqlArg::Timestamp(requested_at),
            ],
        )
        .await?;
    Ok(rows > 0)
}

async fn resolve_pending_overlapping_tx(
    tx: &mut SqlTx<'_>,
    request: &MediaRequest,
    resolution: MediaRequestResolution,
) -> AppResult<MediaRequestResolutionResult> {
    let resolved_at = resolution.resolved_at;
    let mut args = vec![
        SqlArg::Text(resolution.status.as_str().to_string()),
        SqlArg::OptText(resolution.resolved_by_user_id),
        SqlArg::Timestamp(resolved_at),
        SqlArg::OptText(resolution.created_title_id),
        SqlArg::OptText(resolution.approved_quality_profile_id),
        SqlArg::OptText(resolution.approved_quality_profile_name),
        SqlArg::Text(request.id.clone()),
        SqlArg::OptI64(resolution.approved_lease_days),
        SqlArg::Text(resolution.status.as_str().to_string()),
        SqlArg::Text(request.id.clone()),
        SqlArg::OptText(resolution.decision_id.clone()),
        SqlArg::Text(request.id.clone()),
        SqlArg::Text(json_array_text(&resolution.decided_by_rule_set_ids)?),
        SqlArg::Text(request.id.clone()),
        SqlArg::Text(json_array_text(&resolution.policy_tags)?),
        SqlArg::Timestamp(resolved_at),
    ];

    let where_clause = if request.is_list_series_movie() {
        args.push(SqlArg::Text(request.library_id.clone()));
        args.push(SqlArg::Text(request.identity_fingerprint.clone()));
        "status = 'pending' AND library_id = {} AND identity_fingerprint = {}".to_string()
    } else if request.external_ids.is_empty()
        || (resolution.status == MediaRequestStatus::Rejected
            && request.requested_monitor_type.as_deref() == Some("advanced"))
    {
        args.push(SqlArg::Text(request.id.clone()));
        args.push(SqlArg::Text(
            MediaRequestStatus::Pending.as_str().to_string(),
        ));
        "id = {} AND status = {}".to_string()
    } else {
        args.push(SqlArg::Text(
            MediaRequestStatus::Pending.as_str().to_string(),
        ));
        args.push(SqlArg::Text(request.library_id.clone()));
        args.push(SqlArg::Text(request.facet.as_str().to_string()));
        // An advanced request asks for its own seasons: approving one leaves
        // other advanced requests pending, and rejecting a whole-title
        // request does not reject them.
        let selection_filter = if request.requested_monitor_type.as_deref() == Some("advanced") {
            args.push(SqlArg::Text(request.id.clone()));
            "AND (id = {} OR COALESCE(requested_monitor_type, '') <> 'advanced')"
        } else if resolution.status == MediaRequestStatus::Rejected {
            "AND COALESCE(requested_monitor_type, '') <> 'advanced'"
        } else {
            ""
        };
        args.push(SqlArg::Text(request.library_id.clone()));
        let overlap_clauses = std::iter::repeat_n(
            "(source = {} AND external_id = {})",
            request.external_ids.len(),
        )
        .collect::<Vec<_>>()
        .join(" OR ");
        for external_id in &request.external_ids {
            args.push(SqlArg::Text(external_id.source.clone()));
            args.push(SqlArg::Text(external_id.value.clone()));
        }
        format!(
            "status = {{}}
             AND library_id = {{}}
             AND facet = {{}}
             AND identity_fingerprint NOT LIKE 'list-movie:%'
             {selection_filter}
             AND id IN (
                 SELECT DISTINCT request_id
                   FROM media_request_external_ids
                  WHERE library_id = {{}}
                    AND ({overlap_clauses})
             )"
        )
    };

    let sql = format!(
        "UPDATE media_requests
            SET status = {{}},
                resolved_by_user_id = {{}},
                resolved_at = {{}},
                created_title_id = {{}},
                approved_quality_profile_id = {{}},
                approved_quality_profile_name = {{}},
                approved_lease_days = CASE WHEN id = {{}} THEN {{}}
                    WHEN {{}} = 'approved' THEN requested_lease_days ELSE NULL END,
                decision_id = CASE WHEN id = {{}} THEN {{}} ELSE decision_id END,
                decided_by_rule_set_ids = CASE WHEN id = {{}} THEN {{}} ELSE decided_by_rule_set_ids END,
                policy_tags_json = CASE WHEN id = {{}} THEN {{}} ELSE policy_tags_json END,
                updated_at = {{}}
          WHERE {where_clause}
          RETURNING {REQUEST_COLUMNS}"
    );
    let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await?;
    for row in &rows {
        let resolved = row_to_media_request(row)?;
        if resolved.status == MediaRequestStatus::Approved {
            create_approved_request_claim_tx(tx, &resolved).await?;
        }
        if resolved.id != request.id {
            let mut event = resolution.event.clone();
            event.event_id = scryer_domain::Id::new().0;
            if let scryer_domain::DomainEventPayload::MediaRequestApproved(data)
            | scryer_domain::DomainEventPayload::MediaRequestRejected(data) = &mut event.payload
            {
                data.request_id = resolved.id.clone();
                data.title_name = resolved.title.clone();
                data.external_ids =
                    load_media_request_external_ids(SqlExec::Tx(tx), &resolved.id).await?;
                data.requested_quality_profile_id = resolved.requested_quality_profile_id;
                data.requested_quality_profile_name = resolved.requested_quality_profile_name;
                data.requested_monitor_type = resolved.requested_monitor_type;
                data.approved_lease_days = resolved.approved_lease_days;
                data.decided_by_rule_set_ids = resolved.decided_by_rule_set_ids;
                data.decision_reason_codes.clear();
                data.policy_tags = resolved.policy_tags;
            }
            append_domain_event_tx(tx, event).await?;
        }
    }
    let event = if !rows.is_empty() {
        Some(append_domain_event_tx(tx, resolution.event).await?)
    } else {
        None
    };
    Ok(MediaRequestResolutionResult {
        updated: rows.len() as u64,
        event,
    })
}

/// The approval and its lease commit together. If claim persistence fails, the
/// request stays pending, with no approval event, so an operator can retry. A
/// request approved without a lease (none, or zero days) writes no claim.
async fn create_approved_request_claim_tx(
    tx: &mut SqlTx<'_>,
    request: &MediaRequest,
) -> AppResult<()> {
    if request.is_list_series_movie() {
        return Ok(());
    }
    let Some(lease_days) = request.approved_lease_days.filter(|days| *days > 0) else {
        return Ok(());
    };
    let title_id = request.created_title_id.as_ref().ok_or_else(|| {
        AppError::Repository("approved request has no title for its retention claim".into())
    })?;
    let now = request.resolved_at.unwrap_or(request.updated_at);
    tx.execute(
        "INSERT INTO lifecycle_claims
         (id, title_id, library_id, producer, producer_ref, kind, state, duration_days,
          starts_at, expires_at, created_by, created_at, updated_at, released_reason)
         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
        &[
            SqlArg::Text(scryer_domain::Id::new().0),
            SqlArg::Text(title_id.clone()),
            SqlArg::Text(request.library_id.clone()),
            SqlArg::Text("request_lease".into()),
            SqlArg::Text(request.id.clone()),
            SqlArg::Text("retain_until".into()),
            SqlArg::Text("dormant".into()),
            SqlArg::OptI64(Some(lease_days)),
            SqlArg::OptTimestamp(None),
            SqlArg::OptTimestamp(None),
            SqlArg::Text(request.created_by_user_id.clone()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
            SqlArg::OptText(None),
        ],
    )
    .await?;
    Ok(())
}

async fn resolve_pending_tx(
    tx: &mut SqlTx<'_>,
    request_id: &str,
    resolution: MediaRequestResolution,
) -> AppResult<MediaRequestResolutionResult> {
    let resolved_at = resolution.resolved_at;
    let rows = tx
        .execute(
            "UPDATE media_requests
                SET status = {},
                    resolved_by_user_id = {},
                    resolved_at = {},
                    created_title_id = {},
                    approved_quality_profile_id = {},
                    approved_quality_profile_name = {},
                    approved_lease_days = {},
                    decision_id = {},
                    decided_by_rule_set_ids = {},
                    policy_tags_json = {},
                    updated_at = {}
              WHERE id = {} AND status = {}",
            &[
                SqlArg::Text(resolution.status.as_str().to_string()),
                SqlArg::OptText(resolution.resolved_by_user_id),
                SqlArg::Timestamp(resolved_at),
                SqlArg::OptText(resolution.created_title_id),
                SqlArg::OptText(resolution.approved_quality_profile_id),
                SqlArg::OptText(resolution.approved_quality_profile_name),
                SqlArg::OptI64(resolution.approved_lease_days),
                SqlArg::OptText(resolution.decision_id),
                SqlArg::Text(json_array_text(&resolution.decided_by_rule_set_ids)?),
                SqlArg::Text(json_array_text(&resolution.policy_tags)?),
                SqlArg::Timestamp(resolved_at),
                SqlArg::Text(request_id.to_string()),
                SqlArg::Text(MediaRequestStatus::Pending.as_str().to_string()),
            ],
        )
        .await?;
    if rows > 0 && resolution.status == MediaRequestStatus::Approved {
        let row = SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            &format!("SELECT {REQUEST_COLUMNS} FROM media_requests WHERE id = {{}}"),
            &[SqlArg::Text(request_id.to_string())],
        )
        .await?
        .ok_or_else(|| AppError::Repository("resolved request disappeared".into()))?;
        create_approved_request_claim_tx(tx, &row_to_media_request(&row)?).await?;
    }
    let event = if rows > 0 {
        Some(append_domain_event_tx(tx, resolution.event).await?)
    } else {
        None
    };
    Ok(MediaRequestResolutionResult {
        updated: rows,
        event,
    })
}

// One parameter per column the edit writes, mirroring the port method it
// implements; a struct here would only rename the same eight values.
#[allow(clippy::too_many_arguments)]
async fn update_pending_request_preferences_tx(
    tx: &mut SqlTx<'_>,
    request_id: &str,
    requested_quality_profile_id: String,
    requested_quality_profile_name: String,
    requested_monitor_type: Option<String>,
    requested_monitor_selection: Option<MonitorSelection>,
    requested_required_audio_languages: Option<Vec<String>>,
    requested_preferred_audio_languages: Option<Vec<String>>,
    requested_lease_days: Option<i64>,
    updated_event: NewDomainEvent,
) -> AppResult<MediaRequestUpdateResult> {
    let now = Utc::now();
    let rows = tx
        .execute(
            "UPDATE media_requests
                SET requested_quality_profile_id = {},
                    requested_quality_profile_name = {},
                    requested_monitor_type = {},
                    requested_required_audio_languages_json = {},
                    requested_preferred_audio_languages_json = {},
                    requested_lease_days = {},
                    updated_at = {}
              WHERE id = {} AND status = {}",
            &[
                SqlArg::Text(requested_quality_profile_id),
                SqlArg::Text(requested_quality_profile_name),
                SqlArg::OptText(requested_monitor_type),
                SqlArg::OptText(audio_languages_json(
                    requested_required_audio_languages.as_deref(),
                )?),
                SqlArg::OptText(audio_languages_json(
                    requested_preferred_audio_languages.as_deref(),
                )?),
                SqlArg::OptI64(requested_lease_days),
                SqlArg::Timestamp(now),
                SqlArg::Text(request_id.to_string()),
                SqlArg::Text(MediaRequestStatus::Pending.as_str().to_string()),
            ],
        )
        .await?;
    if rows == 0 {
        return Err(AppError::validation_refused(
            crate::error_reasons::MediaRequestReason::StateNotPending,
            "media request is no longer pending",
        ));
    }

    replace_monitor_selection_tx(
        tx,
        OWNER_KIND_MEDIA_REQUEST,
        request_id,
        requested_monitor_selection.as_ref(),
    )
    .await?;

    let event = append_domain_event_tx(tx, updated_event).await?;
    let request = load_media_request_tx(tx, request_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::MediaRequestReason::NotFound,
                format!("media request {request_id}"),
            )
        })?;
    Ok(MediaRequestUpdateResult { request, event })
}

async fn load_media_request_tx(
    tx: &mut SqlTx<'_>,
    request_id: &str,
) -> AppResult<Option<MediaRequest>> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!(
            "SELECT {REQUEST_COLUMNS}
               FROM media_requests
              WHERE id = {{}}"
        ),
        &[SqlArg::Text(request_id.to_string())],
    )
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };
    if !facet_readable(&row)? {
        return Ok(None);
    }

    let mut request = row_to_media_request(&row)?;
    request.external_ids = load_media_request_external_ids(SqlExec::Tx(tx), request_id).await?;
    request.requesters = load_media_request_requesters(SqlExec::Tx(tx), request_id).await?;
    request.requested_monitor_selection =
        load_monitor_selection(SqlExec::Tx(tx), OWNER_KIND_MEDIA_REQUEST, request_id).await?;
    Ok(Some(request))
}

async fn load_media_request_external_ids(
    exec: SqlExec<'_, '_>,
    request_id: &str,
) -> AppResult<Vec<ExternalId>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT source, external_id
           FROM media_request_external_ids
          WHERE request_id = {}
          ORDER BY source, external_id",
        &[SqlArg::Text(request_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(ExternalId::new(
                row.text("source")?,
                row.text("external_id")?,
            ))
        })
        .collect()
}

/// Request ids per `IN (...)` list, well under every engine's bind ceiling.
const MEDIA_REQUEST_ID_CHUNK: usize = 900;

/// [`load_media_request_external_ids`] for many requests; each request's ids
/// keep the per-request `source, external_id` order.
async fn load_media_request_external_ids_for_requests(
    datastore: &StoreDatastore,
    request_ids: &[String],
) -> AppResult<std::collections::HashMap<String, Vec<ExternalId>>> {
    let mut by_request: std::collections::HashMap<String, Vec<ExternalId>> =
        std::collections::HashMap::new();
    for chunk in request_ids.chunks(MEDIA_REQUEST_ID_CHUNK) {
        let placeholders = std::iter::repeat_n("{}", chunk.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT request_id, source, external_id
               FROM media_request_external_ids
              WHERE request_id IN ({placeholders})
              ORDER BY request_id, source, external_id"
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
            by_request
                .entry(row.text("request_id")?)
                .or_default()
                .push(ExternalId::new(
                    row.text("source")?,
                    row.text("external_id")?,
                ));
        }
    }
    Ok(by_request)
}

/// [`load_media_request_requesters`] for many requests; each request's
/// requesters keep the per-request `requested_at, username` order.
async fn load_media_request_requesters_for_requests(
    datastore: &StoreDatastore,
    request_ids: &[String],
) -> AppResult<std::collections::HashMap<String, Vec<MediaRequestRequester>>> {
    let mut by_request: std::collections::HashMap<String, Vec<MediaRequestRequester>> =
        std::collections::HashMap::new();
    for chunk in request_ids.chunks(MEDIA_REQUEST_ID_CHUNK) {
        let placeholders = std::iter::repeat_n("{}", chunk.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT mrr.request_id,
                    mrr.user_id,
                    users.username,
                    (
                        SELECT account.avatar_url
                          FROM user_external_accounts account
                         WHERE account.user_id = mrr.user_id
                           AND account.status = 'active'
                           AND account.avatar_url IS NOT NULL
                           AND account.avatar_url <> ''
                         ORDER BY COALESCE(
                             account.last_login_at,
                             account.verified_at,
                             account.updated_at,
                             account.created_at
                         ) DESC, account.id ASC
                         LIMIT 1
                    ) AS avatar_url,
                    mrr.requested_at
               FROM media_request_requesters mrr
               JOIN users ON users.id = mrr.user_id
              WHERE mrr.request_id IN ({placeholders})
              ORDER BY mrr.request_id, mrr.requested_at ASC, users.username ASC"
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
            by_request
                .entry(row.text("request_id")?)
                .or_default()
                .push(MediaRequestRequester {
                    user_id: row.text("user_id")?,
                    username: row.text("username")?,
                    avatar_url: row.opt_text("avatar_url")?,
                    requested_at: row.timestamp("requested_at")?,
                });
        }
    }
    Ok(by_request)
}

async fn load_media_request_requesters(
    exec: SqlExec<'_, '_>,
    request_id: &str,
) -> AppResult<Vec<MediaRequestRequester>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT mrr.user_id,
                users.username,
                (
                    SELECT account.avatar_url
                      FROM user_external_accounts account
                     WHERE account.user_id = mrr.user_id
                       AND account.status = 'active'
                       AND account.avatar_url IS NOT NULL
                       AND account.avatar_url <> ''
                     ORDER BY COALESCE(
                         account.last_login_at,
                         account.verified_at,
                         account.updated_at,
                         account.created_at
                     ) DESC, account.id ASC
                     LIMIT 1
                ) AS avatar_url,
                mrr.requested_at
           FROM media_request_requesters mrr
           JOIN users ON users.id = mrr.user_id
          WHERE mrr.request_id = {}
          ORDER BY mrr.requested_at ASC, users.username ASC",
        &[SqlArg::Text(request_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(MediaRequestRequester {
                user_id: row.text("user_id")?,
                username: row.text("username")?,
                avatar_url: row.opt_text("avatar_url")?,
                requested_at: row.timestamp("requested_at")?,
            })
        })
        .collect()
}

fn build_media_request_list_sql(query: &MediaRequestQuery) -> (String, Vec<SqlArg>) {
    let mut sql = format!(
        "SELECT {REQUEST_COLUMNS}
           FROM media_requests
          WHERE 1 = 1"
    );
    let mut args = Vec::new();

    if let Some(facet) = &query.facet {
        sql.push_str(" AND facet = {}");
        args.push(SqlArg::Text(facet.as_str().to_string()));
    } else {
        sql.push_str(" AND ");
        sql.push_str(READABLE_FACET_SQL);
    }

    if let Some(status) = query.status {
        sql.push_str(" AND status = {}");
        args.push(SqlArg::Text(status.as_str().to_string()));
    }

    if let Some(library_ids) = &query.library_ids {
        let placeholders = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        sql.push_str(&format!(" AND library_id IN ({placeholders})"));
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));
    }

    // Served by `idx_media_requests_created_title`: a title has few requests.
    if let Some(created_title_id) = &query.created_title_id {
        sql.push_str(" AND created_title_id = {}");
        args.push(SqlArg::Text(created_title_id.clone()));
    }

    if let Some(requester_user_id) = &query.requester_user_id {
        sql.push_str(
            " AND id IN (
                SELECT request_id
                  FROM media_request_requesters
                 WHERE user_id = {}
            )",
        );
        args.push(SqlArg::Text(requester_user_id.clone()));
    }

    // `id` settles ties, so a page boundary never splits or repeats requests
    // written in the same instant.
    sql.push_str(match query.order {
        MediaRequestOrder::RecentlyUpdated => " ORDER BY updated_at DESC, created_at DESC, id DESC",
        MediaRequestOrder::OldestCreated => " ORDER BY created_at ASC, id ASC",
    });
    if let Some(limit) = query.limit {
        sql.push_str(" LIMIT {} OFFSET {}");
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        args.push(SqlArg::I64(i64::try_from(query.offset).unwrap_or(i64::MAX)));
    }
    (sql, args)
}

/// The requests whose stored facet this build can read. Another request is
/// left out of the lists and looked up as not found.
const READABLE_FACET_SQL: &str = "LOWER(facet) IN ('anime', 'movie', 'series')";

fn facet_readable(row: &SqlRow) -> AppResult<bool> {
    Ok(MediaFacet::from_stored(&row.text("facet")?).is_ok())
}

fn row_to_media_request(row: &SqlRow) -> AppResult<MediaRequest> {
    let facet_raw = row.text("facet")?;
    let facet = MediaFacet::parse(&facet_raw)
        .ok_or_else(|| AppError::Repository(format!("unknown media request facet {facet_raw}")))?;
    let status_raw = row.text("status")?;
    let status = MediaRequestStatus::parse(&status_raw).ok_or_else(|| {
        AppError::Repository(format!("unknown media request status {status_raw}"))
    })?;

    Ok(MediaRequest {
        id: row.text("id")?,
        library_id: row.text("library_id")?,
        facet,
        status,
        identity_fingerprint: row.text("identity_fingerprint")?,
        title: row.text("title")?,
        sort_title: row.opt_text("sort_title")?,
        slug: row.opt_text("slug")?,
        poster_url: row.opt_text("poster_url")?,
        background_url: row.opt_text("background_url")?,
        year: row.opt_i32("year")?,
        overview: row.opt_text("overview")?,
        runtime_minutes: row.opt_i32("runtime_minutes")?,
        language: row.opt_text("language")?,
        content_status: row.opt_text("content_status")?,
        rating_summary: scryer_codec::json::from_str(&row.text("rating_summary_json")?).map_err(
            |error| AppError::Repository(format!("parse media request rating summary: {error}")),
        )?,
        requested_quality_profile_id: row.opt_text("requested_quality_profile_id")?,
        requested_quality_profile_name: row.opt_text("requested_quality_profile_name")?,
        requested_monitor_type: row.opt_text("requested_monitor_type")?,
        requested_monitor_selection: None,
        requested_required_audio_languages: parse_audio_languages(
            row,
            "requested_required_audio_languages_json",
        )?,
        requested_preferred_audio_languages: parse_audio_languages(
            row,
            "requested_preferred_audio_languages_json",
        )?,
        resolved_by_user_id: row.opt_text("resolved_by_user_id")?,
        resolved_at: row.opt_timestamp("resolved_at")?,
        created_title_id: row.opt_text("created_title_id")?,
        approved_quality_profile_id: row.opt_text("approved_quality_profile_id")?,
        approved_quality_profile_name: row.opt_text("approved_quality_profile_name")?,
        requested_lease_days: row.opt_i64("requested_lease_days")?,
        approved_lease_days: row.opt_i64("approved_lease_days")?,
        decision_id: row.opt_text("decision_id")?,
        // A JSON column that somehow holds something other than a string array
        // reads back empty rather than failing the whole listing: policy
        // provenance is explanatory, and losing it must not hide the request.
        decided_by_rule_set_ids: parse_json_array(row, "decided_by_rule_set_ids")?,
        policy_tags: parse_json_array(row, "policy_tags_json")?,
        metadata_snapshot_json: json_text_or(row, "metadata_snapshot_json", "{}")?,
        external_ids: Vec::new(),
        requesters: Vec::new(),
        origin: MediaRequestOrigin::from_parts(
            &row.text("origin_kind")?,
            row.opt_text("origin_subscription_id")?,
        ),
        created_by_user_id: row.text("created_by_user_id")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

/// Serialize a string list for one of the JSON text columns 0223 added.
fn json_array_text(values: &[String]) -> AppResult<String> {
    canonical_json_text(&values)
}

/// A requested audio language list, or NULL when the request inherits.
fn audio_languages_json(languages: Option<&[String]>) -> AppResult<Option<String>> {
    languages
        .map(|languages| canonical_json_text(&languages))
        .transpose()
}

/// A requested audio language column. NULL inherits; a value that is not a
/// string array also reads as inheriting rather than hiding the request.
fn parse_audio_languages(row: &SqlRow, column: &str) -> AppResult<Option<Vec<String>>> {
    Ok(row
        .opt_text(column)?
        .and_then(|raw| scryer_codec::json::from_str::<Vec<String>>(&raw).ok()))
}

fn parse_json_array(row: &SqlRow, column: &str) -> AppResult<Vec<String>> {
    let raw = json_text_or(row, column, "[]")?;
    Ok(scryer_codec::json::from_str(&raw).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    use sqlx::sqlite::SqlitePoolOptions;

    pub(super) async fn test_store() -> MediaRequestStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
            &pool, None, true,
        )
        .await
        .expect("fresh migrations should apply");
        MediaRequestStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    /// The library and user rows the request's foreign keys point at.
    ///
    /// Requests are seeded directly rather than submitted — `submit` would drag
    /// a domain event and an external-id table into a test whose whole subject
    /// is one JSON column — but the schema still enforces its foreign keys, so
    /// the two parents have to exist.
    pub(super) async fn seed_owners(store: &MediaRequestStore) {
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_library_for_tag_rewrite",
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text("library-under-test".to_string()),
                SqlArg::Text("movie".to_string()),
                SqlArg::Text("Under test".to_string()),
                SqlArg::Text("under-test".to_string()),
                SqlArg::Bool(false),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("seed the library row");
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_user_for_tag_rewrite",
            "INSERT INTO users (id, username, password_hash, password_change_required, account_kind, status)
             VALUES ({}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text("requester-under-test".to_string()),
                SqlArg::Text("requester-under-test".to_string()),
                SqlArg::OptText(None),
                SqlArg::Bool(false),
                SqlArg::Text("local".to_string()),
                SqlArg::Text("active".to_string()),
            ],
        )
        .await
        .expect("seed the user row");
    }

    /// Insert a request row directly.
    pub(super) async fn seed_request(
        store: &MediaRequestStore,
        id: &str,
        status: &str,
        policy_tags: &[&str],
    ) {
        let tags = policy_tags
            .iter()
            .map(|tag| (*tag).to_string())
            .collect::<Vec<_>>();
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_media_request_for_tag_rewrite",
            "INSERT INTO media_requests (
                id, library_id, facet, status, identity_fingerprint, title,
                policy_tags_json, created_by_user_id, created_at, updated_at
            ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(id.to_string()),
                SqlArg::Text("library-under-test".to_string()),
                SqlArg::Text("movie".to_string()),
                SqlArg::Text(status.to_string()),
                SqlArg::Text(format!("fingerprint-{id}")),
                SqlArg::Text(format!("Request {id}")),
                SqlArg::Text(json_array_text(&tags).expect("serialize policy tags")),
                SqlArg::Text("requester-under-test".to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("seed the request row");
    }

    async fn policy_tags_of(store: &MediaRequestStore, id: &str) -> Vec<String> {
        store
            .get(id)
            .await
            .expect("read the request back")
            .expect("the request exists")
            .policy_tags
    }

    #[tokio::test]
    async fn renaming_a_policy_tag_touches_pending_rows_and_leaves_history_alone() {
        let store = test_store().await;
        seed_owners(&store).await;
        seed_request(&store, "pending-carrier", "pending", &["family", "keep"]).await;
        seed_request(&store, "pending-bystander", "pending", &["keep"]).await;
        // A resolved request records what was decided at the time; rewriting it
        // would falsify the history its decision trace explains.
        seed_request(&store, "approved-carrier", "approved", &["family"]).await;

        let changed = store
            .rewrite_pending_policy_tag("family", Some("family friendly"))
            .await
            .expect("the rewrite should succeed");
        assert_eq!(changed, 1, "only the pending row carrying the label moved");

        assert_eq!(
            policy_tags_of(&store, "pending-carrier").await,
            vec!["keep".to_string(), "family friendly".to_string()]
        );
        assert_eq!(
            policy_tags_of(&store, "pending-bystander").await,
            vec!["keep".to_string()]
        );
        assert_eq!(
            policy_tags_of(&store, "approved-carrier").await,
            vec!["family".to_string()],
            "a resolved request keeps the label it was decided with"
        );
    }

    #[tokio::test]
    async fn deleting_a_policy_tag_strips_it_without_disturbing_the_others() {
        let store = test_store().await;
        seed_owners(&store).await;
        seed_request(&store, "pending-carrier", "pending", &["family", "keep"]).await;

        let changed = store
            .rewrite_pending_policy_tag("family", None)
            .await
            .expect("the rewrite should succeed");
        assert_eq!(changed, 1);
        assert_eq!(
            policy_tags_of(&store, "pending-carrier").await,
            vec!["keep".to_string()]
        );
    }

    /// One request whose facet this build cannot read never takes the others
    /// down with it, and is itself in no list and not found.
    #[tokio::test]
    async fn a_request_with_an_unreadable_facet_is_left_out_of_every_read() {
        let store = test_store().await;
        seed_owners(&store).await;
        for id in ["kept-one", "ashen", "kept-two"] {
            seed_request(&store, id, "pending", &[]).await;
        }
        SqlRuntime::execute_write(
            &store.datastore,
            "set_request_facet",
            // A build with more facets has a wider check on this column.
            "PRAGMA ignore_check_constraints = ON;
             UPDATE media_requests SET identity_fingerprint = 'shared',
                    facet = CASE WHEN id = 'ashen' THEN 'synthetic-facet' ELSE facet END;
             PRAGMA ignore_check_constraints = OFF",
            vec![],
        )
        .await
        .expect("facet should update");

        let mut listed = Vec::new();
        for offset in 0..3 {
            let page = store
                .list(MediaRequestQuery {
                    order: MediaRequestOrder::OldestCreated,
                    limit: Some(1),
                    offset,
                    ..Default::default()
                })
                .await
                .expect("the page reads");
            listed.extend(page.into_iter().map(|request| request.id));
        }
        assert_eq!(listed, ["kept-one", "kept-two"]);
        assert!(store.get("ashen").await.expect("lookup").is_none());
        assert!(store.get("kept-one").await.expect("lookup").is_some());
        assert_eq!(
            store
                .history_for_fingerprint("shared")
                .await
                .expect("history")
                .len(),
            2
        );
        let libraries = ["library-under-test".to_string()];
        assert_eq!(
            store
                .count_pending_by_facet(&libraries)
                .await
                .expect("counts")
                .movie,
            1,
            "one identity is pending"
        );
        assert_eq!(
            store
                .count_pending_by_library_and_facet(&libraries)
                .await
                .expect("counts")["library-under-test"]
                .movie,
            1
        );
    }

    #[tokio::test]
    async fn a_rename_onto_a_label_the_row_already_carries_does_not_duplicate_it() {
        let store = test_store().await;
        seed_owners(&store).await;
        seed_request(&store, "pending-both", "pending", &["family", "keep"]).await;

        let changed = store
            .rewrite_pending_policy_tag("family", Some("keep"))
            .await
            .expect("the rewrite should succeed");
        assert_eq!(changed, 1);
        assert_eq!(
            policy_tags_of(&store, "pending-both").await,
            vec!["keep".to_string()]
        );
    }

    async fn seed_batch_row(
        store: &MediaRequestStore,
        id: &str,
        library_id: &str,
        facet: &str,
        status: &str,
        fingerprint: &str,
    ) {
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_media_request_for_batch_reads",
            "INSERT INTO media_requests (
                id, library_id, facet, status, identity_fingerprint, title,
                policy_tags_json, created_by_user_id, created_at, updated_at
            ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(id.to_string()),
                SqlArg::Text(library_id.to_string()),
                SqlArg::Text(facet.to_string()),
                SqlArg::Text(status.to_string()),
                SqlArg::Text(fingerprint.to_string()),
                SqlArg::Text("Emberfall".to_string()),
                SqlArg::Text("[]".to_string()),
                SqlArg::Text("requester-under-test".to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("seed the request row");
    }

    async fn seed_library(store: &MediaRequestStore, id: &str, facet: &str) {
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_library_for_batch_reads",
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(id.to_string()),
                SqlArg::Text(facet.to_string()),
                SqlArg::Text(id.to_string()),
                SqlArg::Text(id.to_string()),
                SqlArg::Bool(false),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("seed the library row");
    }

    async fn seed_user(store: &MediaRequestStore, id: &str) {
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_user_for_batch_reads",
            "INSERT INTO users (id, username, password_hash, password_change_required, account_kind, status)
             VALUES ({}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(id.to_string()),
                SqlArg::Text(id.to_string()),
                SqlArg::OptText(None),
                SqlArg::Bool(false),
                SqlArg::Text("local".to_string()),
                SqlArg::Text("active".to_string()),
            ],
        )
        .await
        .expect("seed the user row");
    }

    #[tokio::test]
    async fn batched_list_and_history_attach_what_the_per_request_reads_attach() {
        let store = test_store().await;
        seed_owners(&store).await;
        // Usernames sort against insertion order so a tie on requested_at
        // has to fall through to the username.
        for user in ["user-cinderwake", "user-ashgrove", "user-emberfall"] {
            seed_user(&store, user).await;
        }
        assert!(
            store
                .list(MediaRequestQuery::default())
                .await
                .expect("empty list")
                .is_empty()
        );

        let tied_at = Utc::now();
        // More than one chunk of request ids.
        let total = MEDIA_REQUEST_ID_CHUNK + 57;
        for n in 0..total {
            let id = format!("request-{n:04}");
            let fingerprint = format!("fingerprint-{}", n % 3);
            seed_batch_row(
                &store,
                &id,
                "library-under-test",
                "movie",
                "pending",
                &fingerprint,
            )
            .await;
            if n.is_multiple_of(4) {
                continue;
            }
            for (source, value) in [("tvdb", "20"), ("imdb", "tt2"), ("tvdb", "10")] {
                SqlRuntime::execute_write(
                    &store.datastore,
                    "seed_external_id",
                    "INSERT INTO media_request_external_ids
                     (request_id, library_id, source, external_id, created_at)
                     VALUES ({}, {}, {}, {}, {})",
                    vec![
                        SqlArg::Text(id.clone()),
                        SqlArg::Text("library-under-test".to_string()),
                        SqlArg::Text(source.to_string()),
                        SqlArg::Text(format!("{value}-{n}")),
                        SqlArg::Timestamp(Utc::now()),
                    ],
                )
                .await
                .expect("seed external id");
            }
            for (user, offset) in [
                ("user-cinderwake", 0),
                ("user-ashgrove", 0),
                ("user-emberfall", -1),
            ] {
                SqlRuntime::execute_write(
                    &store.datastore,
                    "seed_requester",
                    "INSERT INTO media_request_requesters (request_id, user_id, requested_at)
                     VALUES ({}, {}, {})",
                    vec![
                        SqlArg::Text(id.clone()),
                        SqlArg::Text(user.to_string()),
                        SqlArg::Timestamp(tied_at + chrono::Duration::seconds(offset)),
                    ],
                )
                .await
                .expect("seed requester");
            }
        }

        let listed = store
            .list(MediaRequestQuery::default())
            .await
            .expect("list requests");
        assert_eq!(listed.len(), total);
        for request in &listed {
            let external_ids =
                load_media_request_external_ids(store.datastore.read_exec(), &request.id)
                    .await
                    .expect("per-request external ids");
            let requesters =
                load_media_request_requesters(store.datastore.read_exec(), &request.id)
                    .await
                    .expect("per-request requesters");
            let selection = load_monitor_selection(
                store.datastore.read_exec(),
                OWNER_KIND_MEDIA_REQUEST,
                &request.id,
            )
            .await
            .expect("per-request monitor selection");
            assert_eq!(
                format!("{:?}", request.external_ids),
                format!("{external_ids:?}")
            );
            assert_eq!(
                format!("{:?}", request.requesters),
                format!("{requesters:?}")
            );
            assert_eq!(
                format!("{:?}", request.requested_monitor_selection),
                format!("{selection:?}")
            );
        }
        assert!(
            listed
                .iter()
                .any(|request| request.requesters.len() == 3 && request.external_ids.len() == 3)
        );

        let history = store
            .history_for_fingerprint("fingerprint-1")
            .await
            .expect("history");
        assert!(history.len() > MEDIA_REQUEST_ID_CHUNK / 3);
        for request in &history {
            let external_ids =
                load_media_request_external_ids(store.datastore.read_exec(), &request.id)
                    .await
                    .expect("per-request external ids");
            assert_eq!(
                format!("{:?}", request.external_ids),
                format!("{external_ids:?}")
            );
        }
        assert!(
            store
                .history_for_fingerprint("fingerprint-none")
                .await
                .expect("empty history")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn grouped_pending_counts_match_the_per_library_count() {
        let store = test_store().await;
        seed_owners(&store).await;
        seed_library(&store, "library-cinderwake", "series").await;
        seed_library(&store, "library-ashgrove", "anime").await;
        let rows = [
            ("library-under-test", "movie", "pending", "fp-emberfall"),
            ("library-under-test", "movie", "pending", "fp-emberfall"),
            ("library-under-test", "movie", "approved", "fp-ashgrove"),
            ("library-under-test", "series", "pending", "fp-cinderwake"),
            ("library-cinderwake", "series", "pending", "fp-emberfall"),
            ("library-cinderwake", "series", "pending", "fp-cinderwake"),
            ("library-cinderwake", "anime", "pending", "fp-emberfall"),
            ("library-cinderwake", "movie", "rejected", "fp-emberfall"),
        ];
        for (n, (library, facet, status, fingerprint)) in rows.iter().enumerate() {
            seed_batch_row(
                &store,
                &format!("count-{n}"),
                library,
                facet,
                status,
                fingerprint,
            )
            .await;
        }

        for library_ids in [
            Vec::new(),
            vec!["library-ashgrove".to_string()],
            vec![
                "library-under-test".to_string(),
                "library-cinderwake".to_string(),
                "library-ashgrove".to_string(),
                "library-missing".to_string(),
                "library-cinderwake".to_string(),
            ],
        ] {
            let grouped = store
                .count_pending_by_library_and_facet(&library_ids)
                .await
                .expect("grouped counts");
            let mut expected = std::collections::HashMap::new();
            for library_id in &library_ids {
                expected.insert(
                    library_id.clone(),
                    store
                        .count_pending_by_facet(std::slice::from_ref(library_id))
                        .await
                        .expect("per-library counts"),
                );
            }
            assert_eq!(
                format!("{:?}", sorted(&grouped)),
                format!("{:?}", sorted(&expected))
            );
        }
        let grouped = store
            .count_pending_by_library_and_facet(&["library-under-test".to_string()])
            .await
            .expect("grouped counts");
        let counts = &grouped["library-under-test"];
        assert_eq!((counts.movie, counts.series, counts.anime), (1, 1, 0));
    }

    #[tokio::test]
    async fn paged_list_walks_the_unpaged_list_in_order() {
        let store = test_store().await;
        seed_owners(&store).await;
        seed_library(&store, "library-cinderwake", "series").await;
        let base = Utc::now();
        // Several rows share an update instant, so page boundaries fall
        // inside a tie.
        for n in 0..23_i64 {
            let id = format!("paged-{n:02}");
            let (library, facet, status) = match n % 4 {
                0 => ("library-under-test", "movie", "pending"),
                1 => ("library-under-test", "movie", "approved"),
                2 => ("library-cinderwake", "series", "pending"),
                _ => ("library-cinderwake", "series", "rejected"),
            };
            seed_batch_row(&store, &id, library, facet, status, &format!("fp-{n}")).await;
            SqlRuntime::execute_write(
                &store.datastore,
                "set_media_request_times_for_paging",
                "UPDATE media_requests SET updated_at = {}, created_at = {} WHERE id = {}",
                vec![
                    SqlArg::Timestamp(base - chrono::Duration::minutes(n / 5)),
                    SqlArg::Timestamp(base - chrono::Duration::minutes(n / 10)),
                    SqlArg::Text(id),
                ],
            )
            .await
            .expect("set the request times");
        }

        let ids = |requests: Vec<MediaRequest>| {
            requests
                .into_iter()
                .map(|request| request.id)
                .collect::<Vec<_>>()
        };
        for filter in [
            MediaRequestQuery::default(),
            MediaRequestQuery {
                status: Some(MediaRequestStatus::Pending),
                ..Default::default()
            },
            MediaRequestQuery {
                library_ids: Some(vec!["library-cinderwake".to_string()]),
                ..Default::default()
            },
            MediaRequestQuery {
                requester_user_id: Some("requester-unknown".to_string()),
                ..Default::default()
            },
        ] {
            let whole = ids(store.list(filter.clone()).await.expect("unpaged list"));
            for limit in [1_usize, 2, 5, 7, 23, 24, 100] {
                let mut walked = Vec::new();
                let mut offset = 0;
                loop {
                    let page = ids(store
                        .list(MediaRequestQuery {
                            limit: Some(limit),
                            offset,
                            ..filter.clone()
                        })
                        .await
                        .expect("paged list"));
                    assert!(page.len() <= limit);
                    let short = page.len() < limit;
                    walked.extend(page);
                    if short {
                        break;
                    }
                    offset += limit;
                }
                assert_eq!(walked, whole, "limit {limit}");
            }
            // An offset without a limit is not a page.
            assert_eq!(
                ids(store
                    .list(MediaRequestQuery {
                        offset: 3,
                        ..filter.clone()
                    })
                    .await
                    .expect("unpaged list")),
                whole
            );
        }
        assert_eq!(
            store
                .list(MediaRequestQuery::default())
                .await
                .expect("unpaged list")
                .len(),
            23
        );
    }

    fn sorted(
        counts: &std::collections::HashMap<String, MediaRequestCounts>,
    ) -> Vec<(String, i64, i64, i64)> {
        let mut rows = counts
            .iter()
            .map(|(id, c)| (id.clone(), c.movie, c.series, c.anime))
            .collect::<Vec<_>>();
        rows.sort();
        rows
    }
}

#[cfg(test)]
#[path = "request_resolution_tests.rs"]
mod request_resolution_tests;
