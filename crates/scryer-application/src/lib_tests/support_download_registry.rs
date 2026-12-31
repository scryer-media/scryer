//! The download registry double shared by the download tests and the
//! acquisition fixtures.

use super::*;

type DownloadBindingTimes = HashMap<
    scryer_domain::download_identity::DownloadId,
    (chrono::DateTime<Utc>, Option<chrono::DateTime<Utc>>),
>;

#[derive(Default)]
pub(crate) struct RecordingDownloadRegistry {
    pub(super) rows:
        Arc<Mutex<HashMap<ClientJobLocator, scryer_domain::download_identity::DownloadId>>>,
    pub(super) binding_times: Arc<Mutex<DownloadBindingTimes>>,
    pub(super) ended: Arc<Mutex<HashSet<scryer_domain::download_identity::DownloadId>>>,
    pub(super) terminal: Arc<Mutex<HashSet<scryer_domain::download_identity::DownloadId>>>,
    pub(super) reconcile_candidates: Arc<Mutex<Vec<DownloadClientBindingRecord>>>,
    pub(super) failing_bindings: Arc<Mutex<HashSet<ClientJobLocator>>>,
    /// Submissions listed as never observed while their binding is active.
    pub(super) waiting_submissions: Mutex<Vec<ClientJobLocator>>,
    pub(super) failing_ends: Arc<Mutex<HashSet<scryer_domain::download_identity::DownloadId>>>,
    pub(super) strict_conflicts: bool,
    pub(crate) ended_binding_reads: std::sync::atomic::AtomicUsize,
    pub(crate) fail_ended_binding_reads: std::sync::atomic::AtomicBool,
    pub(super) password_retry_ids: Mutex<HashSet<scryer_domain::download_identity::DownloadId>>,
    /// Registry transactions the resolver actually entered.
    pub(super) resolutions: Arc<std::sync::atomic::AtomicUsize>,
    /// Batched freshness writes, one entry per `touch_observations` call.
    pub(super) touch_batches: Arc<Mutex<Vec<Vec<crate::ports::ObservationTouch>>>>,
    /// A registry generation the next resolution bumps while it runs, standing
    /// in for another writer committing mid-resolution.
    pub(super) concurrent_write_during_next_resolution:
        Arc<std::sync::Mutex<Option<Arc<std::sync::atomic::AtomicU64>>>>,
}

impl RecordingDownloadRegistry {
    pub(super) async fn contains(&self, locator: &ClientJobLocator) -> bool {
        self.rows.lock().await.contains_key(locator)
    }

    pub(super) async fn download_id_for(
        &self,
        locator: &ClientJobLocator,
    ) -> Option<scryer_domain::download_identity::DownloadId> {
        self.rows.lock().await.get(locator).copied()
    }

    pub(super) async fn bind(
        &self,
        locator: ClientJobLocator,
        download_id: scryer_domain::download_identity::DownloadId,
    ) {
        self.rows.lock().await.insert(locator, download_id);
    }

    pub(super) async fn bind_at(
        &self,
        locator: ClientJobLocator,
        download_id: scryer_domain::download_identity::DownloadId,
        created_at: chrono::DateTime<Utc>,
        last_seen_at: Option<chrono::DateTime<Utc>>,
    ) {
        self.bind(locator, download_id).await;
        self.binding_times
            .lock()
            .await
            .insert(download_id, (created_at, last_seen_at));
    }

    pub(super) async fn is_ended(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> bool {
        self.ended.lock().await.contains(download_id)
    }

    /// End a binding the way explicit queue removal does: the durable
    /// password-retry fence does not hold it.
    pub(super) async fn end_binding_ignoring_password_retry(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) {
        self.password_retry_ids.lock().await.remove(download_id);
        self.ended.lock().await.insert(*download_id);
    }

    pub(super) async fn fail_binding_lookup(&self, locator: ClientJobLocator) {
        self.failing_bindings.lock().await.insert(locator);
    }

    pub(super) async fn set_reconcile_candidates(
        &self,
        candidates: Vec<DownloadClientBindingRecord>,
    ) {
        *self.reconcile_candidates.lock().await = candidates;
    }
}

#[async_trait]
impl DownloadRegistryRepository for RecordingDownloadRegistry {
    async fn resolve_observation(
        &self,
        observation: &ObservedClientJob,
    ) -> AppResult<ObservationResolution> {
        self.resolutions
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(generation) = self
            .concurrent_write_during_next_resolution
            .lock()
            .expect("concurrent write hook lock")
            .take()
        {
            generation.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        }
        let mut rows = self.rows.lock().await;
        let ended = self.ended.lock().await;
        let known = rows
            .get(&observation.locator)
            .copied()
            .filter(|download_id| !ended.contains(download_id));
        let token = observation
            .wire_token
            .as_deref()
            .and_then(scryer_domain::download_identity::DownloadId::from_wire);
        if self.strict_conflicts
            && let (Some(binding_download_id), Some(token_id)) = (known, token)
            && binding_download_id != token_id
        {
            return Ok(ObservationResolution::Conflict {
                token_id,
                binding_download_id,
            });
        }
        let download_id = token
            .or(known)
            .unwrap_or_else(scryer_domain::download_identity::DownloadId::new);
        let newly_foreign = known.is_none() && token.is_none();
        rows.insert(observation.locator.clone(), download_id);
        Ok(ObservationResolution::Resolved {
            download_id,
            newly_foreign,
            attached: false,
        })
    }

    async fn load_download(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<DownloadRecord>> {
        let is_terminal = self.terminal.lock().await.contains(id);
        Ok(self
            .rows
            .lock()
            .await
            .values()
            .any(|existing| existing == id)
            .then(|| DownloadRecord {
                id: *id,
                origin: DownloadOrigin::ForeignObservation,
                created_at: Utc::now(),
                first_observed_at: None,
                last_observed_at: None,
                terminal_at: is_terminal.then(Utc::now),
            }))
    }

    async fn load_binding(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<DownloadClientBindingRecord>> {
        let binding = self
            .rows
            .lock()
            .await
            .iter()
            .find_map(|(locator, existing)| (existing == id).then(|| locator.clone()));
        let Some(locator) = binding else {
            return Ok(None);
        };
        let ended_at = self.ended.lock().await.contains(id).then(Utc::now);
        let (created_at, last_seen_at) = self
            .binding_times
            .lock()
            .await
            .get(id)
            .copied()
            .unwrap_or_else(|| (Utc::now(), None));
        Ok(Some(DownloadClientBindingRecord {
            download_id: *id,
            client_config_id: locator.client_id,
            client_type_snapshot: Some(locator.client_type),
            client_name_snapshot: None,
            native_item_id: Some(locator.item_id),
            created_at,
            last_seen_at,
            ended_at,
        }))
    }

    async fn find_active_binding_by_locator(
        &self,
        locator: &ClientJobLocator,
    ) -> AppResult<Option<DownloadClientBindingRecord>> {
        if self.failing_bindings.lock().await.contains(locator) {
            return Err(AppError::Repository(
                "injected registry binding lookup failure".to_string(),
            ));
        }
        // Mirrors the store: the exact locator and nothing else.
        let Some(download_id) = self.rows.lock().await.get(locator).copied() else {
            return Ok(None);
        };
        let matched_locator = locator.clone();
        if self.ended.lock().await.contains(&download_id) {
            return Ok(None);
        }
        let (created_at, last_seen_at) = self
            .binding_times
            .lock()
            .await
            .get(&download_id)
            .copied()
            .unwrap_or_else(|| (Utc::now(), None));
        Ok(Some(DownloadClientBindingRecord {
            download_id,
            client_config_id: matched_locator.client_id.clone(),
            client_type_snapshot: Some(matched_locator.client_type.clone()),
            client_name_snapshot: None,
            native_item_id: Some(matched_locator.item_id.clone()),
            created_at,
            last_seen_at,
            ended_at: None,
        }))
    }

    async fn ended_bindings(
        &self,
        ids: &[scryer_domain::download_identity::DownloadId],
    ) -> AppResult<Vec<scryer_domain::download_identity::DownloadId>> {
        self.ended_binding_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if self
            .fail_ended_binding_reads
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository(
                "synthetic retirement lookup failure".into(),
            ));
        }
        let ended = self.ended.lock().await;
        Ok(ids
            .iter()
            .filter(|id| ended.contains(id))
            .copied()
            .collect())
    }

    async fn bindings_have_password_retry(
        &self,
        ids: &[scryer_domain::download_identity::DownloadId],
    ) -> AppResult<bool> {
        let retries = self.password_retry_ids.lock().await;
        Ok(ids.iter().any(|id| retries.contains(id)))
    }

    async fn end_binding(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<()> {
        if self.password_retry_ids.lock().await.contains(id) {
            return Err(AppError::Validation(
                "synthetic password retry fence preserves the binding".into(),
            ));
        }
        if self.failing_ends.lock().await.contains(id) {
            return Err(AppError::Repository(
                "injected binding end failure".to_string(),
            ));
        }
        self.ended.lock().await.insert(*id);
        Ok(())
    }

    async fn end_bindings_for_deleted_title(
        &self,
        ids: &[scryer_domain::download_identity::DownloadId],
    ) -> AppResult<()> {
        {
            let failing = self.failing_ends.lock().await;
            if let Some(id) = ids.iter().find(|id| failing.contains(id)) {
                return Err(AppError::Repository(format!(
                    "injected binding end failure for {id}"
                )));
            }
        }
        let mut retries = self.password_retry_ids.lock().await;
        let mut ended = self.ended.lock().await;
        for id in ids {
            retries.remove(id);
            ended.insert(*id);
        }
        Ok(())
    }

    async fn list_never_observed_submission_bindings(
        &self,
        _created_before: chrono::DateTime<Utc>,
    ) -> AppResult<Vec<DownloadClientBindingRecord>> {
        let mut waiting = Vec::new();
        for locator in self.waiting_submissions.lock().await.iter() {
            waiting.extend(self.find_active_binding_by_locator(locator).await?);
        }
        Ok(waiting)
    }

    async fn move_submission_binding(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
        submitted: &ClientJobLocator,
        listed: &ClientJobLocator,
    ) -> AppResult<bool> {
        let mut rows = self.rows.lock().await;
        if rows.contains_key(listed) || rows.get(submitted) != Some(id) {
            return Ok(false);
        }
        rows.remove(submitted);
        rows.insert(listed.clone(), *id);
        Ok(true)
    }

    async fn touch_observations(
        &self,
        touches: &[crate::ports::ObservationTouch],
    ) -> AppResult<()> {
        self.touch_batches.lock().await.push(touches.to_vec());
        Ok(())
    }
}
