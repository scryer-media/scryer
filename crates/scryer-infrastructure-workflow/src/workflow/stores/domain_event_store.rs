use super::*;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::{
    AppError, AppResult, DashboardActivityStats, DomainEventRepository, TitleHistoryConditions,
    TitleHistoryTitleScope, UnfinishedLibraryScanSession,
};
use scryer_domain::{
    DomainEvent, DomainEventFilter, DomainEventType, NewDomainEvent, TitleHistoryEventType,
};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, StoreDatastore};

#[derive(Clone)]
pub struct DomainEventStore {
    datastore: StoreDatastore,
}

impl DomainEventStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl DomainEventRepository for DomainEventStore {
    async fn import_space_notification_delivered(
        &self,
        event_id: &str,
        target: &str,
    ) -> AppResult<bool> {
        Ok(SqlRuntime::fetch_optional(self.datastore.read_exec(), "SELECT event_id FROM import_space_notification_receipts WHERE event_id = {} AND target_key = {}", &[SqlArg::Text(event_id.into()), SqlArg::Text(target.into())]).await?.is_some())
    }

    async fn mark_import_space_notification_delivered(
        &self,
        event_id: &str,
        target: &str,
    ) -> AppResult<()> {
        let args = vec![SqlArg::Text(event_id.into()), SqlArg::Text(target.into())];
        SqlRuntime::run_in_transaction(&self.datastore, "mark_import_space_notification_delivered", move |tx| {
            let args = args.clone();
            Box::pin(async move {
                SqlRuntime::execute(SqlExec::Tx(tx), "INSERT INTO import_space_notification_receipts (event_id, target_key) VALUES ({}, {}) ON CONFLICT(event_id, target_key) DO NOTHING", &args).await?;
                Ok(())
            })
        }).await
    }

    async fn record_import_space_notification_attempt(&self, event_id: &str) -> AppResult<i64> {
        let args = vec![
            SqlArg::Text(event_id.into()),
            SqlArg::Text(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, true)),
        ];
        SqlRuntime::run_in_transaction(&self.datastore, "record_import_space_notification_attempt", move |tx| {
            let args = args.clone();
            Box::pin(async move {
                SqlRuntime::execute(SqlExec::Tx(tx), "INSERT INTO import_space_notification_attempts (event_id, attempts, first_attempt_at) VALUES ({}, 1, {}) ON CONFLICT(event_id) DO UPDATE SET attempts = import_space_notification_attempts.attempts + 1", &args).await?;
                let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx), "SELECT attempts FROM import_space_notification_attempts WHERE event_id = {}", &args[..1]).await?
                    .ok_or_else(|| AppError::Repository("import space notification attempt was not recorded".into()))?;
                row.i64("attempts")
            })
        }).await
    }

    async fn reconcile_import_space_incidents(&self) -> AppResult<()> {
        super::import_space_store::reconcile(&self.datastore).await
    }

    async fn update_import_space_incident(
        &self,
        update: scryer_domain::import_space::SpaceIncidentUpdate,
    ) -> AppResult<Vec<DomainEvent>> {
        super::import_space_store::update(&self.datastore, update).await
    }

    async fn append(&self, event: NewDomainEvent) -> AppResult<DomainEvent> {
        append_domain_events(&self.datastore, vec![event])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| AppError::Repository("failed to append domain event".into()))
    }

    async fn append_once(&self, event: NewDomainEvent) -> AppResult<DomainEvent> {
        append_domain_events_once(&self.datastore, vec![event])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| AppError::Repository("failed to append domain event".into()))
    }

    async fn append_many(&self, events: Vec<NewDomainEvent>) -> AppResult<Vec<DomainEvent>> {
        append_domain_events(&self.datastore, events).await
    }

    async fn list(&self, filter: &DomainEventFilter) -> AppResult<Vec<DomainEvent>> {
        let (sql, args) = build_domain_event_list_sql(filter);
        fetch_domain_events(self.datastore.read_exec(), &sql, &args).await
    }

    /// Ask the log directly for scan sessions that never ended.
    ///
    /// The old caller paged every library-scan event in and replayed the whole
    /// projection to count these. `library_scan_progressed` is the bulk of that
    /// log and contributes nothing to the answer, so this reads only
    /// `library_scan_started` rows with no terminal row in the same stream.
    ///
    /// The session id *is* the stream id (`DomainEventStream::LibraryScan`), so
    /// both halves are index work: `idx_domain_events_event_type_sequence`
    /// seeks the started rows, and `idx_domain_events_stream_sequence` (0246)
    /// answers the `NOT EXISTS` and the last-event lookup per surviving row.
    /// The correlated `MAX(occurred_at)` is evaluated after the filter, so it
    /// runs only for sessions that really are unfinished — normally none.
    async fn list_unfinished_library_scan_sessions(
        &self,
    ) -> AppResult<Vec<UnfinishedLibraryScanSession>> {
        let terminal_types = [
            DomainEventType::LibraryScanCompleted,
            DomainEventType::LibraryScanCanceled,
            DomainEventType::LibraryScanFailed,
        ];
        let sql = format!(
            "SELECT {DOMAIN_EVENT_COLUMNS}, \
             (SELECT MAX(last.occurred_at) FROM domain_events last \
               WHERE last.stream_id = domain_events.stream_id) AS last_event_at \
             FROM domain_events \
             WHERE event_type = {{}} \
               AND stream_id IS NOT NULL \
               AND NOT EXISTS (SELECT 1 FROM domain_events terminal \
                                WHERE terminal.stream_id = domain_events.stream_id \
                                  AND terminal.event_type IN ({})) \
             ORDER BY sequence",
            placeholders(terminal_types.len())
        );
        let mut args = vec![SqlArg::Text(
            DomainEventType::LibraryScanStarted.as_str().to_string(),
        )];
        args.extend(
            terminal_types
                .iter()
                .map(|event_type| SqlArg::Text(event_type.as_str().to_string())),
        );

        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .into_iter()
            .map(|row| {
                let last_event_at = row.timestamp("last_event_at")?;
                let event = domain_event_from_row(&row)?;
                let session_id = match &event.stream {
                    scryer_domain::DomainEventStream::LibraryScan { session_id } => {
                        session_id.clone()
                    }
                    _ => {
                        return Err(AppError::Repository(format!(
                            "library scan started event {} is not on a library scan stream",
                            event.event_id
                        )));
                    }
                };
                let library_id = match &event.payload {
                    scryer_domain::DomainEventPayload::LibraryScanStarted(data) => {
                        data.library_id.clone()
                    }
                    _ => None,
                };
                Ok(UnfinishedLibraryScanSession {
                    session_id,
                    library_id,
                    facet: event.facet,
                    started_at: event.occurred_at,
                    last_event_at,
                })
            })
            .collect()
    }

    async fn latest_sequence(&self) -> AppResult<i64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COALESCE(MAX(sequence), 0) AS sequence FROM domain_events",
            &[],
        )
        .await?
        .ok_or_else(|| AppError::Repository("missing domain event sequence".into()))?;
        row.i64("sequence")
    }

    async fn recent_import_events(
        &self,
        library_ids: &[String],
        before_sequence: Option<i64>,
        limit: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        if library_ids.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let mut args = Vec::new();
        let mut branches = Vec::new();
        // Limit each indexed event-type walk before merging; an IN predicate
        // would otherwise sort the entire matching event history in SQLite.
        for event_type in ["import_completed", "media_file_upgraded"] {
            args.push(SqlArg::Text(event_type.into()));
            args.extend(library_ids.iter().cloned().map(SqlArg::Text));
            let mut predicate = format!(
                "event_type = {{}} AND EXISTS (SELECT 1 FROM titles WHERE titles.id = domain_events.title_id AND library_id IN ({}))",
                placeholders(library_ids.len()),
            );
            if let Some(sequence) = before_sequence {
                predicate.push_str(" AND sequence < {}");
                args.push(SqlArg::I64(sequence));
            }
            args.push(SqlArg::I64(limit.min(50) as i64));
            branches.push(format!("SELECT * FROM (SELECT {DOMAIN_EVENT_COLUMNS} FROM domain_events WHERE {predicate} ORDER BY sequence DESC LIMIT {{}}) AS recent_{event_type}"));
        }
        args.push(SqlArg::I64(limit.min(50) as i64));
        fetch_domain_events(
            self.datastore.read_exec(),
            &format!(
                "SELECT * FROM ({}) AS recent_imports ORDER BY sequence DESC LIMIT {{}}",
                branches.join(" UNION ALL ")
            ),
            &args,
        )
        .await
    }

    async fn list_title_history_page_events(
        &self,
        event_types: Option<&[TitleHistoryEventType]>,
        title_scope: Option<TitleHistoryTitleScope<'_>>,
        include_titleless: bool,
        download_id: Option<&str>,
        conditions: &TitleHistoryConditions,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        let page_size = if limit == 0 { 50 } else { limit.min(500) };
        if let Some((sql, args)) = build_title_history_merged_page_sql(
            event_types,
            title_scope,
            include_titleless,
            download_id,
            conditions,
            page_size,
            offset,
        ) {
            return fetch_domain_events(self.datastore.read_exec(), &sql, &args).await;
        }
        let (where_sql, mut args) = build_title_history_filter_sql(
            &self.datastore,
            event_types,
            title_scope,
            include_titleless,
            download_id,
            conditions,
        );
        args.push(SqlArg::I64(page_size as i64));
        args.push(SqlArg::I64(offset as i64));
        fetch_domain_events(
            self.datastore.read_exec(),
            &format!(
                "SELECT {DOMAIN_EVENT_COLUMNS} FROM domain_events{where_sql} ORDER BY sequence DESC LIMIT {{}} OFFSET {{}}"
            ),
            &args,
        )
        .await
    }

    async fn count_dashboard_activity_events(
        &self,
        library_ids: &[String],
        previous_start: DateTime<Utc>,
        current_start: DateTime<Utc>,
        current_end: DateTime<Utc>,
    ) -> AppResult<DashboardActivityStats> {
        if library_ids.is_empty() {
            return Ok(DashboardActivityStats::default());
        }

        let (sql, args) = build_dashboard_activity_stats_sql(
            &self.datastore,
            library_ids,
            previous_start,
            current_start,
            current_end,
        );
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;

        let mut stats = DashboardActivityStats::default();
        for row in rows {
            let window_key = row.text("window_key")?;
            let event_type = row.text("event_type")?;
            let count = row.i64("event_count")?;
            let window = if window_key == "current" {
                &mut stats.current
            } else {
                &mut stats.previous
            };
            // `import_rejected` reaches this point only with a failed status:
            // the aggregate already filtered skipped rejections out.
            match DomainEventType::parse(&event_type) {
                Some(DomainEventType::ReleaseGrabbed) => window.grabbed += count,
                Some(DomainEventType::MediaFileUpgraded) => window.upgraded += count,
                Some(DomainEventType::ImportCompleted) => window.imported += count,
                Some(DomainEventType::ImportRejected) => window.import_failed += count,
                Some(DomainEventType::DownloadFailed) => window.download_failed += count,
                _ => {}
            }
        }
        Ok(stats)
    }

    async fn list_after_sequence(
        &self,
        after_sequence: i64,
        limit: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        let filter = DomainEventFilter {
            after_sequence: Some(after_sequence),
            limit,
            ..DomainEventFilter::default()
        };
        self.list(&filter).await
    }

    async fn delete_for_title_ids(&self, title_ids: &[String]) -> AppResult<u32> {
        if title_ids.is_empty() {
            return Ok(0);
        }
        let mut args = Vec::with_capacity(title_ids.len() + 1);
        args.extend(title_ids.iter().cloned().map(SqlArg::Text));
        args.push(SqlArg::Text(DomainEventType::TitleDeleted.as_str().into()));
        let rows = execute_write(
            &self.datastore,
            "delete_domain_events_for_title_ids",
            format!(
                "DELETE FROM domain_events WHERE title_id IN ({}) AND event_type <> {{}}",
                placeholders(title_ids.len())
            ),
            args,
        )
        .await?;
        Ok(rows as u32)
    }

    async fn get_subscriber_offset(&self, subscriber: &str) -> AppResult<i64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT sequence FROM event_subscriber_offsets WHERE subscriber_name = {}",
            &[SqlArg::Text(subscriber.to_string())],
        )
        .await?;
        Ok(row.map(|row| row.i64("sequence")).transpose()?.unwrap_or(0))
    }

    async fn set_subscriber_offset(&self, subscriber: &str, sequence: i64) -> AppResult<()> {
        let subscriber = subscriber.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "set_event_subscriber_offset", move |tx| {
            let subscriber = subscriber.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO event_subscriber_offsets (subscriber_name, sequence, updated_at)
                         VALUES ({}, {}, {})
                         ON CONFLICT(subscriber_name) DO UPDATE SET
                            sequence = excluded.sequence,
                            updated_at = excluded.updated_at",
                    &[
                        SqlArg::Text(subscriber),
                        SqlArg::I64(sequence),
                        SqlArg::Timestamp(Utc::now()),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// SQLite has one writer, and an event's sequence is drawn inside its
    /// write transaction, so a committed sequence has every lower one
    /// committed or rolled back for good. Postgres draws sequences from a
    /// shared counter in concurrent transactions that commit in any order.
    fn sequences_commit_in_order(&self) -> bool {
        matches!(self.datastore, StoreDatastore::Sqlite { .. })
    }
}

#[cfg(test)]
mod title_history_filter_tests {
    use std::sync::Arc;

    use scryer_domain::{
        DomainEventActorKind, DomainEventPayload, DomainEventStream, DomainExternalIds,
        DownloadIgnoredEventData, ImportRejectedEventData, ImportSkipReason, ImportStatus,
        MediaFacet, MediaFileDeletedEventData, MediaFileDeletedReason, ReleaseGrabbedEventData,
        TitleContextSnapshot,
    };
    use sqlx::{Row, sqlite::SqlitePoolOptions};

    use super::*;

    async fn store() -> DomainEventStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        sqlx::query(
            "CREATE TABLE domain_events(
                 sequence INTEGER PRIMARY KEY AUTOINCREMENT,
                 event_id TEXT NOT NULL UNIQUE,
                 occurred_at TEXT NOT NULL,
                 actor_kind TEXT NOT NULL DEFAULT 'system',
                 actor_user_id TEXT,
                 actor_display_name TEXT NOT NULL DEFAULT 'System',
                 title_id TEXT,
                 facet TEXT,
                 correlation_id TEXT,
                 causation_id TEXT,
                 schema_version INTEGER NOT NULL,
                 stream_kind TEXT NOT NULL,
                 stream_id TEXT,
                 event_type TEXT NOT NULL,
                 payload_json BLOB NOT NULL,
                 import_status TEXT,
                 media_file_delete_reason TEXT,
                 download_id TEXT,
                 import_skip_reason TEXT,
                 media_request_id TEXT
             )",
        )
        .execute(&pool)
        .await
        .expect("domain event table should be created");
        DomainEventStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    fn download_ignored_event() -> NewDomainEvent {
        NewDomainEvent {
            event_id: "event-1".to_string(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: Some("title-1".to_string()),
            facet: Some(MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: DomainEventStream::Title {
                title_id: "title-1".to_string(),
            },
            payload: DomainEventPayload::DownloadIgnored(DownloadIgnoredEventData {
                title: None,
                download_client_item_id: "job-1".to_string(),
                client_id: Some("primary".to_string()),
                client_type: Some("qbittorrent".to_string()),
                source_provider: None,
                source_title: Some("Some Release".to_string()),
            }),
        }
    }

    fn title_snapshot() -> TitleContextSnapshot {
        TitleContextSnapshot {
            title_name: "Projection Test".to_string(),
            facet: MediaFacet::Movie,
            external_ids: DomainExternalIds::default(),
            poster_url: None,
            year: None,
        }
    }

    #[tokio::test]
    async fn private_user_stream_roundtrips_through_durable_storage() {
        let store = store().await;
        let mut event = download_ignored_event();
        event.stream = DomainEventStream::User {
            user_id: "member-owner".into(),
        };
        let appended = store.append(event).await.unwrap();
        assert_eq!(appended.stream.kind(), "user");
        assert_eq!(appended.stream.identifier(), Some("member-owner"));
        let rows = store
            .list(&DomainEventFilter {
                stream_id: Some("member-owner".into()),
                after_sequence: Some(appended.sequence - 1),
                before_sequence: Some(appended.sequence + 1),
                limit: 1,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].sequence, appended.sequence);
        assert_eq!(rows[0].stream, appended.stream);
        assert_eq!(rows[0].payload, appended.payload);
        assert!(stream_from_parts("user", None).is_err());
        assert!(stream_from_parts("user", Some(String::new())).is_err());
    }

    fn event_with_payload(event_id: &str, payload: DomainEventPayload) -> NewDomainEvent {
        let mut event = download_ignored_event();
        event.event_id = event_id.to_string();
        event.payload = payload;
        event
    }

    #[tokio::test]
    async fn dashboard_recent_imports_filters_libraries_and_pages_both_event_types() {
        let store = store().await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT NOT NULL)",
            &[],
        )
        .await
        .unwrap();
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO titles VALUES ('title-1', 'visible'), ('title-2', 'private')",
            &[],
        )
        .await
        .unwrap();
        for (id, title, upgrade) in [
            ("old", "title-1", false),
            ("hidden", "title-2", true),
            ("new", "title-1", true),
        ] {
            let payload = if upgrade {
                DomainEventPayload::MediaFileUpgraded(scryer_domain::MediaFileUpgradedEventData {
                    title: title_snapshot(),
                    media_updates: vec![],
                    episode_ids: vec![],
                    previous_file_id: None,
                    current_file_id: Some(id.into()),
                    old_score: None,
                    new_score: None,
                    size_bytes: None,
                    import_id: None,
                    source_ref: None,
                    profile_slot: scryer_domain::ProfileSlot::main(),
                })
            } else {
                DomainEventPayload::ImportCompleted(scryer_domain::ImportCompletedEventData {
                    title: title_snapshot(),
                    media_updates: vec![],
                    imported_count: 1,
                    import_id: None,
                    source_system: None,
                    source_ref: None,
                    source_title: None,
                    source_path: None,
                    dest_path: None,
                    quality: None,
                    episode_ids: vec![],
                    size_bytes: None,
                    upgrade: false,
                    file_placements: Vec::new(),
                    profile_slot: scryer_domain::ProfileSlot::main(),
                })
            };
            let mut event = event_with_payload(id, payload);
            event.title_id = Some(title.into());
            store.append(event).await.unwrap();
        }
        store.append(download_ignored_event()).await.unwrap();
        assert!(
            store
                .recent_import_events(&[], None, 15)
                .await
                .unwrap()
                .is_empty()
        );
        let page = store
            .recent_import_events(&["visible".into()], None, 1)
            .await
            .unwrap();
        assert_eq!(page[0].event_id, "new");
        let page = store
            .recent_import_events(&["visible".into()], Some(page[0].sequence), 15)
            .await
            .unwrap();
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].event_id, "old");
    }

    #[tokio::test]
    async fn title_move_history_is_idempotent_and_filterable() {
        let store = store().await;
        let event = event_with_payload(
            "location:op:title-1",
            DomainEventPayload::TitleMoved(scryer_domain::TitleMovedEventData {
                title: title_snapshot(),
                operation_id: "op".into(),
                operation_type: "root_move".into(),
                mode: "move_with_scryer".into(),
                source_title_id: "title-1".into(),
                source_title_name: "Projection Test".into(),
                source_library_id: "library".into(),
                source_library_name: "Movies".into(),
                destination_library_id: "library".into(),
                destination_library_name: "Movies".into(),
                source_root_id: "old".into(),
                destination_root_id: "new".into(),
                source_path: Some("/old/Film".into()),
                destination_path: Some("/new/Film".into()),
                completed_with_warnings: true,
                detail: Some("Kept both versions of season.nfo".into()),
                media_updates: Vec::new(),
            }),
        );
        let (first, replay) = tokio::join!(
            store.append_once(event.clone()),
            store.append_once(event.clone())
        );
        let first = first.unwrap();
        assert_eq!(first, replay.unwrap());
        let mut changed_replay = event.clone();
        changed_replay.occurred_at += chrono::Duration::hours(1);
        assert_eq!(store.append_once(changed_replay).await.unwrap(), first);
        assert!(
            store.append(event).await.is_err(),
            "ordinary append still rejects duplicate IDs"
        );
        for filter in [None, Some(&[TitleHistoryEventType::TitleMoved][..])] {
            let page = store
                .list_title_history_page_events(
                    filter,
                    Some(TitleHistoryTitleScope::Titles(&["title-1".into()])),
                    false,
                    None,
                    &TitleHistoryConditions::default(),
                    50,
                    0,
                )
                .await
                .unwrap();
            assert_eq!(page, vec![first.clone()]);
            assert_eq!(
                store
                    .list_title_history_page_events(
                        filter,
                        None,
                        false,
                        None,
                        &TitleHistoryConditions::default(),
                        500,
                        0
                    )
                    .await
                    .unwrap()
                    .len() as i64,
                1
            );
            assert!(
                store
                    .list_title_history_page_events(
                        filter,
                        None,
                        false,
                        None,
                        &TitleHistoryConditions::default(),
                        50,
                        1
                    )
                    .await
                    .unwrap()
                    .is_empty()
            );
        }
    }

    /// An append describes each event from the values it prepared instead of
    /// decoding the row it just wrote, so what it returns has to be what a
    /// read of that row returns.
    #[tokio::test]
    async fn appended_events_equal_their_stored_rows_across_types_and_replay() {
        let store = store().await;
        let read_back = |event_id: String| {
            let store = store.clone();
            async move {
                super::super::core::fetch_domain_event_by_event_id(
                    store.datastore.read_exec(),
                    &event_id,
                )
                .await
                .expect("stored event should load")
                .expect("event should be stored")
            }
        };

        let mut grabbed = event_with_payload(
            "event-grabbed",
            DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                title: title_snapshot(),
                source_title: Some("Synthetic.Release.1080p.WEB-DL".to_string()),
                source_hint: Some("https://indexer.example/api".to_string()),
                source_provider: Some("Configured Indexer".to_string()),
                download_id: Some("download-1".to_string()),
                episode_ids: vec!["episode-1".to_string(), "episode-2".to_string()],
                release_facts: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        );
        grabbed.title_id = None;
        grabbed.facet = None;
        grabbed.stream = DomainEventStream::Global;
        grabbed.actor_kind = DomainEventActorKind::User;
        grabbed.actor_user_id = Some("member-owner".to_string());
        grabbed.actor_display_name = "Synthetic Member".to_string();
        grabbed.correlation_id = Some("correlation-1".to_string());
        grabbed.causation_id = Some("causation-1".to_string());

        let mut ignored = download_ignored_event();
        ignored.event_id = "event-ignored".to_string();
        ignored.actor_kind = DomainEventActorKind::Anonymous;
        ignored.stream = DomainEventStream::User {
            user_id: "member-owner".to_string(),
        };

        let upgraded = event_with_payload(
            "event-upgraded",
            DomainEventPayload::MediaFileUpgraded(scryer_domain::MediaFileUpgradedEventData {
                title: title_snapshot(),
                media_updates: vec![],
                episode_ids: vec!["episode-1".to_string()],
                previous_file_id: Some("file-old".to_string()),
                current_file_id: Some("file-new".to_string()),
                old_score: Some(-120),
                new_score: Some(340),
                size_bytes: Some(5_000_000_000),
                import_id: Some("import-1".to_string()),
                source_ref: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        );

        let mut completed = event_with_payload(
            "event-completed",
            DomainEventPayload::ImportCompleted(scryer_domain::ImportCompletedEventData {
                title: title_snapshot(),
                media_updates: vec![],
                imported_count: 3,
                import_id: Some("import-1".to_string()),
                source_system: None,
                source_ref: None,
                source_title: Some("Synthetic.Release.1080p.WEB-DL".to_string()),
                source_path: Some("/downloads/synthetic".to_string()),
                dest_path: Some("/library/Synthetic Title".to_string()),
                quality: None,
                episode_ids: vec![],
                size_bytes: None,
                upgrade: true,
                file_placements: Vec::new(),
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        );
        completed.stream = DomainEventStream::JobRun {
            run_id: "run-1".to_string(),
        };

        let events = vec![grabbed, ignored, upgraded, completed];
        let appended = store
            .append_many(events.clone())
            .await
            .expect("events should append");
        assert_eq!(appended.len(), events.len());
        for (event, stored) in events.iter().zip(&appended) {
            assert_eq!(stored.event_id, event.event_id);
            assert_eq!(*stored, read_back(event.event_id.clone()).await);
        }
        assert!(
            appended
                .array_windows::<2>()
                .all(|pair| pair[0].sequence < pair[1].sequence),
            "a batch is stored in the order it was given"
        );

        // A replay returns the event as first stored, whatever it carries now.
        for (event, stored) in events.iter().zip(&appended) {
            let mut changed = event.clone();
            changed.occurred_at += chrono::Duration::hours(1);
            changed.actor_display_name = "Replayed".to_string();
            assert_eq!(
                store
                    .append_once(changed)
                    .await
                    .expect("replay should succeed"),
                *stored
            );
        }

        let mut first_once = download_ignored_event();
        first_once.event_id = "event-once".to_string();
        let once = store
            .append_once(first_once)
            .await
            .expect("a first append-once should store the event");
        assert_eq!(once, read_back("event-once".to_string()).await);
        assert!(once.sequence > appended[appended.len() - 1].sequence);
    }

    /// A batch large enough to be prepared in several blocking chunks through
    /// shared zstd contexts stores, for every event, exactly the bytes and
    /// projections a per-event encode with a fresh context produces, in order.
    #[tokio::test]
    async fn a_multi_chunk_batch_stores_what_per_event_encoding_stores() {
        let store = store().await;
        let events = Vec::from_fn(600, |index| {
            let event_id = format!("event-batch-{index:04}");
            let payload = match index % 5 {
                0 => DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                    title: title_snapshot(),
                    source_title: Some(format!("Synthetic.Release.{index}.1080p.WEB-DL")),
                    source_hint: None,
                    source_provider: Some("Configured Indexer".to_string()),
                    download_id: Some(format!("download-{index}")),
                    episode_ids: (0..index % 7).map(|e| format!("episode-{e}")).collect(),
                    release_facts: None,
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
                1 => DomainEventPayload::ImportRejected(ImportRejectedEventData {
                    title: Some(title_snapshot()),
                    status: ImportStatus::Failed,
                    import_id: None,
                    source_system: None,
                    source_ref: None,
                    source_title: Some("x".repeat(index * 40)),
                    source_path: None,
                    dest_path: None,
                    quality: None,
                    reason: Some(format!("synthetic reason {index}")),
                    skip_reason: Some(ImportSkipReason::PostDownloadRuleBlocked),
                    episode_ids: Vec::new(),
                    reason_code: None,
                    source_fault: None,
                }),
                2 => DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                    title: title_snapshot(),
                    media_updates: Vec::new(),
                    file_id: Some(format!("file-{index}")),
                    reason: MediaFileDeletedReason::UpgradeCleanup,
                    episode_ids: Vec::new(),
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
                3 => DomainEventPayload::MediaFileUpgraded(
                    scryer_domain::MediaFileUpgradedEventData {
                        title: title_snapshot(),
                        media_updates: vec![],
                        episode_ids: vec![format!("episode-{index}")],
                        previous_file_id: None,
                        current_file_id: Some(format!("file-{index}")),
                        old_score: Some(-(index as i32)),
                        new_score: Some(index as i32),
                        size_bytes: Some(index as i64 * 1_000_003),
                        import_id: None,
                        source_ref: None,
                        profile_slot: scryer_domain::ProfileSlot::main(),
                    },
                ),
                _ => download_ignored_event().payload,
            };
            event_with_payload(&event_id, payload)
        });
        let appended = store
            .append_many(events.clone())
            .await
            .expect("events should append");
        assert_eq!(appended.len(), events.len());
        assert!(
            appended
                .array_windows::<2>()
                .all(|pair| pair[0].sequence < pair[1].sequence)
        );
        let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
            unreachable!("the test store is SQLite");
        };
        for (event, stored) in events.iter().zip(&appended) {
            assert_eq!(stored.event_id, event.event_id);
            let payload = serde_json::to_value(&event.payload).unwrap();
            let expected_bytes =
                scryer_infrastructure_sql::domain_event_payload::encode_domain_event_payload(
                    &payload,
                )
                .unwrap();
            let expected_projections =
                scryer_infrastructure_sql::domain_event_payload::derive_domain_event_projections(
                    event.payload.event_type().as_str(),
                    &payload,
                );
            let row = sqlx::query(
                "SELECT payload_json, import_status, media_file_delete_reason, download_id,
                        import_skip_reason, media_request_id
                   FROM domain_events WHERE event_id = ?1",
            )
            .bind(&event.event_id)
            .fetch_one(pool)
            .await
            .unwrap();
            assert_eq!(row.get::<Vec<u8>, _>("payload_json"), expected_bytes);
            assert_eq!(
                scryer_infrastructure_sql::domain_event_payload::DomainEventProjections {
                    import_status: row.get("import_status"),
                    import_skip_reason: row.get("import_skip_reason"),
                    media_file_delete_reason: row.get("media_file_delete_reason"),
                    download_id: row.get("download_id"),
                    media_request_id: row.get("media_request_id"),
                },
                expected_projections
            );
            assert_eq!(
                stored.payload,
                scryer_infrastructure_sql::domain_event_payload::decode_domain_event_payload(
                    &expected_bytes
                )
                .map(|value| serde_json::from_value::<DomainEventPayload>(value).unwrap())
                .unwrap()
            );
        }
    }

    /// Filtering the history page by "download ignored" used to push a literal
    /// never-match clause, so the filtered page came back empty while the
    /// unfiltered page showed the very same rows.
    #[tokio::test]
    async fn a_download_ignored_row_survives_its_own_filter() {
        let store = store().await;
        store
            .append(download_ignored_event())
            .await
            .expect("event should append");

        let unfiltered = store
            .list_title_history_page_events(
                None,
                None,
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("unfiltered page should load");
        assert_eq!(unfiltered.len(), 1, "the row is on the unfiltered page");

        let filtered = store
            .list_title_history_page_events(
                Some(&[TitleHistoryEventType::DownloadIgnored]),
                None,
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("filtered page should load");
        assert_eq!(filtered.len(), 1, "and must survive its own filter");
        assert_eq!(filtered[0].event_id, "event-1");

        assert_eq!(
            store
                .list_title_history_page_events(
                    Some(&[TitleHistoryEventType::DownloadIgnored]),
                    None,
                    false,
                    None,
                    &TitleHistoryConditions::default(),
                    500,
                    0
                )
                .await
                .expect("filtered count should load")
                .len() as i64,
            1
        );
    }

    /// FR-026: an unlinked grab has no catalog title behind it, so its domain
    /// event carries a NULL `title_id`. The history page filter opened with an
    /// unconditional `title_id IS NOT NULL`, which deleted those rows in SQL
    /// before any projection ran - the unfiltered History page simply never
    /// showed them. They belong on the unfiltered page, and only an actual
    /// title filter may exclude them.
    #[tokio::test]
    async fn an_untitled_grab_is_on_the_unfiltered_history_page() {
        let store = store().await;
        let mut untitled = event_with_payload(
            "event-untitled-grab",
            DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                title: title_snapshot(),
                source_title: Some("Example.2026.1080p.WEB-DL".to_string()),
                source_hint: Some("https://indexer.example/api".to_string()),
                source_provider: Some("Configured Indexer".to_string()),
                download_id: Some("download-1".to_string()),
                episode_ids: Vec::new(),
                release_facts: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        );
        untitled.title_id = None;
        untitled.facet = None;
        untitled.stream = DomainEventStream::Global;
        store.append(untitled).await.expect("event should append");
        store
            .append(download_ignored_event())
            .await
            .expect("titled event should append");

        let unfiltered = store
            .list_title_history_page_events(
                None,
                None,
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("unfiltered page should load");
        assert_eq!(
            unfiltered.len(),
            2,
            "both the titled and the untitled row are on the unfiltered page"
        );
        assert!(
            unfiltered
                .iter()
                .any(|event| event.event_id == "event-untitled-grab"),
            "the untitled grab is one of them"
        );
        assert_eq!(
            store
                .list_title_history_page_events(
                    None,
                    None,
                    false,
                    None,
                    &TitleHistoryConditions::default(),
                    500,
                    0
                )
                .await
                .expect("unfiltered count should load")
                .len() as i64,
            2
        );

        let grabs = store
            .list_title_history_page_events(
                Some(&[TitleHistoryEventType::Grabbed]),
                None,
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("event-type filtered page should load");
        assert_eq!(grabs.len(), 1, "and survives its own event-type filter");
        assert_eq!(grabs[0].event_id, "event-untitled-grab");

        let title_scoped = store
            .list_title_history_page_events(
                None,
                Some(TitleHistoryTitleScope::Titles(&["title-1".into()])),
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("title-scoped page should load");
        assert_eq!(
            title_scoped.len(),
            1,
            "a title filter still excludes it: it has no catalog title to match"
        );
        assert_eq!(title_scoped[0].event_id, "event-1");

        // A list too long for one bind per id travels as one JSON array and
        // keeps the same rows.
        let long_list = std::iter::once("title-1".to_string())
            .chain((0..40_000).map(|index| format!("absent-title-{index}")))
            .collect::<Vec<_>>();
        let long_scoped = store
            .list_title_history_page_events(
                None,
                Some(TitleHistoryTitleScope::Titles(&long_list)),
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("a title list past the bind limit should load");
        assert_eq!(
            long_scoped
                .iter()
                .map(|event| event.event_id.as_str())
                .collect::<Vec<_>>(),
            vec!["event-1"]
        );
        assert_eq!(
            store
                .list_title_history_page_events(
                    None,
                    Some(TitleHistoryTitleScope::Titles(&["title-1".into()])),
                    false,
                    None,
                    &TitleHistoryConditions::default(),
                    500,
                    0
                )
                .await
                .expect("title-scoped count should load")
                .len() as i64,
            1
        );

        // The same scope, widened: this is what /activity/history sends, where
        // the title list is the caller's library authorization rather than a
        // title the user chose, so the untitled grab comes back alongside.
        let authorization_scoped = store
            .list_title_history_page_events(
                None,
                Some(TitleHistoryTitleScope::Titles(&["title-1".into()])),
                true,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("authorization-scoped page should load");
        assert_eq!(authorization_scoped.len(), 2, "{authorization_scoped:?}");
        assert_eq!(
            store
                .list_title_history_page_events(
                    None,
                    Some(TitleHistoryTitleScope::Titles(&["title-1".into()])),
                    true,
                    None,
                    &TitleHistoryConditions::default(),
                    500,
                    0
                )
                .await
                .expect("authorization-scoped count should load")
                .len() as i64,
            2
        );
    }

    /// `DownloadCompleted` has no stored domain-event equivalent, so its
    /// never-match clause is correct and must stay.
    #[tokio::test]
    async fn download_completed_has_nothing_to_match() {
        let store = store().await;
        store
            .append(download_ignored_event())
            .await
            .expect("event should append");

        let filtered = store
            .list_title_history_page_events(
                Some(&[TitleHistoryEventType::DownloadCompleted]),
                None,
                false,
                None,
                &TitleHistoryConditions::default(),
                50,
                0,
            )
            .await
            .expect("filtered page should load");
        assert!(filtered.is_empty());
    }

    /// The append returns the stored row straight from `INSERT ... RETURNING`,
    /// so what the caller gets must still equal what a read of the row gives —
    /// above all the generated `sequence`.
    #[tokio::test]
    async fn append_returns_the_stored_row_including_its_sequence() {
        let store = store().await;

        let first = store
            .append(event_with_payload(
                "event-a",
                download_ignored_event().payload,
            ))
            .await
            .expect("event should append");
        let second = store
            .append(event_with_payload(
                "event-b",
                download_ignored_event().payload,
            ))
            .await
            .expect("event should append");

        assert_eq!(first.sequence, 1);
        assert_eq!(second.sequence, 2);

        let batch = store
            .append_many(vec![
                event_with_payload("event-c", download_ignored_event().payload),
                event_with_payload("event-d", download_ignored_event().payload),
            ])
            .await
            .expect("events should append");
        assert_eq!(
            batch.iter().map(|event| event.sequence).collect::<Vec<_>>(),
            vec![3, 4]
        );

        let stored = store
            .list(&DomainEventFilter {
                limit: 50,
                ..DomainEventFilter::default()
            })
            .await
            .expect("events should load");
        let by_id = |event_id: &str| {
            stored
                .iter()
                .find(|event| event.event_id == event_id)
                .cloned()
                .expect("event should be stored")
        };
        for returned in [first, second, batch[0].clone(), batch[1].clone()] {
            assert_eq!(by_id(&returned.event_id), returned);
        }
    }

    /// The replay append still answers with the already-stored row, which
    /// `ON CONFLICT DO NOTHING` does not hand back through `RETURNING`.
    #[tokio::test]
    async fn replaying_an_append_returns_the_row_already_stored() {
        let store = store().await;
        let first = store
            .append_once(download_ignored_event())
            .await
            .expect("event should append");
        let replayed = store
            .append_once(download_ignored_event())
            .await
            .expect("replayed event should resolve");

        assert_eq!(first, replayed);
        assert_eq!(
            store
                .list(&DomainEventFilter {
                    limit: 50,
                    ..DomainEventFilter::default()
                })
                .await
                .expect("events should load")
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn append_populates_query_projections() {
        let store = store().await;
        store
            .append_many(vec![
                event_with_payload(
                    "import-rejected",
                    DomainEventPayload::ImportRejected(ImportRejectedEventData {
                        title: None,
                        status: ImportStatus::Failed,
                        import_id: None,
                        source_system: None,
                        source_ref: None,
                        source_title: None,
                        source_path: None,
                        dest_path: None,
                        quality: None,
                        reason: None,
                        skip_reason: None,
                        episode_ids: Vec::new(),
                        reason_code: None,
                        source_fault: None,
                    }),
                ),
                event_with_payload(
                    "media-file-deleted",
                    DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                        title: title_snapshot(),
                        media_updates: Vec::new(),
                        file_id: None,
                        reason: MediaFileDeletedReason::UpgradeCleanup,
                        episode_ids: Vec::new(),
                        profile_slot: scryer_domain::ProfileSlot::main(),
                    }),
                ),
                event_with_payload(
                    "release-grabbed",
                    DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                        title: title_snapshot(),
                        source_title: None,
                        source_hint: None,
                        source_provider: None,
                        download_id: Some("download-1".to_string()),
                        episode_ids: Vec::new(),
                        release_facts: None,
                        profile_slot: scryer_domain::ProfileSlot::main(),
                    }),
                ),
            ])
            .await
            .expect("events should append");

        let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
            unreachable!("test store is sqlite")
        };
        let rows = sqlx::query(
            "SELECT event_id, import_status, media_file_delete_reason, download_id
               FROM domain_events
              ORDER BY event_id",
        )
        .fetch_all(pool)
        .await
        .expect("projection rows should load");

        assert_eq!(rows[0].get::<String, _>("event_id"), "import-rejected");
        assert_eq!(rows[0].get::<String, _>("import_status"), "failed");
        assert_eq!(
            rows[1].get::<String, _>("media_file_delete_reason"),
            "upgrade_cleanup"
        );
        assert_eq!(rows[2].get::<String, _>("download_id"), "download-1");
    }

    /// The page read as one bounded walk per history type returns the rows of
    /// the single filtered statement, in the same order, for every page it
    /// takes over.
    #[tokio::test]
    async fn merged_history_page_matches_the_single_statement() {
        let store = store().await;
        for statement in [
            "CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT NOT NULL)",
            "INSERT INTO titles VALUES ('title-1', 'visible'), ('title-2', 'private')",
        ] {
            SqlRuntime::execute(store.datastore.read_exec(), statement, &[])
                .await
                .unwrap();
        }
        let rejection = |status, skip_reason| {
            DomainEventPayload::ImportRejected(ImportRejectedEventData {
                title: None,
                status,
                import_id: None,
                source_system: None,
                source_ref: None,
                source_title: None,
                source_path: None,
                dest_path: None,
                quality: None,
                reason: None,
                skip_reason,
                episode_ids: Vec::new(),
                reason_code: None,
                source_fault: None,
            })
        };
        let deleted = |reason| {
            DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                title: title_snapshot(),
                media_updates: Vec::new(),
                file_id: None,
                reason,
                episode_ids: Vec::new(),
                profile_slot: scryer_domain::ProfileSlot::main(),
            })
        };
        let history_base = chrono::DateTime::parse_from_rfc3339("2031-04-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut events = Vec::new();
        for n in 0..140usize {
            let payload = match n % 7 {
                0 => download_ignored_event().payload,
                1 => DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                    title: title_snapshot(),
                    source_title: None,
                    source_hint: None,
                    source_provider: None,
                    download_id: Some(format!("download-{}", n % 3)),
                    episode_ids: Vec::new(),
                    release_facts: None,
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
                2 => rejection(
                    ImportStatus::Failed,
                    Some(ImportSkipReason::PostDownloadRuleBlocked),
                ),
                3 => rejection(ImportStatus::Failed, None),
                4 => rejection(ImportStatus::Skipped, Some(ImportSkipReason::DuplicateFile)),
                5 => deleted(MediaFileDeletedReason::UpgradeCleanup),
                // Grabs run more often than the rest, so the newest rows are
                // not spread evenly over the types.
                _ if n > 100 => DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                    title: title_snapshot(),
                    source_title: None,
                    source_hint: None,
                    source_provider: None,
                    download_id: None,
                    episode_ids: Vec::new(),
                    release_facts: None,
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
                _ => deleted(MediaFileDeletedReason::Deleted),
            };
            let mut event = event_with_payload(&format!("event-{n:03}"), payload);
            event.occurred_at = history_base + chrono::Duration::hours(n as i64);
            event.actor_kind = match n % 3 {
                0 => DomainEventActorKind::User,
                1 => DomainEventActorKind::Anonymous,
                _ => DomainEventActorKind::System,
            };
            match n % 5 {
                0 | 1 => {}
                2 | 3 => {
                    event.title_id = Some("title-2".into());
                    event.stream = DomainEventStream::Title {
                        title_id: "title-2".into(),
                    };
                }
                _ => {
                    event.title_id = None;
                    event.facet = None;
                    event.stream = DomainEventStream::Global;
                }
            }
            events.push(event);
        }
        store.append_many(events).await.expect("events append");

        let every_type = [
            TitleHistoryEventType::Grabbed,
            TitleHistoryEventType::DownloadIgnored,
            TitleHistoryEventType::ImportFailed,
            TitleHistoryEventType::ImportSkipped,
            TitleHistoryEventType::ImportRejectedByRule,
            TitleHistoryEventType::FileRecycled,
            TitleHistoryEventType::FileDeleted,
            TitleHistoryEventType::DownloadCompleted,
            TitleHistoryEventType::Rematched,
        ];
        let repeated = [
            TitleHistoryEventType::Grabbed,
            TitleHistoryEventType::FileDeleted,
            TitleHistoryEventType::Grabbed,
        ];
        let two = [
            TitleHistoryEventType::ImportFailed,
            TitleHistoryEventType::FileRecycled,
        ];
        let visible = ["visible".to_string()];
        let both = ["visible".to_string(), "private".to_string()];
        let unknown = ["library-unknown".to_string()];
        let type_choices: [Option<&[TitleHistoryEventType]>; 4] =
            [None, Some(&every_type), Some(&repeated), Some(&two)];
        let scope_choices = [
            None,
            Some(TitleHistoryTitleScope::Libraries(&visible)),
            Some(TitleHistoryTitleScope::Libraries(&both)),
            Some(TitleHistoryTitleScope::Libraries(&unknown)),
        ];

        let in_days = TitleHistoryConditions {
            occurred_from: Some(history_base + chrono::Duration::days(2)),
            occurred_until: Some(history_base + chrono::Duration::days(4)),
            ..TitleHistoryConditions::default()
        };
        let condition_choices = [
            TitleHistoryConditions::default(),
            TitleHistoryConditions {
                actor_kinds: vec![DomainEventActorKind::User],
                ..TitleHistoryConditions::default()
            },
            TitleHistoryConditions {
                exclude_actor_kinds: vec![DomainEventActorKind::System],
                ..TitleHistoryConditions::default()
            },
            in_days.clone(),
            TitleHistoryConditions {
                occurred_negate: true,
                actor_kinds: vec![
                    DomainEventActorKind::System,
                    DomainEventActorKind::Anonymous,
                ],
                ..in_days.clone()
            },
        ];

        let mut compared = 0usize;
        let mut non_empty = 0usize;
        for conditions in &condition_choices {
            for event_types in type_choices {
                for title_scope in scope_choices {
                    for include_titleless in [false, true] {
                        for (page_size, offset) in [
                            (1, 0),
                            (1, 1),
                            (7, 3),
                            (20, 19),
                            (50, 0),
                            (50, 120),
                            (500, 0),
                            (10, 1_000),
                        ] {
                            let (merged_sql, merged_args) = build_title_history_merged_page_sql(
                                event_types,
                                title_scope,
                                include_titleless,
                                None,
                                conditions,
                                page_size,
                                offset,
                            )
                            .expect("a page of several history types is merged");
                            let merged = fetch_domain_events(
                                store.datastore.read_exec(),
                                &merged_sql,
                                &merged_args,
                            )
                            .await
                            .expect("merged page");
                            let (where_sql, mut args) = build_title_history_filter_sql(
                                &store.datastore,
                                event_types,
                                title_scope,
                                include_titleless,
                                None,
                                conditions,
                            );
                            args.push(SqlArg::I64(page_size as i64));
                            args.push(SqlArg::I64(offset as i64));
                            let single = fetch_domain_events(
                            store.datastore.read_exec(),
                            &format!(
                                "SELECT {DOMAIN_EVENT_COLUMNS} FROM domain_events{where_sql} ORDER BY sequence DESC LIMIT {{}} OFFSET {{}}"
                            ),
                            &args,
                        )
                        .await
                        .expect("single statement page");
                            let label = format!(
                                "{conditions:?} {event_types:?} {title_scope:?} titleless={include_titleless} {page_size}/{offset}"
                            );
                            assert_eq!(merged, single, "{label}");
                            // The store serves this page through the merged read.
                            let served = store
                                .list_title_history_page_events(
                                    event_types,
                                    title_scope,
                                    include_titleless,
                                    None,
                                    conditions,
                                    page_size,
                                    offset,
                                )
                                .await
                                .expect("served page");
                            assert_eq!(served, single, "{label}");
                            compared += 1;
                            if !single.is_empty() {
                                non_empty += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(non_empty > compared / 2, "{non_empty} of {compared}");

        // Pages narrowed by chosen titles or one download, and pages of one
        // history type, stay on the single statement.
        let chosen = ["title-1".to_string()];
        for (event_types, title_scope, download_id) in [
            (None, Some(TitleHistoryTitleScope::Titles(&chosen)), None),
            (None, Some(TitleHistoryTitleScope::Libraries(&[])), None),
            (None, None, Some("download-1")),
            (Some(&repeated[..1]), None, None),
            (Some(&[][..]), None, None),
        ] {
            assert!(
                build_title_history_merged_page_sql(
                    event_types,
                    title_scope,
                    false,
                    download_id,
                    &TitleHistoryConditions::default(),
                    50,
                    0
                )
                .is_none()
            );
        }
    }

    /// Event time keeps `from` and drops `until`; a negated range keeps the
    /// rest. Actor kinds include and exclude by the recorded kind.
    #[tokio::test]
    async fn history_conditions_bound_event_time_and_actor_kind() {
        let store = store().await;
        let base = chrono::DateTime::parse_from_rfc3339("2031-04-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut events = Vec::new();
        for (id, at, actor_kind) in [
            (
                "before",
                base - chrono::Duration::nanoseconds(1),
                DomainEventActorKind::User,
            ),
            ("at-from", base, DomainEventActorKind::System),
            (
                "inside",
                base + chrono::Duration::hours(12),
                DomainEventActorKind::Anonymous,
            ),
            (
                "last-instant",
                base + chrono::Duration::days(1) - chrono::Duration::microseconds(1),
                DomainEventActorKind::User,
            ),
            (
                "at-until",
                base + chrono::Duration::days(1),
                DomainEventActorKind::System,
            ),
        ] {
            let mut event = event_with_payload(id, download_ignored_event().payload);
            event.occurred_at = at;
            event.actor_kind = actor_kind;
            event.title_id = None;
            event.facet = None;
            event.stream = DomainEventStream::Global;
            events.push(event);
        }
        store.append_many(events).await.expect("events append");
        let ids = |conditions: TitleHistoryConditions| {
            let store = &store;
            async move {
                let mut ids = store
                    .list_title_history_page_events(None, None, true, None, &conditions, 50, 0)
                    .await
                    .expect("history page")
                    .into_iter()
                    .map(|event| event.event_id)
                    .collect::<Vec<_>>();
                ids.sort();
                ids
            }
        };
        let day = TitleHistoryConditions {
            occurred_from: Some(base),
            occurred_until: Some(base + chrono::Duration::days(1)),
            ..TitleHistoryConditions::default()
        };
        assert_eq!(
            ids(day.clone()).await,
            vec!["at-from", "inside", "last-instant"]
        );
        assert_eq!(
            ids(TitleHistoryConditions {
                occurred_negate: true,
                ..day.clone()
            })
            .await,
            vec!["at-until", "before"]
        );
        assert_eq!(
            ids(TitleHistoryConditions {
                occurred_from: None,
                ..day.clone()
            })
            .await,
            vec!["at-from", "before", "inside", "last-instant"]
        );
        assert_eq!(
            ids(TitleHistoryConditions {
                actor_kinds: vec![DomainEventActorKind::User],
                ..TitleHistoryConditions::default()
            })
            .await,
            vec!["before", "last-instant"]
        );
        assert_eq!(
            ids(TitleHistoryConditions {
                exclude_actor_kinds: vec![
                    DomainEventActorKind::User,
                    DomainEventActorKind::System,
                ],
                ..TitleHistoryConditions::default()
            })
            .await,
            vec!["inside"]
        );
        assert_eq!(
            ids(TitleHistoryConditions {
                actor_kinds: vec![DomainEventActorKind::System],
                ..day
            })
            .await,
            vec!["at-from"]
        );
    }

    #[tokio::test]
    async fn rule_rejections_filter_under_their_own_history_type_only() {
        let store = store().await;
        let rejection = |event_id: &str, status, skip_reason| {
            event_with_payload(
                event_id,
                DomainEventPayload::ImportRejected(ImportRejectedEventData {
                    title: None,
                    status,
                    import_id: None,
                    source_system: None,
                    source_ref: None,
                    source_title: None,
                    source_path: None,
                    dest_path: None,
                    quality: None,
                    reason: None,
                    skip_reason,
                    episode_ids: Vec::new(),
                    reason_code: None,
                    source_fault: None,
                }),
            )
        };
        store
            .append_many(vec![
                rejection(
                    "rule-failed",
                    ImportStatus::Failed,
                    Some(ImportSkipReason::PostDownloadRuleBlocked),
                ),
                rejection(
                    "rule-skipped",
                    ImportStatus::Skipped,
                    Some(ImportSkipReason::PostDownloadRuleBlocked),
                ),
                rejection("plain-failed", ImportStatus::Failed, None),
                rejection(
                    "plain-skipped",
                    ImportStatus::Skipped,
                    Some(ImportSkipReason::DuplicateFile),
                ),
            ])
            .await
            .expect("events should append");

        let listed = |event_type| {
            let store = store.clone();
            async move {
                let mut ids = store
                    .list_title_history_page_events(
                        Some(&[event_type]),
                        None,
                        false,
                        None,
                        &TitleHistoryConditions::default(),
                        50,
                        0,
                    )
                    .await
                    .expect("history should load")
                    .into_iter()
                    .map(|event| event.event_id)
                    .collect::<Vec<_>>();
                ids.sort();
                ids
            }
        };
        assert_eq!(
            listed(TitleHistoryEventType::ImportRejectedByRule).await,
            vec!["rule-failed", "rule-skipped"]
        );
        assert_eq!(
            listed(TitleHistoryEventType::ImportFailed).await,
            vec!["plain-failed"]
        );
        assert_eq!(
            listed(TitleHistoryEventType::ImportSkipped).await,
            vec!["plain-skipped"]
        );
    }
}
