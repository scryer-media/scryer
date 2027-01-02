use std::sync::atomic::AtomicBool;

use super::*;

#[cfg(test)]
mod fixture_reasons {
    crate::reason_codes! {
        /// A reason another crate defines, or one only these tests know.
        pub(super) enum FixtureReason {
            /// The one refusal the fixture answers with.
            DiscDownloadKept => "WORKFLOW_DISC_DOWNLOAD_KEPT",
        }
    }
}

#[derive(Default)]
pub(super) struct MockUserRepo {
    pub(super) store: Arc<Mutex<Vec<User>>>,
    /// Each user's own permission set, as the access store keeps it.
    pub(super) permission_sets: Arc<Mutex<HashMap<String, scryer_domain::PermissionSet>>>,
    /// How many times each user's permissions were read: one per
    /// authorization load.
    pub(super) permission_reads: Arc<std::sync::Mutex<HashMap<String, usize>>>,
    pub(super) auth_session_versions: Arc<Mutex<HashMap<String, String>>>,
    pub(super) get_by_id_calls: Arc<AtomicUsize>,
    pub(super) list_all_calls: Arc<AtomicUsize>,
    pause_next_own_password_update: Arc<Mutex<bool>>,
    own_password_update_reached: Arc<Notify>,
    resume_own_password_update: Arc<Notify>,
}

impl MockUserRepo {
    pub(super) fn get_by_id_call_count(&self) -> usize {
        self.get_by_id_calls.load(Ordering::SeqCst)
    }

    pub(super) fn list_all_call_count(&self) -> usize {
        self.list_all_calls.load(Ordering::SeqCst)
    }

    pub(super) async fn pause_next_own_password_update(&self) {
        *self.pause_next_own_password_update.lock().await = true;
    }

    pub(super) async fn wait_for_own_password_update(&self) {
        self.own_password_update_reached.notified().await;
    }

    pub(super) fn resume_own_password_update(&self) {
        self.resume_own_password_update.notify_one();
    }
}

#[derive(Default, Clone)]
pub(super) struct CopyingFileImporter;

pub(super) fn test_import_source_snapshot(
    path: &Path,
) -> AppResult<scryer_domain::ImportSourceSnapshot> {
    let metadata = std::fs::metadata(path).map_err(|err| {
        AppError::Repository(format!(
            "failed to stat import source {}: {err}",
            path.display()
        ))
    })?;
    let bytes = std::fs::read(path).map_err(|err| {
        AppError::Repository(format!(
            "failed to read import source {}: {err}",
            path.display()
        ))
    })?;

    Ok(scryer_domain::ImportSourceSnapshot {
        identity: scryer_domain::ImportSourceIdentity {
            file: scryer_domain::ImportFileIdentity {
                len: metadata.len(),
                modified: metadata.modified().ok(),
                // File numbers are never compared; the importer writes zero.
                #[cfg(unix)]
                dev: 0,
                #[cfg(unix)]
                ino: 0,
            },
            kind: scryer_domain::ImportSourceIdentityKind::Regular,
        },
        proof: scryer_domain::ImportContentProof {
            size_bytes: metadata.len(),
            sample_bytes: bytes.len() as u64,
            sample_blake3: blake3::hash(&bytes).to_hex().to_string(),
        },
    })
}

#[async_trait]
impl FileImporter for CopyingFileImporter {
    async fn snapshot_import_source(
        &self,
        source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot> {
        test_import_source_snapshot(source)
    }

    async fn import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        let actual = test_import_source_snapshot(source)?;
        if let Some(expected_source) = expected_source {
            // As the importer: the source must still be of the gate's kind
            // and hold the gate's content sample. Its length, times and
            // numbers do not decide.
            let same_source = actual.identity.kind == expected_source.identity.kind
                && actual.proof == expected_source.proof;
            if !same_source {
                return Err(AppError::Repository(format!(
                    "import source changed after validation: {}",
                    source.display()
                )));
            }
        }

        // As the real importer: a file already at the destination is adopted
        // when it holds the source's content and refused, both kept, when it
        // does not. A kept source's adopted pair leaves open whether the two
        // names are one file, for the download's cleanup to settle; a move
        // adopts with the source's removal guarded by the adopted mark.
        if let Ok(existing) = std::fs::read(dest) {
            let source_bytes = std::fs::read(source).map_err(|err| {
                AppError::Repository(format!(
                    "failed to read import source {}: {err}",
                    source.display()
                ))
            })?;
            if existing != source_bytes {
                return Err(AppError::ManualReconciliationRefused {
                    message: format!(
                        "import destination appeared with different content: {}",
                        dest.display()
                    ),
                    reason: crate::ImportReason::DestinationContentDiffers.code(),
                    facts: Vec::new(),
                });
            }
            let moving = mode == scryer_domain::ImportMode::Move;
            let source_cleanup = if moving {
                let adopted = crate::disk::Disk::process()
                    .fingerprint_blocking(dest)
                    .map_err(|_| {
                        AppError::Repository(format!(
                            "failed to read import destination {}",
                            dest.display()
                        ))
                    })?;
                Some(scryer_domain::ImportSourceCleanupGuard {
                    source_path: source.to_path_buf(),
                    dest_path: dest.to_path_buf(),
                    size_bytes: existing.len() as u64,
                    source_identity: actual.identity.clone(),
                    source_proof: None,
                    dest_proof: None,
                    depth: Some(scryer_domain::VerificationDepth::Quick),
                    adopted_destination_mark: Some(adopted.to_stored()),
                })
            } else {
                None
            };
            return Ok(scryer_domain::ImportFileResult {
                strategy: if moving {
                    scryer_domain::ImportStrategy::Move
                } else {
                    scryer_domain::ImportStrategy::Copy
                },
                source_path: source.to_path_buf(),
                dest_path: dest.to_path_buf(),
                size_bytes: existing.len() as u64,
                destination_disposition:
                    scryer_domain::ImportDestinationDisposition::AlreadyPresent,
                source_disposition: scryer_domain::ImportSourceDisposition::Retained,
                source_cleanup,
                verification: None,
                library_file_unsettled: !moving,
                link_fallback: None,
            });
        }

        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|err| {
                AppError::Repository(format!(
                    "failed to create import destination {}: {err}",
                    parent.display()
                ))
            })?;
        }

        let strategy = match mode {
            scryer_domain::ImportMode::HardlinkOrCopy => {
                if tokio::fs::hard_link(source, dest).await.is_ok() {
                    scryer_domain::ImportStrategy::HardLink
                } else {
                    tokio::fs::copy(source, dest).await.map_err(|err| {
                        AppError::Repository(format!(
                            "failed to copy import source {} to {}: {err}",
                            source.display(),
                            dest.display()
                        ))
                    })?;
                    scryer_domain::ImportStrategy::Copy
                }
            }
            scryer_domain::ImportMode::Move => {
                tokio::fs::rename(source, dest).await.map_err(|err| {
                    AppError::Repository(format!(
                        "failed to move import source {} to {}: {err}",
                        source.display(),
                        dest.display()
                    ))
                })?;
                scryer_domain::ImportStrategy::Move
            }
        };
        let size_bytes = std::fs::metadata(dest).map_or_default(|metadata| metadata.len());

        Ok(scryer_domain::ImportFileResult {
            strategy,
            source_path: source.to_path_buf(),
            dest_path: dest.to_path_buf(),
            size_bytes,
            destination_disposition: scryer_domain::ImportDestinationDisposition::Created,
            source_disposition: scryer_domain::ImportSourceDisposition::Retained,
            source_cleanup: None,
            verification: None,
            library_file_unsettled: false,
            link_fallback: None,
        })
    }

    async fn remove_import_source_after_verified_import(
        &self,
        _guard: scryer_domain::ImportSourceCleanupGuard,
        _final_dest_path: &Path,
    ) -> AppResult<()> {
        Ok(())
    }
}

/// [`CopyingFileImporter`] that also reports transfer progress the way the
/// real importer does (copying 0 → total, then finalizing), so tests can
/// observe what an import path writes onto its import record.
#[cfg(feature = "runtime-media-analysis")]
pub(super) struct ProgressReportingFileImporter;

#[cfg(feature = "runtime-media-analysis")]
#[async_trait]
impl FileImporter for ProgressReportingFileImporter {
    async fn snapshot_import_source(
        &self,
        source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot> {
        CopyingFileImporter.snapshot_import_source(source).await
    }

    async fn import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        CopyingFileImporter
            .import_file(source, dest, mode, expected_source)
            .await
    }

    async fn import_file_with_progress_and_permissions(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        progress: Option<crate::ImportFileTransferProgressSender>,
        _permissions: &crate::ImportFilePermissions,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        let total_bytes = std::fs::metadata(source).map_or_default(|metadata| metadata.len());
        if let Some(progress) = progress.as_ref() {
            for (phase, bytes) in [
                (scryer_domain::ImportTransferPhase::Copying, 0),
                (scryer_domain::ImportTransferPhase::Copying, total_bytes),
                (scryer_domain::ImportTransferPhase::Finalizing, total_bytes),
            ] {
                let _ = progress.send(crate::ImportFileTransferProgress {
                    phase,
                    bytes,
                    total_bytes,
                });
            }
        }
        self.import_file(source, dest, mode, expected_source).await
    }

    async fn remove_import_source_after_verified_import(
        &self,
        _guard: scryer_domain::ImportSourceCleanupGuard,
        _final_dest_path: &Path,
    ) -> AppResult<()> {
        Ok(())
    }
}

#[derive(Default, Clone)]
pub(crate) struct MockMediaFileRepo {
    pub(super) score_evaluations: Arc<Mutex<HashMap<String, crate::FileScoreEvaluation>>>,
    pub(super) store: Arc<Mutex<Vec<TitleMediaFile>>>,
    /// The volume each file was last seen alive on, by file id.
    pub(super) link_volumes: Arc<Mutex<HashMap<String, String>>>,
    /// Titles in a library with the full-hash backfill off: the SQL queue
    /// joins them out, so the double leaves them out too.
    pub(super) full_hash_off_title_ids: Arc<Mutex<std::collections::HashSet<String>>>,
    pub(super) pending_analysis_ids: Arc<Mutex<Vec<String>>>,
    pub(super) analysis_attempts: Arc<Mutex<Vec<(String, MediaFileAnalysis)>>>,
    pub(super) delete_media_file_error: Arc<Mutex<Option<String>>>,
    pub(super) fail_verified_scan_insert: Arc<AtomicBool>,
    /// Stands in for a store failure while replacing a file's episode links.
    pub(super) replace_file_episode_links_error: Arc<Mutex<Option<String>>>,
    /// Stands in for a store failure while listing a title's media files.
    pub(super) list_media_files_for_title_error: Arc<Mutex<Option<String>>>,
    /// Stands in for a store failure while looking a media file up by path.
    pub(super) get_media_file_by_path_error: Arc<Mutex<Option<String>>>,
    /// Stands in for a store failure while listing the live files of episodes.
    pub(super) list_live_media_files_for_episode_ids_error: Arc<Mutex<Option<String>>>,
    /// Optional bridge for the background acquisition cursor: when set, the
    /// derived missing-target sweep reads the seeded acquisition-state rows so a
    /// mock-backed store still yields targets for `run_background_acquisition_cycle_once`.
    /// Left `None` for stores that manage their own media files directly.
    pub(super) missing_scope_source: Option<Arc<super::TrackingAcquisitionScopeStateRepo>>,
    /// Catalog candidates independent of workflow status, as returned by SQL.
    pub(super) missing_scope_candidates_override: Option<MissingScopeCandidates>,
    /// The catalog the seeded scopes belong to — used to resolve each scope's
    /// real facet (movie/series/anime) for the derived target, since the thinned
    /// state row does not carry it.
    pub(super) missing_scope_titles: Option<Arc<super::MockTitleRepo>>,
    /// How many catalog-wide missing-scope sweeps ran. The real sweep is an
    /// anti-join over every monitored episode, so a scheduled cycle that cannot
    /// act on the result must not take one.
    pub(super) missing_scope_sweeps: Arc<std::sync::atomic::AtomicUsize>,
    /// Title-wide and episode-scoped file reads, for read-budget tests.
    pub(super) title_file_reads: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) primary_cutoff_reads: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) scoped_file_reads: Arc<std::sync::atomic::AtomicUsize>,
    /// How many single-file lookups by id ran.
    pub(super) file_id_reads: Arc<std::sync::atomic::AtomicUsize>,
    /// Runs on the store before each single-file lookup by id, so a test can
    /// change the catalog between two steps of one pass.
    #[allow(clippy::type_complexity)]
    pub(super) before_file_id_read:
        Arc<std::sync::Mutex<Option<Box<dyn Fn(&str, &mut Vec<TitleMediaFile>) + Send + Sync>>>>,
    /// Each file's title-wide role, as `media_files.role` holds it. Episode
    /// elections change only the per-link role (`role` on the link rows in
    /// `store`), the way the real store changes only `file_episode_map`, so
    /// an election's losing file keeps this role.
    pub(super) title_roles: Arc<Mutex<std::collections::HashMap<String, crate::MediaFileRole>>>,
    /// Return episode-scoped file rows, and a file read by id, with no
    /// `episode_id`, as the SQL store projects them (`NULL AS episode_id`):
    /// the links are only in `episode_ids` and the file's link rows. Off by
    /// default for fixtures written before this switch.
    pub(super) scoped_rows_without_episode_id: bool,
    /// Stands in for a store failure while writing several file paths at once.
    pub(super) grouped_path_write_error: Arc<Mutex<Option<String>>>,
    /// How many grouped path writes were attempted.
    pub(super) grouped_path_writes: Arc<std::sync::atomic::AtomicUsize>,
    /// Each placed transcode's record, by file id, as its source row keeps it.
    pub(super) transcode_records:
        Arc<Mutex<HashMap<String, crate::transcoding::record::TranscodeRecord>>>,
    /// Stands in for a store failure while recording what a file was made from.
    pub(super) record_media_file_source_error: Arc<Mutex<Option<String>>>,
}

impl MockMediaFileRepo {
    pub(super) async fn fail_delete_media_file(&self, message: &str) {
        *self.delete_media_file_error.lock().await = Some(message.to_string());
    }

    pub(super) async fn fail_replace_file_episode_links(&self, message: &str) {
        *self.replace_file_episode_links_error.lock().await = Some(message.to_string());
    }

    pub(super) async fn fail_list_media_files_for_title(&self, message: &str) {
        *self.list_media_files_for_title_error.lock().await = Some(message.to_string());
    }

    pub(crate) async fn fail_get_media_file_by_path(&self, message: &str) {
        *self.get_media_file_by_path_error.lock().await = Some(message.to_string());
    }

    /// Add one more episode link to a tracked file. The store keeps one row
    /// per link, the way the title listing returns them, so a file spanning
    /// several episodes is several rows sharing one id.
    pub(super) async fn link_additional_episode(&self, file_id: &str, episode_id: &str) {
        let mut list = self.store.lock().await;
        let template = list
            .iter()
            .find(|entry| entry.id == file_id)
            .cloned()
            .expect("tracked file");
        if !list
            .iter()
            .any(|entry| entry.id == file_id && entry.episode_id.as_deref() == Some(episode_id))
        {
            list.push(TitleMediaFile {
                episode_id: Some(episode_id.to_string()),
                ..template
            });
        }
    }

    /// Every episode a tracked file is linked to, sorted.
    pub(super) async fn linked_episode_ids(&self, file_id: &str) -> Vec<String> {
        let mut ids = self
            .store
            .lock()
            .await
            .iter()
            .filter(|entry| entry.id == file_id)
            .filter_map(|entry| entry.episode_id.clone())
            .collect::<Vec<_>>();
        ids.sort();
        ids.dedup();
        ids
    }

    /// Wire the seeded wanted-state store (and its catalog) as the missing-target
    /// source so the convergence cursor sees each monitored, fileless scope as a
    /// target with its correct facet.
    pub(super) fn with_missing_scope_source(
        source: Arc<super::TrackingAcquisitionScopeStateRepo>,
        titles: Arc<super::MockTitleRepo>,
    ) -> Self {
        Self {
            store: Arc::new(Mutex::new(Vec::new())),
            missing_scope_source: Some(source),
            missing_scope_titles: Some(titles),
            ..Default::default()
        }
    }
}

fn mock_media_file(id: String, input: &InsertMediaFileInput) -> TitleMediaFile {
    TitleMediaFile {
        analysis_details: Default::default(),
        analysis_attempt: None,
        analysis_attempt_of_this_source: false,
        id,
        title_id: input.title_id.clone(),
        episode_id: None,
        series_movie_link_ids: Vec::new(),
        role: input.role,
        profile_slot: input.profile_slot.clone(),
        file_path: input.file_path.clone(),
        size_bytes: input.size_bytes,
        announced_size_bytes: input.announced_size_bytes,
        source_signature_scheme: input.source_signature_scheme.clone(),
        source_signature_value: input.source_signature_value.clone(),
        content_hashes: None,
        quality_label: input.quality_label.clone(),
        scan_status: crate::MediaFileScanStatus::Pending,
        created_at: Utc::now().to_rfc3339(),
        video_codec: None,
        video_width: None,
        video_height: None,
        video_bitrate_kbps: None,
        video_bit_depth: None,
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: None,
        audio_profile: None,
        audio_channels: None,
        audio_bitrate_kbps: None,
        audio_languages: Vec::new(),
        audio_streams: Vec::new(),
        subtitle_languages: Vec::new(),
        subtitle_codecs: Vec::new(),
        subtitle_streams: Vec::new(),
        has_multiaudio: false,
        duration_seconds: None,
        num_chapters: None,
        container_format: None,
        scene_name: input.scene_name.clone(),
        release_group: input.release_group.clone(),
        source_type: input.source_type.clone(),
        resolution: input.resolution.clone(),
        video_codec_parsed: input.video_codec_parsed,
        audio_codec_parsed: input.audio_codec_parsed.clone(),
        audio_channels_parsed: input.audio_channels_parsed.clone(),
        acquisition_score: input.acquisition_score,
        scoring_log: input.scoring_log.clone(),
        indexer_source: input.indexer_source.clone(),
        grabbed_release_title: input.grabbed_release_title.clone(),
        grabbed_at: input.grabbed_at.clone(),
        edition: input.edition.clone(),
        original_file_path: input.original_file_path.clone(),
        release_hash: input.release_hash.clone(),
        release_listing_json: input.release_listing_json.clone(),
        arr_file_evidence: input.arr_file_evidence.clone(),
        source: None,
    }
    .with_arr_media_fallback()
}

#[async_trait]
impl MediaFileRepository for MockMediaFileRepo {
    async fn media_file_link_volumes(
        &self,
        file_ids: &[String],
    ) -> AppResult<HashMap<String, String>> {
        let volumes = self.link_volumes.lock().await;
        Ok(file_ids
            .iter()
            .filter_map(|id| Some((id.clone(), volumes.get(id)?.clone())))
            .collect())
    }

    async fn record_media_file_link_volumes(&self, volumes: &[(String, String)]) -> AppResult<()> {
        self.link_volumes
            .lock()
            .await
            .extend(volumes.iter().cloned());
        Ok(())
    }

    async fn get_score_evaluation(
        &self,
        file_id: &str,
    ) -> AppResult<Option<crate::FileScoreEvaluation>> {
        Ok(self.score_evaluations.lock().await.get(file_id).cloned())
    }

    async fn save_score_evaluation(
        &self,
        file_id: &str,
        title_id: &str,
        evaluation: &crate::FileScoreEvaluation,
    ) -> AppResult<()> {
        if !self
            .store
            .lock()
            .await
            .iter()
            .any(|file| file.id == file_id && file.title_id == title_id)
        {
            return Err(AppError::NotFound("media file".into()));
        }
        self.score_evaluations
            .lock()
            .await
            .insert(file_id.into(), evaluation.clone());
        Ok(())
    }

    async fn insert_media_file(&self, input: &InsertMediaFileInput) -> AppResult<String> {
        let id = Id::new().0;
        self.store
            .lock()
            .await
            .push(mock_media_file(id.clone(), input));
        self.title_roles.lock().await.insert(id.clone(), input.role);
        Ok(id)
    }

    async fn insert_scanned_media_file_if_missing(
        &self,
        input: &InsertMediaFileInput,
        verified_episode_ids: &[String],
    ) -> AppResult<Option<String>> {
        let mut files = self.store.lock().await;
        if files.iter().any(|file| file.file_path == input.file_path) {
            return Ok(None);
        }
        if input.arr_file_evidence.is_some()
            && self.fail_verified_scan_insert.load(Ordering::SeqCst)
        {
            return Err(AppError::Repository(
                "injected verified scan insert failure".into(),
            ));
        }
        let id = Id::new().0;
        let file = mock_media_file(id.clone(), input);
        if verified_episode_ids.is_empty() {
            files.push(file);
        } else {
            files.extend(
                verified_episode_ids
                    .iter()
                    .map(|episode_id| TitleMediaFile {
                        episode_id: Some(episode_id.clone()),
                        role: crate::MediaFileRole::Additional,
                        ..file.clone()
                    }),
            );
        }
        drop(files);
        self.title_roles.lock().await.insert(id.clone(), input.role);
        Ok(Some(id))
    }

    async fn attach_release_to_scanned_media_file(
        &self,
        file_id: &str,
        release: &InsertMediaFileInput,
    ) -> AppResult<bool> {
        let mut written = false;
        for file in self.store.lock().await.iter_mut().filter(|file| {
            file.id == file_id
                && file.title_id == release.title_id
                && file.file_path == release.file_path
                && file.size_bytes == release.size_bytes
                && file.profile_slot == release.profile_slot
                && file.acquisition_score.is_none()
                && file.grabbed_release_title.is_none()
                && file.release_listing_json.is_none()
        }) {
            file.acquisition_score = release.acquisition_score;
            file.scoring_log.clone_from(&release.scoring_log);
            file.scene_name.clone_from(&release.scene_name);
            file.release_group.clone_from(&release.release_group);
            file.grabbed_release_title
                .clone_from(&release.grabbed_release_title);
            file.release_listing_json
                .clone_from(&release.release_listing_json);
            written = true;
        }
        Ok(written)
    }

    async fn claim_import_destination(
        &self,
        input: &InsertMediaFileInput,
        associations: &MediaFileAssociations,
        hashes: Option<&crate::location::model::PersistedContentHashes>,
    ) -> AppResult<crate::ClaimedMediaFile> {
        // Like the store, what the file was made from is written with the
        // row, and a failure writes neither.
        if input.produced_from.is_some()
            && let Some(message) = self.record_media_file_source_error.lock().await.clone()
        {
            return Err(AppError::Repository(message));
        }
        let produced_from = |existing: Option<&TitleMediaFile>| {
            existing.and_then(|file| file.source.clone()).or_else(|| {
                input
                    .produced_from
                    .as_ref()
                    .map(|source| Box::new(source.facts.clone()))
            })
        };
        let mut files = self.store.lock().await;
        if let Some(existing) = files
            .iter_mut()
            .find(|file| file.file_path == input.file_path)
        {
            let episode_matches = existing
                .episode_id
                .as_ref()
                .is_none_or(|id| associations.episode_ids.contains(id));
            let links_match = existing
                .series_movie_link_ids
                .iter()
                .all(|id| associations.series_movie_link_ids.contains(id));
            let has_associations =
                existing.episode_id.is_some() || !existing.series_movie_link_ids.is_empty();
            let provenance_matches =
                has_associations || existing.original_file_path == input.original_file_path;
            if existing.title_id != input.title_id
                || !episode_matches
                || !links_match
                || !provenance_matches
            {
                return Err(AppError::ManualReconciliationRequired(format!(
                    "destination {} belongs to another import target",
                    input.file_path
                )));
            }
            if existing.episode_id.is_none() {
                existing.episode_id = associations.episode_ids.first().cloned();
            }
            for link_id in &associations.series_movie_link_ids {
                if !existing.series_movie_link_ids.contains(link_id) {
                    existing.series_movie_link_ids.push(link_id.clone());
                }
            }
            if input.release_listing_json.is_some() {
                existing.release_listing_json = input.release_listing_json.clone();
            }
            // Like the store: the row takes the input's size and signature,
            // and keeps its hash only when both are unchanged.
            let unchanged = existing.size_bytes == input.size_bytes
                && input.source_signature_value.is_some()
                && existing.source_signature_scheme == input.source_signature_scheme
                && existing.source_signature_value == input.source_signature_value;
            if !unchanged {
                existing.content_hashes = None;
            }
            existing.size_bytes = input.size_bytes;
            existing.source_signature_scheme = input.source_signature_scheme.clone();
            existing.source_signature_value = input.source_signature_value.clone();
            if let Some(hashes) = hashes {
                existing.content_hashes = Some(hashes.clone());
            }
            existing.source = produced_from(Some(&*existing));
            return Ok(crate::ClaimedMediaFile {
                media_file_id: existing.id.clone(),
                disposition: crate::MediaFileCatalogDisposition::Reused,
            });
        }

        let id = Id::new().0;
        let mut file = mock_media_file(id.clone(), input);
        file.episode_id = associations.episode_ids.first().cloned();
        file.series_movie_link_ids = associations.series_movie_link_ids.clone();
        file.content_hashes = hashes.cloned();
        file.source = produced_from(None);
        // Like the store, every episode is linked: one row per link, the way
        // the title listing returns a file spanning several episodes.
        let further_links = associations
            .episode_ids
            .iter()
            .skip(1)
            .map(|episode_id| TitleMediaFile {
                episode_id: Some(episode_id.clone()),
                ..file.clone()
            })
            .collect::<Vec<_>>();
        files.push(file);
        files.extend(further_links);
        self.title_roles.lock().await.insert(id.clone(), input.role);
        if let Some(record) = input
            .produced_from
            .as_ref()
            .and_then(|source| source.transcode_record.as_deref())
        {
            self.transcode_records
                .lock()
                .await
                .insert(id.clone(), record.clone());
        }
        Ok(crate::ClaimedMediaFile {
            media_file_id: id,
            disposition: crate::MediaFileCatalogDisposition::Created,
        })
    }

    /// Like the store, a new link row starts Additional (the column default);
    /// it never inherits the file's title role. An existing link is left alone.
    async fn link_file_to_episode(&self, file_id: &str, episode_id: &str) -> AppResult<()> {
        let mut list = self.store.lock().await;
        if list
            .iter()
            .any(|entry| entry.id == file_id && entry.episode_id.as_deref() == Some(episode_id))
        {
            return Ok(());
        }
        if let Some(entry) = list
            .iter_mut()
            .find(|entry| entry.id == file_id && entry.episode_id.is_none())
        {
            entry.episode_id = Some(episode_id.to_string());
            entry.role = crate::MediaFileRole::Additional;
            return Ok(());
        }
        let template = list
            .iter()
            .find(|entry| entry.id == file_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("media file {}", file_id)))?;
        list.push(TitleMediaFile {
            episode_id: Some(episode_id.to_string()),
            role: crate::MediaFileRole::Additional,
            ..template
        });
        Ok(())
    }

    async fn replace_file_episode_links(
        &self,
        file_id: &str,
        expected_episode_ids: &[String],
        episode_ids: &[String],
    ) -> AppResult<crate::EpisodeLinkReplacement> {
        if let Some(message) = self.replace_file_episode_links_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        let sorted = |ids: &[String]| {
            let mut ids = ids.to_vec();
            ids.sort();
            ids.dedup();
            ids
        };
        // One row per link, like the store's title listing.
        let mut list = self.store.lock().await;
        let rows = list
            .iter()
            .filter(|entry| entry.id == file_id)
            .cloned()
            .collect::<Vec<_>>();
        let Some(template) = rows.first().cloned() else {
            return Ok(crate::EpisodeLinkReplacement::Skipped);
        };
        let current = sorted(
            &rows
                .iter()
                .filter_map(|entry| entry.episode_id.clone())
                .collect::<Vec<_>>(),
        );
        if template.original_file_path.is_some()
            || rows
                .iter()
                .any(|entry| !entry.series_movie_link_ids.is_empty())
            || current != sorted(expected_episode_ids)
        {
            return Ok(crate::EpisodeLinkReplacement::Skipped);
        }
        let wanted = sorted(episode_ids);
        list.retain(|entry| {
            entry.id != file_id
                || entry
                    .episode_id
                    .as_ref()
                    .is_some_and(|episode_id| wanted.contains(episode_id))
        });
        // New link rows start Additional, as the store's column default does.
        for episode_id in wanted.iter().filter(|id| !current.contains(id)) {
            list.push(TitleMediaFile {
                episode_id: Some(episode_id.clone()),
                role: crate::MediaFileRole::Additional,
                ..template.clone()
            });
        }
        Ok(crate::EpisodeLinkReplacement::Replaced)
    }

    async fn link_file_to_series_movie(
        &self,
        file_id: &str,
        series_movie_link_id: &str,
    ) -> AppResult<()> {
        let mut list = self.store.lock().await;
        let entry = list
            .iter_mut()
            .find(|entry| entry.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("media file {}", file_id)))?;
        if !entry
            .series_movie_link_ids
            .iter()
            .any(|existing| existing == series_movie_link_id)
        {
            entry
                .series_movie_link_ids
                .push(series_movie_link_id.to_string());
        }
        Ok(())
    }

    async fn list_missing_scope_candidates(&self) -> AppResult<MissingScopeCandidates> {
        self.missing_candidates_for_key(&scryer_domain::ProfileSlot::main())
            .await
    }

    async fn list_missing_scope_candidates_for_slot(
        &self,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        follow_linked_movies: bool,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<MissingScopeCandidates> {
        if profile_slot.is_main() {
            return self
                .list_missing_scope_candidates_for_search(
                    title_id,
                    respect_title_monitoring,
                    follow_linked_movies,
                )
                .await;
        }
        let mut candidates = self.missing_candidates_for_key(profile_slot).await?;
        if let Some(title_id) = title_id {
            candidates
                .titles
                .retain(|candidate| candidate.title_id == title_id);
            candidates
                .episodes
                .retain(|candidate| candidate.title_id == title_id);
            candidates
                .series_movie_links
                .retain(|candidate| candidate.title_id == title_id);
        }
        Ok(candidates)
    }

    /// Kept on the row, as the store reads it back with the row; a file
    /// that already has a source keeps it.
    async fn record_media_file_source(&self, source: &crate::MediaFileSource) -> AppResult<bool> {
        if let Some(message) = self.record_media_file_source_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        let mut store = self.store.lock().await;
        let Some(file) = store
            .iter_mut()
            .find(|file| file.id == source.media_file_id)
        else {
            return Ok(false);
        };
        if file.source.is_some() {
            return Ok(false);
        }
        file.source = Some(Box::new(source.facts.clone()));
        if let Some(record) = source.transcode_record.as_deref() {
            self.transcode_records
                .lock()
                .await
                .insert(source.media_file_id.clone(), record.clone());
        }
        Ok(true)
    }

    async fn media_file_transcode_record(
        &self,
        media_file_id: &str,
    ) -> AppResult<Option<crate::transcoding::record::TranscodeRecord>> {
        Ok(self
            .transcode_records
            .lock()
            .await
            .get(media_file_id)
            .cloned())
    }

    async fn list_media_files_for_title(&self, title_id: &str) -> AppResult<Vec<TitleMediaFile>> {
        self.title_file_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(message) = self.list_media_files_for_title_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|entry| entry.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_primary_file_cutoffs_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<crate::MediaFileCutoffSummary>> {
        self.primary_cutoff_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(message) = self.list_media_files_for_title_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .filter(|file| file.title_id == title_id && file.role.is_primary())
            .map(crate::MediaFileCutoffSummary::from)
            .collect())
    }

    async fn list_live_media_files_for_episode_ids(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeScopedMediaFile>> {
        self.scoped_file_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(error) = self
            .list_live_media_files_for_episode_ids_error
            .lock()
            .await
            .clone()
        {
            return Err(AppError::Repository(error));
        }
        let requested = episode_ids
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        // The real store joins the file-episode table and aggregates, so a file
        // spanning two episodes comes back **once** with both ids. Modelling it
        // as one row per link here would let a test pass against a span the
        // product never sees.
        let title_roles = self.title_roles.lock().await.clone();
        // Each link row carries its own episode role, as the real
        // file-episode table does, so the Primary episodes are collected per
        // link rather than copied from the file's first row.
        let mut spans: Vec<(TitleMediaFile, Vec<String>, Vec<String>)> = Vec::new();
        for entry in self.store.lock().await.iter() {
            if entry.title_id != title_id {
                continue;
            }
            let Some(episode_id) = entry.episode_id.clone() else {
                continue;
            };
            let span = match spans
                .iter_mut()
                .position(|(file, _, _)| file.id == entry.id)
            {
                Some(index) => &mut spans[index],
                None => spans.push_mut((entry.clone(), Vec::new(), Vec::new())),
            };
            if !span.1.contains(&episode_id) {
                span.1.push(episode_id.clone());
            }
            if entry.role.is_primary() && !span.2.contains(&episode_id) {
                span.2.push(episode_id);
            }
        }
        Ok(spans
            .into_iter()
            .filter(|(_, episode_ids, _)| {
                episode_ids
                    .iter()
                    .any(|episode_id| requested.contains(episode_id.as_str()))
            })
            .map(|(mut media_file, episode_ids, primary_episode_ids)| {
                if self.scoped_rows_without_episode_id {
                    media_file.episode_id = None;
                }
                let title_role = title_roles
                    .get(&media_file.id)
                    .copied()
                    .unwrap_or(media_file.role);
                EpisodeScopedMediaFile {
                    media_file,
                    title_role,
                    episode_ids,
                    primary_episode_ids,
                }
            })
            .collect())
    }

    async fn list_series_movie_link_ids_with_files_for_title(
        &self,
        _title_id: &str,
    ) -> AppResult<Vec<String>> {
        Ok(vec![])
    }

    async fn list_episode_ids_with_files_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<String>> {
        let mut episode_ids = Vec::new();
        for entry in self.store.lock().await.iter() {
            if entry.title_id == title_id
                && let Some(episode_id) = &entry.episode_id
                && !episode_ids.contains(episode_id)
            {
                episode_ids.push(episode_id.clone());
            }
        }
        Ok(episode_ids)
    }

    async fn list_title_media_size_summaries(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaSizeSummary>> {
        Ok(Vec::new())
    }

    async fn collection_media_size_bytes(
        &self,
        _title_id: &str,
        _ordered_path: &str,
    ) -> AppResult<Option<i64>> {
        Ok(None)
    }

    async fn list_title_quality_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleQualitySummary>> {
        let rank = |value: &str| match value.trim().to_ascii_uppercase().as_str() {
            "4320P" => 0,
            "2160P" => 1,
            "1440P" => 2,
            "1080P" => 3,
            "1080I" => 4,
            "720P" => 5,
            "480P" => 6,
            "360P" => 7,
            _ => 999,
        };

        let store = self.store.lock().await;
        let mut out = Vec::new();
        for title_id in title_ids {
            let mut selected: Option<(i32, String)> = None;
            for entry in store.iter().filter(|entry| &entry.title_id == title_id) {
                let Some(label) = entry.quality_label.as_ref() else {
                    continue;
                };
                let normalized = label.trim().to_ascii_uppercase();
                if normalized.is_empty() {
                    continue;
                }
                let candidate = (rank(&normalized), normalized);
                if selected
                    .as_ref()
                    .is_none_or(|current| candidate.0 > current.0)
                {
                    selected = Some(candidate);
                }
            }
            if let Some((_, quality_tier)) = selected {
                out.push(TitleQualitySummary {
                    title_id: title_id.clone(),
                    quality_tier,
                });
            }
        }

        Ok(out)
    }

    async fn list_title_movie_media_summaries(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<TitleMovieMediaSummary>> {
        Ok(Vec::new())
    }

    async fn list_cutoff_unmet_quality_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<CutoffUnmetQualitySummary>> {
        let store = self.store.lock().await;
        let mut out = Vec::new();
        for title_id in title_ids {
            for entry in store.iter().filter(|entry| &entry.title_id == title_id) {
                let Some(label) = entry.quality_label.as_ref() else {
                    continue;
                };
                let normalized = label.trim().to_ascii_uppercase();
                if normalized.is_empty() {
                    continue;
                }
                out.push(CutoffUnmetQualitySummary {
                    title_id: title_id.clone(),
                    episode_id: entry.episode_id.clone(),
                    season_number: None,
                    episode_number: None,
                    quality_tier: normalized,
                    profile_slot: entry.profile_slot.clone(),
                });
            }
        }

        Ok(out)
    }

    async fn list_title_episode_progress_summaries(
        &self,
        _title_ids: &[String],
        _aired_through: chrono::NaiveDate,
    ) -> AppResult<Vec<TitleEpisodeProgressSummary>> {
        Ok(Vec::new())
    }

    async fn list_collection_episode_progress_summaries(
        &self,
        _title_ids: &[String],
        _aired_through: chrono::NaiveDate,
    ) -> AppResult<Vec<CollectionEpisodeProgressSummary>> {
        Ok(Vec::new())
    }

    async fn list_media_files_needing_analysis(
        &self,
        _library_id: &str,
        revision: u32,
        _retry_before: chrono::DateTime<chrono::Utc>,
        _limit: usize,
    ) -> AppResult<Vec<TitleMediaFile>> {
        let ids = self.pending_analysis_ids.lock().await.clone();
        let rows = self.store.lock().await;
        // Deliberately return duplicate and oversized batches so worker bounds
        // are tested independently from datastore query limits.
        Ok(ids
            .iter()
            .filter_map(|id| {
                rows.iter()
                    .find(|row| row.id == *id && row.analysis_details.revision < revision)
                    .cloned()
            })
            .collect())
    }

    async fn record_media_analysis_attempt(
        &self,
        expected: &TitleMediaFile,
        analysis: &MediaFileAnalysis,
    ) -> AppResult<bool> {
        let mut rows = self.store.lock().await;
        let Some(entry) = rows.iter_mut().find(|row| row.id == expected.id) else {
            return Ok(false);
        };
        if entry.title_id != expected.title_id
            || entry.file_path != expected.file_path
            || entry.size_bytes != expected.size_bytes
            || entry.source_signature_scheme != expected.source_signature_scheme
            || entry.source_signature_value != expected.source_signature_value
            || entry.analysis_details != expected.analysis_details
        {
            return Ok(false);
        }
        entry.analysis_attempt = Some(scryer_media_types::AnalysisAttempt {
            revision: analysis.details.revision,
            attempted_at: Utc::now().to_rfc3339(),
            succeeded: false,
            report: analysis.details.report.clone(),
            disc: None,
        });
        entry.analysis_attempt_of_this_source = true;
        drop(rows);
        self.analysis_attempts
            .lock()
            .await
            .push((expected.id.clone(), analysis.clone()));
        Ok(true)
    }

    async fn update_media_file_analysis_if_unchanged(
        &self,
        expected: &TitleMediaFile,
        analysis: MediaFileAnalysis,
    ) -> AppResult<bool> {
        let mut list = self.store.lock().await;
        let Some(entry) = list.iter_mut().find(|entry| entry.id == expected.id) else {
            return Ok(false);
        };
        if entry.file_path != expected.file_path
            || entry.size_bytes != expected.size_bytes
            || entry.source_signature_scheme != expected.source_signature_scheme
            || entry.source_signature_value != expected.source_signature_value
            || entry.analysis_details != expected.analysis_details
        {
            return Ok(false);
        }
        entry.scan_status = crate::MediaFileScanStatus::Scanned;
        entry.analysis_details = analysis.details;
        entry.audio_profile = analysis.audio_profile;
        entry.video_codec = analysis.video_codec;
        entry.video_width = analysis.video_width;
        entry.video_height = analysis.video_height;
        entry.video_bitrate_kbps = analysis.video_bitrate_kbps;
        entry.video_bit_depth = analysis.video_bit_depth;
        entry.video_hdr_format = analysis.video_hdr_format;
        entry.video_frame_rate = analysis.video_frame_rate;
        entry.video_profile = analysis.video_profile;
        entry.audio_codec = analysis.audio_codec;
        entry.audio_channels = analysis.audio_channels;
        entry.audio_bitrate_kbps = analysis.audio_bitrate_kbps;
        entry.audio_languages = analysis.audio_languages;
        entry.audio_streams = analysis.audio_streams;
        entry.subtitle_languages = analysis.subtitle_languages;
        entry.subtitle_codecs = analysis.subtitle_codecs;
        entry.subtitle_streams = analysis.subtitle_streams;
        entry.has_multiaudio = analysis.has_multiaudio;
        entry.duration_seconds = analysis.duration_seconds;
        entry.num_chapters = analysis.num_chapters;
        entry.container_format = analysis.container_format;
        Ok(true)
    }

    async fn update_media_file_analysis_recording_source(
        &self,
        expected: &TitleMediaFile,
        analysis: MediaFileAnalysis,
        source: &crate::MediaFileSource,
    ) -> AppResult<bool> {
        if !self
            .update_media_file_analysis_if_unchanged(expected, analysis)
            .await?
        {
            return Ok(false);
        }
        let mut list = self.store.lock().await;
        if let Some(entry) = list.iter_mut().find(|entry| entry.id == expected.id)
            && entry.source.is_none()
        {
            entry.source = Some(Box::new(source.facts.clone()));
        }
        Ok(true)
    }

    async fn update_media_file_analysis(
        &self,
        file_id: &str,
        analysis: MediaFileAnalysis,
    ) -> AppResult<()> {
        let mut list = self.store.lock().await;
        let entry = list
            .iter_mut()
            .find(|entry| entry.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("media file {}", file_id)))?;
        entry.scan_status = crate::MediaFileScanStatus::Scanned;
        entry.analysis_details = analysis.details;
        entry.audio_profile = analysis.audio_profile;
        entry.video_codec = analysis.video_codec;
        entry.video_width = analysis.video_width;
        entry.video_height = analysis.video_height;
        entry.video_bitrate_kbps = analysis.video_bitrate_kbps;
        entry.video_bit_depth = analysis.video_bit_depth;
        entry.video_hdr_format = analysis.video_hdr_format;
        entry.video_frame_rate = analysis.video_frame_rate;
        entry.video_profile = analysis.video_profile;
        entry.audio_codec = analysis.audio_codec;
        entry.audio_channels = analysis.audio_channels;
        entry.audio_bitrate_kbps = analysis.audio_bitrate_kbps;
        entry.audio_languages = analysis.audio_languages;
        entry.audio_streams = analysis.audio_streams;
        entry.subtitle_languages = analysis.subtitle_languages;
        entry.subtitle_codecs = analysis.subtitle_codecs;
        entry.subtitle_streams = analysis.subtitle_streams;
        entry.has_multiaudio = analysis.has_multiaudio;
        entry.duration_seconds = analysis.duration_seconds;
        entry.num_chapters = analysis.num_chapters;
        entry.container_format = analysis.container_format;
        Ok(())
    }

    async fn update_media_file_source_signature(
        &self,
        file_id: &str,
        size_bytes: i64,
        source_signature_scheme: Option<String>,
        source_signature_value: Option<String>,
    ) -> AppResult<()> {
        self.refresh_media_file_source_signature(
            file_id,
            size_bytes,
            source_signature_scheme,
            source_signature_value,
            false,
        )
        .await
    }

    async fn refresh_media_file_source_signature(
        &self,
        file_id: &str,
        size_bytes: i64,
        source_signature_scheme: Option<String>,
        source_signature_value: Option<String>,
        invalidate_full_hashes: bool,
    ) -> AppResult<()> {
        let mut list = self.store.lock().await;
        let entry = list
            .iter_mut()
            .find(|entry| entry.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("media file {}", file_id)))?;
        entry.size_bytes = size_bytes;
        entry.source_signature_scheme = source_signature_scheme;
        entry.source_signature_value = source_signature_value;
        if invalidate_full_hashes {
            entry.content_hashes = None;
        }
        Ok(())
    }

    async fn update_media_file_path(&self, file_id: &str, file_path: &str) -> AppResult<()> {
        let mut list = self.store.lock().await;
        let entry = list
            .iter_mut()
            .find(|entry| entry.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("media file {}", file_id)))?;
        entry.file_path = file_path.to_string();
        Ok(())
    }

    async fn update_media_file_paths(&self, paths: &[(String, String)]) -> AppResult<()> {
        self.grouped_path_writes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(message) = self.grouped_path_write_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        // All or nothing, as the SQL store's transaction is.
        let mut list = self.store.lock().await;
        if let Some((missing, _)) = paths
            .iter()
            .find(|(file_id, _)| !list.iter().any(|entry| &entry.id == file_id))
        {
            return Err(AppError::NotFound(format!("media file {missing}")));
        }
        for (file_id, file_path) in paths {
            // The same row the single write would change.
            if let Some(entry) = list.iter_mut().find(|entry| &entry.id == file_id) {
                entry.file_path = file_path.clone();
            }
        }
        Ok(())
    }

    async fn set_media_file_roles_for_title(
        &self,
        title_id: &str,
        primary_file_id: &str,
        additional_file_ids: &[String],
    ) -> AppResult<()> {
        let additional_ids = additional_file_ids
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let mut list = self.store.lock().await;
        let mut updated = 0usize;
        for entry in list.iter_mut().filter(|entry| entry.title_id == title_id) {
            if entry.id == primary_file_id {
                entry.role = crate::MediaFileRole::Primary;
                updated += 1;
            } else if additional_ids.contains(entry.id.as_str()) {
                entry.role = crate::MediaFileRole::Additional;
                updated += 1;
            }
        }
        if updated != additional_ids.len() + 1 {
            return Err(AppError::NotFound(format!(
                "media files for title {title_id}"
            )));
        }
        let mut title_roles = self.title_roles.lock().await;
        title_roles.insert(primary_file_id.to_string(), crate::MediaFileRole::Primary);
        for file_id in additional_ids {
            title_roles.insert(file_id.to_string(), crate::MediaFileRole::Additional);
        }
        Ok(())
    }

    async fn set_media_file_roles_for_episode(
        &self,
        title_id: &str,
        episode_id: &str,
        primary_file_id: &str,
        additional_file_ids: &[String],
    ) -> AppResult<()> {
        let additional_ids = additional_file_ids
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let mut list = self.store.lock().await;
        let mut updated = 0usize;
        for entry in list.iter_mut().filter(|entry| {
            entry.title_id == title_id && entry.episode_id.as_deref() == Some(episode_id)
        }) {
            if entry.id == primary_file_id {
                entry.role = crate::MediaFileRole::Primary;
                updated += 1;
            } else if additional_ids.contains(entry.id.as_str()) {
                entry.role = crate::MediaFileRole::Additional;
                updated += 1;
            }
        }
        if updated != additional_ids.len() + 1 {
            return Err(AppError::NotFound(format!(
                "media files for episode {episode_id}"
            )));
        }
        Ok(())
    }

    async fn mark_scan_failed(&self, file_id: &str, _error: &str) -> AppResult<()> {
        let mut list = self.store.lock().await;
        let entry = list
            .iter_mut()
            .find(|entry| entry.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("media file {}", file_id)))?;
        entry.scan_status = crate::MediaFileScanStatus::ScanFailed;
        Ok(())
    }

    async fn get_media_file_by_id(&self, file_id: &str) -> AppResult<Option<TitleMediaFile>> {
        self.file_id_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut store = self.store.lock().await;
        if let Some(hook) = self.before_file_id_read.lock().unwrap().as_ref() {
            hook(file_id, &mut store);
        }
        Ok(store
            .iter()
            .find(|entry| entry.id == file_id)
            .map(|entry| TitleMediaFile {
                episode_id: match self.scoped_rows_without_episode_id {
                    true => None,
                    false => entry.episode_id.clone(),
                },
                ..entry.clone()
            }))
    }

    async fn get_media_file_by_path(&self, file_path: &str) -> AppResult<Option<TitleMediaFile>> {
        if let Some(message) = self.get_media_file_by_path_error.lock().await.clone() {
            return Err(AppError::Repository(message));
        }
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|entry| entry.file_path == file_path)
            .cloned())
    }
    async fn delete_media_file(&self, file_id: &str) -> AppResult<()> {
        if let Some(error) = self.delete_media_file_error.lock().await.clone() {
            return Err(AppError::Repository(error));
        }
        let mut list = self.store.lock().await;
        if !list.iter().any(|entry| entry.id == file_id) {
            return Err(AppError::NotFound(format!("media file {}", file_id)));
        }
        // One row per episode link: removing the file removes every link, as
        // the store's cascade does.
        list.retain(|entry| entry.id != file_id);
        Ok(())
    }

    /// Mirrors the SQL queue: rows with no full hash, in id order, after the
    /// cursor. The ordering is what makes the backfill job's cursor mean
    /// anything, so the double has to honour it.
    async fn list_media_files_missing_full_hash(
        &self,
        after_id: Option<&str>,
        limit: u32,
    ) -> AppResult<Vec<crate::MediaFileHashCandidate>> {
        let off = self.full_hash_off_title_ids.lock().await.clone();
        let list = self.store.lock().await;
        let mut candidates: Vec<_> = list
            .iter()
            .filter(|entry| entry.content_hashes.is_none())
            .filter(|entry| !off.contains(&entry.title_id))
            .filter(|entry| after_id.is_none_or(|cursor| entry.id.as_str() > cursor))
            .map(|entry| crate::MediaFileHashCandidate {
                id: entry.id.clone(),
                title_id: entry.title_id.clone(),
                file_path: entry.file_path.clone(),
                size_bytes: entry.size_bytes,
            })
            .collect();
        candidates.sort_by(|left, right| left.id.cmp(&right.id));
        candidates.truncate(limit as usize);
        Ok(candidates)
    }

    /// Rows by id only, as the store keys them; a title-and-path row is
    /// left to the store tests.
    async fn stored_media_file_full_hash(
        &self,
        row: &crate::disk::HashRow,
    ) -> AppResult<Option<crate::location::model::PersistedContentHashes>> {
        let crate::disk::HashRow::Id(id) = row else {
            return Ok(None);
        };
        Ok(self
            .store
            .lock()
            .await
            .iter()
            .find(|entry| &entry.id == id)
            .and_then(|entry| entry.content_hashes.clone()))
    }

    async fn record_media_file_full_hash(
        &self,
        row: &crate::disk::HashRow,
        size_bytes: i64,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<bool> {
        let crate::disk::HashRow::Id(id) = row else {
            return Ok(false);
        };
        let mut list = self.store.lock().await;
        let mut changed = false;
        for entry in list
            .iter_mut()
            .filter(|entry| &entry.id == id && entry.size_bytes == size_bytes)
        {
            entry.content_hashes = Some(hashes.clone());
            changed = true;
        }
        Ok(changed)
    }

    async fn update_media_file_content_hashes(
        &self,
        file_id: &str,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<()> {
        let mut list = self.store.lock().await;
        let entry = list
            .iter_mut()
            .find(|entry| entry.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("media file {file_id}")))?;
        entry.content_hashes = Some(hashes.clone());
        Ok(())
    }

    async fn update_media_file_content_hashes_if_unchanged(
        &self,
        expected: &TitleMediaFile,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<bool> {
        let mut list = self.store.lock().await;
        let Some(entry) = list.iter_mut().find(|entry| {
            entry.id == expected.id
                && entry.title_id == expected.title_id
                && entry.file_path == expected.file_path
                && entry.size_bytes == expected.size_bytes
                && entry.source_signature_scheme == expected.source_signature_scheme
                && entry.source_signature_value == expected.source_signature_value
                && entry.content_hashes.is_none()
        }) else {
            return Ok(false);
        };
        entry.content_hashes = Some(hashes.clone());
        Ok(true)
    }

    async fn clear_media_file_content_hashes(&self, file_id: &str) -> AppResult<bool> {
        let mut list = self.store.lock().await;
        let Some(entry) = list.iter_mut().find(|entry| entry.id == file_id) else {
            return Ok(false);
        };
        Ok(entry.content_hashes.take().is_some())
    }
}

/// Keeps every per-file import artifact so tests can assert what each file in a
/// pack was recorded as (imported / rejected / already present) and why.
#[derive(Default, Clone)]
pub(super) struct RecordingImportArtifactRepo {
    pub(super) artifacts: Arc<Mutex<Vec<crate::ImportArtifact>>>,
}

impl RecordingImportArtifactRepo {
    pub(super) async fn artifacts_for_file(&self, file_name: &str) -> Vec<crate::ImportArtifact> {
        let normalized = file_name.to_ascii_lowercase();
        self.artifacts
            .lock()
            .await
            .iter()
            .filter(|artifact| artifact.normalized_file_name == normalized)
            .cloned()
            .collect()
    }
}

#[async_trait]
impl crate::ImportArtifactRepository for RecordingImportArtifactRepo {
    async fn insert_artifact(&self, artifact: crate::ImportArtifact) -> AppResult<()> {
        self.artifacts.lock().await.push(artifact);
        Ok(())
    }

    async fn list_by_source_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<crate::ImportArtifact>> {
        Ok(self
            .artifacts
            .lock()
            .await
            .iter()
            .filter(|artifact| &artifact.source_identity() == identity)
            .cloned()
            .collect())
    }

    async fn count_by_result_for_source_identity(
        &self,
        identity: &ClientJobLocator,
        result: &str,
    ) -> AppResult<u64> {
        Ok(self
            .list_by_source_identity(identity)
            .await?
            .iter()
            .filter(|artifact| artifact.result == result)
            .count() as u64)
    }

    async fn imported_source_for_media_file(
        &self,
        media_file_id: &str,
    ) -> AppResult<Option<crate::ImportedMediaFileSource>> {
        Ok(self
            .artifacts
            .lock()
            .await
            .iter()
            .filter(|artifact| {
                artifact.imported_media_file_id.as_deref() == Some(media_file_id)
                    && artifact.result == "imported"
                    && artifact.import_id.is_some()
                    && artifact.relative_path.is_some()
            })
            .max_by_key(|artifact| artifact.created_at)
            .and_then(|artifact| {
                Some(crate::ImportedMediaFileSource {
                    import_id: artifact.import_id.clone()?,
                    relative_path: artifact.relative_path.clone()?,
                })
            }))
    }
}

/// An import's earlier read: its job, what it copied and where the disc is.
pub(super) type EarlierRead = (
    String,
    scryer_domain::OpticalCopyMode,
    scryer_domain::OpticalPlace,
);
/// A disc eject as kept: the import, what became of the disc and why an eject
/// failed.
pub(super) type DiscEject = (
    String,
    scryer_domain::OpticalDiscEject,
    Option<scryer_domain::OpticalEjectCode>,
);

#[derive(Default, Clone)]
pub(super) struct TrackingImportRepo {
    pub(super) retry_claims: Arc<Mutex<HashMap<String, crate::ImportRetryClaim>>>,
    pub(super) retry_finish_fail: Arc<std::sync::atomic::AtomicBool>,
    pub(super) records: Arc<Mutex<Vec<ImportRecord>>>,
    pub(super) canonical_ids:
        Arc<Mutex<HashMap<String, scryer_domain::download_identity::DownloadId>>>,
    pub(super) identities: ImportIdentities,
    pub(super) manual_import_selection: Arc<Mutex<Option<crate::ManualImportSelection>>>,
    pub(super) manual_import_selection_consume_calls: Arc<std::sync::atomic::AtomicUsize>,
    /// Roots of further unconsumed manual-import selections.
    pub(super) open_selection_roots: Arc<Mutex<Vec<String>>>,
    /// Makes the next hold release fail before it changes anything.
    pub(super) release_holds_fail: Arc<std::sync::atomic::AtomicBool>,
    /// The tracked state each finished history retry settled on.
    pub(super) retry_finished_states: Arc<Mutex<Vec<TrackedDownloadState>>>,
    /// Held-source reads of one download.
    pub(super) held_reads_per_download: Arc<std::sync::atomic::AtomicUsize>,
    /// Fail every held-source read, as an unavailable store would.
    pub(super) sources_read_fails: Arc<std::sync::atomic::AtomicBool>,
    /// Refuse to mark a disc download kept, as a store that cannot would.
    pub(super) keep_disc_download_fails: Arc<std::sync::atomic::AtomicBool>,
    /// The operator's disc key files, oldest first.
    pub(super) optical_key_files: Arc<Mutex<Vec<scryer_domain::OpticalKeyFile>>>,
    /// The titles of disc imports, as the store keeps them.
    pub(super) disc_titles: Arc<Mutex<Vec<scryer_domain::DiscImportTitle>>>,
    /// Every change of an optical import's read, as written.
    pub(super) optical_reads: Arc<Mutex<Vec<scryer_domain::OpticalReadChange>>>,
    /// Optical imports, as the store keeps them.
    pub(super) optical_rows: Arc<Mutex<Vec<scryer_domain::OpticalImport>>>,
    /// The earlier read each import being read again goes back to: the
    /// import, that read's job, what it copied and where the disc is.
    pub(super) earlier_reads: Arc<Mutex<HashMap<String, EarlierRead>>>,
    /// Each read report kept, with its read job.
    pub(super) read_reports: Arc<Mutex<Vec<(String, scryer_domain::OpticalReadReport)>>>,
    /// Each disc eject kept: the import, what became of the disc, and why
    /// an eject failed.
    pub(super) disc_ejects: Arc<Mutex<Vec<DiscEject>>>,
    /// The imports whose download the store reports as no longer tracked.
    pub(super) untracked: Arc<Mutex<HashSet<String>>>,
    /// The downloads the store reads as over: ignored, removed or superseded.
    pub(super) ended_downloads: Arc<Mutex<HashSet<scryer_domain::download_identity::DownloadId>>>,
}

fn tracking_payload_has_hold(record: &ImportRecord) -> bool {
    serde_json::from_str::<serde_json::Value>(&record.payload_json).is_ok_and(|payload| {
        payload["archive_processing_pending"] == true || crate::disc_download_held(&payload)
    })
}

fn tracking_payload_keeps_disc(record: &ImportRecord) -> bool {
    serde_json::from_str::<serde_json::Value>(&record.payload_json)
        .is_ok_and(|payload| crate::disc_download_held(&payload))
}

#[async_trait]
impl ImportRepository for TrackingImportRepo {
    async fn optical_key_files(&self) -> AppResult<Vec<scryer_domain::OpticalKeyFile>> {
        Ok(self.optical_key_files.lock().await.clone())
    }

    async fn insert_optical_key_file(
        &self,
        file: &scryer_domain::OpticalKeyFile,
    ) -> AppResult<bool> {
        let mut files = self.optical_key_files.lock().await;
        if files.len() >= scryer_domain::MAX_OPTICAL_KEY_FILES {
            return Ok(false);
        }
        files.push(file.clone());
        Ok(true)
    }

    async fn delete_optical_key_file(&self, id: &str) -> AppResult<bool> {
        let mut files = self.optical_key_files.lock().await;
        let before = files.len();
        files.retain(|file| file.id != id);
        Ok(files.len() != before)
    }

    async fn list_untracked_pending_imports(
        &self,
        _cutoffs: &crate::ImportExpiryCutoffs,
        _after: Option<&crate::PendingImportCursor>,
        _limit: usize,
    ) -> AppResult<crate::UntrackedPendingImports> {
        let untracked = self.untracked.lock().await;
        Ok(crate::UntrackedPendingImports {
            imports: self
                .records
                .lock()
                .await
                .iter()
                .filter(|record| {
                    record.status == ImportStatus::Pending && untracked.contains(&record.id)
                })
                .cloned()
                .collect(),
            next_after: None,
        })
    }

    async fn expire_untracked_pending_imports(
        &self,
        _cutoffs: &crate::ImportExpiryCutoffs,
        expired: &[crate::ExpiredImport],
    ) -> AppResult<u64> {
        for import in expired {
            self.update_import_status(
                &import.import_id,
                ImportStatus::Failed,
                Some(import.result_json.clone()),
            )
            .await?;
        }
        Ok(expired.len() as u64)
    }

    async fn set_archive_processing_pending(
        &self,
        import_id: &str,
        pending: bool,
    ) -> AppResult<()> {
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|record| record.id == import_id)
            .ok_or_else(|| AppError::NotFound(format!("import record {import_id}")))?;
        let mut payload: serde_json::Value =
            serde_json::from_str(&record.payload_json).unwrap_or_else(|_| serde_json::json!({}));
        if let Some(object) = payload.as_object_mut() {
            if pending {
                object.insert("archive_processing_pending".into(), true.into());
                object.remove(crate::ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY);
            } else {
                object.remove("archive_processing_pending");
                object.remove(crate::ARCHIVE_HOLD_REASON_PAYLOAD_KEY);
            }
        }
        record.payload_json = payload.to_string();
        Ok(())
    }

    async fn keep_disc_download(&self, import_id: &str) -> AppResult<()> {
        if self
            .keep_disc_download_fails
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository("disc download mark failed".into()));
        }
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|record| record.id == import_id)
            .ok_or_else(|| AppError::NotFound(format!("import record {import_id}")))?;
        let mut payload: serde_json::Value =
            serde_json::from_str(&record.payload_json).unwrap_or_else(|_| serde_json::json!({}));
        payload[crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] = true.into();
        if let Some(object) = payload.as_object_mut() {
            object.remove(crate::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY);
        }
        record.payload_json = payload.to_string();
        Ok(())
    }

    async fn release_disc_download(&self, import_id: &str) -> AppResult<bool> {
        let mut records = self.records.lock().await;
        let Some(record) = records.iter_mut().find(|record| record.id == import_id) else {
            return Ok(false);
        };
        let mut payload: serde_json::Value =
            serde_json::from_str(&record.payload_json).unwrap_or_else(|_| serde_json::json!({}));
        if record.status != ImportStatus::Completed
            || payload[crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] != true
        {
            return Ok(false);
        }
        if let Some(object) = payload.as_object_mut() {
            object.remove("archive_processing_pending");
            object.insert(
                crate::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY.into(),
                true.into(),
            );
        }
        record.payload_json = payload.to_string();
        Ok(true)
    }

    async fn record_archive_hold_reason(&self, import_id: &str, reason: &str) -> AppResult<()> {
        let mut records = self.records.lock().await;
        let Some(record) = records.iter_mut().find(|record| record.id == import_id) else {
            return Ok(());
        };
        if !tracking_payload_has_hold(record) {
            return Ok(());
        }
        let mut payload: serde_json::Value =
            serde_json::from_str(&record.payload_json).unwrap_or_else(|_| serde_json::json!({}));
        payload[crate::ARCHIVE_HOLD_REASON_PAYLOAD_KEY] = reason.into();
        record.payload_json = payload.to_string();
        Ok(())
    }

    async fn release_archive_holds(
        &self,
        source: &ClientJobLocator,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        import_ids: &[String],
    ) -> AppResult<()> {
        if self
            .release_holds_fail
            .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository("hold release failed".into()));
        }
        let canonical_ids = self.canonical_ids.lock().await;
        let mut records = self.records.lock().await;
        let of_download = |record: &ImportRecord| {
            (canonical_download_id.is_some()
                && canonical_ids.get(&record.id) == canonical_download_id)
                || (record.source_client_id.as_deref().unwrap_or("") == source.client_id_or_empty()
                    && record.source_system == source.client_type
                    && record.source_ref == source.item_id)
        };
        for record in records.iter().filter(|record| of_download(record)) {
            if record.status.is_active() {
                return Err(AppError::Validation(
                    "this download is still being imported".into(),
                ));
            }
            let listed = import_ids.contains(&record.id);
            if tracking_payload_keeps_disc(record) {
                return Err(AppError::validation_refused(
                    fixture_reasons::FixtureReason::DiscDownloadKept,
                    "a disc import of this download keeps its sources",
                ));
            }
            if listed && record.status != ImportStatus::Completed {
                return Err(AppError::Validation("the import changed".into()));
            }
            if !listed && tracking_payload_has_hold(record) {
                return Err(AppError::Validation(
                    "another import of this download holds its sources".into(),
                ));
            }
        }
        if import_ids.iter().any(|id| {
            !records
                .iter()
                .any(|record| &record.id == id && of_download(record))
        }) {
            return Err(AppError::Validation("the import changed".into()));
        }
        for record in records
            .iter_mut()
            .filter(|record| import_ids.contains(&record.id))
        {
            if !tracking_payload_has_hold(record) {
                continue;
            }
            let mut payload: serde_json::Value = serde_json::from_str(&record.payload_json)
                .unwrap_or_else(|_| serde_json::json!({}));
            if let Some(object) = payload.as_object_mut() {
                object.remove("archive_processing_pending");
                object.remove(crate::ARCHIVE_HOLD_REASON_PAYLOAD_KEY);
                object.insert(crate::ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY.into(), true.into());
            }
            record.payload_json = payload.to_string();
        }
        Ok(())
    }

    async fn open_manual_selection_roots(&self) -> AppResult<Vec<String>> {
        let mut roots = self.open_selection_roots.lock().await.clone();
        if self
            .manual_import_selection_consume_calls
            .load(std::sync::atomic::Ordering::SeqCst)
            == 0
            && let Some(selection) = self.manual_import_selection.lock().await.as_ref()
        {
            roots.push(selection.trusted_source_root.clone());
            roots.extend(selection.archive_workspace_root.clone());
        }
        Ok(roots)
    }

    async fn archive_processing_pending_for_download(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<bool> {
        self.held_reads_per_download
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let canonical_ids = self.canonical_ids.lock().await;
        Ok(self.records.lock().await.iter().any(|record| {
            canonical_ids.get(&record.id) == Some(download_id) && tracking_payload_has_hold(record)
        }))
    }

    async fn download_import_sources(
        &self,
        download_id: Option<&scryer_domain::download_identity::DownloadId>,
        job: &ClientJobLocator,
    ) -> AppResult<crate::DownloadImportSources> {
        self.held_reads_per_download
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self
            .sources_read_fails
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            return Err(AppError::Repository("import sources unavailable".into()));
        }
        let canonical_ids = self.canonical_ids.lock().await;
        let mut answer = crate::DownloadImportSources::default();
        for record in self.records.lock().await.iter() {
            let of_download = download_id.is_some() && canonical_ids.get(&record.id) == download_id;
            let of_job = ClientJobLocator::new(
                record.source_client_id.as_deref(),
                &record.source_system,
                &record.source_ref,
            ) == *job;
            if of_download || of_job {
                answer.add_payload(&serde_json::from_str(&record.payload_json).unwrap_or_default());
            }
        }
        Ok(answer)
    }

    async fn record_library_files_unsettled(
        &self,
        import_id: &str,
        files: &[crate::UnsettledLibraryFile],
    ) -> AppResult<bool> {
        if !self.canonical_ids.lock().await.contains_key(import_id) {
            return Ok(false);
        }
        let mut records = self.records.lock().await;
        let Some(record) = records.iter_mut().find(|record| record.id == import_id) else {
            return Ok(false);
        };
        let mut payload: serde_json::Value =
            serde_json::from_str(&record.payload_json).unwrap_or_else(|_| serde_json::json!({}));
        let mut recorded = crate::UnsettledLibraryFile::from_payload(&payload);
        for file in files {
            if !recorded.contains(file) {
                recorded.push(file.clone());
            }
        }
        if let Some(object) = payload.as_object_mut() {
            object.insert(
                crate::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY.into(),
                serde_json::to_value(&recorded).unwrap(),
            );
        }
        record.payload_json = payload.to_string();
        Ok(true)
    }

    async fn settle_library_files_unsettled(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
        library_holds_payload: bool,
    ) -> AppResult<()> {
        let canonical_ids = self.canonical_ids.lock().await;
        for record in self.records.lock().await.iter_mut() {
            if canonical_ids.get(&record.id) != Some(download_id) {
                continue;
            }
            let mut payload: serde_json::Value =
                serde_json::from_str(&record.payload_json).unwrap_or_default();
            let Some(object) = payload.as_object_mut() else {
                continue;
            };
            if object
                .remove(crate::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY)
                .is_none()
            {
                continue;
            }
            if library_holds_payload {
                object.insert(crate::LIBRARY_HOLDS_PAYLOAD_KEY.into(), true.into());
            }
            record.payload_json = payload.to_string();
        }
        Ok(())
    }

    async fn record_library_holds_download_payload(&self, import_id: &str) -> AppResult<bool> {
        if !self.canonical_ids.lock().await.contains_key(import_id) {
            return Ok(false);
        }
        let mut records = self.records.lock().await;
        let Some(record) = records.iter_mut().find(|record| record.id == import_id) else {
            return Ok(false);
        };
        let mut payload: serde_json::Value =
            serde_json::from_str(&record.payload_json).unwrap_or_else(|_| serde_json::json!({}));
        if let Some(object) = payload.as_object_mut() {
            object.insert(crate::LIBRARY_HOLDS_PAYLOAD_KEY.into(), true.into());
        }
        record.payload_json = payload.to_string();
        Ok(true)
    }

    async fn queue_import_request_with_identity_for_download(
        &self,
        source: ClientJobLocator,
        kind: String,
        payload: String,
        identity: Option<DownloadSubmissionIdentity>,
        canonical: Option<&scryer_domain::download_identity::DownloadId>,
    ) -> AppResult<String> {
        // As the store: an import found by its download id only takes an id
        // it lacks, and one of another download is settled when that download
        // is over or else refuses; one queued by its source takes a supplied
        // id, and keeps what it holds when none is supplied.
        let download_id = identity
            .as_ref()
            .and_then(|identity| identity.download_id.clone());
        let by_download_id = download_id.is_some();
        if let (Some(download_id), Some(canonical)) = (download_id, canonical) {
            let canonical_ids = self.canonical_ids.lock().await;
            let ended = self.ended_downloads.lock().await;
            let mut records = self.records.lock().await;
            if let Some((record, held)) = records.iter_mut().rev().find_map(|record| {
                let held = *canonical_ids.get(&record.id)?;
                (record.status.is_active()
                    && record.source_client_id.as_deref().unwrap_or("")
                        == source.client_id_or_empty()
                    && record.source_system == source.client_type
                    && record.download_id.as_deref() == Some(download_id.trim())
                    && held != *canonical)
                    .then_some((record, held))
            }) {
                if record.status != ImportStatus::Pending || !ended.contains(&held) {
                    return Err(AppError::validation_refused(
                        crate::ImportReason::DownloadAlreadyBeingImported,
                        "another download of the same client job is still being imported",
                    ));
                }
                let now = Utc::now();
                record.result_json = Some(
                    crate::ended_import(record, now)
                        .map_err(|error| AppError::Repository(error.to_string()))?
                        .result_json,
                );
                record.status = ImportStatus::Failed;
                record.finished_at = Some(now.to_rfc3339());
                record.updated_at = now.to_rfc3339();
            }
        }
        let id = self
            .queue_import_request_with_identity(source, kind, payload, identity)
            .await?;
        if let Some(canonical) = canonical {
            let mut canonical_ids = self.canonical_ids.lock().await;
            if by_download_id {
                canonical_ids.entry(id.clone()).or_insert(*canonical);
            } else {
                canonical_ids.insert(id.clone(), *canonical);
            }
        }
        Ok(id)
    }

    async fn claim_import_retry(
        &self,
        claim: &crate::ImportRetryClaim,
        _: chrono::DateTime<Utc>,
        payload_json: &str,
    ) -> AppResult<crate::ImportRetryClaimOutcome> {
        let mut claims = self.retry_claims.lock().await;
        if claims.contains_key(&claim.import_id) {
            return Ok(crate::ImportRetryClaimOutcome::Busy);
        }
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|r| r.id == claim.import_id)
            .unwrap();
        if !matches!(record.status, ImportStatus::Failed | ImportStatus::Skipped) {
            return Ok(crate::ImportRetryClaimOutcome::Busy);
        }
        record.status = ImportStatus::Processing;
        record.result_json = None;
        record.payload_json = payload_json.to_owned();
        claims.insert(claim.import_id.clone(), claim.clone());
        Ok(crate::ImportRetryClaimOutcome::Claimed)
    }

    async fn finish_import_retry(
        &self,
        claim: &crate::ImportRetryClaim,
        state: TrackedDownloadState,
        _: Option<&str>,
        _: Option<&str>,
    ) -> AppResult<crate::ImportRetryFinishOutcome> {
        if self
            .retry_finish_fail
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository(
                "injected retry finalization failure".into(),
            ));
        }
        let mut claims = self.retry_claims.lock().await;
        if !claims
            .get(&claim.import_id)
            .is_some_and(|stored| stored.attempt_id == claim.attempt_id)
        {
            return Ok(crate::ImportRetryFinishOutcome::Superseded);
        }
        claims.remove(&claim.import_id);
        self.retry_finished_states.lock().await.push(state);
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|record| record.id == claim.import_id)
            .unwrap();
        record.status = if state.counts_as_imported() {
            ImportStatus::Completed
        } else if state == TrackedDownloadState::ImportBlocked {
            ImportStatus::Skipped
        } else {
            ImportStatus::Failed
        };
        Ok(crate::ImportRetryFinishOutcome::Finalized)
    }

    async fn get_import_retry_claim(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<crate::ImportRetryClaim>> {
        Ok(self
            .retry_claims
            .lock()
            .await
            .values()
            .find(|claim| &claim.download_id == id)
            .cloned())
    }

    async fn list_import_retry_recovery(
        &self,
        _: Option<&scryer_domain::download_identity::DownloadId>,
        _: usize,
    ) -> AppResult<Vec<crate::ImportRetryClaim>> {
        Ok(self.retry_claims.lock().await.values().cloned().collect())
    }

    async fn canonical_download_id_for_import(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::download_identity::DownloadId>> {
        Ok(self.canonical_ids.lock().await.get(id).copied())
    }

    async fn list_imports_for_canonical_download(
        &self,
        canonical_download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Vec<ImportRecord>> {
        let canonical_ids = self.canonical_ids.lock().await;
        Ok(self
            .records
            .lock()
            .await
            .iter()
            .filter(|record| canonical_ids.get(&record.id) == Some(canonical_download_id))
            .cloned()
            .collect())
    }

    async fn get_manual_import_selection(
        &self,
        selection_id: &str,
        actor_user_id: &str,
    ) -> AppResult<Option<crate::ManualImportSelection>> {
        Ok(self
            .manual_import_selection
            .lock()
            .await
            .clone()
            .filter(|selection| {
                selection.id == selection_id && selection.actor_user_id == actor_user_id
            }))
    }

    async fn replace_manual_import_selection(
        &self,
        selection: crate::ManualImportSelection,
    ) -> AppResult<()> {
        *self.manual_import_selection.lock().await = Some(selection);
        Ok(())
    }

    async fn find_manual_import_selection(
        &self,
        actor_user_id: &str,
        title_id: &str,
        source_identity: &ClientJobLocator,
    ) -> AppResult<Option<crate::ManualImportSelection>> {
        Ok(self
            .manual_import_selection
            .lock()
            .await
            .clone()
            .filter(|selection| {
                selection.actor_user_id == actor_user_id
                    && selection.title_id == title_id
                    && &selection.source_identity == source_identity
            }))
    }

    async fn consume_manual_import_selection(
        &self,
        selection_id: &str,
        actor_user_id: &str,
        _candidate_ids: &[String],
    ) -> AppResult<Option<crate::ManualImportSelection>> {
        self.manual_import_selection_consume_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .manual_import_selection
            .lock()
            .await
            .clone()
            .filter(|selection| {
                selection.id == selection_id && selection.actor_user_id == actor_user_id
            }))
    }

    async fn queue_import_request(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
    ) -> AppResult<String> {
        self.queue_import_request_with_identity(source_identity, import_type, payload_json, None)
            .await
    }

    async fn queue_import_request_with_identity(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
        submission_identity: Option<DownloadSubmissionIdentity>,
    ) -> AppResult<String> {
        let download_id = submission_identity.as_ref().and_then(|identity| {
            identity
                .download_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        });
        if let Some(download_id) = download_id.as_deref() {
            let records = self.records.lock().await;
            if let Some(record) = records.iter().rev().find(|record| {
                record.status.is_active()
                    && record.source_client_id.as_deref().unwrap_or("")
                        == source_identity.client_id_or_empty()
                    && record.source_system == source_identity.client_type
                    && record.download_id.as_deref() == Some(download_id)
            }) {
                return Ok(record.id.clone());
            }
        }
        let id = Id::new().0;
        let now = Utc::now().to_rfc3339();
        self.records.lock().await.push(ImportRecord {
            id: id.clone(),
            source_client_id: source_identity.client_id.clone(),
            source_system: source_identity.client_type,
            source_ref: source_identity.item_id,
            import_type: ImportType::parse(&import_type).unwrap_or(ImportType::ManualImport),
            status: ImportStatus::Pending,
            payload_json,
            result_json: None,
            download_id,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            started_at: None,
            finished_at: None,
            created_at: now.clone(),
            updated_at: now,
        });
        if let Some(submission_identity) = submission_identity {
            self.identities
                .lock()
                .await
                .insert(id.clone(), submission_identity);
        }
        Ok(id)
    }

    async fn get_import_by_id(&self, id: &str) -> AppResult<Option<ImportRecord>> {
        Ok(self
            .records
            .lock()
            .await
            .iter()
            .find(|record| record.id == id)
            .cloned())
    }

    async fn update_import_status(
        &self,
        id: &str,
        status: ImportStatus,
        result_json: Option<String>,
    ) -> AppResult<()> {
        let now = Utc::now().to_rfc3339();
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or_else(|| AppError::NotFound(format!("import record {id}")))?;
        record.status = status;
        record.result_json = result_json;
        if record.started_at.is_none() {
            record.started_at = Some(now.clone());
        }
        if status.is_terminal() {
            record.finished_at = Some(now.clone());
            record.import_transfer_phase = None;
        }
        record.updated_at = now;
        Ok(())
    }

    async fn update_import_transfer_progress(
        &self,
        id: &str,
        phase: scryer_domain::ImportTransferPhase,
        bytes: i64,
        total_bytes: i64,
    ) -> AppResult<()> {
        let now = Utc::now().to_rfc3339();
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or_else(|| AppError::NotFound(format!("import record {id}")))?;
        record.import_transfer_phase = Some(phase);
        record.import_transfer_bytes = Some(bytes.max(0));
        record.import_transfer_total_bytes = Some(total_bytes.max(bytes));
        if record.import_transfer_started_at.is_none() {
            record.import_transfer_started_at = Some(now.clone());
        }
        record.import_transfer_updated_at = Some(now.clone());
        record.updated_at = now;
        Ok(())
    }

    async fn recover_stale_processing_imports(&self, _stale_seconds: i64) -> AppResult<u64> {
        Ok(0)
    }

    async fn recover_stale_processing_imports_for_type(
        &self,
        _import_type: ImportType,
        _stale_seconds: i64,
    ) -> AppResult<u64> {
        Ok(0)
    }

    async fn list_pending_imports(&self) -> AppResult<Vec<ImportRecord>> {
        Ok(self
            .records
            .lock()
            .await
            .iter()
            .filter(|record| record.status.is_active())
            .cloned()
            .collect())
    }

    async fn list_pending_imports_for_type(
        &self,
        import_type: ImportType,
    ) -> AppResult<Vec<ImportRecord>> {
        Ok(self
            .records
            .lock()
            .await
            .iter()
            .filter(|record| record.import_type == import_type && record.status.is_active())
            .cloned()
            .collect())
    }

    async fn list_imports_for_identities(
        &self,
        identities: &[ClientJobLocator],
    ) -> AppResult<Vec<ImportRecord>> {
        let records = self.records.lock().await;
        Ok(records
            .iter()
            .rev()
            .filter(|record| {
                identities.iter().any(|identity| {
                    record.source_client_id.as_deref().unwrap_or("")
                        == identity.client_id_or_empty()
                        && record.source_system == identity.client_type
                        && record.source_ref == identity.item_id
                })
            })
            .cloned()
            .collect())
    }

    async fn list_imports(&self, limit: usize) -> AppResult<Vec<ImportRecord>> {
        let mut records = self.records.lock().await.clone();
        records.reverse();
        records.truncate(limit);
        Ok(records)
    }

    async fn delete_unfinished_imports(&self, import_ids: &[String]) -> AppResult<u64> {
        let mut records = self.records.lock().await;
        let before = records.len();
        records.retain(|record| !(import_ids.contains(&record.id) && !record.status.is_terminal()));
        Ok((before - records.len()) as u64)
    }

    async fn delete_manual_import_selections_for_title(&self, title_id: &str) -> AppResult<()> {
        let mut selection = self.manual_import_selection.lock().await;
        if selection
            .as_ref()
            .is_some_and(|selection| selection.title_id == title_id)
        {
            *selection = None;
        }
        Ok(())
    }

    async fn disc_import_titles(
        &self,
        import_id: &str,
    ) -> AppResult<Vec<scryer_domain::DiscImportTitle>> {
        let mut titles: Vec<_> = self
            .disc_titles
            .lock()
            .await
            .iter()
            .filter(|title| title.import_id == import_id)
            .cloned()
            .collect();
        titles.sort_by(|a, b| a.disc_title_id.cmp(&b.disc_title_id));
        Ok(titles)
    }

    /// The store's rule for a read whose unreadable files wait for the
    /// operator, over what this double holds.
    async fn open_optical_import_on_drive(
        &self,
        worker_id: &str,
        drive_id: &str,
    ) -> AppResult<Option<(String, String, scryer_domain::OpticalReadPhase)>> {
        Ok(self
            .optical_rows
            .lock()
            .await
            .iter()
            .filter(|row| {
                row.state == scryer_domain::OpticalImportState::Open
                    && row.worker_id == worker_id
                    && row.drive_id == drive_id
            })
            .max_by_key(|row| row.created_at)
            .map(|row| (row.id.clone(), row.created_by.clone(), row.read_phase)))
    }

    async fn optical_import_of_record(
        &self,
        import_id: &str,
    ) -> AppResult<Option<crate::optical::OpticalImportChanged>> {
        Ok(self
            .optical_rows
            .lock()
            .await
            .iter()
            .find(|row| row.import_id.as_deref() == Some(import_id))
            .map(|row| crate::optical::OpticalImportChanged {
                id: row.id.clone(),
                library_id: row.library_id.clone(),
                created_by: row.created_by.clone(),
            }))
    }

    async fn optical_import_summary(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::OpticalImport>> {
        use scryer_domain::{DiscImportTitleState, OpticalImportState, OpticalReadPhase};
        let Some(mut row) = self
            .optical_rows
            .lock()
            .await
            .iter()
            .find(|row| row.id == id)
            .cloned()
        else {
            return Ok(None);
        };
        let unreadable = self.optical_unreadable_files(id).await?;
        let evidence = self.optical_read_evidence(id).await?;
        let differ = unreadable
            .iter()
            .any(|file| file.doubt == scryer_domain::OpticalFileDoubt::ReadsDisagree);
        let unaccepted = row.answers.unvouched_accepted.is_none()
            || unreadable
                .iter()
                .any(|file| file.doubt != scryer_domain::OpticalFileDoubt::Unvouched);
        let titles = self.disc_titles.lock().await;
        row.unreadable_pending = row.state == OpticalImportState::Open
            && row.read_phase == OpticalReadPhase::Ready
            && (titles.iter().any(|title| {
                Some(&title.import_id) == row.import_id.as_ref()
                    && title.state == DiscImportTitleState::Held
                    && title.reason_code.as_deref().is_some_and(|code| {
                        crate::optical::refusal::CopyLost::ALL
                            .iter()
                            .any(|lost| lost.code() == code)
                    })
            }) || match &evidence {
                Some(evidence) => {
                    differ
                        || row.selection_phase == scryer_domain::OpticalSelectionPhase::Confirmed
                        || evidence.titles.is_empty()
                        || evidence.titles.iter().any(|title| {
                            title.verdict != scryer_domain::OpticalTitleVerdict::Vouched
                        })
                }
                None => {
                    row.reader_kind == Some(scryer_domain::OpticalReaderKind::MakeMkv)
                        || !unreadable.is_empty()
                }
            } && (row.selection_phase
                != scryer_domain::OpticalSelectionPhase::Confirmed
                || titles.iter().any(|title| {
                    Some(&title.import_id) == row.import_id.as_ref()
                        && match title.state {
                            DiscImportTitleState::Pending => {
                                !title.unreadable_accepted
                                    && match &evidence {
                                        Some(evidence) => {
                                            let verdict = evidence.of(&title.disc_title_id).verdict;
                                            differ
                                                || verdict.failed()
                                                || (verdict
                                                    != scryer_domain::OpticalTitleVerdict::Vouched
                                                    && unaccepted)
                                        }
                                        None => {
                                            row.copy_mode
                                                != scryer_domain::OpticalCopyMode::SelectedTitles
                                                && unaccepted
                                        }
                                    }
                            }
                            DiscImportTitleState::Held => held_for_its_read(title),
                            _ => false,
                        }
                })));
        Ok(Some(row))
    }

    async fn return_optical_selection(
        &self,
        optical_id: &str,
        code: crate::optical::refusal::OpticalReason,
        facts_json: Option<String>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        use scryer_domain::OpticalSelectionPhase::{Awaiting, Confirmed};
        let mut rows = self.optical_rows.lock().await;
        let Some(row) = rows
            .iter_mut()
            .find(|row| row.id == optical_id && row.selection_phase == Confirmed)
        else {
            return Ok(false);
        };
        row.selection_phase = Awaiting;
        row.attention_code = Some(code.to_string());
        row.attention_facts_json = facts_json;
        row.updated_at = at;
        Ok(true)
    }

    async fn optical_import(&self, id: &str) -> AppResult<Option<scryer_domain::OpticalImport>> {
        self.optical_import_summary(id).await
    }

    /// The store's listing rule, without state, cursor or order: a placed
    /// import by its library, an unplaced one by `unplaced_owner`.
    async fn list_optical_imports(
        &self,
        listing: &scryer_domain::OpticalImportListing,
    ) -> AppResult<Vec<scryer_domain::OpticalImport>> {
        Ok(self
            .optical_rows
            .lock()
            .await
            .iter()
            .filter(|row| match row.library_id.as_deref() {
                Some(library) => listing
                    .library_ids
                    .as_ref()
                    .is_none_or(|ids| ids.iter().any(|id| id == library)),
                None => listing
                    .unplaced_owner
                    .as_ref()
                    .is_none_or(|owner| *owner == row.created_by),
            })
            .take(listing.limit)
            .cloned()
            .collect())
    }

    async fn expire_optical_imports(
        &self,
        now: chrono::DateTime<chrono::Utc>,
        code: crate::optical::refusal::OpticalReason,
    ) -> AppResult<Vec<String>> {
        use scryer_domain::{OpticalImportState, OpticalReadPhase};
        let titles = self.disc_titles.lock().await;
        let mut rows = self.optical_rows.lock().await;
        let mut expired = Vec::new();
        for row in rows.iter_mut() {
            // The store asks for an open copy job; a running title
            // stands in for one here.
            let copying = row.import_id.as_deref().is_some_and(|import_id| {
                titles.iter().any(|title| {
                    title.import_id == import_id
                        && title.state == scryer_domain::DiscImportTitleState::Running
                })
            });
            if row.state == OpticalImportState::Open
                && row.expires_at < now
                && !matches!(
                    row.read_phase,
                    OpticalReadPhase::Navigating
                        | OpticalReadPhase::Queued
                        | OpticalReadPhase::Reading
                )
                && !copying
            {
                row.state = OpticalImportState::Expired;
                row.attention_code = Some(code.code().to_owned());
                expired.push(row.id.clone());
            }
        }
        Ok(expired)
    }

    async fn note_optical_read_report(
        &self,
        job_id: &str,
        report: &scryer_domain::OpticalReadReport,
        delivered: bool,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        self.read_reports
            .lock()
            .await
            .push((job_id.to_string(), report.clone()));
        if let Some(row) = self
            .optical_rows
            .lock()
            .await
            .iter_mut()
            .find(|row| row.read_job_id.as_deref() == Some(job_id))
        {
            let mut earlier = self.earlier_reads.lock().await;
            if delivered {
                earlier.remove(&row.id);
            } else if earlier.contains_key(&row.id) {
                return Ok(true);
            }
            if !report.read_the_disc() && !delivered {
                return Ok(true);
            }
            if report.read_the_disc() {
                row.reader_kind = report.reader;
                row.hashes_unverified = report.hashes_unverified;
            }
            for title in self.disc_titles.lock().await.iter_mut().filter(|title| {
                Some(&title.import_id) == row.import_id.as_ref()
                    && title.state != scryer_domain::DiscImportTitleState::Placed
            }) {
                title.unreadable_accepted = false;
            }
        }
        Ok(true)
    }

    async fn select_optical_reader(
        &self,
        id: &str,
        reader: Option<scryer_domain::OpticalReaderKind>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        use scryer_domain::{OpticalImportState, OpticalReadPhase};
        let mut rows = self.optical_rows.lock().await;
        let Some(row) = rows.iter_mut().find(|row| {
            row.id == id
                && row.state == OpticalImportState::Open
                && matches!(
                    row.read_phase,
                    OpticalReadPhase::None
                        | OpticalReadPhase::Failed
                        | OpticalReadPhase::Paused
                        | OpticalReadPhase::Ready
                )
        }) else {
            return Ok(false);
        };
        row.reader_choice = reader;
        Ok(true)
    }

    async fn cancel_optical_import(
        &self,
        id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        use scryer_domain::OpticalImportState;
        let mut rows = self.optical_rows.lock().await;
        let Some(row) = rows.iter_mut().find(|row| {
            row.id == id
                && matches!(
                    row.state,
                    OpticalImportState::Open | OpticalImportState::Failed
                )
        }) else {
            return Ok(false);
        };
        row.state = OpticalImportState::Cancelled;
        row.reserved_bytes = 0;
        row.updated_at = at;
        Ok(true)
    }

    async fn note_optical_read_held(
        &self,
        id: &str,
        job_id: &str,
        held_bytes: u64,
        _at: chrono::DateTime<Utc>,
    ) -> AppResult<bool> {
        let mut rows = self.optical_rows.lock().await;
        let Some(row) = rows.iter_mut().find(|row| {
            row.id == id
                && row.state == scryer_domain::OpticalImportState::Open
                && matches!(
                    row.read_phase,
                    scryer_domain::OpticalReadPhase::Failed
                        | scryer_domain::OpticalReadPhase::Paused
                )
                && row.read_job_id.as_deref() == Some(job_id)
                && row.received_bytes < held_bytes
        }) else {
            return Ok(false);
        };
        row.received_bytes = held_bytes;
        Ok(true)
    }

    async fn change_optical_read(
        &self,
        change: &scryer_domain::OpticalReadChange,
    ) -> AppResult<bool> {
        self.optical_reads.lock().await.push(change.clone());
        if let Some(row) = self.optical_rows.lock().await.iter_mut().find(|row| {
            row.id == change.id
                && row.state == scryer_domain::OpticalImportState::Open
                && row.read_job_id.as_deref() == Some(change.job_id.as_str())
        }) {
            row.state = change.state;
            row.read_phase = change.read_phase;
            row.attention_code = change.attention_code.clone();
            row.attempt = change.attempt;
            row.received_bytes = change.received_bytes;
            row.reader_progress = change.reader_progress;
            row.attempts = change.attempts;
            row.earlier_read_kept = false;
            if matches!(
                change.read_phase,
                scryer_domain::OpticalReadPhase::Failed
                    | scryer_domain::OpticalReadPhase::Paused
                    | scryer_domain::OpticalReadPhase::None
            ) && let Some((job, mode, place)) = self.earlier_reads.lock().await.remove(&row.id)
            {
                row.read_phase = scryer_domain::OpticalReadPhase::Ready;
                row.read_job_id = Some(job);
                row.copy_mode = mode;
                row.disc_place = place;
                row.earlier_read_kept = change.attention_code.is_some();
            }
            row.disc_eject = None;
            row.disc_eject_code = None;
        }
        Ok(true)
    }

    async fn insert_disc_import_title(
        &self,
        title: &scryer_domain::DiscImportTitle,
    ) -> AppResult<bool> {
        let mut titles = self.disc_titles.lock().await;
        if titles.iter().any(|kept| {
            kept.import_id == title.import_id && kept.disc_title_id == title.disc_title_id
        }) {
            return Ok(false);
        }
        titles.push(title.clone());
        Ok(true)
    }

    async fn change_disc_import_title(
        &self,
        change: &scryer_domain::DiscImportTitleChange,
    ) -> AppResult<bool> {
        let mut titles = self.disc_titles.lock().await;
        let Some(title) = titles.iter_mut().find(|title| {
            title.import_id == change.import_id && title.disc_title_id == change.disc_title_id
        }) else {
            return Ok(false);
        };
        if !change.from.contains(&title.state) {
            return Ok(false);
        }
        if change.state == scryer_domain::DiscImportTitleState::Running {
            title.job_id = change.job_id.clone();
        } else {
            if let (Some(bound), Some(job)) = (&title.job_id, &change.job_id)
                && bound != job
            {
                return Ok(false);
            }
            if title.job_id.is_none() {
                title.job_id = change.job_id.clone();
            }
        }
        title.state = change.state;
        title.reason_code = change.reason_code.clone();
        title.reason_facts_json = change.reason_facts_json.clone();
        if change.result_json.is_some() {
            title.result_json = change.result_json.clone();
        }
        title.updated_at = change.at;
        Ok(true)
    }

    async fn accept_unreadable_disc_import_titles(
        &self,
        import_id: &str,
        disc_title_id: Option<&str>,
        _accepted_by: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        let mut accepted = 0;
        for title in self.disc_titles.lock().await.iter_mut() {
            if title.import_id == import_id
                && disc_title_id.is_none_or(|id| id == title.disc_title_id)
                && title.state == scryer_domain::DiscImportTitleState::Held
                && held_for_its_read(title)
            {
                title.state = scryer_domain::DiscImportTitleState::Pending;
                title.reason_code = None;
                title.reason_facts_json = None;
                title.unreadable_accepted = true;
                title.updated_at = at;
                accepted += 1;
            }
        }
        Ok(accepted)
    }

    async fn confirm_optical_selection(
        &self,
        optical_id: &str,
        import_id: &str,
        titles: &[scryer_domain::DiscImportTitle],
        answers: Option<&scryer_domain::OpticalAnswersGiven>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        use scryer_domain::DiscImportTitleState::{Placed, Running};
        let mut rows = self.optical_rows.lock().await;
        let mut stored = self.disc_titles.lock().await;
        let locked = stored
            .iter()
            .any(|title| title.import_id == import_id && matches!(title.state, Running | Placed));
        let Some(row) = rows
            .iter_mut()
            .find(|row| row.id == optical_id && row.import_id.as_deref() == Some(import_id))
            .filter(|_| !locked)
        else {
            return Ok(false);
        };
        row.selection_phase = scryer_domain::OpticalSelectionPhase::Confirmed;
        if let Some(answers) = answers {
            row.answers.existing_files = answers.existing_files;
        }
        row.updated_at = at;
        stored.retain(|title| title.import_id != import_id);
        stored.extend_from_slice(titles);
        Ok(true)
    }

    async fn reset_disc_import_titles(
        &self,
        import_id: &str,
        disc_title_id: Option<&str>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        use scryer_domain::DiscImportTitleState::{Cancelled, Failed, Held, Pending};
        let mut reset = 0;
        for title in self.disc_titles.lock().await.iter_mut() {
            if title.import_id == import_id
                && disc_title_id.is_none_or(|id| id == title.disc_title_id)
                && matches!(title.state, Held | Failed | Cancelled)
            {
                title.state = Pending;
                title.job_id = None;
                title.reason_code = None;
                title.reason_facts_json = None;
                title.updated_at = at;
                reset += 1;
            }
        }
        Ok(reset)
    }

    async fn note_optical_disc_eject(
        &self,
        id: &str,
        eject: scryer_domain::OpticalDiscEject,
        code: Option<scryer_domain::OpticalEjectCode>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        self.disc_ejects
            .lock()
            .await
            .push((id.to_owned(), eject, code));
        if let Some(row) = self
            .optical_rows
            .lock()
            .await
            .iter_mut()
            .find(|row| row.id == id)
        {
            row.disc_eject = Some(eject);
            row.disc_eject_code = code;
        }
        Ok(true)
    }

    async fn note_optical_menu_fetch(
        &self,
        id: &str,
        outcome: scryer_domain::OpticalMenuFetch,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        let mut rows = self.optical_rows.lock().await;
        let Some(row) = rows
            .iter_mut()
            .find(|row| row.id == id && row.state == scryer_domain::OpticalImportState::Open)
        else {
            return Ok(false);
        };
        row.menu_fetch = Some(outcome);
        Ok(true)
    }

    async fn optical_unreadable_files(
        &self,
        optical_id: &str,
    ) -> AppResult<Vec<scryer_domain::OpticalUnreadableFile>> {
        let job = self
            .optical_rows
            .lock()
            .await
            .iter()
            .find(|row| row.id == optical_id)
            .and_then(|row| row.read_job_id.clone());
        let reports = self.read_reports.lock().await;
        let mut files: Vec<scryer_domain::OpticalUnreadableFile> = reports
            .iter()
            .rev()
            .find(|(job_id, _)| Some(job_id) == job.as_ref())
            .map(|(_, report)| report.unreadable.clone())
            .unwrap_or_default();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    async fn optical_read_evidence(
        &self,
        optical_id: &str,
    ) -> AppResult<Option<scryer_domain::OpticalReadEvidence>> {
        let job = self
            .optical_rows
            .lock()
            .await
            .iter()
            .find(|row| row.id == optical_id)
            .and_then(|row| row.read_job_id.clone());
        let reports = self.read_reports.lock().await;
        Ok(reports
            .iter()
            .rev()
            .find(|(job_id, _)| Some(job_id) == job.as_ref())
            .and_then(|(_, report)| report.evidence.clone()))
    }
}

/// Whether a held title waits for its read to be accepted, by the store's
/// rule.
fn held_for_its_read(title: &scryer_domain::DiscImportTitle) -> bool {
    title.reason_facts_json.is_some()
        && title
            .reason_code
            .as_deref()
            .and_then(crate::optical::refusal::OpticalReason::parse)
            .is_some_and(|reason| crate::optical::refusal::FILE_HOLD_REASONS.contains(&reason))
}

#[async_trait]
impl UserRepository for MockUserRepo {
    async fn get_by_username(&self, username: &str) -> AppResult<Option<User>> {
        let users = self.store.lock().await;
        Ok(users.iter().find(|user| user.username == username).cloned())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<User>> {
        self.get_by_id_calls.fetch_add(1, Ordering::SeqCst);
        let users = self.store.lock().await;
        Ok(users.iter().find(|user| user.id == id).cloned())
    }

    async fn create(
        &self,
        user: User,
        permissions: scryer_domain::PermissionSet,
    ) -> AppResult<User> {
        self.store.lock().await.push(user.clone());
        self.permission_sets
            .lock()
            .await
            .insert(user.id.clone(), permissions);
        Ok(user)
    }

    async fn list_all(&self) -> AppResult<Vec<User>> {
        self.list_all_calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.store.lock().await.clone())
    }

    async fn auth_session_version(&self, user_id: &str) -> AppResult<Option<String>> {
        Ok(self
            .auth_session_versions
            .lock()
            .await
            .get(user_id)
            .cloned())
    }

    async fn update_password_and_invalidate_sessions(
        &self,
        id: &str,
        password_hash: String,
        password_change_required: bool,
        auth_session_version: &str,
    ) -> AppResult<User> {
        let user = {
            let mut users = self.store.lock().await;
            let user = users
                .iter_mut()
                .find(|entry| entry.id == id)
                .ok_or_else(|| AppError::NotFound(format!("user {}", id)))?;
            user.password_hash = Some(password_hash);
            user.password_change_required = password_change_required;
            user.clone()
        };
        self.auth_session_versions
            .lock()
            .await
            .insert(id.to_string(), auth_session_version.to_string());
        Ok(user)
    }

    async fn update_own_password_and_invalidate_sessions(
        &self,
        id: &str,
        password_hash: String,
        password_change_required: bool,
        auth_session_version: &str,
        expected_password_hash: Option<&str>,
    ) -> AppResult<User> {
        let pause = {
            let mut pause = self.pause_next_own_password_update.lock().await;
            let pause_now = *pause;
            *pause = false;
            pause_now
        };
        if pause {
            self.own_password_update_reached.notify_one();
            self.resume_own_password_update.notified().await;
        }
        let user = {
            let mut users = self.store.lock().await;
            let user = users
                .iter_mut()
                .find(|entry| entry.id == id)
                .ok_or_else(|| AppError::NotFound(format!("user {id}")))?;
            let precondition_matches = match expected_password_hash {
                Some(expected) => user.password_hash.as_deref() == Some(expected),
                None => user.password_hash.is_none(),
            };
            if !precondition_matches {
                return Err(AppError::ReauthenticationRequired(
                    "account credentials changed; authenticate again".into(),
                ));
            }
            user.password_hash = Some(password_hash);
            user.password_change_required = password_change_required;
            user.clone()
        };
        self.auth_session_versions
            .lock()
            .await
            .insert(id.to_string(), auth_session_version.to_string());
        Ok(user)
    }

    async fn complete_required_password_change(
        &self,
        id: &str,
        password_hash: String,
        expected_auth_session_version: &Option<String>,
        auth_session_version: &str,
    ) -> AppResult<User> {
        if self.auth_session_versions.lock().await.get(id).cloned()
            != *expected_auth_session_version
        {
            return Err(AppError::Unauthorized(
                "authentication session was invalidated".into(),
            ));
        }
        let mut users = self.store.lock().await;
        let user = users
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| AppError::NotFound(format!("user {id}")))?;
        if !user.password_change_required {
            return Err(AppError::Unauthorized(
                "password change is no longer required".into(),
            ));
        }
        user.password_hash = Some(password_hash);
        user.password_change_required = false;
        let user = user.clone();
        self.auth_session_versions
            .lock()
            .await
            .insert(id.to_string(), auth_session_version.to_string());
        Ok(user)
    }

    async fn update_login_status_and_rotate_session(
        &self,
        id: &str,
        status: scryer_domain::UserLoginStatus,
        auth_session_version: &str,
    ) -> AppResult<User> {
        let mut users = self.store.lock().await;
        let user = users
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| AppError::NotFound(format!("user {id}")))?;
        user.set_login_status(status);
        let user = user.clone();
        self.auth_session_versions
            .lock()
            .await
            .insert(id.to_string(), auth_session_version.to_string());
        Ok(user)
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let mut users = self.store.lock().await;
        let index = users
            .iter()
            .position(|entry| entry.id == id)
            .ok_or_else(|| AppError::NotFound(format!("user {}", id)))?;
        users.remove(index);
        self.auth_session_versions.lock().await.remove(id);
        Ok(())
    }
}

impl MockMediaFileRepo {
    /// The missing scopes the seeded acquisition-state rows of one quality
    /// profile key stand for.
    async fn missing_candidates_for_key(
        &self,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<MissingScopeCandidates> {
        self.missing_scope_sweeps
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if let Some(candidates) = &self.missing_scope_candidates_override {
            return Ok(candidates.clone());
        }
        // Without a real library store, derive the missing-scope
        // sweep from the seeded acquisition-state rows so the convergence cursor
        // sees each monitored, fileless `wanted` scope as a target. Synthetic
        // recency inputs (past air date, current add date) keep the scope inside
        // its availability window and in the hot lane, matching a freshly wanted
        // scope.
        let Some(source) = self.missing_scope_source.as_ref() else {
            return Ok(MissingScopeCandidates::default());
        };
        let now = Utc::now();
        let past_air = (now - chrono::Duration::days(1)).to_rfc3339();
        let created = now.to_rfc3339();
        let mut candidates = MissingScopeCandidates::default();
        for item in source.store.lock().await.iter() {
            // Each quality profile key tracks only its own rows.
            if item.status != AcquisitionScopeStatus::Wanted || item.profile_slot != *profile_slot {
                continue;
            }
            // Resolve the scope's real facet from the catalog (the thinned state
            // row does not carry it); fall back to the row's facet, then to the
            // media-type shape.
            let facet = match self.missing_scope_titles.as_ref() {
                Some(titles) => titles
                    .get_by_id(&item.title_id)
                    .await
                    .ok()
                    .flatten()
                    .map(|title| title.facet.as_str().to_string()),
                None => None,
            }
            .or_else(|| item.title_facet.clone())
            .unwrap_or_else(|| {
                if item.episode_id.is_some() {
                    scryer_domain::MediaFacet::Series.as_str().to_string()
                } else {
                    scryer_domain::MediaFacet::Movie.as_str().to_string()
                }
            });
            let library_id = item.library_id.clone().unwrap_or_default();
            if let Some(link_id) = item.series_movie_link_id.clone() {
                candidates
                    .series_movie_links
                    .push(MissingSeriesMovieLinkCandidate {
                        series_movie_link_id: link_id,
                        title_id: item.title_id.clone(),
                        library_id,
                        title_facet: facet,
                        continuity_status: None,
                        movie_digital_release_date: None,
                        link_created_at: created.clone(),
                    });
            } else if let Some(episode_id) = item.episode_id.clone() {
                candidates.episodes.push(MissingEpisodeCandidate {
                    episode_id,
                    title_id: item.title_id.clone(),
                    library_id,
                    title_facet: facet,
                    collection_id: item.collection_id.clone(),
                    season_number: item.season_number.clone(),
                    episode_number: item.episode_number.clone(),
                    air_date: Some(past_air.clone()),
                    title_created_at: created.clone(),
                });
            } else {
                candidates.titles.push(MissingTitleCandidate {
                    title_id: item.title_id.clone(),
                    library_id,
                    title_facet: facet,
                    // The double carries no title dates, so it holds the
                    // threshold at announced rather than the instance default.
                    min_availability: Some("announced".to_string()),
                    first_aired: None,
                    digital_release_date: None,
                    metadata_fetched: false,
                    movie_release_dates: None,
                    created_at: created.clone(),
                });
            }
        }
        // Deterministic season/episode order for the derived episode set, so
        // per-cycle season-pack grouping and grab ordering are stable in tests.
        candidates.episodes.sort_by(|left, right| {
            let key = |candidate: &MissingEpisodeCandidate| {
                (
                    candidate
                        .season_number
                        .as_deref()
                        .and_then(|value| value.parse::<i64>().ok())
                        .unwrap_or(i64::MAX),
                    candidate
                        .episode_number
                        .as_deref()
                        .and_then(|value| value.parse::<i64>().ok())
                        .unwrap_or(i64::MAX),
                    candidate.episode_id.clone(),
                )
            };
            key(left).cmp(&key(right))
        });
        Ok(candidates)
    }
}

/// Access changes over the in-memory user store, with the administrator
/// guard checked against the store before and after the change and the
/// change undone when the guard refuses. Users here belong to no group.
pub(super) struct InMemoryAccessRepo {
    users: Arc<MockUserRepo>,
    writer: Mutex<()>,
}

impl InMemoryAccessRepo {
    pub(super) fn new(users: Arc<MockUserRepo>) -> Self {
        Self {
            users,
            writer: Mutex::new(()),
        }
    }

    async fn census(&self) -> crate::AdminCensus {
        let users = self.users.store.lock().await.clone();
        let sets = self.users.permission_sets.lock().await.clone();
        let mut census = crate::AdminCensus::default();
        for user in users {
            let app = sets.get(&user.id).map(|set| set.app).unwrap_or_default();
            if app.is_empty() {
                continue;
            }
            census.add(
                user.id.clone(),
                user.login_status().is_enabled(),
                user.account_kind.allows_local_credentials(),
                user.password_hash.clone(),
                app,
            );
        }
        census
    }

    async fn apply(&self, change: &crate::AccessChange) -> AppResult<crate::AccessChangeOutcome> {
        use crate::{AccessChange, AccessChangeOutcome};
        let changed = |user_id: &String| AccessChangeOutcome {
            affected_user_ids: vec![user_id.clone()],
            user: None,
        };
        match change {
            AccessChange::SetUserAppPermissions {
                user_id,
                permissions,
            } => {
                let mut sets = self.users.permission_sets.lock().await;
                sets.entry(user_id.clone()).or_default().app = *permissions;
                Ok(changed(user_id))
            }
            AccessChange::SetUserLibraryPermissions { user_id, libraries } => {
                let mut sets = self.users.permission_sets.lock().await;
                sets.entry(user_id.clone()).or_default().libraries = libraries.clone();
                Ok(changed(user_id))
            }
            AccessChange::SetUserPermissions {
                user_id,
                permissions,
            } => {
                self.users
                    .permission_sets
                    .lock()
                    .await
                    .insert(user_id.clone(), permissions.clone());
                Ok(changed(user_id))
            }
            AccessChange::SetUserLoginStatus {
                user_id,
                status,
                auth_session_version,
            } => {
                let user = self
                    .users
                    .update_login_status_and_rotate_session(user_id, *status, auth_session_version)
                    .await?;
                Ok(AccessChangeOutcome {
                    affected_user_ids: vec![user_id.clone()],
                    user: Some(user),
                })
            }
            AccessChange::DeleteUser { user_id } => {
                self.users.delete(user_id).await?;
                self.users.permission_sets.lock().await.remove(user_id);
                Ok(changed(user_id))
            }
            _ => Err(AppError::Repository(
                "groups are not stored by the in-memory test stores".into(),
            )),
        }
    }
}

#[async_trait]
impl crate::AccessRepository for InMemoryAccessRepo {
    async fn permission_sets_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, crate::UserPermissionSets>> {
        let sets = self.users.permission_sets.lock().await;
        let mut reads = self.users.permission_reads.lock().expect("read counter");
        Ok(user_ids
            .iter()
            .filter_map(|user_id| {
                *reads.entry(user_id.clone()).or_default() += 1;
                sets.get(user_id).map(|own| {
                    (
                        user_id.clone(),
                        crate::UserPermissionSets {
                            own: own.clone(),
                            groups: Default::default(),
                        },
                    )
                })
            })
            .collect())
    }

    async fn list_groups(
        &self,
        _limit: usize,
        _offset: usize,
        _parts: crate::GroupListParts,
    ) -> AppResult<crate::GroupPage> {
        Ok(crate::GroupPage::default())
    }

    async fn groups_by_ids(
        &self,
        _group_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::PermissionGroup>> {
        Ok(Vec::new())
    }

    async fn list_group_members(
        &self,
        _group_id: &str,
        _limit: usize,
        _offset: usize,
        _parts: crate::MemberListParts,
    ) -> AppResult<crate::GroupMemberPage> {
        Ok(crate::GroupMemberPage::default())
    }

    async fn group_memberships_for_users(
        &self,
        _user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<crate::UserGroupMembership>>> {
        Ok(HashMap::new())
    }

    async fn admin_census(&self) -> AppResult<crate::AdminCensus> {
        Ok(self.census().await)
    }

    async fn apply_access_change(
        &self,
        change: crate::AccessChange,
        guard: crate::AccessGuard,
    ) -> AppResult<crate::AccessChangeOutcome> {
        let _writer = self.writer.lock().await;
        let users_before = self.users.store.lock().await.clone();
        let sessions_before = self.users.auth_session_versions.lock().await.clone();
        let sets_before = self.users.permission_sets.lock().await.clone();
        let before = self.census().await;
        let outcome = self.apply(&change).await?;
        let after = self.census().await;
        let sets_after = self.users.permission_sets.lock().await.clone();
        // Users here belong to no group, so a user's own set is all.
        let scoped = |sets: &HashMap<String, scryer_domain::PermissionSet>| {
            let mut granted = crate::GrantedSets::default();
            if let crate::GrantScope::Users(user_ids) = change.grant_scope() {
                for user_id in user_ids {
                    if let Some(own) = sets.get(user_id) {
                        granted.users.insert(
                            user_id.clone(),
                            crate::UserPermissionSets {
                                own: own.clone(),
                                groups: Default::default(),
                            },
                        );
                    }
                }
            }
            granted
        };
        let checked = guard.check_administrators(&before, &after).and_then(|()| {
            let Some(limit) = guard.grant_limit() else {
                return Ok(());
            };
            limit.check_rank(&scoped(&sets_before).users)?;
            limit.check(&scoped(&sets_before), &scoped(&sets_after))
        });
        if let Err(error) = checked {
            *self.users.store.lock().await = users_before;
            *self.users.auth_session_versions.lock().await = sessions_before;
            *self.users.permission_sets.lock().await = sets_before;
            return Err(error);
        }
        Ok(outcome)
    }
}

/// Store a user's own app permissions directly, as a test's starting state.
pub(super) async fn set_test_app_permissions(
    app: &AppUseCase,
    user_id: &str,
    permissions: AppPermissionMask,
) -> AppResult<()> {
    app.services
        .identity
        .access
        .apply_access_change(
            crate::AccessChange::SetUserAppPermissions {
                user_id: user_id.to_string(),
                permissions,
            },
            crate::AccessGuard::new(|_, _| Ok(())),
        )
        .await
        .map(drop)
}

/// Store a user's own library rows directly, as a test's starting state.
pub(super) async fn set_test_library_grants(
    app: &AppUseCase,
    user_id: &str,
    grants: Vec<scryer_domain::LibraryGrant>,
) -> AppResult<()> {
    app.services
        .identity
        .access
        .apply_access_change(
            crate::AccessChange::SetUserLibraryPermissions {
                user_id: user_id.to_string(),
                libraries: grants
                    .into_iter()
                    .filter(|grant| !grant.permissions.is_empty())
                    .map(|grant| (grant.library_id, grant.permissions))
                    .collect(),
            },
            crate::AccessGuard::new(|_, _| Ok(())),
        )
        .await
        .map(drop)
}

/// A user's own library rows as stored.
pub(super) async fn test_library_grants(
    app: &AppUseCase,
    user_id: &str,
) -> AppResult<Vec<scryer_domain::LibraryGrant>> {
    let mut sets = app.user_permission_sets(&[user_id.to_string()]).await?;
    Ok(sets
        .remove(user_id)
        .unwrap_or_default()
        .own
        .libraries
        .into_iter()
        .map(|(library_id, permissions)| scryer_domain::LibraryGrant {
            user_id: user_id.to_string(),
            library_id,
            permissions,
        })
        .collect())
}
