use super::*;
use std::sync::atomic::AtomicBool;

#[derive(Default)]
pub(crate) struct MockDomainEventRepo {
    space_notification_receipts: Mutex<std::collections::BTreeSet<(String, String)>>,
    space_notification_attempts: Mutex<HashMap<String, i64>>,
    pub(super) fail_append_many: AtomicBool,
    pub(super) fail_append: AtomicBool,
    pub(super) events: Arc<Mutex<Vec<DomainEvent>>>,
    pub(super) subscriber_offsets: Arc<Mutex<HashMap<String, i64>>>,
    pub(super) delete_operation_log: OptionalDeleteOperationLog,
    pub(super) list_calls: AtomicUsize,
    /// Every `list` filter this repo was asked for, so a test can assert on the
    /// *shape* of the read and not only its result.
    pub(super) list_filters: Arc<Mutex<Vec<DomainEventFilter>>>,
    /// Every subscriber offset write, in order.
    pub(crate) subscriber_offset_writes: std::sync::Mutex<Vec<(String, i64)>>,
    /// One per append transaction: `append` and `append_once` count one, and
    /// `append_many` counts one for the whole batch.
    pub(crate) append_commits: AtomicUsize,
    /// The catalog a library-scoped history page read resolves its titles
    /// from, as the store resolves them in SQL.
    pub(super) titles: Option<Arc<MockTitleRepo>>,
}

impl MockDomainEventRepo {
    /// The title ids a history page read is scoped to.
    async fn history_scope_title_ids(
        &self,
        title_scope: Option<crate::TitleHistoryTitleScope<'_>>,
    ) -> AppResult<Option<Vec<String>>> {
        Ok(match title_scope {
            None => None,
            Some(crate::TitleHistoryTitleScope::Titles(title_ids)) => Some(title_ids.to_vec()),
            Some(crate::TitleHistoryTitleScope::Libraries(library_ids)) => Some(
                self.titles
                    .as_ref()
                    .expect("a library-scoped history read needs the title repo")
                    .list_title_ids_for_libraries(library_ids, None)
                    .await?,
            ),
            // The fake title store answers every catalog filter with ids.
            Some(crate::TitleHistoryTitleScope::Matching(_)) => {
                unreachable!("the fake title store never compiles a predicate")
            }
        })
    }

    async fn store_event(&self, event: NewDomainEvent) -> AppResult<DomainEvent> {
        if self.fail_append.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic event append failure".into(),
            ));
        }
        let mut events = self.events.lock().await;
        let sequence = events
            .last()
            .map(|existing| existing.sequence + 1)
            .unwrap_or(1);
        let stored = DomainEvent {
            sequence,
            event_id: event.event_id,
            occurred_at: event.occurred_at,
            actor_kind: event.actor_kind,
            actor_user_id: event.actor_user_id,
            actor_display_name: event.actor_display_name,
            title_id: event.title_id,
            facet: event.facet,
            correlation_id: event.correlation_id,
            causation_id: event.causation_id,
            schema_version: event.schema_version,
            stream: event.stream,
            payload: event.payload,
        };
        events.push(stored.clone());
        Ok(stored)
    }

    pub(super) async fn set_delete_operation_log(&self, operation_log: Arc<Mutex<Vec<String>>>) {
        *self.delete_operation_log.lock().await = Some(operation_log);
    }
}

#[derive(Default)]
pub(super) struct MockExternalImportMonitorSnapshotRepo {
    pub(super) chunks: Arc<Mutex<Vec<ExternalImportMonitorSnapshotChunk>>>,
    pub(super) fail_claim: AtomicBool,
    pub(super) fail_cleanup: AtomicBool,
    pub(super) fail_reads_after: Mutex<Option<i32>>,
    pub(super) fail_arr_index_read_once: AtomicBool,
    pub(super) fail_arr_file_lookup: AtomicBool,
    /// Refuses to keep a series' monitoring for its hydration.
    pub(super) fail_keep: AtomicBool,
    /// Canceled as soon as a chunk batch is read.
    pub(super) cancel_on_read: Mutex<Option<tokio_util::sync::CancellationToken>>,
    /// Chunk batches read, and session prefixes looked up.
    pub(super) batch_reads: AtomicUsize,
    pub(super) prefix_reads: AtomicUsize,
    /// The catalog sessions are kept for, as the store joins them.
    pub(super) titles: Option<Arc<Mutex<Vec<Title>>>>,
}

/// When the test snapshots are staged unless a test says otherwise. Older than
/// any title a test creates, so those titles count as brought in by the import.
pub(super) const SNAPSHOT_STAGED_AT: &str = "2000-01-01T00:00:00+00:00";

#[async_trait]
impl ExternalImportMonitorSnapshotRepository for MockExternalImportMonitorSnapshotRepo {
    async fn claim_external_import_monitor_snapshot(
        &self,
        session_id: &str,
        consumed_session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<u64> {
        if self.fail_claim.load(Ordering::SeqCst) {
            return Err(AppError::Repository("injected claim failure".into()));
        }
        let mut chunks = self.chunks.lock().await;
        let mut claimed = 0;
        for chunk in chunks.iter_mut() {
            if chunk.session_id == session_id && chunk.facet == facet {
                chunk.session_id = consumed_session_id.to_string();
                claimed += 1;
            }
        }
        Ok(claimed)
    }

    async fn append_external_import_monitor_snapshot_chunk(
        &self,
        chunk: &ExternalImportMonitorSnapshotChunk,
    ) -> AppResult<()> {
        if self.fail_keep.load(Ordering::SeqCst)
            && chunk
                .session_id
                .starts_with(crate::types::EXTERNAL_IMPORT_MONITOR_TITLE_SESSION_PREFIX)
        {
            return Err(AppError::Repository("injected keep failure".into()));
        }
        let mut chunks = self.chunks.lock().await;
        chunks.retain(|stored| {
            stored.session_id != chunk.session_id
                || stored.facet != chunk.facet
                || stored.entry_kind != chunk.entry_kind
                || stored.chunk_index != chunk.chunk_index
        });
        chunks.push(chunk.clone());
        Ok(())
    }

    async fn list_external_import_monitor_snapshot_chunk_batch(
        &self,
        session_id: &str,
        facet: MediaFacet,
        entry_kind: ExternalImportMonitorSnapshotEntryKind,
        after_chunk_index: Option<i32>,
        limit: i32,
    ) -> AppResult<Vec<ExternalImportMonitorSnapshotChunk>> {
        self.batch_reads.fetch_add(1, Ordering::SeqCst);
        if let Some(cancel) = self.cancel_on_read.lock().await.as_ref() {
            cancel.cancel();
        }
        if self.fail_arr_index_read_once.swap(false, Ordering::SeqCst) {
            return Err(AppError::Repository(
                "injected Arr index read failure".into(),
            ));
        }
        if let Some(boundary) = *self.fail_reads_after.lock().await
            && after_chunk_index.unwrap_or(-1) >= boundary
        {
            return Err(AppError::Repository("injected chunk read failure".into()));
        }
        let chunks = self.chunks.lock().await;
        let mut matched = chunks
            .iter()
            .filter(|chunk| {
                chunk.session_id == session_id
                    && chunk.facet == facet
                    && chunk.entry_kind == entry_kind
                    && after_chunk_index
                        .map(|after| chunk.chunk_index > after)
                        .unwrap_or(true)
            })
            .cloned()
            .collect::<Vec<_>>();
        matched.sort_by_key(|chunk| chunk.chunk_index);
        matched.truncate(limit.max(0) as usize);
        Ok(matched)
    }

    async fn list_external_import_monitor_snapshot_chunks_by_index(
        &self,
        session_id: &str,
        facet: MediaFacet,
        entry_kind: ExternalImportMonitorSnapshotEntryKind,
        indices: &[i32],
    ) -> AppResult<Vec<ExternalImportMonitorSnapshotChunk>> {
        if self.fail_arr_file_lookup.load(Ordering::SeqCst)
            && !indices.contains(&crate::arr_file_snapshot::ARR_FILE_SNAPSHOT_READY_CHUNK)
        {
            return Err(AppError::Repository("injected chunk lookup failure".into()));
        }
        Ok(self
            .chunks
            .lock()
            .await
            .iter()
            .filter(|chunk| {
                chunk.session_id == session_id
                    && chunk.facet == facet
                    && chunk.entry_kind == entry_kind
                    && indices.contains(&chunk.chunk_index)
            })
            .cloned()
            .collect())
    }

    async fn delete_external_import_monitor_snapshot_chunks(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<()> {
        if self.fail_cleanup.load(Ordering::SeqCst) {
            return Err(AppError::Repository("injected cleanup failure".into()));
        }
        let mut chunks = self.chunks.lock().await;
        chunks.retain(|chunk| chunk.session_id != session_id || chunk.facet != facet);
        Ok(())
    }

    async fn delete_external_import_monitor_snapshot_chunks_for_session_prefix(
        &self,
        session_prefix: &str,
        facet: MediaFacet,
    ) -> AppResult<()> {
        if self.fail_cleanup.load(Ordering::SeqCst) {
            return Err(AppError::Repository("injected cleanup failure".into()));
        }
        let mut chunks = self.chunks.lock().await;
        chunks
            .retain(|chunk| !chunk.session_id.starts_with(session_prefix) || chunk.facet != facet);
        Ok(())
    }

    async fn delete_external_import_monitor_snapshot_chunks_without_title(
        &self,
        title_session_prefix: &str,
    ) -> AppResult<()> {
        let Some(titles) = self.titles.as_ref() else {
            return Ok(());
        };
        let sessions = titles
            .lock()
            .await
            .iter()
            .map(|title| format!("{title_session_prefix}{}", title.id))
            .collect::<HashSet<_>>();
        self.chunks.lock().await.retain(|chunk| {
            !chunk.session_id.starts_with(title_session_prefix)
                || sessions.contains(&chunk.session_id)
        });
        Ok(())
    }

    async fn earliest_external_import_monitor_snapshot_chunk_time(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<Option<chrono::DateTime<Utc>>> {
        Ok(self
            .chunks
            .lock()
            .await
            .iter()
            .filter(|chunk| chunk.session_id == session_id && chunk.facet == facet)
            .filter_map(|chunk| chunk.created_at.parse().ok())
            .min())
    }

    async fn has_external_import_monitor_snapshot_session_prefix(
        &self,
        session_prefix: &str,
    ) -> AppResult<bool> {
        self.prefix_reads.fetch_add(1, Ordering::SeqCst);
        Ok(self
            .chunks
            .lock()
            .await
            .iter()
            .any(|chunk| chunk.session_id.starts_with(session_prefix)))
    }

    async fn delete_external_import_monitor_snapshot_chunks_except_session_prefix(
        &self,
        preserved_session_prefix: &str,
    ) -> AppResult<()> {
        let mut chunks = self.chunks.lock().await;
        chunks.retain(|chunk| chunk.session_id.starts_with(preserved_session_prefix));
        Ok(())
    }
}

pub(super) async fn append_movie_monitor_snapshot_chunk_for_library(
    app: &AppUseCase,
    user: &User,
    library_id: &str,
    entries: Vec<ExternalImportMonitorMovieEntry>,
) {
    let payload_ndjson = entries
        .into_iter()
        .map(|entry| serde_json::to_string(&entry).expect("serialize movie snapshot entry"))
        .collect::<Vec<_>>()
        .join("\n");
    app.append_external_import_monitor_snapshot_chunk(
        user,
        ExternalImportMonitorSnapshotChunk {
            session_id: crate::external_import_monitor_apply_session_id_for_library(library_id),
            facet: MediaFacet::Movie,
            entry_kind: ExternalImportMonitorSnapshotEntryKind::Movie,
            chunk_index: 0,
            payload_ndjson,
            created_at: SNAPSHOT_STAGED_AT.into(),
        },
    )
    .await
    .expect("append movie monitor snapshot chunk");
}

pub(super) async fn append_series_monitor_snapshot_chunk(
    app: &AppUseCase,
    user: &User,
    facet: MediaFacet,
    entries: Vec<ExternalImportMonitorSeriesEntry>,
) {
    let payload_ndjson = entries
        .into_iter()
        .map(|entry| serde_json::to_string(&entry).expect("serialize series snapshot entry"))
        .collect::<Vec<_>>()
        .join("\n");
    let session_id = crate::external_import_monitor_apply_session_id_for_library(
        &scryer_domain::default_library_id_for_facet(&facet),
    );
    app.append_external_import_monitor_snapshot_chunk(
        user,
        ExternalImportMonitorSnapshotChunk {
            session_id,
            facet,
            entry_kind: ExternalImportMonitorSnapshotEntryKind::Series,
            chunk_index: 0,
            payload_ndjson,
            created_at: SNAPSHOT_STAGED_AT.into(),
        },
    )
    .await
    .expect("append monitor snapshot chunk");
}

#[async_trait]
impl DomainEventRepository for MockDomainEventRepo {
    async fn reconcile_import_space_incidents(&self) -> AppResult<()> {
        Ok(())
    }

    async fn record_import_space_notification_attempt(&self, event_id: &str) -> AppResult<i64> {
        let mut attempts = self.space_notification_attempts.lock().await;
        let count = attempts.entry(event_id.into()).or_default();
        *count += 1;
        Ok(*count)
    }

    async fn import_space_notification_delivered(
        &self,
        event_id: &str,
        target: &str,
    ) -> AppResult<bool> {
        Ok(self
            .space_notification_receipts
            .lock()
            .await
            .contains(&(event_id.into(), target.into())))
    }

    async fn mark_import_space_notification_delivered(
        &self,
        event_id: &str,
        target: &str,
    ) -> AppResult<()> {
        self.space_notification_receipts
            .lock()
            .await
            .insert((event_id.into(), target.into()));
        Ok(())
    }

    async fn append_once(&self, event: NewDomainEvent) -> AppResult<DomainEvent> {
        if let Some(existing) = self
            .events
            .lock()
            .await
            .iter()
            .find(|row| row.event_id == event.event_id)
            .cloned()
        {
            return Ok(existing);
        }
        self.append(event).await
    }

    async fn append(&self, event: NewDomainEvent) -> AppResult<DomainEvent> {
        self.append_commits.fetch_add(1, Ordering::SeqCst);
        self.store_event(event).await
    }

    async fn append_many(&self, events: Vec<NewDomainEvent>) -> AppResult<Vec<DomainEvent>> {
        if self.fail_append_many.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic event append failure".into(),
            ));
        }
        self.append_commits.fetch_add(1, Ordering::SeqCst);
        let mut stored = Vec::with_capacity(events.len());
        for event in events {
            stored.push(self.store_event(event).await?);
        }
        Ok(stored)
    }

    /// In-memory twin of the store's bounded query: started sessions with no
    /// terminal event, and no `library_scan_progressed` row read at all.
    async fn list_unfinished_library_scan_sessions(
        &self,
    ) -> AppResult<Vec<crate::ports::UnfinishedLibraryScanSession>> {
        fn session_id(event: &DomainEvent) -> Option<&str> {
            match &event.stream {
                scryer_domain::DomainEventStream::LibraryScan { session_id } => {
                    Some(session_id.as_str())
                }
                _ => None,
            }
        }
        let events = self.events.lock().await;
        let terminated: std::collections::HashSet<&str> = events
            .iter()
            .filter(|event| {
                matches!(
                    event.payload,
                    DomainEventPayload::LibraryScanCompleted(_)
                        | DomainEventPayload::LibraryScanCanceled(_)
                        | DomainEventPayload::LibraryScanFailed(_)
                )
            })
            .filter_map(session_id)
            .collect();
        Ok(events
            .iter()
            .filter_map(|event| match &event.payload {
                DomainEventPayload::LibraryScanStarted(data) => Some((event, data)),
                _ => None,
            })
            .filter_map(|(event, data)| {
                let id = session_id(event)?;
                (!terminated.contains(id)).then(|| crate::ports::UnfinishedLibraryScanSession {
                    session_id: id.to_string(),
                    library_id: data.library_id.clone(),
                    facet: event.facet.clone(),
                    started_at: event.occurred_at,
                    last_event_at: events
                        .iter()
                        .filter(|other| session_id(other) == Some(id))
                        .map(|other| other.occurred_at)
                        .max()
                        .unwrap_or(event.occurred_at),
                })
            })
            .collect())
    }

    async fn list(&self, filter: &DomainEventFilter) -> AppResult<Vec<DomainEvent>> {
        self.list_calls.fetch_add(1, Ordering::SeqCst);
        self.list_filters.lock().await.push(filter.clone());
        let events = self.events.lock().await;
        let limit = if filter.limit == 0 {
            usize::MAX
        } else {
            filter.limit
        };
        let iter: Box<dyn Iterator<Item = &DomainEvent>> =
            if filter.after_sequence.is_some() && filter.before_sequence.is_none() {
                Box::new(events.iter())
            } else {
                Box::new(events.iter().rev())
            };
        Ok(iter
            .filter(|event| {
                filter
                    .after_sequence
                    .is_none_or(|after| event.sequence > after)
                    && filter
                        .before_sequence
                        .is_none_or(|before| event.sequence < before)
                    && filter
                        .title_id
                        .as_ref()
                        .is_none_or(|title_id| event.title_id.as_deref() == Some(title_id.as_str()))
                    && filter
                        .facet
                        .as_ref()
                        .is_none_or(|facet| event.facet.as_ref() == Some(facet))
                    && filter.event_types.as_ref().is_none_or(|event_types| {
                        event_types
                            .iter()
                            .any(|event_type| &event.payload.event_type() == event_type)
                    })
                    // Every request this fake knows is still stored.
                    && filter.media_request_ids.as_ref().is_none_or(|keys| {
                        matches!(
                            &event.payload,
                            DomainEventPayload::MediaRequestSubmitted(data)
                                if keys.request_ids.contains(&data.request_id)
                        )
                    })
            })
            .take(limit)
            .cloned()
            .collect())
    }

    async fn count_dashboard_activity_events(
        &self,
        _: &[String],
        _: chrono::DateTime<chrono::Utc>,
        _: chrono::DateTime<chrono::Utc>,
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<crate::DashboardActivityStats> {
        Ok(crate::DashboardActivityStats::default())
    }

    async fn list_title_history_page_events(
        &self,
        event_types: Option<&[TitleHistoryEventType]>,
        title_scope: Option<crate::TitleHistoryTitleScope<'_>>,
        _include_titleless: bool,
        download_id: Option<&str>,
        _conditions: &crate::TitleHistoryConditions,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        let page_size = if limit == 0 { usize::MAX } else { limit };
        let title_ids = self.history_scope_title_ids(title_scope).await?;
        let title_ids = title_ids.as_deref();
        let events = self.events.lock().await;
        Ok(events
            .iter()
            .rev()
            .filter(|event| {
                crate::event_views::title_history_record_from_domain_event(event).is_some_and(
                    |record| {
                        event_types.is_none_or(|values| values.contains(&record.event_type))
                            && title_ids.is_none_or(|values| {
                                record
                                    .title_id
                                    .as_ref()
                                    .is_some_and(|title_id| values.contains(title_id))
                            })
                            && download_id
                                .is_none_or(|value| record.download_id.as_deref() == Some(value))
                    },
                )
            })
            .skip(offset)
            .take(page_size)
            .cloned()
            .collect())
    }

    async fn list_after_sequence(
        &self,
        after_sequence: i64,
        limit: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        let events = self.events.lock().await;
        Ok(events
            .iter()
            .filter(|event| event.sequence > after_sequence)
            .take(limit)
            .cloned()
            .collect())
    }

    async fn delete_for_title_ids(&self, title_ids: &[String]) -> AppResult<u32> {
        if let Some(operation_log) = self.delete_operation_log.lock().await.clone() {
            operation_log
                .lock()
                .await
                .push("delete_domain_events".to_string());
        }
        let mut events = self.events.lock().await;
        let before = events.len();
        events.retain(|event| {
            event
                .title_id
                .as_ref()
                .is_none_or(|title_id| !title_ids.iter().any(|candidate| candidate == title_id))
        });
        Ok((before - events.len()) as u32)
    }

    async fn get_subscriber_offset(&self, subscriber: &str) -> AppResult<i64> {
        let offsets = self.subscriber_offsets.lock().await;
        Ok(*offsets.get(subscriber).unwrap_or(&0))
    }

    async fn set_subscriber_offset(&self, subscriber: &str, sequence: i64) -> AppResult<()> {
        self.subscriber_offset_writes
            .lock()
            .expect("subscriber offset writes")
            .push((subscriber.to_string(), sequence));
        let mut offsets = self.subscriber_offsets.lock().await;
        offsets.insert(subscriber.to_string(), sequence);
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct MockMediaRequestRepo {
    pub(super) titles: Option<Arc<MockTitleRepo>>,
    pub(super) fail_policy_tag_rewrites: AtomicBool,
    /// Stands in for a store failure while approving a request.
    pub(super) fail_approvals: AtomicBool,
    /// Where an approval stores the title's own quality profile choices.
    pub(super) profile_slots:
        std::sync::OnceLock<Arc<crate::null_repositories::InMemoryQualityProfileSlotRepository>>,
    pub(super) requests: Arc<Mutex<Vec<MediaRequest>>>,
    /// The added quality profiles the rules switched off, by request id, as
    /// the request row stores them.
    pub(super) rule_switched_off_profiles:
        std::sync::Mutex<HashMap<String, Vec<scryer_domain::ProfileSlot>>>,
    pub(super) domain_events: Option<Arc<MockDomainEventRepo>>,
    /// The staged request metadata, by staging key.
    pub(super) staged_metadata:
        Arc<std::sync::Mutex<HashMap<String, crate::StagedMediaRequestMetadata>>>,
}

impl MockMediaRequestRepo {
    pub(super) fn with_domain_events(domain_events: Arc<MockDomainEventRepo>) -> Self {
        Self {
            titles: None,
            requests: Arc::new(Mutex::new(Vec::new())),
            domain_events: Some(domain_events),
            staged_metadata: Arc::default(),
            fail_policy_tag_rewrites: AtomicBool::new(false),
            fail_approvals: AtomicBool::new(false),
            profile_slots: std::sync::OnceLock::new(),
            rule_switched_off_profiles: std::sync::Mutex::default(),
        }
    }
}

pub(super) async fn append_mock_media_request_event(
    domain_events: Option<&Arc<MockDomainEventRepo>>,
    event: NewDomainEvent,
) -> AppResult<DomainEvent> {
    if let Some(domain_events) = domain_events {
        return domain_events.append(event).await;
    }

    Ok(DomainEvent {
        sequence: 0,
        event_id: event.event_id,
        occurred_at: event.occurred_at,
        actor_kind: event.actor_kind,
        actor_user_id: event.actor_user_id,
        actor_display_name: event.actor_display_name,
        title_id: event.title_id,
        facet: event.facet,
        correlation_id: event.correlation_id,
        causation_id: event.causation_id,
        schema_version: event.schema_version,
        stream: event.stream,
        payload: event.payload,
    })
}

#[async_trait]
impl MediaRequestRepository for MockMediaRequestRepo {
    /// Every request is stored with the ids its submission carries, so the
    /// requests sharing an id with a title are those of the submissions that
    /// share one.
    async fn request_ids_for_title_identity(
        &self,
        library_id: &str,
        external_ids: &[ExternalId],
    ) -> AppResult<Option<Vec<String>>> {
        let Some(domain_events) = &self.domain_events else {
            return Ok(None);
        };
        let mut ids = std::collections::BTreeSet::new();
        for event in domain_events.events.lock().await.iter() {
            let DomainEventPayload::MediaRequestSubmitted(data) = &event.payload else {
                continue;
            };
            let shares_an_id = data.external_ids.iter().any(|request_id| {
                external_ids.iter().any(|title_id| {
                    title_id.source.eq_ignore_ascii_case(&request_id.source)
                        && title_id.value == request_id.value
                })
            });
            if data.library_id == library_id && shares_an_id {
                ids.insert(data.request_id.clone());
            }
        }
        Ok((ids.len() <= crate::MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS)
            .then(|| ids.into_iter().collect()))
    }

    async fn approve_with_title(
        &self,
        request: &MediaRequest,
        title: Title,
        options: TitleOptionsPatch,
        profile_choices: crate::ports::ApprovalProfileChoices,
        resolution: MediaRequestResolution,
        added_event: NewDomainEvent,
    ) -> AppResult<(
        CreateTitleOutcome,
        MediaRequestResolutionResult,
        Option<DomainEvent>,
    )> {
        if self.fail_approvals.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic request approval failure".into(),
            ));
        }
        let titles = self.titles.as_ref().expect("approval title store");
        let created = titles
            .create_or_get_existing_with_options_patch(title, options.clone())
            .await?;
        if let Some(selection) = options.monitor_selection {
            titles
                .replace_title_monitor_selection(&created.title.id, selection)
                .await?;
        }
        let switched_off = match profile_choices {
            crate::ports::ApprovalProfileChoices::SwitchedOff(keys) => keys,
            crate::ports::ApprovalProfileChoices::RequestRules => self
                .rule_switched_off_profiles
                .lock()
                .expect("rule choices")
                .get(&request.id)
                .cloned()
                .unwrap_or_default(),
        };
        if !created.reused_existing && !switched_off.is_empty() {
            let slots = self
                .profile_slots
                .get()
                .expect("an approval that switches quality profiles off needs a profile store");
            slots.place_title(&created.title.id, &created.title.library_id);
            // As the store does: a key the library no longer adds is skipped.
            let library_keys =
                crate::ports::QualityProfileSlotRepository::list_library_profile_slots(
                    slots.as_ref(),
                    &created.title.library_id,
                )
                .await?
                .into_iter()
                .map(|slot| slot.profile_slot)
                .collect::<Vec<_>>();
            for key in switched_off.iter().filter(|key| library_keys.contains(key)) {
                crate::ports::QualityProfileSlotRepository::upsert_title_profile_slot_override(
                    slots.as_ref(),
                    &scryer_domain::TitleProfileSlotOverride {
                        title_id: created.title.id.clone(),
                        profile_slot: key.clone(),
                        enabled: false,
                        quality_profile_id: None,
                    },
                )
                .await?;
            }
        }
        let result = self
            .resolve_pending_overlapping(request, resolution)
            .await?;
        let event = if created.reused_existing {
            None
        } else {
            Some(append_mock_media_request_event(self.domain_events.as_ref(), added_event).await?)
        };
        Ok((created, result, event))
    }

    async fn submit(
        &self,
        request: NewMediaRequest,
        requester: &User,
        submitted_event: NewDomainEvent,
    ) -> AppResult<MediaRequestSubmissionResult> {
        let mut requests = self.requests.lock().await;
        let now = Utc::now();
        let stored = MediaRequest {
            id: request.id,
            library_id: request.library_id,
            facet: request.facet,
            status: MediaRequestStatus::Pending,
            identity_fingerprint: request.identity_fingerprint,
            title: request.title,
            sort_title: request.sort_title,
            slug: request.slug,
            poster_url: request.poster_url,
            background_url: request.background_url,
            year: request.year,
            overview: request.overview,
            runtime_minutes: request.runtime_minutes,
            language: request.language,
            content_status: request.content_status,
            rating_summary: request.rating_summary,
            requested_quality_profile_id: request.requested_quality_profile_id,
            requested_quality_profile_name: request.requested_quality_profile_name,
            requested_monitor_type: request.requested_monitor_type,
            requested_monitor_selection: request.requested_monitor_selection,
            requested_required_audio_languages: request.requested_required_audio_languages,
            requested_preferred_audio_languages: request.requested_preferred_audio_languages,
            requested_lease_days: request.requested_lease_days,
            approved_lease_days: None,
            decision_id: None,
            decided_by_rule_set_ids: Vec::new(),
            policy_tags: Vec::new(),
            metadata_snapshot_json: request.metadata_snapshot_json,
            external_ids: request.external_ids,
            requesters: vec![MediaRequestRequester {
                user_id: requester.id.clone(),
                username: requester.username.clone(),
                avatar_url: None,
                requested_at: now,
            }],
            created_by_user_id: request.created_by_user_id,
            origin: request.origin,
            resolved_by_user_id: None,
            resolved_at: None,
            created_title_id: None,
            approved_quality_profile_id: None,
            approved_quality_profile_name: None,
            created_at: now,
            updated_at: now,
        };
        requests.push(stored.clone());
        drop(requests);
        let event =
            append_mock_media_request_event(self.domain_events.as_ref(), submitted_event).await?;
        Ok(MediaRequestSubmissionResult {
            request: stored,
            event,
        })
    }

    async fn get(&self, request_id: &str) -> AppResult<Option<MediaRequest>> {
        let requests = self.requests.lock().await;
        Ok(requests
            .iter()
            .find(|request| request.id == request_id)
            .cloned())
    }

    async fn resolve_pending_overlapping(
        &self,
        request: &MediaRequest,
        resolution: MediaRequestResolution,
    ) -> AppResult<MediaRequestResolutionResult> {
        let mut requests = self.requests.lock().await;
        let mut updated = 0;
        for candidate in requests.iter_mut().filter(|candidate| {
            candidate.status == MediaRequestStatus::Pending
                && candidate.library_id == request.library_id
                && candidate.facet == request.facet
                && if request.requested_monitor_type.as_deref() == Some("advanced") {
                    candidate.id == request.id
                        || (resolution.status != MediaRequestStatus::Rejected
                            && candidate.requested_monitor_type.as_deref() != Some("advanced"))
                } else {
                    resolution.status != MediaRequestStatus::Rejected
                        || candidate.requested_monitor_type.as_deref() != Some("advanced")
                }
                && candidate.external_ids.iter().any(|candidate_id| {
                    request.external_ids.iter().any(|request_id| {
                        candidate_id.source == request_id.source
                            && candidate_id.value == request_id.value
                    })
                })
        }) {
            candidate.status = resolution.status;
            candidate.resolved_by_user_id = resolution.resolved_by_user_id.clone();
            candidate.resolved_at = Some(resolution.resolved_at);
            candidate.created_title_id = resolution.created_title_id.clone();
            candidate.approved_quality_profile_id = resolution.approved_quality_profile_id.clone();
            candidate.approved_quality_profile_name =
                resolution.approved_quality_profile_name.clone();
            if candidate.id == request.id {
                candidate.approved_lease_days = resolution.approved_lease_days;
                candidate.decision_id = resolution.decision_id.clone();
                candidate.decided_by_rule_set_ids = resolution.decided_by_rule_set_ids.clone();
                candidate.policy_tags = resolution.policy_tags.clone();
            } else if resolution.status == MediaRequestStatus::Approved {
                candidate.approved_lease_days = candidate.requested_lease_days;
            }
            candidate.updated_at = resolution.resolved_at;
            updated += 1;
        }
        drop(requests);

        let event = if updated > 0 {
            Some(
                append_mock_media_request_event(self.domain_events.as_ref(), resolution.event)
                    .await?,
            )
        } else {
            None
        };

        Ok(MediaRequestResolutionResult { updated, event })
    }

    async fn resolve_pending(
        &self,
        request_id: &str,
        resolution: MediaRequestResolution,
    ) -> AppResult<MediaRequestResolutionResult> {
        let mut requests = self.requests.lock().await;
        let mut updated = 0;
        for candidate in requests.iter_mut().filter(|candidate| {
            candidate.id == request_id && candidate.status == MediaRequestStatus::Pending
        }) {
            candidate.status = resolution.status;
            candidate.resolved_by_user_id = resolution.resolved_by_user_id.clone();
            candidate.resolved_at = Some(resolution.resolved_at);
            candidate.created_title_id = resolution.created_title_id.clone();
            candidate.approved_quality_profile_id = resolution.approved_quality_profile_id.clone();
            candidate.approved_quality_profile_name =
                resolution.approved_quality_profile_name.clone();
            candidate.approved_lease_days = resolution.approved_lease_days;
            candidate.decision_id = resolution.decision_id.clone();
            candidate.decided_by_rule_set_ids = resolution.decided_by_rule_set_ids.clone();
            candidate.policy_tags = resolution.policy_tags.clone();
            candidate.updated_at = resolution.resolved_at;
            updated += 1;
        }
        drop(requests);

        let event = if updated > 0 {
            Some(
                append_mock_media_request_event(self.domain_events.as_ref(), resolution.event)
                    .await?,
            )
        } else {
            None
        };

        Ok(MediaRequestResolutionResult { updated, event })
    }

    async fn update_pending_request_preferences(
        &self,
        request_id: &str,
        requested_quality_profile_id: String,
        requested_quality_profile_name: String,
        requested_monitor_type: Option<String>,
        requested_monitor_selection: Option<scryer_domain::MonitorSelection>,
        requested_required_audio_languages: Option<Vec<String>>,
        requested_preferred_audio_languages: Option<Vec<String>>,
        requested_lease_days: Option<i64>,
        updated_event: NewDomainEvent,
    ) -> AppResult<MediaRequestUpdateResult> {
        let mut requests = self.requests.lock().await;
        let now = Utc::now();
        let Some(request) = requests.iter_mut().find(|request| {
            request.id == request_id && request.status == MediaRequestStatus::Pending
        }) else {
            return Err(AppError::Validation(
                "media request is no longer pending".into(),
            ));
        };
        request.requested_quality_profile_id = Some(requested_quality_profile_id);
        request.requested_quality_profile_name = Some(requested_quality_profile_name);
        request.requested_monitor_type = requested_monitor_type;
        request.requested_monitor_selection = requested_monitor_selection;
        request.requested_required_audio_languages = requested_required_audio_languages;
        request.requested_preferred_audio_languages = requested_preferred_audio_languages;
        request.requested_lease_days = requested_lease_days;
        request.updated_at = now;
        let updated = request.clone();
        drop(requests);

        let event =
            append_mock_media_request_event(self.domain_events.as_ref(), updated_event).await?;

        Ok(MediaRequestUpdateResult {
            request: updated,
            event,
        })
    }

    async fn reopen_rejected(
        &self,
        request_id: &str,
        reopened_event: NewDomainEvent,
    ) -> AppResult<MediaRequestUpdateResult> {
        let mut requests = self.requests.lock().await;
        let Some(request) = requests.iter_mut().find(|request| {
            request.id == request_id && request.status == MediaRequestStatus::Rejected
        }) else {
            return Err(AppError::Validation(
                "only a dismissed media request can be reopened".into(),
            ));
        };
        request.status = MediaRequestStatus::Pending;
        request.resolved_by_user_id = None;
        request.resolved_at = None;
        request.created_title_id = None;
        request.approved_quality_profile_id = None;
        request.approved_quality_profile_name = None;
        request.approved_lease_days = None;
        request.updated_at = Utc::now();
        let reopened = request.clone();
        drop(requests);

        let event =
            append_mock_media_request_event(self.domain_events.as_ref(), reopened_event).await?;

        Ok(MediaRequestUpdateResult {
            request: reopened,
            event,
        })
    }

    async fn count_pending_by_facet(
        &self,
        library_ids: &[String],
    ) -> AppResult<MediaRequestCounts> {
        let requests = self.requests.lock().await;
        let mut counts = MediaRequestCounts::default();
        let mut seen = HashSet::new();
        for request in requests.iter().filter(|request| {
            request.status == MediaRequestStatus::Pending
                && library_ids
                    .iter()
                    .any(|library_id| library_id == &request.library_id)
        }) {
            if !seen.insert((
                request.library_id.clone(),
                request.identity_fingerprint.clone(),
            )) {
                continue;
            }
            match request.facet {
                MediaFacet::Movie => counts.movie += 1,
                MediaFacet::Series => counts.series += 1,
                MediaFacet::Anime => counts.anime += 1,
            }
        }
        Ok(counts)
    }

    /// Mirrors the SQL store's contract: a title is a key only when a request
    /// created it, and each list is submitter-first, deduped, in request order.
    async fn requester_user_ids_by_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, crate::TitleRequesters>> {
        let wanted: HashSet<&String> = title_ids.iter().collect();
        let mut requests: Vec<MediaRequest> = self
            .requests
            .lock()
            .await
            .iter()
            .filter(|request| {
                request
                    .created_title_id
                    .as_ref()
                    .is_some_and(|title_id| wanted.contains(title_id))
            })
            .cloned()
            .collect();
        requests.sort_by(|left, right| {
            left.created_at
                .cmp(&right.created_at)
                .then_with(|| left.id.cmp(&right.id))
        });

        let mut by_title: HashMap<String, crate::TitleRequesters> = HashMap::new();
        for request in requests {
            let title_id = request
                .created_title_id
                .clone()
                .expect("filtered to requests with a created title");
            let entry = &mut by_title
                .entry(title_id)
                .or_insert_with(|| crate::TitleRequesters {
                    user_ids: Vec::new(),
                    first_requested_at: request.created_at,
                })
                .user_ids;
            let mut requesters = request.requesters.clone();
            requesters.sort_by(|left, right| {
                left.requested_at
                    .cmp(&right.requested_at)
                    .then_with(|| left.user_id.cmp(&right.user_id))
            });
            for user_id in std::iter::once(request.created_by_user_id.clone())
                .chain(requesters.into_iter().map(|requester| requester.user_id))
            {
                if !entry.contains(&user_id) {
                    entry.push(user_id);
                }
            }
        }
        Ok(by_title)
    }

    async fn list(&self, query: MediaRequestQuery) -> AppResult<Vec<MediaRequest>> {
        let requests = self.requests.lock().await;
        let mut ordered = requests.iter().collect::<Vec<_>>();
        if query.order == crate::MediaRequestOrder::OldestCreated {
            ordered.sort_by(|left, right| {
                (left.created_at, &left.id).cmp(&(right.created_at, &right.id))
            });
        }
        Ok(ordered
            .into_iter()
            .filter(|request| {
                query
                    .facet
                    .as_ref()
                    .is_none_or(|facet| &request.facet == facet)
                    && query.status.is_none_or(|status| request.status == status)
                    && query.library_ids.as_ref().is_none_or(|library_ids| {
                        library_ids.iter().any(|id| id == &request.library_id)
                    })
                    && query.requester_user_id.as_ref().is_none_or(|user_id| {
                        request
                            .requesters
                            .iter()
                            .any(|requester| &requester.user_id == user_id)
                    })
            })
            .skip(if query.limit.is_some() {
                query.offset
            } else {
                0
            })
            .take(query.limit.unwrap_or(usize::MAX))
            .cloned()
            .collect())
    }

    /// Mirrors the SQL store: submissions only, so a user who seconded someone
    /// else's request is not counted as having asked for it.
    async fn count_for_requester(
        &self,
        user_id: &str,
        status: Option<MediaRequestStatus>,
        since: Option<chrono::DateTime<Utc>>,
        excluding_request_id: Option<&str>,
    ) -> AppResult<u64> {
        let requests = self.requests.lock().await;
        Ok(requests
            .iter()
            .filter(|request| {
                request.created_by_user_id == user_id
                    && excluding_request_id != Some(request.id.as_str())
                    && status.is_none_or(|status| request.status == status)
                    && since.is_none_or(|since| request.created_at >= since)
            })
            .count() as u64)
    }

    async fn history_for_fingerprint(
        &self,
        identity_fingerprint: &str,
    ) -> AppResult<Vec<MediaRequest>> {
        let requests = self.requests.lock().await;
        let mut history: Vec<MediaRequest> = requests
            .iter()
            .filter(|request| request.identity_fingerprint == identity_fingerprint)
            .cloned()
            .collect();
        history.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.id.cmp(&left.id))
        });
        Ok(history)
    }

    async fn staged_metadata(
        &self,
        staging_key: &str,
    ) -> AppResult<Option<crate::StagedMediaRequestMetadata>> {
        Ok(self
            .staged_metadata
            .lock()
            .expect("staged metadata lock")
            .get(staging_key)
            .cloned())
    }

    async fn stage_metadata(&self, record: &crate::StagedMediaRequestMetadata) -> AppResult<()> {
        self.staged_metadata
            .lock()
            .expect("staged metadata lock")
            .insert(record.staging_key.clone(), record.clone());
        Ok(())
    }

    async fn delete_staged_metadata_before(
        &self,
        cutoff: chrono::DateTime<Utc>,
        limit: usize,
    ) -> AppResult<usize> {
        let mut staged = self.staged_metadata.lock().expect("staged metadata lock");
        let stale: Vec<String> = staged
            .values()
            .filter(|record| record.staged_at < cutoff)
            .take(limit)
            .map(|record| record.staging_key.clone())
            .collect();
        for key in &stale {
            staged.remove(key);
        }
        Ok(stale.len())
    }

    async fn latest_request_at_for_user(
        &self,
        user_id: &str,
        excluding_request_id: Option<&str>,
    ) -> AppResult<Option<chrono::DateTime<Utc>>> {
        let requests = self.requests.lock().await;
        Ok(requests
            .iter()
            .filter(|request| {
                request.created_by_user_id == user_id
                    && excluding_request_id != Some(request.id.as_str())
            })
            .map(|request| request.created_at)
            .max())
    }

    async fn record_decision_on_request(
        &self,
        request_id: &str,
        decision_id: Option<&str>,
        rule_set_ids: &[String],
        tags: &[String],
        switched_off_profiles: &[scryer_domain::ProfileSlot],
    ) -> AppResult<()> {
        self.rule_switched_off_profiles
            .lock()
            .expect("rule choices")
            .insert(request_id.to_string(), switched_off_profiles.to_vec());
        let mut requests = self.requests.lock().await;
        let Some(request) = requests.iter_mut().find(|request| request.id == request_id) else {
            return Ok(());
        };
        request.decision_id = decision_id.map(str::to_string);
        request.decided_by_rule_set_ids = rule_set_ids.to_vec();
        request.policy_tags = tags.to_vec();
        request.updated_at = Utc::now();
        Ok(())
    }

    async fn rewrite_pending_policy_tag(
        &self,
        label: &str,
        replacement: Option<&str>,
    ) -> AppResult<u64> {
        if self.fail_policy_tag_rewrites.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic pending policy tag rewrite failure".into(),
            ));
        }
        let mut requests = self.requests.lock().await;
        let mut changed = 0_u64;
        for request in requests
            .iter_mut()
            .filter(|request| request.status == scryer_domain::MediaRequestStatus::Pending)
        {
            if !request.policy_tags.iter().any(|tag| tag == label) {
                continue;
            }
            request.policy_tags.retain(|tag| tag != label);
            if let Some(replacement) = replacement
                && !request.policy_tags.iter().any(|tag| tag == replacement)
            {
                request.policy_tags.push(replacement.to_string());
            }
            request.updated_at = Utc::now();
            changed += 1;
        }
        Ok(changed)
    }
}
