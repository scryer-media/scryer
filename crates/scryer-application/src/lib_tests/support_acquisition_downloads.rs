use super::*;

/// The two ends of a one-shot gate a test holds a stub call at.
pub(super) type OneshotGate = (
    tokio::sync::oneshot::Sender<()>,
    tokio::sync::oneshot::Receiver<()>,
);

#[derive(Clone)]
pub(super) struct MockReleaseAttemptRecord {
    pub(super) id: String,
    pub(super) title_id: Option<String>,
    pub(super) source_hint: Option<String>,
    pub(super) source_title: Option<String>,
    pub(super) outcome: ReleaseDownloadAttemptOutcome,
    pub(super) error_message: Option<String>,
    pub(super) source_password: Option<String>,
    pub(super) attempted_at: String,
}

#[derive(Default)]
pub(super) struct MockReleaseAttemptRepo {
    pub(super) attempts: Arc<Mutex<Vec<MockReleaseAttemptRecord>>>,
}

#[derive(Default)]
pub(super) struct MockBlocklistRepo {
    pub(super) entries: Arc<Mutex<Vec<BlocklistEntry>>>,
    pub(super) title_reads: std::sync::atomic::AtomicUsize,
    pub(super) fail_writes: std::sync::atomic::AtomicBool,
    pub(super) fail_reads: std::sync::atomic::AtomicBool,
    pub(super) recycle_receipts: Mutex<std::collections::HashMap<String, String>>,
}

#[async_trait]
impl ReleaseAttemptRepository for MockReleaseAttemptRepo {
    async fn insert_release_attempt(
        &self,
        title_id: Option<String>,
        source_hint: Option<String>,
        source_title: Option<String>,
        outcome: ReleaseDownloadAttemptOutcome,
        error_message: Option<String>,
        source_password: Option<String>,
    ) -> AppResult<()> {
        self.attempts.lock().await.push(MockReleaseAttemptRecord {
            id: scryer_domain::Id::new().0,
            title_id,
            source_hint,
            source_title,
            outcome,
            error_message,
            source_password,
            attempted_at: Utc::now().to_rfc3339(),
        });
        Ok(())
    }

    async fn begin_release_attempt(
        &self,
        title_id: Option<String>,
        source_hint: Option<String>,
        source_title: Option<String>,
        source_password: Option<String>,
    ) -> AppResult<Option<String>> {
        let id = scryer_domain::Id::new().0;
        self.attempts.lock().await.push(MockReleaseAttemptRecord {
            id: id.clone(),
            title_id,
            source_hint: crate::url_redaction::redact_optional_url_credentials(source_hint),
            source_title,
            outcome: ReleaseDownloadAttemptOutcome::Pending,
            error_message: None,
            source_password,
            attempted_at: Utc::now().to_rfc3339(),
        });
        Ok(Some(id))
    }

    async fn settle_release_attempt(
        &self,
        attempt_id: &str,
        outcome: ReleaseDownloadAttemptOutcome,
        error_message: Option<String>,
    ) -> AppResult<()> {
        if let Some(attempt) = self
            .attempts
            .lock()
            .await
            .iter_mut()
            .find(|attempt| attempt.id == attempt_id)
        {
            attempt.outcome = outcome;
            attempt.error_message = error_message;
        }
        Ok(())
    }

    async fn list_failed_release_signatures(
        &self,
        limit: usize,
    ) -> AppResult<Vec<ReleaseDownloadFailureSignature>> {
        let mut attempts: Vec<_> = self
            .attempts
            .lock()
            .await
            .iter()
            .filter(|attempt| attempt.outcome == ReleaseDownloadAttemptOutcome::Failed)
            .cloned()
            .collect();
        attempts.sort_by(|left, right| right.attempted_at.cmp(&left.attempted_at));
        let mut seen = HashSet::new();
        let mut deduped = Vec::new();
        for attempt in attempts {
            let Some(normalized_title) =
                crate::normalize_release_name(attempt.source_title.as_deref())
            else {
                continue;
            };
            if seen.insert(normalized_title) {
                deduped.push(ReleaseDownloadFailureSignature {
                    source_hint: attempt.source_hint,
                    source_title: attempt.source_title,
                });
            }
            if deduped.len() >= limit {
                break;
            }
        }

        Ok(deduped)
    }

    async fn list_failed_release_signatures_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<crate::ReleaseDownloadFailureRecord>> {
        let mut attempts: Vec<_> = self
            .attempts
            .lock()
            .await
            .iter()
            .filter(|attempt| {
                attempt.outcome == ReleaseDownloadAttemptOutcome::Failed
                    && attempt.title_id.as_deref() == Some(title_id)
            })
            .cloned()
            .collect();
        attempts.sort_by(|left, right| right.attempted_at.cmp(&left.attempted_at));
        let mut seen = HashSet::new();
        let mut deduped = Vec::new();
        for attempt in attempts {
            let Some(normalized_title) =
                crate::normalize_release_name(attempt.source_title.as_deref())
            else {
                continue;
            };
            if seen.insert(normalized_title) {
                deduped.push(crate::ReleaseDownloadFailureRecord {
                    id: format!(
                        "failed-attempt:{}:{}:{}",
                        attempt.attempted_at,
                        attempt.source_title.as_deref().unwrap_or_default(),
                        attempt.source_hint.as_deref().unwrap_or_default(),
                    ),
                    source_hint: attempt.source_hint,
                    source_title: attempt.source_title,
                    error_message: attempt.error_message,
                    attempted_at: attempt.attempted_at,
                });
            }
            if deduped.len() >= limit {
                break;
            }
        }

        Ok(deduped)
    }

    async fn get_latest_source_password(
        &self,
        title_id: Option<&str>,
        source_hint: Option<&str>,
        source_title: Option<&str>,
    ) -> AppResult<Option<String>> {
        Ok(self
            .attempts
            .lock()
            .await
            .iter()
            .rev()
            .find(|attempt| {
                title_id.is_none_or(|title_id| attempt.title_id.as_deref() == Some(title_id))
                    && source_hint.is_none_or(|source_hint| {
                        attempt.source_hint.as_deref() == Some(source_hint)
                    })
                    && source_title.is_none_or(|source_title| {
                        attempt.source_title.as_deref() == Some(source_title)
                    })
            })
            .and_then(|attempt| attempt.source_password.clone()))
    }
}

#[async_trait]
impl BlocklistRepository for MockBlocklistRepo {
    async fn block(&self, entry: &NewBlocklistEntry) -> AppResult<bool> {
        if self.fail_writes.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::Repository("blocklist write failed".into()));
        }
        let Some(normalized_release_name) =
            crate::normalize_release_name(Some(&entry.release_name))
        else {
            return Ok(false);
        };
        let indexer_id = entry.indexer_id.trim().to_string();
        let info_hash = entry.info_hash.clone();
        let mut entries = self.entries.lock().await;
        // Mirrors the two unique indexes: infohash keys a torrent block,
        // (indexer, name) keys everything else.
        let already_recorded = entries.iter().any(|existing| {
            existing.title_id == entry.title_id
                && match (&info_hash, &existing.info_hash) {
                    (Some(left), Some(right)) => left == right,
                    _ => {
                        existing.indexer_id == indexer_id
                            && existing.normalized_release_name == normalized_release_name
                    }
                }
        });
        if already_recorded {
            return Ok(false);
        }
        entries.push(BlocklistEntry {
            id: Id::new().0,
            title_id: entry.title_id.clone(),
            release_name: entry.release_name.trim().to_string(),
            normalized_release_name,
            indexer_id,
            info_hash,
            reason: entry.reason.clone(),
            created_at: Utc::now().to_rfc3339(),
            content: None,
        });
        Ok(true)
    }

    async fn list_for_title(&self, title_id: &str, limit: usize) -> AppResult<Vec<BlocklistEntry>> {
        self.title_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut entries: Vec<_> = self
            .entries
            .lock()
            .await
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .cloned()
            .collect();
        entries.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        entries.truncate(limit);
        Ok(entries)
    }

    async fn list_matching_for_title(
        &self,
        title_id: &str,
        normalized_release_names: &[String],
        info_hashes: &[String],
    ) -> AppResult<Vec<crate::BlocklistMatch>> {
        self.title_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .entries
            .lock()
            .await
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .filter(|entry| {
                normalized_release_names.contains(&entry.normalized_release_name)
                    || entry
                        .info_hash
                        .as_ref()
                        .is_some_and(|info_hash| info_hashes.contains(info_hash))
            })
            .map(|entry| crate::BlocklistMatch {
                indexer_id: entry.indexer_id.clone(),
                normalized_release_name: entry.normalized_release_name.clone(),
                info_hash: entry.info_hash.clone(),
            })
            .collect())
    }

    async fn list_all(&self, limit: usize, offset: usize) -> AppResult<(Vec<BlocklistEntry>, i64)> {
        let mut entries = self.entries.lock().await.clone();
        entries.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        let total = entries.len() as i64;
        let page = entries.into_iter().skip(offset).take(limit).collect();
        Ok((page, total))
    }

    async fn get(&self, id: &str) -> AppResult<Option<BlocklistEntry>> {
        Ok(self
            .entries
            .lock()
            .await
            .iter()
            .find(|entry| entry.id == id)
            .cloned())
    }

    async fn is_blocked(
        &self,
        title_id: &str,
        indexer_id: &str,
        release_name: &str,
        info_hash: Option<&str>,
    ) -> AppResult<bool> {
        if self.fail_reads.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic blocklist read failure".into(),
            ));
        }
        let entries = self.entries.lock().await;
        if let Some(info_hash) = info_hash
            && entries.iter().any(|entry| {
                entry.title_id == title_id && entry.info_hash.as_deref() == Some(info_hash)
            })
        {
            return Ok(true);
        }
        let Some(normalized_release_name) = crate::normalize_release_name(Some(release_name))
        else {
            return Ok(false);
        };
        Ok(entries.iter().any(|entry| {
            entry.title_id == title_id
                && entry.normalized_release_name == normalized_release_name
                && (entry.indexer_id.is_empty() || entry.indexer_id == indexer_id.trim())
        }))
    }

    async fn remove(&self, id: &str) -> AppResult<()> {
        self.entries.lock().await.retain(|entry| entry.id != id);
        Ok(())
    }

    async fn delete_for_title(&self, title_id: &str) -> AppResult<()> {
        self.entries
            .lock()
            .await
            .retain(|entry| entry.title_id != title_id);
        Ok(())
    }

    async fn delete_for_indexer(&self, indexer_id: &str) -> AppResult<()> {
        let indexer_id = indexer_id.trim();
        if indexer_id.is_empty() {
            return Ok(());
        }
        self.entries
            .lock()
            .await
            .retain(|entry| entry.indexer_id != indexer_id);
        Ok(())
    }

    async fn list_content_identities_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<(String, scryer_domain::BlocklistContentIdentity)>> {
        if self.fail_reads.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic blocklist read failure".into(),
            ));
        }
        self.title_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .entries
            .lock()
            .await
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .filter_map(|entry| {
                entry
                    .content
                    .clone()
                    .map(|content| (entry.id.clone(), content))
            })
            .collect())
    }

    async fn remove_and_unmark(&self, id: &str) -> AppResult<Vec<crate::UnmarkedMediaIssue>> {
        self.entries.lock().await.retain(|entry| entry.id != id);
        Ok(Vec::new())
    }

    async fn save_media_issue_recycle_receipt(
        &self,
        id: &str,
        receipt_json: &str,
    ) -> AppResult<()> {
        if self.fail_writes.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::Repository("receipt write failed".into()));
        }
        self.recycle_receipts
            .lock()
            .await
            .insert(id.to_string(), receipt_json.to_string());
        Ok(())
    }

    async fn get_media_issue_recycle_receipt(&self, id: &str) -> AppResult<Option<String>> {
        Ok(self.recycle_receipts.lock().await.get(id).cloned())
    }
}

/// The title's per-title release blocklist entries as the app sees them.
pub(super) async fn title_blocklist_entries(
    app: &AppUseCase,
    title_id: &str,
) -> Vec<BlocklistEntry> {
    app.services
        .workflow
        .blocklist_repo
        .list_for_title(title_id, 50)
        .await
        .expect("list title blocklist entries")
}

pub(super) type NotifyHandshake = (Arc<Notify>, Arc<Notify>);
/// One download's stall record as written; `None` clears it.
pub(super) type StallWrite = (
    scryer_domain::download_identity::DownloadId,
    Option<crate::DownloadStallRecord>,
);
pub(super) type EnrichmentCall = (&'static str, Vec<ClientJobLocator>);

#[derive(Default, Clone)]
pub(super) struct TrackingDownloadSubmissionRepo {
    pub(super) stall_records: Arc<
        Mutex<HashMap<scryer_domain::download_identity::DownloadId, crate::DownloadStallRecord>>,
    >,
    /// Every write of stall records, in order.
    pub(super) stall_writes: Arc<Mutex<Vec<StallWrite>>>,
    /// The title and facet each download's cleanup was given, in order.
    pub(super) cleanup_attributions: Arc<Mutex<Vec<(String, String, String)>>>,
    /// Refuse to give a download's cleanup its title.
    pub(super) cleanup_attribution_fails: Arc<std::sync::atomic::AtomicBool>,
    pub(super) grabbed_names_gate: Arc<Mutex<Option<NotifyHandshake>>>,
    pub(super) enrichment_canonical_reads: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) enrichment_calls: Arc<Mutex<Vec<EnrichmentCall>>>,
    pub(super) enrichment_goals: Arc<Mutex<HashMap<ClientJobLocator, crate::PersistedSeedGoals>>>,
    pub(super) enrichment_failures: Arc<Mutex<HashSet<&'static str>>>,
    pub(super) enrichment_generation_on_read: Arc<Mutex<Option<Arc<std::sync::atomic::AtomicU64>>>>,
    pub(super) enrichment_gate: Arc<Mutex<Option<NotifyHandshake>>>,
    pub(super) presence_scopes: Arc<Mutex<Option<Arc<TrackingAcquisitionScopeStateRepo>>>>,
    pub(super) password_retry_recovery: Arc<Mutex<Vec<DownloadSubmission>>>,
    /// Calls to `list_password_retry_recovery_submissions`.
    pub(super) password_retry_recovery_reads: Arc<std::sync::atomic::AtomicUsize>,
    /// Registry that `delete_by_download_id` ends the binding in, the way the
    /// real store ends it in the same transaction regardless of retry fences.
    pub(super) linked_registry: Arc<Mutex<Option<Arc<super::RecordingDownloadRegistry>>>>,
    pub(super) simulate_password_retry: Arc<std::sync::atomic::AtomicBool>,
    pub(super) password_claim_gate: Arc<Mutex<Option<OneshotGate>>>,
    pub(super) store: Arc<Mutex<Vec<DownloadSubmission>>>,
    pub(super) record_submission_error: Arc<Mutex<Option<String>>>,
    /// Simulate canonical identity adoption after the corresponding row has
    /// disappeared from the submission store.
    pub(super) adopted_existing_download_id:
        Arc<Mutex<Option<scryer_domain::download_identity::DownloadId>>>,
    pub(super) identities: DownloadSubmissionIdentities,
    pub(super) identity_states: DownloadIdentityStates,
    pub(super) identity_state_reasons: Arc<Mutex<HashMap<String, String>>>,
    pub(super) identity_state_details: Arc<Mutex<HashMap<String, String>>>,
    pub(super) tracked_states: TrackedDownloadStates,
    /// Every `record_identity_tracked_state_for_download` call as
    /// (canonical download, source, state, reason), in order.
    #[allow(clippy::type_complexity)]
    pub(super) download_tracked_states: Arc<
        Mutex<
            Vec<(
                Option<scryer_domain::download_identity::DownloadId>,
                Option<ClientJobLocator>,
                String,
                Option<String>,
            )>,
        >,
    >,
    /// Stored import-blocked submissions with their recorded folders;
    /// `list_import_blocked_submissions` returns those still import-blocked.
    pub(super) import_blocked_submissions: Arc<Mutex<Vec<crate::ImportBlockedSubmission>>>,
    /// Calls to `list_import_blocked_submissions`.
    pub(super) import_blocked_reads: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) pending_cleanup: Arc<Mutex<HashSet<scryer_domain::download_identity::DownloadId>>>,
    pub(super) settled_cleanup:
        Arc<Mutex<HashMap<scryer_domain::download_identity::DownloadId, String>>>,
    pub(super) cleanup_checkpoints:
        Arc<Mutex<HashMap<scryer_domain::download_identity::DownloadId, String>>>,
    /// Every `finish_download_cleanup` call as (download, outcome, complete),
    /// in order; a record only, it never feeds `claim_download_cleanup`.
    pub(super) finished_cleanup:
        Arc<Mutex<Vec<(scryer_domain::download_identity::DownloadId, String, bool)>>>,
    /// The retry delay of every `finish_download_cleanup` call, in order.
    pub(super) finished_cleanup_retry_seconds: Arc<Mutex<Vec<i64>>>,
    /// Durable cleanup rows that are due: `list_due_download_cleanup` returns
    /// them in order and `claim_download_cleanup` hands each one out as a claim.
    pub(super) claimable_cleanup: Arc<Mutex<Vec<crate::DownloadCleanupRecord>>>,
    /// Stands in for the sqlite writer gate, as on
    /// `TrackingAcquisitionScopeStateRepo`: when set, the cleanup claim and the
    /// writes the cleanup tick reaches take this one mutex for the whole call
    /// and yield while holding it, the way a real transaction awaits sqlite.
    pub(super) writer_gate: Option<Arc<Mutex<()>>>,
    pub(super) deleted_title_ids: Arc<Mutex<Vec<String>>>,
    /// Every download id passed to `delete_identity_tracked_states_for_downloads`,
    /// in call order.
    pub(super) deleted_identity_state_download_ids:
        Arc<Mutex<Vec<scryer_domain::download_identity::DownloadId>>>,
    pub(super) list_for_client_item_ids_calls: Arc<Mutex<Vec<Vec<String>>>>,
    pub(super) list_for_title_calls: Arc<Mutex<Vec<String>>>,
    pub(super) active_unbound_title_calls: Arc<Mutex<Vec<String>>>,
    /// Make `list_for_title` skip submissions with no client item id, as the
    /// real store does.
    pub(super) list_for_title_requires_item_id: Arc<std::sync::atomic::AtomicBool>,
    /// Answer `supports_durable_download_cleanup` with `true`, so a caller
    /// that branches on durable support takes the binding-backed path.
    pub(super) durable_cleanup: Arc<std::sync::atomic::AtomicBool>,
    /// Every `reassign_download_to_title` call that moved a submission, in
    /// order.
    pub(super) reassigned: Arc<Mutex<Vec<crate::DownloadTitleReassignment>>>,
    /// Downloads whose `reassign_download_to_title` fails with an error.
    pub(super) failing_reassignments:
        Arc<Mutex<HashSet<scryer_domain::download_identity::DownloadId>>>,
    /// When each unbound intent was submitted, as the real store's
    /// `submitted_at`. An unbound row with no entry reads as submitted just
    /// now, so it is never old enough to release.
    pub(super) unbound_submitted_at:
        Arc<Mutex<HashMap<scryer_domain::download_identity::DownloadId, chrono::DateTime<Utc>>>>,
    /// Every unconfirmed intent `release_unconfirmed_submission` released, in
    /// order.
    pub(super) released_unconfirmed: Arc<Mutex<Vec<scryer_domain::download_identity::DownloadId>>>,
    /// Release password candidates persisted per download, as the real store
    /// keeps them for archive extraction and password retry.
    pub(super) password_candidates: Arc<
        Mutex<
            HashMap<
                scryer_domain::download_identity::DownloadId,
                crate::DownloadPasswordCandidates,
            >,
        >,
    >,
    /// Client items whose binding has ended, as the real store ends it once a
    /// download settles: the binding-backed lookup no longer finds their
    /// submission, while the by-client-item reads still do.
    pub(super) closed_bindings: Arc<Mutex<HashSet<ClientJobLocator>>>,
}

#[derive(Default, Clone)]
pub(super) struct TrackingAcquisitionScopeStateRepo {
    pub(super) store: Arc<Mutex<Vec<AcquisitionScopeState>>>,
    pub(super) release_decisions: Arc<Mutex<Vec<ReleaseDecision>>>,
    pub(super) title_facets: Arc<Mutex<HashMap<String, MediaFacet>>>,
    pub(super) status_update_calls: Arc<Mutex<Vec<String>>>,
    /// Stands in for the sqlite writer gate. On sqlite every write takes one
    /// process-wide mutex and holds it for the whole transaction, awaits
    /// included, so a caller that yields mid-transaction owns the gate while it
    /// is not running. Set this and each of this repository's writes behaves the
    /// same way.
    pub(super) writer_gate: Option<Arc<Mutex<()>>>,
    /// Stands in for another writer between reads: after each list read, the
    /// next id here is updated, which moves it to the front of the list's
    /// `updated_at` order.
    pub(super) update_after_each_list: Arc<Mutex<std::collections::VecDeque<String>>>,
    /// The title ids of every `list_grabbed_acquisition_scopes_for_titles`
    /// call, in call order.
    pub(super) grabbed_scopes_for_titles_calls: Arc<Mutex<Vec<Vec<String>>>>,
}

impl TrackingAcquisitionScopeStateRepo {
    /// A repository whose writes take the given modeled writer gate.
    pub(super) fn gated_on(writer_gate: Arc<Mutex<()>>) -> Self {
        Self {
            writer_gate: Some(writer_gate),
            ..Self::default()
        }
    }

    /// Enter a modeled write transaction: take the gate and yield while holding
    /// it, the way a real transaction awaits sqlite with the gate in hand.
    async fn writer_transaction(&self) -> Option<tokio::sync::MutexGuard<'_, ()>> {
        let gate = self.writer_gate.as_ref()?;
        let guard = gate.lock().await;
        tokio::task::yield_now().await;
        Some(guard)
    }

    pub(super) async fn remember_title_facet(&self, title_id: &str, facet: MediaFacet) {
        self.title_facets
            .lock()
            .await
            .insert(title_id.to_string(), facet);
    }

    /// Like the SQL store's keyed completion: every row of `profile_slot`
    /// that `matches` is completed in one write, with the in-flight grab
    /// cleared only when `landed_import`. Returns how many rows it completed.
    async fn complete_rows_in_slot(
        &self,
        title_id: &str,
        profile_slot: &scryer_domain::ProfileSlot,
        last_search_at: Option<&str>,
        landed_import: bool,
        matches: impl Fn(&AcquisitionScopeState) -> bool,
    ) -> usize {
        let _writer = self.writer_transaction().await;
        let mut store = self.store.lock().await;
        let now = Utc::now().to_rfc3339();
        let mut completed = Vec::new();
        for item in store.iter_mut().filter(|item| {
            item.title_id == title_id && item.profile_slot == *profile_slot && matches(item)
        }) {
            item.status = AcquisitionScopeStatus::Completed;
            item.last_search_at = last_search_at.map(str::to_string);
            if landed_import {
                item.grabbed_release = None;
            }
            item.updated_at = now.clone();
            completed.push(item.id.clone());
        }
        drop(store);
        let count = completed.len();
        self.status_update_calls.lock().await.extend(completed);
        count
    }

    pub(super) async fn status_update_call_count_for(&self, id: &str) -> usize {
        self.status_update_calls
            .lock()
            .await
            .iter()
            .filter(|existing| existing.as_str() == id)
            .count()
    }
}

/// The SQL store's mismatch-recovery rule: a wanted scope with at least one
/// release decision, every one of them a title mismatch.
fn mismatch_recovery_eligible(item: &AcquisitionScopeState, decisions: &[ReleaseDecision]) -> bool {
    let mut decisions = decisions
        .iter()
        .filter(|decision| decision.wanted_item_id == item.id)
        .peekable();
    item.status == AcquisitionScopeStatus::Wanted
        && decisions.peek().is_some()
        && decisions.all(|decision| decision.decision_code == "title_mismatch")
}

#[derive(Clone)]
pub(super) struct TrackingAcquisitionStateRepo {
    pub(super) pending_releases: Arc<TrackingPendingReleaseRepo>,
    pub(super) acquisition_scope_states: Arc<TrackingAcquisitionScopeStateRepo>,
}

#[async_trait]
impl AcquisitionScopeStateRepository for TrackingAcquisitionScopeStateRepo {
    async fn upsert_acquisition_scope_state(
        &self,
        item: &AcquisitionScopeState,
    ) -> AppResult<String> {
        let _writer = self.writer_transaction().await;
        let mut store = self.store.lock().await;
        if let Some(existing) = store.iter_mut().find(|existing| existing.id == item.id) {
            *existing = item.clone();
        } else {
            store.push(item.clone());
        }
        Ok(item.id.clone())
    }

    async fn update_acquisition_scope_status(
        &self,
        id: &str,
        status: &str,
        last_search_at: Option<&str>,
        grabbed_release: Option<&str>,
    ) -> AppResult<()> {
        let _writer = self.writer_transaction().await;
        let mut store = self.store.lock().await;
        let item = store
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or_else(|| AppError::NotFound(format!("wanted item {id}")))?;
        item.status = AcquisitionScopeStatus::parse(status)
            .ok_or_else(|| AppError::Repository(format!("invalid wanted status {status}")))?;
        item.last_search_at = last_search_at.map(str::to_string);
        item.grabbed_release = grabbed_release.map(str::to_string);
        item.updated_at = Utc::now().to_rfc3339();
        drop(store);
        self.status_update_calls.lock().await.push(id.to_string());
        Ok(())
    }

    async fn record_acquisition_scope_search_attempt(
        &self,
        id: &str,
        last_search_at: &str,
    ) -> AppResult<()> {
        let _writer = self.writer_transaction().await;
        let mut store = self.store.lock().await;
        let item = store
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or_else(|| AppError::NotFound(format!("wanted item {id}")))?;
        item.last_search_at = Some(last_search_at.to_string());
        item.updated_at = Utc::now().to_rfc3339();
        Ok(())
    }

    async fn get_acquisition_scope_state_for_title(
        &self,
        title_id: &str,
        episode_id: Option<&str>,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        // The same arms as the SQL: an episode's row, or the title's own row
        // with no episode, collection or series-movie link.
        let scope = episode_id.map_or(AcquisitionScopeKey::Title, AcquisitionScopeKey::Episode);
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|item| {
                item.title_id == title_id && item.profile_slot.is_main() && scope.matches(item)
            })
            .cloned())
    }

    async fn get_acquisition_scope_state_for_scope(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        self.get_acquisition_scope_state_for_scope_in_slot(
            title_id,
            scope,
            &scryer_domain::ProfileSlot::main(),
        )
        .await
    }

    async fn get_acquisition_scope_state_for_scope_in_slot(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        // Like the SQL: one row per scope and quality profile key.
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|item| {
                item.title_id == title_id
                    && item.profile_slot == *profile_slot
                    && scope.matches(item)
            })
            .cloned())
    }

    async fn complete_acquisition_scope_for_key_in_slot(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
        profile_slot: &scryer_domain::ProfileSlot,
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<bool> {
        if profile_slot.is_main() {
            return self
                .complete_acquisition_scope_for_key(title_id, scope, last_search_at, landed_import)
                .await;
        }
        let completed = self
            .complete_rows_in_slot(
                title_id,
                profile_slot,
                last_search_at,
                landed_import,
                |item| scope.matches(item),
            )
            .await;
        Ok(completed > 0)
    }

    async fn complete_acquisition_scopes_for_episodes_in_slot(
        &self,
        title_id: &str,
        episode_ids: &[String],
        profile_slot: &scryer_domain::ProfileSlot,
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<()> {
        if profile_slot.is_main() {
            return self
                .complete_acquisition_scopes_for_episodes(
                    title_id,
                    episode_ids,
                    last_search_at,
                    landed_import,
                )
                .await;
        }
        let episode_ids = episode_ids
            .iter()
            .map(String::as_str)
            .collect::<std::collections::HashSet<_>>();
        self.complete_rows_in_slot(
            title_id,
            profile_slot,
            last_search_at,
            landed_import,
            |item| {
                item.episode_id
                    .as_deref()
                    .is_some_and(|episode_id| episode_ids.contains(episode_id))
            },
        )
        .await;
        Ok(())
    }

    async fn delete_acquisition_scope_states_for_title(&self, title_id: &str) -> AppResult<()> {
        self.store
            .lock()
            .await
            .retain(|item| item.title_id != title_id);
        Ok(())
    }

    async fn delete_acquisition_scope_states_for_collection(
        &self,
        collection_id: &str,
    ) -> AppResult<()> {
        self.store
            .lock()
            .await
            .retain(|item| item.collection_id.as_deref() != Some(collection_id));
        Ok(())
    }

    async fn delete_acquisition_scope_states_for_series_movie_link(
        &self,
        series_movie_link_id: &str,
    ) -> AppResult<()> {
        self.store
            .lock()
            .await
            .retain(|item| item.series_movie_link_id.as_deref() != Some(series_movie_link_id));
        Ok(())
    }

    async fn delete_acquisition_scope_states_for_episode(&self, episode_id: &str) -> AppResult<()> {
        self.store
            .lock()
            .await
            .retain(|item| item.episode_id.as_deref() != Some(episode_id));
        Ok(())
    }

    /// Mirrors the SQL store's upsert (5dcc7b375): a decision whose identity —
    /// scope, verdict, and the release it is about — is already on file ages
    /// that row forward and returns *its* id, rather than appending a second
    /// row that says the same thing. Callers read the returned id to tell a
    /// first sighting from a repeat, so an append-only fake here would hide
    /// the behaviour under test.
    async fn insert_release_decision(&self, decision: &ReleaseDecision) -> AppResult<String> {
        let _writer = self.writer_transaction().await;
        let mut decisions = self.release_decisions.lock().await;
        let identity = |candidate: &ReleaseDecision| {
            (
                candidate.wanted_item_id.clone(),
                candidate.decision_code.clone(),
                candidate.release_url.clone().unwrap_or_default(),
                candidate.release_title.clone(),
                candidate.release_size_bytes.unwrap_or(-1),
            )
        };
        let wanted_identity = identity(decision);
        if let Some(existing) = decisions
            .iter_mut()
            .rev()
            .find(|candidate| identity(candidate) == wanted_identity)
        {
            let existing_id = existing.id.clone();
            existing.title_id = decision.title_id.clone();
            existing.candidate_score = decision.candidate_score;
            existing.current_score = decision.current_score;
            existing.score_delta = decision.score_delta;
            existing.explanation_json = decision.explanation_json.clone();
            existing.created_at = decision.created_at.clone();
            return Ok(existing_id);
        }
        decisions.push(decision.clone());
        Ok(decision.id.clone())
    }

    async fn get_acquisition_scope_state_by_id(
        &self,
        id: &str,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|item| item.id == id)
            .cloned())
    }

    async fn list_grabbed_acquisition_scopes_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        self.grabbed_scopes_for_titles_calls
            .lock()
            .await
            .push(title_ids.to_vec());
        let mut states = self
            .store
            .lock()
            .await
            .iter()
            .filter(|state| {
                state.status == AcquisitionScopeStatus::Grabbed
                    && title_ids.contains(&state.title_id)
            })
            .cloned()
            .collect::<Vec<_>>();
        // The SQL store's order: newest update first, then by id.
        states.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        for state in &mut states {
            state.latest_release_decision = None;
        }
        Ok(states)
    }

    async fn list_acquisition_scope_states(
        &self,
        query: AcquisitionScopeStatesQuery,
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let AcquisitionScopeStatesQuery {
            statuses,
            media_types,
            title_id,
            title_search,
            latest_decision_codes,
            mismatch_recovery_eligible_only,
            limit,
            offset,
            library_ids: _,
            skip_total: _,
            explanation,
        } = query;
        let latest_decisions = self.release_decisions.lock().await.clone();
        let normalized_title_search = title_search.as_deref().map(str::to_lowercase);
        let mut store = self.store.lock().await;
        // The SQL store's order: newest update first.
        let mut ordered = store.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
        let items: Vec<AcquisitionScopeState> = ordered
            .into_iter()
            .filter(|item| {
                let latest_decision = latest_decisions
                    .iter()
                    .filter(|decision| decision.wanted_item_id == item.id)
                    .max_by(|left, right| left.created_at.cmp(&right.created_at));
                (statuses.is_empty()
                    || statuses.iter().any(|status| item.status.as_str() == status))
                    && (media_types.is_empty() || media_types.contains(&item.media_type))
                    && title_id
                        .as_deref()
                        .is_none_or(|title_id| item.title_id == title_id)
                    && normalized_title_search.as_ref().is_none_or(|title_search| {
                        item.title_name.as_deref().is_some_and(|title_name| {
                            title_name.to_lowercase().contains(title_search)
                        })
                    })
                    && (latest_decision_codes.is_empty()
                        || latest_decision_codes.iter().any(|code| {
                            latest_decision
                                .as_ref()
                                .is_some_and(|decision| decision.decision_code == *code)
                        }))
                    && (!mismatch_recovery_eligible_only
                        || mismatch_recovery_eligible(item, &latest_decisions))
            })
            .skip(offset.max(0) as usize)
            .take(limit.max(0) as usize)
            .cloned()
            .map(|mut item| {
                if explanation == crate::ExplanationRead::Skip
                    && let Some(decision) = item.latest_release_decision.as_mut()
                {
                    decision.explanation_json = None;
                }
                item
            })
            .collect();
        if let Some(id) = self.update_after_each_list.lock().await.pop_front()
            && let Some(item) = store.iter_mut().find(|item| item.id == id)
        {
            item.updated_at = Utc::now().to_rfc3339();
        }
        drop(store);
        Ok(items)
    }

    async fn count_acquisition_scope_states(
        &self,
        query: AcquisitionScopeStatesQuery,
    ) -> AppResult<i64> {
        let AcquisitionScopeStatesQuery {
            statuses,
            media_types,
            title_id,
            title_search,
            latest_decision_codes,
            mismatch_recovery_eligible_only,
            ..
        } = query;
        let latest_decisions = self.release_decisions.lock().await.clone();
        let normalized_title_search = title_search.as_deref().map(str::to_lowercase);
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|item| {
                let latest_decision = latest_decisions
                    .iter()
                    .filter(|decision| decision.wanted_item_id == item.id)
                    .max_by(|left, right| left.created_at.cmp(&right.created_at));
                (statuses.is_empty()
                    || statuses.iter().any(|status| item.status.as_str() == status))
                    && (media_types.is_empty() || media_types.contains(&item.media_type))
                    && title_id
                        .as_deref()
                        .is_none_or(|title_id| item.title_id == title_id)
                    && normalized_title_search.as_ref().is_none_or(|title_search| {
                        item.title_name.as_deref().is_some_and(|title_name| {
                            title_name.to_lowercase().contains(title_search)
                        })
                    })
                    && (latest_decision_codes.is_empty()
                        || latest_decision_codes.iter().any(|code| {
                            latest_decision
                                .as_ref()
                                .is_some_and(|decision| decision.decision_code == *code)
                        }))
                    && (!mismatch_recovery_eligible_only
                        || mismatch_recovery_eligible(item, &latest_decisions))
            })
            .count() as i64)
    }

    async fn list_release_decisions_for_title(
        &self,
        title_id: &str,
        limit: i64,
        offset: i64,
        explanation: crate::ExplanationRead,
    ) -> AppResult<Vec<ReleaseDecision>> {
        Ok(self
            .release_decisions
            .lock()
            .await
            .iter()
            .filter(|decision| decision.title_id == title_id)
            .skip(offset.max(0) as usize)
            .take(limit.max(0) as usize)
            .cloned()
            .map(|mut decision| {
                if explanation == crate::ExplanationRead::Skip {
                    decision.explanation_json = None;
                }
                decision
            })
            .collect())
    }

    async fn list_release_decisions_for_acquisition_scope_state(
        &self,
        wanted_item_id: &str,
        limit: i64,
        offset: i64,
        explanation: crate::ExplanationRead,
    ) -> AppResult<Vec<ReleaseDecision>> {
        Ok(self
            .release_decisions
            .lock()
            .await
            .iter()
            .filter(|decision| decision.wanted_item_id == wanted_item_id)
            .skip(offset.max(0) as usize)
            .take(limit.max(0) as usize)
            .cloned()
            .map(|mut decision| {
                if explanation == crate::ExplanationRead::Skip {
                    decision.explanation_json = None;
                }
                decision
            })
            .collect())
    }
    async fn count_release_decisions_for_title(&self, title_id: &str) -> AppResult<i64> {
        Ok(self
            .release_decisions
            .lock()
            .await
            .iter()
            .filter(|decision| decision.title_id == title_id)
            .count() as i64)
    }

    async fn count_release_decisions_for_acquisition_scope_state(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<i64> {
        Ok(self
            .release_decisions
            .lock()
            .await
            .iter()
            .filter(|decision| decision.wanted_item_id == wanted_item_id)
            .count() as i64)
    }

    async fn tally_recent_release_decision_codes(
        &self,
        sample: i64,
    ) -> AppResult<crate::ReleaseDecisionCodeTally> {
        let decisions = self.release_decisions.lock().await;
        let mut newest = decisions.iter().collect::<Vec<_>>();
        newest.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        let mut by_code = std::collections::BTreeMap::<String, i64>::new();
        for decision in newest.iter().take(sample.max(0) as usize) {
            *by_code.entry(decision.decision_code.clone()).or_default() += 1;
        }
        Ok(crate::ReleaseDecisionCodeTally {
            total_rows: decisions.len() as i64,
            sampled: by_code.values().sum(),
            by_code: by_code.into_iter().collect(),
        })
    }
}

#[async_trait]
impl AcquisitionStateRepository for TrackingAcquisitionStateRepo {
    async fn commit_successful_grab(&self, commit: &SuccessfulGrabCommit) -> AppResult<()> {
        let mut covered_wanted_item_ids = commit.covered_wanted_item_ids.clone();
        if !covered_wanted_item_ids
            .iter()
            .any(|id| id == &commit.wanted_item_id)
        {
            covered_wanted_item_ids.push(commit.wanted_item_id.clone());
        }
        covered_wanted_item_ids.sort();
        covered_wanted_item_ids.dedup();
        for wanted_item_id in &covered_wanted_item_ids {
            self.acquisition_scope_states
                .update_acquisition_scope_status(
                    wanted_item_id,
                    AcquisitionScopeStatus::Grabbed.as_str(),
                    commit.last_search_at.as_deref(),
                    Some(&commit.grabbed_release),
                )
                .await?;
        }

        if let Some(pending_release_id) = commit.grabbed_pending_release_id.as_deref() {
            self.pending_releases
                .update_pending_release_status(
                    pending_release_id,
                    PendingReleaseStatus::Grabbed,
                    commit.grabbed_at.as_deref(),
                )
                .await?;
        }

        let mut store = self.pending_releases.store.lock().await;
        for release in store.iter_mut() {
            let is_sibling = covered_wanted_item_ids
                .iter()
                .any(|wanted_item_id| wanted_item_id == &release.wanted_item_id)
                && commit
                    .grabbed_pending_release_id
                    .as_deref()
                    .is_none_or(|pending_release_id| release.id != pending_release_id);
            // Mirrors `commit_successful_grab_tx`: only delay-waiting siblings
            // are superseded; saved search results stay for the failure walk.
            let should_supersede = matches!(release.status, PendingReleaseStatus::Waiting);
            if is_sibling && should_supersede {
                release.status = PendingReleaseStatus::Superseded;
            }
        }

        Ok(())
    }
}

pub(super) fn download_submission_key(submission: &DownloadSubmission) -> TrackedDownloadStateKey {
    (
        submission
            .download_client_id
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_string(),
        submission.download_client_type.clone(),
        submission.download_client_item_id.clone(),
    )
}

pub(super) fn download_source_identity_key(identity: &ClientJobLocator) -> TrackedDownloadStateKey {
    (
        identity
            .client_id
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_string(),
        identity.client_type.clone(),
        identity.item_id.clone(),
    )
}

pub(super) fn test_tracked_state_key(
    identity: &DownloadSubmissionIdentity,
    source_identity: Option<&ClientJobLocator>,
) -> Option<String> {
    let download_id = identity
        .download_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)?;

    if download_id.starts_with("scryer-download:")
        || (matches!(download_id.len(), 40 | 64)
            && download_id.chars().all(|ch| ch.is_ascii_hexdigit()))
    {
        return Some(format!("download:{download_id}"));
    }

    let source_identity = source_identity?;
    let client_type = source_identity.client_type.trim();
    if client_type.is_empty() {
        return None;
    }

    Some(format!(
        "client:{}:{}:download:{}",
        source_identity
            .client_id
            .as_deref()
            .map(str::trim)
            .unwrap_or_default(),
        client_type.to_ascii_lowercase(),
        download_id
    ))
}

impl TrackingDownloadSubmissionRepo {
    /// Enter a modeled write transaction: take the gate and yield while holding
    /// it, the way a real transaction awaits sqlite with the gate in hand.
    async fn writer_transaction(&self) -> Option<tokio::sync::MutexGuard<'_, ()>> {
        let gate = self.writer_gate.as_ref()?;
        let guard = gate.lock().await;
        tokio::task::yield_now().await;
        Some(guard)
    }
}

#[async_trait]
impl DownloadSubmissionRepository for TrackingDownloadSubmissionRepo {
    async fn list_download_stall_records(
        &self,
        download_ids: &[scryer_domain::download_identity::DownloadId],
    ) -> AppResult<HashMap<scryer_domain::download_identity::DownloadId, crate::DownloadStallRecord>>
    {
        let records = self.stall_records.lock().await;
        Ok(download_ids
            .iter()
            .filter_map(|id| records.get(id).map(|record| (*id, *record)))
            .collect())
    }

    async fn save_download_stall_records(
        &self,
        changes: &[(
            scryer_domain::download_identity::DownloadId,
            Option<crate::DownloadStallRecord>,
        )],
    ) -> AppResult<()> {
        let mut records = self.stall_records.lock().await;
        for (id, record) in changes {
            match record {
                Some(record) => records.insert(*id, *record),
                None => records.remove(id),
            };
        }
        self.stall_writes.lock().await.extend_from_slice(changes);
        Ok(())
    }

    async fn list_import_blocked_submissions(
        &self,
        after: Option<&scryer_domain::download_identity::DownloadId>,
        limit: usize,
    ) -> AppResult<Vec<crate::ImportBlockedSubmission>> {
        self.import_blocked_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut rows = self.import_blocked_submissions.lock().await.clone();
        rows.sort_by_key(|row| row.download_id.to_string());
        let after = after.map(ToString::to_string).unwrap_or_default();
        let mut listed = Vec::new();
        for row in rows {
            if row.download_id.to_string() <= after || listed.len() >= limit {
                continue;
            }
            if self.get_tracked_state(&row.source).await?.as_deref() == Some("import_blocked") {
                listed.push(row);
            }
        }
        Ok(listed)
    }

    async fn set_download_cleanup_attribution(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
        title_id: &str,
        facet: &str,
    ) -> AppResult<()> {
        if self
            .cleanup_attribution_fails
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            return Err(AppError::Repository("the store is unavailable".into()));
        }
        self.cleanup_attributions.lock().await.push((
            id.to_string(),
            title_id.to_string(),
            facet.to_string(),
        ));
        Ok(())
    }

    async fn record_grabbed_file_names(
        &self,
        _download_id: &scryer_domain::download_identity::DownloadId,
        _names: &[crate::GrabbedFileName],
    ) -> AppResult<()> {
        let gate = self.grabbed_names_gate.lock().await.take();
        if let Some((entered, release)) = gate {
            entered.notify_one();
            tokio::time::timeout(std::time::Duration::from_secs(30), release.notified())
                .await
                .expect("release filename persistence gate");
        }
        Ok(())
    }

    async fn transition_client_presence(
        &self,
        change: &crate::ClientPresenceTransition,
    ) -> AppResult<bool> {
        let previous = self
            .get_identity_tracked_state_for_download(
                Some(&change.download_id),
                &change.identity,
                Some(&change.source),
            )
            .await?;
        let submission_state = self.get_tracked_state(&change.source).await?;
        // Mirrors the store: a row that only counts stalled passes may go
        // missing.
        let counts_stalled_passes = change.state == scryer_domain::TrackedDownloadState::Missing
            && previous.as_deref() == Some("import_pending")
            && self
                .get_identity_tracked_state_reason_for_download(
                    Some(&change.download_id),
                    &change.identity,
                    Some(&change.source),
                )
                .await?
                .as_deref()
                == Some(crate::STALLED_IMPORT_PASSES_TRACKED_STATE_REASON);
        // Mirrors the store: an import-blocked job may go missing when asked.
        let present_state = |state: &str| {
            matches!(state, "missing" | "downloading")
                || (change.release_import_blocked
                    && change.state == scryer_domain::TrackedDownloadState::Missing
                    && state == "import_blocked")
        };
        if previous != change.expected_state
            || (previous
                .as_deref()
                .is_some_and(|state| !present_state(state))
                && !counts_stalled_passes)
            || submission_state
                .as_deref()
                .is_some_and(|state| !present_state(state))
        {
            return Ok(false);
        }
        let scopes = self.presence_scopes.lock().await.clone();
        if !change.scopes.is_empty() && scopes.is_none() {
            return Err(AppError::Repository(
                "test presence scopes not linked".into(),
            ));
        }
        self.upsert_identity_tracked_state_for_download_returning_previous(
            crate::IdentityTrackedStateTarget {
                canonical_download_id: Some(&change.download_id),
                identity: &change.identity,
                source_identity: Some(&change.source),
            },
            change.state.as_str(),
            &[],
            change.reason.as_deref(),
            change.detail.as_deref(),
        )
        .await?;
        self.update_tracked_state(&change.source, change.state.as_str())
            .await?;
        if let Some(scopes) = scopes {
            for update in &change.scopes {
                let current = scopes
                    .get_acquisition_scope_state_by_id(&update.previous.id)
                    .await?;
                if current.as_ref().is_some_and(|row| {
                    row.status == update.previous.status
                        && row.grabbed_release == update.previous.grabbed_release
                }) {
                    scopes
                        .update_acquisition_scope_status(
                            &update.previous.id,
                            update.status.as_str(),
                            update.previous.last_search_at.as_deref(),
                            Some(&update.grabbed_release),
                        )
                        .await?;
                }
            }
        }
        Ok(true)
    }

    async fn list_password_retry_recovery_submissions(&self) -> AppResult<Vec<DownloadSubmission>> {
        self.password_retry_recovery_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self.password_retry_recovery.lock().await.clone())
    }

    async fn claim_password_retry(
        &self,
        claim: &crate::DownloadPasswordRetryClaim,
        _password: &str,
    ) -> AppResult<crate::DownloadPasswordRetryClaimOutcome> {
        if self
            .simulate_password_retry
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            let submission = self
                .store
                .lock()
                .await
                .iter()
                .find(|row| row.download_id == claim.download_id)
                .cloned()
                .unwrap();
            self.password_retry_recovery.lock().await.push(submission);
            return Ok(crate::DownloadPasswordRetryClaimOutcome::Claimed);
        }
        let gate = self.password_claim_gate.lock().await.take();
        if let Some((entered, release)) = gate {
            entered.send(()).expect("claim observer alive");
            crate::test_wait::within_deadline("release synthetic password claim", release)
                .await
                .expect("claim released");
            Ok(crate::DownloadPasswordRetryClaimOutcome::Busy)
        } else {
            Err(AppError::Repository(
                "durable download password retry is unavailable".into(),
            ))
        }
    }

    async fn finish_password_retry(
        &self,
        claim: &crate::DownloadPasswordRetryClaim,
        outcome: &crate::DownloadClientRetryOutcome,
    ) -> AppResult<()> {
        if self
            .simulate_password_retry
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            if matches!(outcome, crate::DownloadClientRetryOutcome::Refused) {
                self.password_retry_recovery
                    .lock()
                    .await
                    .retain(|row| row.download_id != claim.download_id);
            }
            return Ok(());
        }
        Err(AppError::Repository(
            "durable download password retry is unavailable".into(),
        ))
    }

    async fn set_password_candidates(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
        candidates: &crate::DownloadPasswordCandidates,
    ) -> AppResult<()> {
        self.password_candidates
            .lock()
            .await
            .insert(*id, candidates.clone());
        Ok(())
    }

    async fn password_candidates(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<crate::DownloadPasswordCandidates> {
        Ok(self
            .password_candidates
            .lock()
            .await
            .get(id)
            .cloned()
            .unwrap_or_default())
    }

    fn supports_durable_download_cleanup(&self) -> bool {
        self.durable_cleanup
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    async fn claim_download_cleanup(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<crate::DownloadCleanupClaim> {
        let _gate = self.writer_transaction().await;
        if let Some(outcome) = self.settled_cleanup.lock().await.get(id) {
            return Ok(crate::DownloadCleanupClaim::Settled {
                outcome: outcome.clone(),
            });
        }
        Ok(
            match self
                .claimable_cleanup
                .lock()
                .await
                .iter()
                .find(|record| &record.download_id == id)
            {
                Some(record) => crate::DownloadCleanupClaim::Claimed(Box::new(record.clone())),
                None => crate::DownloadCleanupClaim::Unmanaged,
            },
        )
    }

    async fn list_due_download_cleanup(
        &self,
        limit: usize,
    ) -> AppResult<Vec<crate::DownloadCleanupRecord>> {
        Ok(self
            .claimable_cleanup
            .lock()
            .await
            .iter()
            .take(limit)
            .cloned()
            .collect())
    }

    async fn checkpoint_download_cleanup_payload(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
        checkpoint: &str,
    ) -> AppResult<()> {
        self.cleanup_checkpoints
            .lock()
            .await
            .insert(*id, checkpoint.into());
        Ok(())
    }

    async fn has_pending_download_cleanup(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<bool> {
        Ok(self.pending_cleanup.lock().await.contains(id))
    }

    async fn finish_download_cleanup(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
        outcome: &str,
        complete: bool,
        retry_seconds: i64,
        _history_offset: usize,
        _error: Option<&str>,
    ) -> AppResult<()> {
        let _gate = self.writer_transaction().await;
        self.finished_cleanup_retry_seconds
            .lock()
            .await
            .push(retry_seconds);
        self.finished_cleanup
            .lock()
            .await
            .push((*id, outcome.to_string(), complete));
        Ok(())
    }

    async fn record_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        if let Some(message) = self.record_submission_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        let mut entries = self.store.lock().await;
        if let Some(existing) = entries.iter_mut().find(|entry| {
            entry.download_client_id == submission.download_client_id
                && entry.download_client_type == submission.download_client_type
                && entry.download_client_item_id == submission.download_client_item_id
        }) {
            *existing = submission;
        } else {
            entries.push(submission);
        }
        Ok(())
    }

    async fn record_ambiguous_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        self.record_submission(submission).await
    }

    async fn record_submission_with_identity(
        &self,
        submission: DownloadSubmission,
        submission_identity: DownloadSubmissionIdentity,
        _seed_goals: Option<PersistedSeedGoals>,
    ) -> AppResult<CanonicalDownloadIdentityDisposition> {
        if let Some(download_id) = self.adopted_existing_download_id.lock().await.take() {
            return Ok(CanonicalDownloadIdentityDisposition::AdoptedExisting { download_id });
        }
        let requested_download_id = submission.download_id;
        let identity = ClientJobLocator::from_submission(&submission);
        if let Some(existing) = self.find_by_client_item_id(&identity).await?
            && existing.download_id != requested_download_id
            && !self
                .tracked_states
                .lock()
                .await
                .get(&download_source_identity_key(&identity))
                .and_then(|state| scryer_domain::TrackedDownloadState::from_str_opt(state))
                .is_some_and(scryer_domain::TrackedDownloadState::is_terminal)
        {
            return Ok(CanonicalDownloadIdentityDisposition::AdoptedExisting {
                download_id: existing.download_id,
            });
        }
        self.record_submission(submission).await?;
        self.record_submission_identity(&identity, &submission_identity)
            .await?;
        Ok(CanonicalDownloadIdentityDisposition::Requested)
    }

    async fn record_submission_identity(
        &self,
        identity: &ClientJobLocator,
        submission_identity: &DownloadSubmissionIdentity,
    ) -> AppResult<()> {
        let key = download_source_identity_key(identity);
        let mut identities = self.identities.lock().await;
        let previous = identities.insert(key.clone(), submission_identity.clone());
        if previous.as_ref() != Some(submission_identity) {
            self.tracked_states.lock().await.remove(&key);
        }
        Ok(())
    }

    async fn find_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .find(|entry| {
                entry.download_client_id.as_deref().unwrap_or("").trim()
                    == identity.client_id.as_deref().unwrap_or("")
                    && entry.download_client_type == identity.client_type.as_str()
                    && entry.download_client_item_id == identity.item_id.as_str()
            })
            .cloned())
    }

    async fn list_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .rev()
            .filter(|entry| ClientJobLocator::from_submission(entry) == *identity)
            .cloned()
            .collect())
    }

    async fn find_by_client_item_id_for_download(
        &self,
        _canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        if self.closed_bindings.lock().await.contains(identity) {
            return Ok(None);
        }
        self.find_by_client_item_id(identity).await
    }

    async fn find_by_canonical_download_id(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<DownloadSubmission>> {
        self.enrichment_canonical_reads
            .fetch_add(1, Ordering::SeqCst);
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|submission| &submission.download_id == download_id)
            .cloned())
    }

    async fn list_by_download_id_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        client_id: Option<&str>,
        client_type: &str,
        download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        if let Some(id) = canonical_download_id {
            return Ok(self
                .find_by_canonical_download_id(id)
                .await?
                .into_iter()
                .collect());
        }
        self.list_by_download_id(client_id, client_type, download_id)
            .await
    }

    async fn list_by_download_id(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        let keys = self
            .identities
            .lock()
            .await
            .iter()
            .filter(|(key, identity)| {
                key.0.as_str() == client_id.unwrap_or("")
                    && key.1.eq_ignore_ascii_case(client_type)
                    && identity.download_id.as_deref() == Some(download_id)
            })
            .map(|(key, _)| key.clone())
            .collect::<Vec<_>>();
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .rev()
            .filter(|entry| {
                keys.iter()
                    .any(|key| *key == download_submission_key(entry))
            })
            .cloned()
            .collect())
    }

    async fn get_submission_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmissionIdentity>> {
        Ok(self
            .identities
            .lock()
            .await
            .get(&download_source_identity_key(identity))
            .cloned())
    }

    async fn record_identity_tracked_state_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<()> {
        self.download_tracked_states.lock().await.push((
            canonical_download_id.copied(),
            source_identity.cloned(),
            tracked_state.to_string(),
            reason.map(str::to_string),
        ));
        self.record_identity_tracked_state(identity, source_identity, tracked_state, reason, detail)
            .await
    }

    async fn record_identity_tracked_state(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<()> {
        let _gate = self.writer_transaction().await;
        if let Some(key) = test_tracked_state_key(identity, source_identity) {
            self.identity_states
                .lock()
                .await
                .insert(key.clone(), tracked_state.to_string());
            let mut reasons = self.identity_state_reasons.lock().await;
            if let Some(reason) = reason {
                reasons.insert(key.clone(), reason.to_string());
            } else {
                reasons.remove(&key);
            }
            let mut details = self.identity_state_details.lock().await;
            if let Some(detail) = detail {
                details.insert(key, detail.to_string());
            } else {
                details.remove(&key);
            }
        }
        Ok(())
    }

    async fn get_identity_tracked_state(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let Some(key) = test_tracked_state_key(identity, source_identity) else {
            return Ok(None);
        };
        Ok(self.identity_states.lock().await.get(&key).cloned())
    }

    async fn get_identity_tracked_state_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        // Mirror the real store: legacy-keyed writes always carry a canonical
        // id there, so a canonical read still finds rows written through the
        // legacy API. The double keeps them under separate keys, so fall back
        // to the caller's identity when the canonical key misses.
        if let Some(download_id) = canonical_download_id {
            let mut canonical_identity = identity.clone();
            canonical_identity.download_id = Some(download_id.to_wire());
            if let Some(state) = self
                .get_identity_tracked_state(&canonical_identity, source_identity)
                .await?
            {
                return Ok(Some(state));
            }
        }
        self.get_identity_tracked_state(identity, source_identity)
            .await
    }

    async fn delete_identity_tracked_states_for_downloads(
        &self,
        download_ids: &[scryer_domain::download_identity::DownloadId],
    ) -> AppResult<u32> {
        self.deleted_identity_state_download_ids
            .lock()
            .await
            .extend_from_slice(download_ids);
        let mut states = self.identity_states.lock().await;
        let mut reasons = self.identity_state_reasons.lock().await;
        let mut details = self.identity_state_details.lock().await;
        let mut deleted = 0;
        for download_id in download_ids {
            let key = format!("download:{}", download_id.to_wire());
            if states.remove(&key).is_some() {
                deleted += 1;
            }
            reasons.remove(&key);
            details.remove(&key);
        }
        Ok(deleted)
    }

    async fn upsert_identity_tracked_state_for_download_returning_previous(
        &self,
        target: IdentityTrackedStateTarget<'_>,
        tracked_state: &str,
        preserve_previous: &[&str],
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<Option<String>> {
        let mut identity = target.identity.clone();
        if let Some(download_id) = target.canonical_download_id {
            identity.download_id = Some(download_id.to_wire());
        }
        self.upsert_identity_tracked_state_returning_previous(
            &identity,
            target.source_identity,
            tracked_state,
            preserve_previous,
            reason,
            detail,
        )
        .await
    }

    async fn get_identity_tracked_state_reason(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let Some(key) = test_tracked_state_key(identity, source_identity) else {
            return Ok(None);
        };
        Ok(self.identity_state_reasons.lock().await.get(&key).cloned())
    }

    async fn get_identity_tracked_state_detail(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let Some(key) = test_tracked_state_key(identity, source_identity) else {
            return Ok(None);
        };
        Ok(self.identity_state_details.lock().await.get(&key).cloned())
    }

    async fn get_identity_tracked_state_detail_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        if let Some(download_id) = canonical_download_id {
            let mut canonical_identity = identity.clone();
            canonical_identity.download_id = Some(download_id.to_wire());
            if let Some(detail) = self
                .get_identity_tracked_state_detail(&canonical_identity, source_identity)
                .await?
            {
                return Ok(Some(detail));
            }
        }
        self.get_identity_tracked_state_detail(identity, source_identity)
            .await
    }

    async fn get_identity_tracked_state_reason_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        // Keyed like the state and detail reads above, as the store is.
        if let Some(download_id) = canonical_download_id {
            let mut canonical_identity = identity.clone();
            canonical_identity.download_id = Some(download_id.to_wire());
            if let Some(reason) = self
                .get_identity_tracked_state_reason(&canonical_identity, source_identity)
                .await?
            {
                return Ok(Some(reason));
            }
        }
        self.get_identity_tracked_state_reason(identity, source_identity)
            .await
    }

    async fn list_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<DownloadSubmission>> {
        self.enrichment_calls
            .lock()
            .await
            .push(("submission", client_items.to_vec()));
        if self.enrichment_failures.lock().await.contains("submission") {
            return Err(AppError::Repository(
                "synthetic submission read failure".into(),
            ));
        }
        let entries = self.store.lock().await;
        let requested: HashSet<_> = client_items.iter().cloned().collect();
        let result = entries
            .iter()
            .filter(|entry| requested.contains(&ClientJobLocator::from_submission(entry)))
            .cloned()
            .collect();
        drop(entries);
        let gate = self.enrichment_gate.lock().await.take();
        if let Some((entered, release)) = gate {
            entered.notify_one();
            tokio::time::timeout(std::time::Duration::from_secs(30), release.notified())
                .await
                .expect("enrichment fill released");
        }
        if let Some(generation) = self.enrichment_generation_on_read.lock().await.as_ref() {
            generation.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        }
        Ok(result)
    }

    async fn list_for_client_item_ids(
        &self,
        item_ids: &[String],
    ) -> AppResult<Vec<DownloadSubmission>> {
        self.list_for_client_item_ids_calls
            .lock()
            .await
            .push(item_ids.to_vec());
        // Newest first, as the SQL store orders them.
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .rev()
            .filter(|entry| item_ids.contains(&entry.download_client_item_id))
            .cloned()
            .collect())
    }

    async fn list_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadSubmission>> {
        self.list_for_title_calls
            .lock()
            .await
            .push(title_id.to_string());
        let requires_item_id = self
            .list_for_title_requires_item_id
            .load(std::sync::atomic::Ordering::SeqCst);
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .filter(|entry| !requires_item_id || !entry.download_client_item_id.trim().is_empty())
            .cloned()
            .collect())
    }

    async fn list_title_download_references(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<crate::DownloadTitleReferences>> {
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .map(|entry| {
                let mut references = crate::DownloadTitleReferences {
                    download_id: entry.download_id,
                    episode_id: None,
                    collection_id: None,
                    series_movie_link_id: None,
                    episode_set_ids: Vec::new(),
                };
                match &entry.scope {
                    SubmissionScope::Episode { episode_id } => {
                        references.episode_id = Some(episode_id.clone());
                    }
                    SubmissionScope::EpisodeSet { episode_ids } => {
                        references.episode_set_ids = episode_ids.clone();
                    }
                    SubmissionScope::SeriesMovie {
                        series_movie_link_id,
                    } => references.series_movie_link_id = Some(series_movie_link_id.clone()),
                    SubmissionScope::Collection { collection_id } => {
                        references.collection_id = Some(collection_id.clone());
                    }
                    SubmissionScope::Title | SubmissionScope::Orphan => {}
                }
                references
            })
            .collect())
    }

    async fn reassign_download_to_title(
        &self,
        reassignment: &crate::DownloadTitleReassignment,
    ) -> AppResult<bool> {
        let download_id = reassignment.references.download_id;
        if self
            .failing_reassignments
            .lock()
            .await
            .contains(&download_id)
        {
            return Err(AppError::Repository(
                "synthetic reassignment failure".into(),
            ));
        }
        let mut entries = self.store.lock().await;
        let Some(entry) = entries.iter_mut().find(|entry| {
            entry.download_id == download_id && entry.title_id == reassignment.source_title_id
        }) else {
            return Ok(false);
        };
        let references = &reassignment.references;
        entry.title_id = reassignment.destination_title_id.clone();
        entry.facet = reassignment.destination_facet.clone();
        entry.scope = SubmissionScope::from_persisted(
            &entry.title_id,
            references.episode_id.clone(),
            references.collection_id.clone(),
            references.series_movie_link_id.clone(),
            Some(references.episode_set_ids.clone()),
        );
        drop(entries);
        self.reassigned.lock().await.push(reassignment.clone());
        Ok(true)
    }

    async fn list_active_unbound_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        self.active_unbound_title_calls
            .lock()
            .await
            .push(title_id.to_owned());
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .filter(|entry| {
                entry.title_id == title_id && entry.download_client_item_id.trim().is_empty()
            })
            .cloned()
            .collect())
    }

    async fn list_active_unbound_submitted_before(
        &self,
        submitted_before: chrono::DateTime<Utc>,
    ) -> AppResult<Vec<crate::UnconfirmedDownloadSubmission>> {
        let submitted_at = self.unbound_submitted_at.lock().await.clone();
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .filter(|entry| entry.download_client_item_id.trim().is_empty())
            .filter_map(|entry| {
                let at = *submitted_at.get(&entry.download_id)?;
                (at < submitted_before).then(|| crate::UnconfirmedDownloadSubmission {
                    submission: entry.clone(),
                    submitted_at: Some(at),
                })
            })
            .collect())
    }

    async fn release_unconfirmed_submission(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<bool> {
        let mut entries = self.store.lock().await;
        let before = entries.len();
        entries.retain(|entry| {
            entry.download_id != *download_id || !entry.download_client_item_id.trim().is_empty()
        });
        let released = entries.len() != before;
        drop(entries);
        if released {
            self.released_unconfirmed.lock().await.push(*download_id);
        }
        Ok(released)
    }

    async fn find_by_title_and_request_signature(
        &self,
        title_id: &str,
        request_signature: &str,
        purpose: DownloadSubmissionPurpose,
        scope: &SubmissionScope,
    ) -> AppResult<Option<DownloadSubmission>> {
        let entries = self.store.lock().await;
        Ok(entries
            .iter()
            .find(|entry| {
                entry.title_id == title_id
                    && entry.request_signature.as_deref() == Some(request_signature)
                    && entry.purpose == purpose
                    && &entry.scope == scope
            })
            .cloned())
    }

    async fn delete_for_title(&self, title_id: &str) -> AppResult<()> {
        self.deleted_title_ids
            .lock()
            .await
            .push(title_id.to_string());
        let removed_keys: Vec<_> = self
            .store
            .lock()
            .await
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .map(download_submission_key)
            .collect();
        self.store
            .lock()
            .await
            .retain(|entry| entry.title_id != title_id);
        self.tracked_states
            .lock()
            .await
            .retain(|key, _| !removed_keys.iter().any(|removed| removed == key));
        self.identities
            .lock()
            .await
            .retain(|key, _| !removed_keys.iter().any(|removed| removed == key));
        Ok(())
    }

    async fn delete_by_download_id(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<()> {
        self.store
            .lock()
            .await
            .retain(|entry| entry.download_id != *download_id);
        self.password_retry_recovery
            .lock()
            .await
            .retain(|entry| entry.download_id != *download_id);
        if let Some(registry) = self.linked_registry.lock().await.as_ref() {
            registry
                .end_binding_ignoring_password_retry(download_id)
                .await;
        }
        Ok(())
    }

    async fn delete_by_client_item_id(&self, identity: &ClientJobLocator) -> AppResult<()> {
        let key = download_source_identity_key(identity);
        self.store.lock().await.retain(|entry| {
            entry.download_client_id.as_deref().unwrap_or("").trim()
                != identity.client_id.as_deref().unwrap_or("")
                || entry.download_client_type != identity.client_type.as_str()
                || entry.download_client_item_id != identity.item_id.as_str()
        });
        self.tracked_states.lock().await.remove(&key);
        self.identities.lock().await.remove(&key);
        Ok(())
    }

    async fn update_tracked_state(
        &self,
        identity: &ClientJobLocator,
        tracked_state: &str,
    ) -> AppResult<()> {
        let _gate = self.writer_transaction().await;
        let key = download_source_identity_key(identity);
        self.tracked_states
            .lock()
            .await
            .insert(key, tracked_state.to_string());

        let mut entries = self.store.lock().await;
        if !entries.iter().any(|entry| {
            entry.download_client_id.as_deref().unwrap_or("").trim()
                == identity.client_id.as_deref().unwrap_or("")
                && entry.download_client_type == identity.client_type.as_str()
                && entry.download_client_item_id == identity.item_id.as_str()
        }) {
            entries.push(DownloadSubmission {
                download_id: scryer_domain::download_identity::DownloadId::new(),
                title_id: String::new(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: String::new(),
                download_client_id: identity.client_id.clone(),
                download_client_type: identity.client_type.clone(),
                download_client_item_id: identity.item_id.clone(),
                source_hint: None,
                source_provider_id: None,
                source_provider_name: None,
                source_kind: None,
                source_title: None,
                info_hash: None,
                release_size_bytes: None,
                request_signature: None,
                scope: SubmissionScope::Orphan,
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            });
        }
        Ok(())
    }

    async fn list_identity_tracked_states_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, String)>> {
        self.enrichment_calls
            .lock()
            .await
            .push(("state", client_items.to_vec()));
        if self.enrichment_failures.lock().await.contains("state") {
            return Err(AppError::Repository("synthetic state read failure".into()));
        }
        let tracked_states = self.tracked_states.lock().await;
        Ok(client_items
            .iter()
            .filter_map(|identity| {
                tracked_states
                    .get(&download_source_identity_key(identity))
                    .cloned()
                    .map(|state| (identity.clone(), state))
            })
            .collect())
    }

    async fn list_seed_goals_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, crate::PersistedSeedGoals)>> {
        self.enrichment_calls
            .lock()
            .await
            .push(("goals", client_items.to_vec()));
        if self.enrichment_failures.lock().await.contains("goals") {
            return Err(AppError::Repository("synthetic goal read failure".into()));
        }
        let mut out = Vec::new();
        for identity in client_items {
            let explicit = self.enrichment_goals.lock().await.get(identity).cloned();
            if let Some(goals) = explicit.or(self.get_seed_goals(identity).await?) {
                out.push((identity.clone(), goals));
            }
        }
        Ok(out)
    }

    async fn list_client_ids_with_live_downloads(&self) -> AppResult<Vec<String>> {
        let tracked_states = self.tracked_states.lock().await;
        let mut client_ids = Vec::new();
        for entry in self.store.lock().await.iter() {
            let Some(client_id) = entry
                .download_client_id
                .as_deref()
                .map(str::trim)
                .filter(|client_id| !client_id.is_empty())
            else {
                continue;
            };
            let key = download_source_identity_key(&ClientJobLocator::new(
                entry.download_client_id.as_deref(),
                entry.download_client_type.as_str(),
                entry.download_client_item_id.as_str(),
            ));
            let is_terminal = tracked_states
                .get(&key)
                .is_some_and(|state| matches!(state.as_str(), "imported" | "failed" | "ignored"));
            if !is_terminal && !client_ids.iter().any(|existing| existing == client_id) {
                client_ids.push(client_id.to_string());
            }
        }
        Ok(client_ids)
    }

    async fn get_tracked_state(&self, identity: &ClientJobLocator) -> AppResult<Option<String>> {
        Ok(self
            .tracked_states
            .lock()
            .await
            .get(&download_source_identity_key(identity))
            .cloned())
    }
}

pub(super) type ActiveTitleReads = Vec<(String, Vec<String>)>;

#[derive(Default, Clone)]
pub(super) struct TrackingPendingReleaseRepo {
    pub(super) store: Arc<Mutex<Vec<PendingRelease>>>,
    pub(super) title_history_reads: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) active_title_reads: Arc<Mutex<ActiveTitleReads>>,
    pub(super) deleted_title_ids: Arc<Mutex<Vec<String>>>,
    pub(super) delete_error: Arc<Mutex<Option<String>>>,
    /// Standby inserts allowed before the store starts refusing them. Models the
    /// write that fails partway, which is the only way to reach the retention
    /// recovery branch.
    pub(super) standby_inserts_before_failure: Arc<Mutex<Option<usize>>>,
    /// Status writes attempted, claims included, in order: `(row id, new
    /// status)`. Shared by clones.
    status_writes: Arc<std::sync::Mutex<Vec<(String, PendingReleaseStatus)>>>,
    /// Release title of every observation written, in order, whether it
    /// created a row or refreshed one. Shared by clones.
    observation_writes: Arc<std::sync::Mutex<Vec<String>>>,
}

impl TrackingPendingReleaseRepo {
    pub(super) fn observation_writes_for(&self, release_title: &str) -> usize {
        self.observation_writes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .filter(|written| written.as_str() == release_title)
            .count()
    }

    pub(super) fn status_writes(&self) -> Vec<(String, PendingReleaseStatus)> {
        self.status_writes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub(super) fn reset_status_writes(&self) {
        self.status_writes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    fn record_status_write(&self, id: &str, status: PendingReleaseStatus) {
        self.status_writes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((id.to_string(), status));
    }

    pub(super) async fn fail_delete_for_title(&self, message: &str) {
        *self.delete_error.lock().await = Some(message.to_string());
    }

    pub(super) async fn fail_standby_insert_after(&self, allowed: usize) {
        *self.standby_inserts_before_failure.lock().await = Some(allowed);
    }
}

#[async_trait]
impl PendingReleaseRepository for TrackingPendingReleaseRepo {
    async fn insert_pending_release(&self, release: &PendingRelease) -> AppResult<String> {
        let observation = PendingReleaseObservation::derived(release, PendingReleaseRole::Primary);
        self.insert_pending_release_observation(release, &observation)
            .await
    }

    async fn insert_pending_release_with_role(
        &self,
        release: &PendingRelease,
        role: PendingReleaseRole,
    ) -> AppResult<String> {
        let observation = PendingReleaseObservation::derived(release, role);
        self.insert_pending_release_observation(release, &observation)
            .await
    }

    async fn insert_pending_release_observation(
        &self,
        release: &PendingRelease,
        observation: &PendingReleaseObservation,
    ) -> AppResult<String> {
        if release.status == PendingReleaseStatus::Standby {
            let mut budget = self.standby_inserts_before_failure.lock().await;
            if let Some(remaining) = budget.as_mut() {
                if *remaining == 0 {
                    return Err(AppError::Repository(
                        "standby insert failed (test)".to_string(),
                    ));
                }
                *remaining -= 1;
            }
        }
        self.observation_writes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(release.release_title.clone());
        let mut store = self.store.lock().await;
        if !observation.release_identity.is_empty()
            && let Some(existing) = store.iter_mut().find(|existing| {
                // The datastore keys an active row by release identity and
                // quality profile.
                existing.release_identity == observation.release_identity
                    && existing.profile_slot == release.profile_slot
                    && matches!(
                        existing.status,
                        PendingReleaseStatus::Waiting
                            | PendingReleaseStatus::Standby
                            | PendingReleaseStatus::Processing
                            | PendingReleaseStatus::NeedsReview
                    )
            })
        {
            let persisted_id = existing.id.clone();
            if existing.status == PendingReleaseStatus::NeedsReview
                && !observation.release_age_unknown
            {
                existing.status = PendingReleaseStatus::Waiting;
            }
            existing.release_url = release.release_url.clone();
            existing.source_kind = release.source_kind;
            existing.release_size_bytes = release.release_size_bytes;
            existing.release_score = release.release_score;
            existing.scoring_log_json = release.scoring_log_json.clone();
            existing.indexer_source = release.indexer_source.clone();
            existing.indexer_id = release.indexer_id.clone();
            existing.release_guid = release.release_guid.clone();
            if release.source_password.is_some() {
                existing.source_password = release.source_password.clone();
            }
            existing.info_hash = release.info_hash.clone();
            existing.seed_minimums = release.seed_minimums;
            existing.seeders = release.seeders;
            existing.delay_until = observation.eligible_at.clone();
            let already_had_publication_time = existing.published_at.is_some();
            if !already_had_publication_time {
                existing.published_at = release.published_at.clone();
            }
            existing.release_age_unknown =
                observation.release_age_unknown && !already_had_publication_time;
            existing.coverage_identity = observation.coverage_identity.clone();
            existing.role = observation.role;
            if observation.latest_decision_code.is_some() {
                existing.last_decision_code = observation.latest_decision_code.clone();
            }
            existing.last_observed_at = observation.last_observed_at.clone();
            return Ok(persisted_id);
        }

        let mut stored = release.clone();
        stored.delay_until = observation.eligible_at.clone();
        stored.last_observed_at = observation.last_observed_at.clone();
        stored.release_identity = observation.release_identity.clone();
        stored.coverage_identity = observation.coverage_identity.clone();
        stored.role = observation.role;
        stored.last_decision_code = observation.latest_decision_code.clone();
        stored.release_age_unknown = observation.release_age_unknown;
        let persisted_id = stored.id.clone();
        store.push(stored);
        Ok(persisted_id)
    }

    async fn list_expired_pending_releases(&self, now: &str) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| {
                release.status == PendingReleaseStatus::Waiting
                    && release.delay_until.as_str() <= now
            })
            .cloned()
            .collect())
    }

    async fn list_waiting_pending_releases(&self) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| {
                matches!(
                    release.status,
                    PendingReleaseStatus::Waiting | PendingReleaseStatus::Standby
                )
            })
            .cloned()
            .collect())
    }

    async fn list_active_release_age_unknown_pending_releases(
        &self,
    ) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| {
                release.release_age_unknown
                    && matches!(
                        release.status,
                        PendingReleaseStatus::Waiting
                            | PendingReleaseStatus::Standby
                            | PendingReleaseStatus::Processing
                            | PendingReleaseStatus::NeedsReview
                    )
            })
            .cloned()
            .collect())
    }

    async fn get_pending_release(&self, id: &str) -> AppResult<Option<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|release| release.id == id)
            .cloned())
    }

    async fn list_pending_releases_for_wanted_item(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| {
                release.wanted_item_id == wanted_item_id
                    && release.status == PendingReleaseStatus::Waiting
            })
            .cloned()
            .collect())
    }

    async fn list_pending_releases_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<PendingRelease>> {
        self.title_history_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| release.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_active_pending_releases_for_title(
        &self,
        title_id: &str,
        replay_ids: &[String],
    ) -> AppResult<Vec<PendingRelease>> {
        self.active_title_reads
            .lock()
            .await
            .push((title_id.to_owned(), replay_ids.to_vec()));
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| release.title_id == title_id)
            .filter(|release| {
                matches!(
                    release.status,
                    PendingReleaseStatus::Waiting
                        | PendingReleaseStatus::Standby
                        | PendingReleaseStatus::Processing
                        | PendingReleaseStatus::NeedsReview
                ) || replay_ids.contains(&release.id)
            })
            .cloned()
            .collect())
    }

    async fn list_pending_releases_page(
        &self,
        query: PendingReleasesPageQuery,
    ) -> AppResult<(Vec<PendingRelease>, i64)> {
        let mut matched = self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| release.status.is_open_for_review())
            .filter(|release| {
                query
                    .title_id
                    .as_deref()
                    .is_none_or(|title_id| release.title_id == title_id)
            })
            .filter(|release| {
                query
                    .wanted_item_id
                    .as_deref()
                    .is_none_or(|wanted_item_id| release.wanted_item_id == wanted_item_id)
            })
            .filter(|release| {
                query.statuses.is_empty()
                    || query
                        .statuses
                        .iter()
                        .any(|status| status.as_str() == release.status.as_str())
            })
            .cloned()
            .collect::<Vec<_>>();
        match query.sort {
            PendingReleasePageSort::DelayUntilAsc => matched.sort_by(|a, b| {
                a.delay_until
                    .cmp(&b.delay_until)
                    .then_with(|| a.id.cmp(&b.id))
            }),
            PendingReleasePageSort::ReleaseScoreDesc => matched.sort_by(|a, b| {
                b.release_score
                    .cmp(&a.release_score)
                    .then_with(|| a.delay_until.cmp(&b.delay_until))
                    .then_with(|| a.id.cmp(&b.id))
            }),
        }
        let total = matched.len() as i64;
        let offset = query.offset.max(0) as usize;
        let limit = query.limit.max(0) as usize;
        let page = matched.into_iter().skip(offset).take(limit).collect();
        Ok((page, total))
    }

    async fn update_pending_release_status(
        &self,
        id: &str,
        status: PendingReleaseStatus,
        grabbed_at: Option<&str>,
    ) -> AppResult<()> {
        self.record_status_write(id, status);
        if let Some(release) = self
            .store
            .lock()
            .await
            .iter_mut()
            .find(|release| release.id == id)
        {
            release.status = status;
            release.grabbed_at = grabbed_at.map(str::to_string);
        }
        Ok(())
    }

    /// Like the SQL store, a row that has left the active set is left alone.
    async fn expire_pending_release(&self, id: &str, decision_code: &str) -> AppResult<()> {
        let active = self.store.lock().await.iter().any(|release| {
            release.id == id
                && matches!(
                    release.status,
                    PendingReleaseStatus::Waiting
                        | PendingReleaseStatus::Standby
                        | PendingReleaseStatus::Processing
                        | PendingReleaseStatus::NeedsReview
                )
        });
        if !active {
            return Ok(());
        }
        self.update_pending_release_status(id, PendingReleaseStatus::Expired, None)
            .await?;
        // The SQL store records why the row expired.
        if let Some(release) = self
            .store
            .lock()
            .await
            .iter_mut()
            .find(|release| release.id == id)
        {
            release.last_decision_code = Some(decision_code.to_string());
        }
        Ok(())
    }

    async fn mark_release_age_unknown_pending_release_needs_review(
        &self,
        id: &str,
        _: &str,
    ) -> AppResult<()> {
        if let Some(release) = self
            .store
            .lock()
            .await
            .iter_mut()
            .find(|release| release.id == id && release.published_at.is_none())
        {
            release.status = PendingReleaseStatus::NeedsReview;
        }
        Ok(())
    }

    async fn update_pending_release_delay_until(
        &self,
        id: &str,
        delay_until: &str,
    ) -> AppResult<()> {
        if let Some(release) = self
            .store
            .lock()
            .await
            .iter_mut()
            .find(|release| release.id == id)
        {
            release.delay_until = delay_until.to_string();
        }
        Ok(())
    }

    async fn defer_waiting_pending_release(
        &self,
        id: &str,
        delay_until: &str,
        decision_code: &str,
    ) -> AppResult<()> {
        if let Some(release) = self
            .store
            .lock()
            .await
            .iter_mut()
            .find(|release| release.id == id && release.status == PendingReleaseStatus::Waiting)
        {
            release.delay_until = delay_until.to_string();
            release.last_decision_code = Some(decision_code.to_string());
        }
        Ok(())
    }

    async fn list_standby_pending_releases_for_wanted_item(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| {
                release.wanted_item_id == wanted_item_id
                    && release.status == PendingReleaseStatus::Standby
            })
            .cloned()
            .collect())
    }

    async fn count_standby_pending_releases_for_wanted_items(
        &self,
        wanted_item_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, i64>> {
        let mut counts = std::collections::HashMap::<String, i64>::new();
        for release in self.store.lock().await.iter() {
            if release.status == PendingReleaseStatus::Standby
                && wanted_item_ids.contains(&release.wanted_item_id)
            {
                *counts.entry(release.wanted_item_id.clone()).or_default() += 1;
            }
        }
        Ok(counts)
    }

    async fn list_standby_pending_releases_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<PendingRelease>> {
        let mut releases = self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| {
                release.title_id == title_id && release.status == PendingReleaseStatus::Standby
            })
            .cloned()
            .collect::<Vec<_>>();
        releases.sort_by(|left, right| {
            right
                .release_score
                .cmp(&left.release_score)
                .then_with(|| left.added_at.cmp(&right.added_at))
        });
        Ok(releases)
    }

    async fn delete_standby_pending_releases_for_wanted_item(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<()> {
        self.store.lock().await.retain(|release| {
            !(release.wanted_item_id == wanted_item_id
                && release.status == PendingReleaseStatus::Standby)
        });
        Ok(())
    }

    async fn list_all_standby_pending_releases(&self) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|release| release.status == PendingReleaseStatus::Standby)
            .cloned()
            .collect())
    }

    async fn compare_and_set_pending_release_status(
        &self,
        id: &str,
        current_status: PendingReleaseStatus,
        next_status: PendingReleaseStatus,
        grabbed_at: Option<&str>,
    ) -> AppResult<bool> {
        self.record_status_write(id, next_status);
        let mut store = self.store.lock().await;
        let Some(release) = store.iter_mut().find(|release| release.id == id) else {
            return Ok(false);
        };
        if release.status != current_status {
            return Ok(false);
        }
        release.status = next_status;
        release.grabbed_at = grabbed_at.map(str::to_string);
        Ok(true)
    }

    async fn retire_lower_or_equal_overlapping_pending_releases(
        &self,
        lower_or_equal_ids: &[String],
    ) -> AppResult<()> {
        for release in self.store.lock().await.iter_mut() {
            if lower_or_equal_ids.contains(&release.id)
                && matches!(
                    release.status,
                    PendingReleaseStatus::Waiting
                        | PendingReleaseStatus::Standby
                        | PendingReleaseStatus::Processing
                        | PendingReleaseStatus::NeedsReview
                )
            {
                release.status = PendingReleaseStatus::Superseded;
            }
        }
        Ok(())
    }

    async fn delete_pending_releases_for_title(&self, title_id: &str) -> AppResult<()> {
        if let Some(message) = self.delete_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        self.deleted_title_ids
            .lock()
            .await
            .push(title_id.to_string());
        self.store
            .lock()
            .await
            .retain(|release| release.title_id != title_id);
        Ok(())
    }
}

#[derive(Default, Clone)]
pub(super) struct TrackingHousekeepingRepo {
    pub(super) operation_log: Arc<Mutex<Vec<String>>>,
    /// The rows orphan media-file cleanup walks.
    pub(super) media_file_roots: Arc<Mutex<Vec<crate::HousekeepingMediaFileRootRow>>>,
}

impl TrackingHousekeepingRepo {
    pub(super) fn with_operation_log(operation_log: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            operation_log,
            ..Self::default()
        }
    }
}

#[async_trait]
impl HousekeepingRepository for TrackingHousekeepingRepo {
    async fn delete_stale_workflow_operations(
        &self,
        _completed_days: i64,
        _warning_failed_days: i64,
    ) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_release_decisions_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_release_attempts_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_history_events_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_domain_events_older_than_for_types(
        &self,
        _days: i64,
        _event_types: &[DomainEventType],
    ) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_title_history_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_download_import_artifacts_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_terminal_imports_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_terminal_download_queue_commands_older_than(
        &self,
        _days: i64,
    ) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_rule_set_history_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }

    async fn delete_history_events_for_title_ids(&self, _title_ids: &[String]) -> AppResult<u32> {
        self.operation_log
            .lock()
            .await
            .push("delete_history_events".to_string());
        Ok(0)
    }

    async fn delete_download_import_artifacts_for_title_ids(
        &self,
        _title_ids: &[String],
    ) -> AppResult<u32> {
        self.operation_log
            .lock()
            .await
            .push("delete_download_import_artifacts".to_string());
        Ok(0)
    }

    async fn delete_release_attempts_for_title_ids(&self, _title_ids: &[String]) -> AppResult<u32> {
        self.operation_log
            .lock()
            .await
            .push("delete_release_attempts".to_string());
        Ok(0)
    }

    async fn list_all_media_file_paths(&self) -> AppResult<Vec<(String, String)>> {
        Ok(Vec::new())
    }

    async fn list_media_files_with_roots(
        &self,
    ) -> AppResult<Vec<crate::HousekeepingMediaFileRootRow>> {
        Ok(self.media_file_roots.lock().await.clone())
    }

    async fn delete_media_files_by_ids(&self, _ids: &[String]) -> AppResult<u32> {
        Ok(0)
    }

    async fn prune_unreferenced_title_image_blobs(
        &self,
        _after: Option<&str>,
        _limit: u32,
    ) -> AppResult<crate::TitleImageBlobPrune> {
        Ok(crate::TitleImageBlobPrune::default())
    }
}

#[derive(Clone)]
pub(super) enum StubSubmitError {
    SubmitUnavailable(String),
    /// The indexer or the download client answered with a rate limit.
    RateLimited(String),
    SourceGone(String),
    /// The router exhausted every prioritized client (typed).
    FailoverExhausted(String),
    /// A plain repository error — including the exact text the router used to
    /// emit before failover exhaustion was typed. Never failover evidence.
    Repository(String),
    Validation(String),
    Rejected(String),
    Ambiguous(String),
}

/// The exact message the router produced before `DownloadSubmitFailoverExhausted`
/// existed; paths must treat it as a definitive failure now.
pub(super) const LEGACY_FAILOVER_REPOSITORY_MESSAGE: &str =
    "all prioritized download clients failed to enqueue this release";

impl StubSubmitError {
    pub(super) fn into_app_error(self) -> AppError {
        match self {
            Self::SubmitUnavailable(message) => AppError::download_submit_unavailable(message),
            Self::RateLimited(message) => AppError::rate_limited_temporary_unavailable(
                message,
                Some(std::time::Duration::from_secs(3600)),
                crate::RateLimitCooldownAction::AlreadyRecorded,
            ),
            Self::SourceGone(message) => AppError::DownloadSourceGone(message),
            Self::FailoverExhausted(message) => {
                AppError::download_submit_failover_exhausted(message)
            }
            Self::Repository(message) => AppError::Repository(message),
            Self::Validation(message) => AppError::Validation(message),
            Self::Rejected(message) => AppError::DownloadSubmitRejected(message),
            Self::Ambiguous(message) => AppError::DownloadSubmitAmbiguous(message),
        }
    }
}

#[derive(Default, Clone)]
pub(super) struct StubDownloadClient {
    pub(super) grabbed_file_names: Vec<crate::GrabbedFileName>,
    pub(super) password_retry_gate: Arc<Mutex<Option<OneshotGate>>>,
    pub(super) native_data_removal: bool,
    pub(super) observation_error: Arc<Mutex<Option<String>>>,
    /// Scripted `observe_download` answers, consumed front to back before the
    /// fixture's own listings are consulted; the offsets asked for are kept.
    pub(super) observation_script:
        Arc<Mutex<std::collections::VecDeque<crate::DownloadClientObservation>>>,
    pub(super) observed_history_offsets: Arc<Mutex<Vec<usize>>>,
    /// Every locator `observe_download` was asked about, scripted or not, so a
    /// caller-level test can prove how many live client round-trips a pass cost.
    pub(super) observed_locators: Arc<Mutex<Vec<crate::ClientJobLocator>>>,
    pub(super) queue_items: Arc<Mutex<Vec<DownloadQueueItem>>>,
    pub(super) history_items: Arc<Mutex<Vec<DownloadQueueItem>>>,
    pub(super) completed_downloads: Arc<Mutex<Vec<CompletedDownload>>>,
    pub(super) cleanup_payloads: Arc<Mutex<HashMap<String, crate::DownloadCleanupPayload>>>,
    pub(super) cleanup_payload_error: Arc<Mutex<Option<String>>>,
    /// How many times `get_cleanup_payload_for_source` was asked, so a test
    /// can prove one cleanup attempt costs a single history read.
    pub(super) cleanup_payload_lookups: Arc<Mutex<usize>>,
    pub(super) delete_requires_absent_paths: Arc<Mutex<Vec<std::path::PathBuf>>>,
    pub(super) recent_completed_downloads: Arc<Mutex<Option<Vec<CompletedDownload>>>>,
    pub(super) deleted_items: Arc<Mutex<Vec<(String, bool)>>>,
    pub(super) remove_queue_item_on_delete: bool,
    /// With `remove_queue_item_on_delete`, keep a cancelled job listed under
    /// its id as a failed history row, the way Weaver archives it.
    pub(super) keep_cancelled_in_history: bool,
    /// Item ids whose delete is refused, leaving other deletes to succeed.
    pub(super) delete_refused_ids: Arc<Mutex<HashSet<String>>>,
    pub(super) deleted_requests: DeletedDownloadRequests,
    pub(super) delete_error: Arc<Mutex<Option<String>>>,
    /// A typed refusal returned for every delete while set, after
    /// `delete_error`.
    pub(super) delete_app_error: Arc<Mutex<Option<AppError>>>,
    /// Every delete the client was asked for as `(item id, is_history)`,
    /// recorded before `delete_error` is applied.
    pub(super) delete_attempts: Arc<Mutex<Vec<(String, bool)>>>,
    pub(super) queue_error: Arc<Mutex<Option<String>>>,
    pub(super) recent_activity_error: Arc<Mutex<Option<String>>>,
    pub(super) snapshot_authoritative_client_ids: Arc<Mutex<HashSet<String>>>,
    pub(super) snapshot_saturated_activity_windows:
        Arc<Mutex<HashMap<String, Option<chrono::DateTime<Utc>>>>>,
    pub(super) submit_error: Arc<Mutex<Option<StubSubmitError>>>,
    pub(super) submit_errors: Arc<Mutex<std::collections::VecDeque<StubSubmitError>>>,
    pub(super) submit_started: Arc<tokio::sync::Notify>,
    pub(super) submit_gate: Arc<Mutex<Option<Arc<tokio::sync::Notify>>>>,
    /// NZB payload the real pre-submission category gate is run against, so a
    /// caller-level test can exercise the production veto instead of a
    /// hand-written error string.
    pub(super) category_gate_nzb: Arc<Mutex<Option<Vec<u8>>>>,
    pub(super) grab_info_hash: Arc<Mutex<Option<String>>>,
    pub(super) unique_job_ids: bool,
    pub(super) submitted_release_titles: Arc<Mutex<Vec<String>>>,
    pub(super) submitted_title_ids: Arc<Mutex<Vec<String>>>,
    pub(super) submitted_download_ids:
        Arc<Mutex<Vec<Option<scryer_domain::download_identity::DownloadId>>>>,
    pub(super) submitted_source_passwords: Arc<Mutex<Vec<Option<String>>>>,
    /// The source hint each submission fetched from, credentials included.
    pub(super) submitted_source_hints: Arc<Mutex<Vec<Option<String>>>>,
    pub(super) submitted_info_hash_hints: Arc<Mutex<Vec<Option<String>>>>,
    /// Tracker-declared minimums as they reached the client, so a caller-level
    /// test can prove the clamp inputs survived the path under test.
    pub(super) submitted_seed_minimums: Arc<Mutex<Vec<crate::ReleaseSeedMinimums>>>,
    pub(super) queue_calls: Arc<Mutex<usize>>,
    pub(super) queue_for_title_calls: Arc<Mutex<Vec<String>>>,
    pub(super) history_calls: Arc<Mutex<usize>>,
    pub(super) recent_activity_calls: Arc<Mutex<Vec<usize>>>,
    pub(super) recent_activity_for_title_calls: Arc<Mutex<Vec<(String, usize)>>>,
    pub(super) completed_download_calls: Arc<Mutex<usize>>,
    pub(super) recent_completed_download_calls: Arc<Mutex<Vec<usize>>>,
    pub(super) targeted_completed_downloads: Arc<Mutex<HashMap<String, CompletedDownload>>>,
    pub(super) targeted_completed_download_calls: Arc<Mutex<Vec<String>>>,
    pub(super) client_status: Arc<Mutex<Option<crate::DownloadClientStatus>>>,
    /// `(client_id, item_id)` for every pause the caller issued. Pause is how a
    /// `StopSeeding` seeding profile stops a finished torrent uploading, so the
    /// gate's non-removal actions are observable.
    pub(super) paused_requests: PausedDownloadRequests,
    pub(super) pause_error: Arc<Mutex<Option<String>>>,
    /// When set, every pause is refused with this coded reason.
    pub(super) pause_refusal: Arc<Mutex<Option<crate::torbox_refusal::TorboxRefusal>>>,
}

impl StubDownloadClient {
    pub(super) fn with_unique_job_ids(mut self) -> Self {
        self.unique_job_ids = true;
        self
    }

    pub(super) async fn set_delete_error(&self, error: Option<&str>) {
        *self.delete_error.lock().await = error.map(str::to_string);
    }

    pub(super) async fn set_queue_error(&self, error: Option<&str>) {
        *self.queue_error.lock().await = error.map(str::to_string);
    }

    pub(super) async fn set_recent_activity_error(&self, error: Option<&str>) {
        *self.recent_activity_error.lock().await = error.map(str::to_string);
    }

    pub(super) async fn set_snapshot_authoritative_client_ids(
        &self,
        client_ids: impl IntoIterator<Item = String>,
    ) {
        *self.snapshot_authoritative_client_ids.lock().await = client_ids.into_iter().collect();
    }

    /// Report `client_id`'s recent-activity window as filled to the limit,
    /// reaching back to `oldest` (`None`: the window's age is unknown).
    pub(super) async fn set_snapshot_saturated_activity_window(
        &self,
        client_id: &str,
        oldest: Option<chrono::DateTime<Utc>>,
    ) {
        self.snapshot_saturated_activity_windows
            .lock()
            .await
            .insert(client_id.to_string(), oldest);
    }

    pub(super) async fn set_submit_error(&self, error: Option<StubSubmitError>) {
        *self.submit_error.lock().await = error;
    }

    pub(super) async fn set_submit_errors(
        &self,
        errors: impl IntoIterator<Item = StubSubmitError>,
    ) {
        *self.submit_errors.lock().await = errors.into_iter().collect();
    }

    pub(super) async fn set_grab_info_hash(&self, info_hash: Option<&str>) {
        *self.grab_info_hash.lock().await = info_hash.map(str::to_string);
    }

    pub(super) async fn set_client_status(&self, status: crate::DownloadClientStatus) {
        *self.client_status.lock().await = Some(status);
    }

    /// Serve `nzb` as the payload every submission would download, gated by the
    /// production pre-submission category check.
    pub(super) async fn set_category_gate_nzb(&self, nzb: Option<&[u8]>) {
        *self.category_gate_nzb.lock().await = nzb.map(<[u8]>::to_vec);
    }

    pub(super) async fn record_delete(
        &self,
        client_id: Option<&str>,
        client_type: Option<&str>,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        for path in self.delete_requires_absent_paths.lock().await.iter() {
            assert!(
                !path.exists(),
                "payload must be removed before the client entry: {}",
                path.display()
            );
        }
        self.delete_attempts
            .lock()
            .await
            .push((id.to_string(), is_history));
        if let Some(error) = self.delete_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        if let Some(error) = self.delete_app_error.lock().await.clone() {
            return Err(error);
        }
        if self.delete_refused_ids.lock().await.contains(id) {
            return Err(AppError::Repository(format!("synthetic refusal for {id}")));
        }
        self.deleted_requests.lock().await.push((
            client_id.map(str::to_string),
            client_type.map(str::to_string),
            id.to_string(),
            is_history,
            remove_data,
        ));
        self.deleted_items
            .lock()
            .await
            .push((id.to_string(), is_history));
        if self.remove_queue_item_on_delete && !is_history {
            let matches = |item: &DownloadQueueItem| {
                item.download_client_item_id == id
                    && client_id.is_none_or(|client| client == item.client_id)
                    && client_type.is_none_or(|kind| kind == item.client_type)
            };
            let mut queue = self.queue_items.lock().await;
            if self.keep_cancelled_in_history {
                for item in queue.iter_mut().filter(|item| matches(item)) {
                    item.state = DownloadQueueState::Failed;
                }
            } else {
                queue.retain(|item| !matches(item));
            }
        }
        Ok(())
    }
}

#[async_trait]
impl DownloadClient for StubDownloadClient {
    async fn retry_failed_job_for_client(
        &self,
        _client_id: &str,
        _id: &str,
        _password: &str,
    ) -> AppResult<crate::DownloadClientRetryOutcome> {
        let gate = self.password_retry_gate.lock().await.take();
        if let Some((entered, release)) = gate {
            entered.send(()).expect("retry observer alive");
            crate::test_wait::within_deadline("release synthetic retry client", release)
                .await
                .expect("retry released");
        }
        Ok(crate::DownloadClientRetryOutcome::Refused)
    }

    fn supports_native_data_removal(&self) -> bool {
        self.native_data_removal
    }
    async fn observe_download(
        &self,
        locator: &crate::ClientJobLocator,
        offset: usize,
    ) -> AppResult<crate::DownloadClientObservation> {
        self.observed_locators.lock().await.push(locator.clone());
        if let Some(error) = self.observation_error.lock().await.as_ref() {
            return Err(AppError::Repository(error.clone()));
        }
        if let Some(observation) = self.observation_script.lock().await.pop_front() {
            self.observed_history_offsets.lock().await.push(offset);
            return Ok(observation);
        }
        let authoritative = self.snapshot_authoritative_client_ids.lock().await;
        if !authoritative.is_empty()
            && !locator
                .client_id
                .as_ref()
                .is_some_and(|id| authoritative.contains(id))
        {
            return Ok(crate::DownloadClientObservation::Unknown {
                reason: "fixture client is unavailable".into(),
                next_history_offset: 0,
            });
        }
        drop(authoritative);
        // The fixture's vectors are complete client listings.
        for item in self
            .list_queue()
            .await?
            .into_iter()
            .chain(self.list_history().await?)
        {
            if item.download_client_item_id == locator.item_id
                && (item.client_id.is_empty()
                    || locator.client_id.as_deref() == Some(item.client_id.as_str()))
            {
                return Ok(crate::DownloadClientObservation::Present(Box::new(item)));
            }
        }
        Ok(crate::DownloadClientObservation::Absent)
    }
    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        // Mirrors production ordering: the NZB payload is inspected before the
        // client is ever handed the job, so a vetoed release leaves no trace.
        if let Some(nzb) = self.category_gate_nzb.lock().await.as_deref() {
            crate::enforce_nzb_category_gate(nzb, &request.title.facet)?;
        }
        let submit_gate = self.submit_gate.lock().await.clone();
        if let Some(gate) = submit_gate {
            self.submit_started.notify_one();
            gate.notified().await;
        }
        let job_id = if self.unique_job_ids {
            format!(
                "job-for-{}-{}",
                request.title.id,
                request
                    .download_id
                    .as_ref()
                    .map_or_else(|| "unidentified".to_string(), ToString::to_string,)
            )
        } else {
            format!("job-for-{}", request.title.id)
        };
        self.submitted_release_titles.lock().await.push(
            request
                .release_title
                .clone()
                .unwrap_or_else(|| request.title.name.clone()),
        );
        self.submitted_title_ids
            .lock()
            .await
            .push(request.title.id.clone());
        self.submitted_download_ids
            .lock()
            .await
            .push(request.download_id);
        self.submitted_source_passwords
            .lock()
            .await
            .push(request.source_password.clone());
        self.submitted_source_hints
            .lock()
            .await
            .push(request.source_hint.clone());
        self.submitted_info_hash_hints
            .lock()
            .await
            .push(request.info_hash_hint.clone());
        self.submitted_seed_minimums
            .lock()
            .await
            .push(crate::ReleaseSeedMinimums {
                min_seed_ratio: request.tracker_min_seed_ratio,
                min_seed_time_minutes: request.tracker_min_seed_time_minutes,
                season_pack_seed_ratio: request.season_pack_seed_ratio,
                season_pack_seed_time_minutes: request.season_pack_seed_time_minutes,
            });
        if let Some(error) = self.submit_errors.lock().await.pop_front() {
            return Err(error.into_app_error());
        }
        if let Some(error) = self.submit_error.lock().await.clone() {
            return Err(error.into_app_error());
        }
        let mut queue_items = self.queue_items.lock().await;
        if !queue_items
            .iter()
            .any(|item| item.download_client_item_id == job_id)
        {
            let mut queued = queue_history_fixture_item(&job_id, DownloadQueueState::Queued, 0);
            queued.title_id = Some(request.title.id.clone());
            queued.title_name = request.title.name.clone();
            queued.facet = Some(request.title.facet.as_str().to_string());
            queue_items.push(queued);
        }
        Ok(DownloadGrabResult {
            download_id: None,
            job_id,
            client_id: Some("primary".to_string()),
            client_type: "nzbget".to_string(),
            info_hash: self.grab_info_hash.lock().await.clone(),
            seed_goals: None,
            grabbed_file_names: self.grabbed_file_names.clone(),
        })
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        *self.queue_calls.lock().await += 1;
        if let Some(error) = self.queue_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        Ok(self.queue_items.lock().await.clone())
    }

    async fn list_queue_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
        self.queue_for_title_calls
            .lock()
            .await
            .push(title_id.to_string());
        Ok(self.queue_items.lock().await.clone())
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        *self.history_calls.lock().await += 1;
        Ok(self.history_items.lock().await.clone())
    }

    async fn list_recent_activity(&self, limit: usize) -> AppResult<Vec<DownloadQueueItem>> {
        self.recent_activity_calls.lock().await.push(limit);
        if let Some(error) = self.recent_activity_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        Ok(self
            .history_items
            .lock()
            .await
            .iter()
            .take(limit)
            .cloned()
            .collect())
    }

    async fn list_snapshot_outcome_excluding_client_types(
        &self,
        recent_activity_limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<crate::ports::DownloadClientSnapshotOutcome> {
        let excluded = |items: &mut Vec<DownloadQueueItem>| {
            items.retain(|item| {
                !excluded_client_types
                    .iter()
                    .any(|client_type| item.client_type.eq_ignore_ascii_case(client_type.trim()))
            });
        };
        let queue = self.list_queue().await.map(|mut items| {
            excluded(&mut items);
            items
        });
        let activity = self
            .list_recent_activity(recent_activity_limit)
            .await
            .map(|mut items| {
                excluded(&mut items);
                items
            });
        match (queue, activity) {
            (Ok(mut queue_items), Ok(activity_items)) => {
                queue_items.extend(activity_items);
                let mut authoritative_client_ids =
                    self.snapshot_authoritative_client_ids.lock().await.clone();
                if authoritative_client_ids.is_empty() {
                    authoritative_client_ids.insert("primary".to_string());
                }
                Ok(crate::ports::DownloadClientSnapshotOutcome {
                    items: queue_items,
                    authoritative_client_ids,
                    saturated_activity_windows: self
                        .snapshot_saturated_activity_windows
                        .lock()
                        .await
                        .clone(),
                    any_client_read_succeeded: true,
                    ..Default::default()
                })
            }
            (Ok(items), Err(_)) | (Err(_), Ok(items)) => {
                Ok(crate::ports::DownloadClientSnapshotOutcome {
                    items,
                    any_client_read_succeeded: true,
                    ..Default::default()
                })
            }
            (Err(error), Err(_)) => Err(error),
        }
    }

    async fn list_recent_activity_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.recent_activity_for_title_calls
            .lock()
            .await
            .push((title_id.to_string(), limit));
        Ok(self
            .history_items
            .lock()
            .await
            .iter()
            .take(limit)
            .cloned()
            .collect())
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        *self.completed_download_calls.lock().await += 1;
        Ok(self.completed_downloads.lock().await.clone())
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.recent_completed_download_calls
            .lock()
            .await
            .push(limit);
        let items = match self.recent_completed_downloads.lock().await.clone() {
            Some(items) => items,
            None => self.completed_downloads.lock().await.clone(),
        };
        Ok(items.into_iter().take(limit).collect())
    }

    async fn get_cleanup_payload_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        item_id: &str,
    ) -> AppResult<Option<crate::DownloadCleanupPayload>> {
        *self.cleanup_payload_lookups.lock().await += 1;
        if let Some(error) = self.cleanup_payload_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        if let Some(payload) = self.cleanup_payloads.lock().await.get(item_id).cloned() {
            return Ok(Some(payload));
        }
        Ok(self
            .get_completed_download_for_source(client_id, client_type, item_id)
            .await?
            .map(|download| crate::DownloadCleanupPayload {
                download,
                native_delete_paths: Vec::new(),
            }))
    }

    async fn get_completed_download_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        self.targeted_completed_download_calls
            .lock()
            .await
            .push(download_client_item_id.to_string());
        if let Some(found) = self
            .targeted_completed_downloads
            .lock()
            .await
            .get(download_client_item_id)
        {
            return Ok(Some(found.clone()));
        }
        let items = match self.recent_completed_downloads.lock().await.clone() {
            Some(items) => items,
            None => self.completed_downloads.lock().await.clone(),
        };
        Ok(items
            .into_iter()
            .find(|item| item.download_client_item_id == download_client_item_id))
    }

    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.record_delete(None, None, id, is_history, remove_data)
            .await
    }

    async fn delete_queue_item_for_client_id(
        &self,
        client_id: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.record_delete(Some(client_id), None, id, is_history, remove_data)
            .await
    }

    async fn delete_queue_item_for_client(
        &self,
        client_type: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.record_delete(None, Some(client_type), id, is_history, remove_data)
            .await
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        if let Some(error) = self.pause_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        if let Some(reason) = *self.pause_refusal.lock().await {
            return Err(AppError::validation_refused(
                reason,
                "this client cannot pause the entry",
            ));
        }
        self.paused_requests
            .lock()
            .await
            .push((None, id.to_string()));
        Ok(())
    }

    async fn pause_queue_item_for_client(&self, client_id: &str, id: &str) -> AppResult<()> {
        if let Some(error) = self.pause_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        if let Some(reason) = *self.pause_refusal.lock().await {
            return Err(AppError::validation_refused(
                reason,
                "this client cannot pause the entry",
            ));
        }
        self.paused_requests
            .lock()
            .await
            .push((Some(client_id.to_string()), id.to_string()));
        Ok(())
    }

    async fn get_client_status_for_client_id(
        &self,
        _client_id: &str,
    ) -> AppResult<crate::DownloadClientStatus> {
        self.client_status.lock().await.clone().ok_or_else(|| {
            AppError::Repository("client status was not configured for this test".to_string())
        })
    }
}

#[derive(Default)]
pub(super) struct TrackingDownloadQueueCommandRepo {
    pub(super) queued: Arc<Mutex<Vec<DownloadQueueCommandRecord>>>,
    pub(super) recovered_count: Arc<Mutex<u64>>,
    pub(super) recover_calls: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) list_pending_calls: Arc<std::sync::atomic::AtomicUsize>,
    /// Signalled whenever a command's status changes, so tests wait on the
    /// transition instead of polling.
    status_changed: Arc<tokio::sync::Notify>,
}

impl TrackingDownloadQueueCommandRepo {
    /// Resolve once the command reaches `Completed`. Callers bound this with a
    /// deadline; a command that never completes fails the test there.
    pub(super) async fn wait_completed(&self, id: &str) -> DownloadQueueCommandRecord {
        loop {
            // Register before checking, so a transition between the check and
            // the await still wakes this waiter.
            let notified = self.status_changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if let Some(record) = self.get(id).await
                && record.status == scryer_domain::DownloadQueueDeleteStatus::Completed
            {
                return record;
            }
            notified.await;
        }
    }

    pub(super) async fn seed_pending(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        is_history: bool,
    ) -> String {
        let id = format!("delete-command-{download_client_item_id}");
        self.queued.lock().await.push(DownloadQueueCommandRecord {
            id: id.clone(),
            action: scryer_domain::DownloadQueueCommandAction::Delete,
            canonical_download_id: None,
            client_id: client_id.map(str::to_string),
            client_type: client_type.to_string(),
            download_client_item_id: download_client_item_id.to_string(),
            is_history,
            remove_data: false,
            status: scryer_domain::DownloadQueueDeleteStatus::Queued,
            error_text: None,
            requested_by_user_id: Some("admin".to_string()),
            started_at: None,
            finished_at: None,
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        });
        id
    }

    pub(super) async fn get(&self, id: &str) -> Option<DownloadQueueCommandRecord> {
        self.queued
            .lock()
            .await
            .iter()
            .find(|record| record.id == id)
            .cloned()
    }
}

#[async_trait]
impl DownloadQueueCommandRepository for TrackingDownloadQueueCommandRepo {
    async fn queue_delete_command(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        is_history: bool,
        remove_data: bool,
        requested_by_user_id: Option<&str>,
    ) -> AppResult<DownloadQueueCommandRecord> {
        let id = self
            .seed_pending(client_id, client_type, download_client_item_id, is_history)
            .await;
        let mut queued = self.queued.lock().await;
        let record = queued
            .iter_mut()
            .find(|record| record.id == id)
            .expect("seeded queued delete command");
        record.requested_by_user_id = requested_by_user_id.map(str::to_string);
        record.remove_data |= remove_data;
        Ok(record.clone())
    }

    async fn queue_delete_command_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        is_history: bool,
        remove_data: bool,
        requested_by_user_id: Option<&str>,
    ) -> AppResult<DownloadQueueCommandRecord> {
        let id = self
            .seed_pending(client_id, client_type, download_client_item_id, is_history)
            .await;
        let mut queued = self.queued.lock().await;
        let record = queued
            .iter_mut()
            .find(|record| record.id == id)
            .expect("seeded queued delete command");
        record.canonical_download_id = canonical_download_id.copied();
        record.requested_by_user_id = requested_by_user_id.map(str::to_string);
        record.remove_data |= remove_data;
        Ok(record.clone())
    }

    async fn recover_stale_running_delete_commands(&self, _stale_seconds: i64) -> AppResult<u64> {
        self.recover_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(*self.recovered_count.lock().await)
    }

    async fn list_pending_delete_commands(&self) -> AppResult<Vec<DownloadQueueCommandRecord>> {
        self.list_pending_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .queued
            .lock()
            .await
            .iter()
            .filter(|record| record.status == scryer_domain::DownloadQueueDeleteStatus::Queued)
            .cloned()
            .collect())
    }

    async fn mark_delete_command_running(&self, id: &str) -> AppResult<()> {
        let mut queued = self.queued.lock().await;
        let record = queued
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or_else(|| AppError::NotFound(format!("queued delete {}", id)))?;
        record.status = scryer_domain::DownloadQueueDeleteStatus::Running;
        record.started_at = Some(Utc::now().to_rfc3339());
        record.updated_at = Utc::now().to_rfc3339();
        drop(queued);
        self.status_changed.notify_waiters();
        Ok(())
    }

    async fn mark_delete_command_completed(&self, id: &str) -> AppResult<()> {
        let mut queued = self.queued.lock().await;
        let record = queued
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or_else(|| AppError::NotFound(format!("queued delete {}", id)))?;
        record.status = scryer_domain::DownloadQueueDeleteStatus::Completed;
        record.finished_at = Some(Utc::now().to_rfc3339());
        record.updated_at = Utc::now().to_rfc3339();
        drop(queued);
        self.status_changed.notify_waiters();
        Ok(())
    }

    async fn mark_delete_command_failed(
        &self,
        id: &str,
        error_text: Option<&str>,
    ) -> AppResult<()> {
        let mut queued = self.queued.lock().await;
        let record = queued
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or_else(|| AppError::NotFound(format!("queued delete {}", id)))?;
        record.status = scryer_domain::DownloadQueueDeleteStatus::Failed;
        record.error_text = error_text.map(str::to_string);
        record.finished_at = Some(Utc::now().to_rfc3339());
        record.updated_at = Utc::now().to_rfc3339();
        drop(queued);
        self.status_changed.notify_waiters();
        Ok(())
    }

    async fn list_latest_delete_commands_for_sources(
        &self,
        sources: &[(Option<String>, String, String, bool)],
        completed_only: bool,
    ) -> AppResult<Vec<DownloadQueueCommandRecord>> {
        let queued = self.queued.lock().await;
        Ok(sources
            .iter()
            .filter_map(|(client_id, client_type, item_id, is_history)| {
                queued
                    .iter()
                    .rev()
                    .find(|record| {
                        (!completed_only
                            || record.status == scryer_domain::DownloadQueueDeleteStatus::Completed)
                            && record.client_id.as_deref() == client_id.as_deref()
                            && record.client_type == *client_type
                            && record.download_client_item_id == *item_id
                            && record.is_history == *is_history
                    })
                    .cloned()
            })
            .collect())
    }
}
