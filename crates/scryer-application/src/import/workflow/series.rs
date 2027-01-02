fn base_completed_import_result(
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    started_at: DateTime<Utc>,
) -> ImportResult {
    ImportResult {
        import_id: import_id.to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: None,
        title_id: None,
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: release_evidence.release_title(None),
        source_path: completed.dest_dir.clone(),
        dest_path: None,
        quality: None,
        episode_ids: Vec::new(),
        file_size_bytes: None,
        link_type: None,
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    }
}
fn facet_for_completed_download(completed: &CompletedDownload) -> Option<MediaFacet> {
    facet_from_tracked_label(extract_parameter(&completed.parameters, "*scryer_facet").as_deref())
}
pub(crate) fn facet_from_tracked_label(value: Option<&str>) -> Option<MediaFacet> {
    value.map(str::trim).and_then(MediaFacet::parse)
}
// ---------------------------------------------------------------------------
// Series import: process ALL video files, link each to its episode
// ---------------------------------------------------------------------------

#[expect(
    clippy::too_many_arguments,
    reason = "series import keeps operational completion and release evidence as separate inputs"
)]
async fn import_series_download(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    source_root: &Path,
    video_files: &[ImportVideoFile],
    started_at: chrono::DateTime<Utc>,
    subtitle_deliveries: &mut Vec<(PathBuf, PathBuf)>,
) -> AppResult<ImportResult> {
    let title = &app.title_for_naming(title).await;
    let ImportPathSettings {
        media_root,
        rename_enabled,
        rename_template,
        folder_template,
        season_folder_template,
        specials_folder_template,
    } = resolve_import_paths(app, title).await?;
    let full_folder_path = effective_title_folder_path(&media_root, title, &folder_template, None);
    ensure_import_title_folder_available(app, title, &full_folder_path).await?;

    let quality_profile =
        resolve_import_quality_profile(app, title, release_evidence.profile_slot()).await?;

    let nfo_enabled = app
        .resolve_nfo_write_on_import(Some(&title.library_id), &title.facet)
        .await?;
    let import_mode = crate::seeding_gate::resolve_seeding_safe_import_mode(
        app,
        Some(&title.library_id),
        &title.facet,
        Some(completed),
    )
    .await?;

    let mut imported_count: usize = 0;
    let mut skipped_count: usize = 0;
    let mut ignored_count: usize = 0;
    let mut rejected_count: usize = 0;
    let mut release_burned = false;
    // Skipped and rejected members that lost a fair comparison with the
    // library, as opposed to ones an operator has to resolve.
    let mut refused_count: usize = 0;
    let mut failed_count: usize = 0;
    let mut last_error: Option<String> = None;
    // The reason codes of failed members: a refusal only an operator can
    // settle, and the last other failure that named one.
    let mut reconciliation_code: Option<String> = None;
    let mut needs_reconciliation = false;
    let mut last_failure_code: Option<String> = None;
    let mut rejection_reasons: BTreeMap<String, usize> = BTreeMap::new();
    let mut last_rejection_skip_reason: Option<ImportSkipReason> = None;
    let mut last_skipped_message: Option<String> = None;
    let mut last_skipped_skip_reason: Option<ImportSkipReason> = None;
    // Set when a member was held because it is shorter than its container
    // declares, with that container's declared extent.
    let mut truncation_hold: Option<Option<scryer_media_types::DeclaredExtent>> = None;
    let mut imported_updates: Vec<scryer_domain::MediaPathUpdate> = Vec::new();
    let mut imported_placements: Vec<scryer_domain::ImportFilePlacement> = Vec::new();
    let mut imported_upgrade = false;
    // Total bytes across every file this import brought in. Stays `None` until
    // at least one file reports a size, so a legacy-shaped import that knows no
    // sizes reports null rather than a misleading zero.
    let mut imported_size_bytes: Option<i64> = None;
    let mut imported_episode_ids: Vec<String> = Vec::new();
    let mut attributed_episode_ids: Vec<String> = Vec::new();
    // Library files that already held a member's bytes and had its release
    // recorded on them by this import.
    let mut recorded_updates: Vec<scryer_domain::MediaPathUpdate> = Vec::new();
    let mut recorded_episode_ids: Vec<String> = Vec::new();
    let mut recorded_size_bytes: i64 = 0;
    let mut imported_link_type: Option<scryer_domain::ImportStrategy> = None;
    let expected_episode_ids =
        expected_episode_ids_for_completed_download(app, title, release_evidence).await;
    let (pack_plan, season_episode_counts) = build_episode_pack_import_plan(
        app,
        title,
        release_evidence,
        source_root,
        video_files,
        expected_episode_ids.as_ref(),
        // A pack member's numbering is corroborated by when the download
        // finished, the pack-wide stand-in for a single file's mtime.
        completed
            .completed_at
            .map(|completed_at| completed_at.date_naive()),
    )
    .await?;
    // `video_files` came from `discover_video_files(dir, true)`: samples are already
    // excluded, so this is the count Sonarr's `OtherVideoFiles` rule wants.
    let video_file_count = video_files.len();
    // One release, one blocklist row — accumulated across the members and
    // written once after the loop. See [`DownloadBlocklistLedger`].
    let mut blocklist_ledger = DownloadBlocklistLedger::for_download(release_evidence);
    let placed_files = DownloadPlacedFiles::load(app, import_id, Some(completed)).await?;
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&title.id);
    // Whether some video of a multi-video download names its own episode. An
    // unparseable video is an extra beside such a video; when none names one,
    // every video is unidentified and the download waits for manual import.
    let episode_named_videos = if video_file_count > 1 {
        video_files
            .iter()
            .filter(|video| {
                file_episode_identity_for_title(video.path(), title).is_some()
                    || file_episode_identity_for_title(video.parse_path().as_ref(), title)
                        .is_some()
            })
            .count()
    } else {
        0
    };
    let a_video_names_an_episode = episode_named_videos > 0;
    // A pack carries more than one episode video; an extra beside a single
    // episode does not make that episode a pack member.
    let several_episode_videos = episode_named_videos > 1;

    // The title's episodes, read at most once for the whole download and only
    // when a member's episode title has to be compared with them.
    let mut title_episodes: Option<Vec<scryer_domain::Episode>> = None;
    let mut episode_title_hold = false;
    let mut source_fault: Option<scryer_domain::ImportSourceFault> = None;
    for source_video in video_files {
        match import_single_episode_file(
            app,
            actor,
            title,
            import_id,
            rename_enabled,
            &rename_template,
            &season_folder_template,
            &specials_folder_template,
            &full_folder_path,
            completed,
            release_evidence,
            source_video,
            &quality_profile,
            nfo_enabled,
            expected_episode_ids.as_ref(),
            pack_plan
                .as_ref()
                .and_then(|plan| plan.disposition_for(source_video.path())),
            video_file_count,
            a_video_names_an_episode,
            several_episode_videos,
            &season_episode_counts,
            &mut blocklist_ledger,
            &placed_files,
            &bad_files,
            &mut title_episodes,
        )
        .await
        {
            Ok(EpisodeImportOutcome::Imported {
                dest_path,
                episode_ids,
                link_type,
                size_bytes,
                reason_code,
                previous_path,
                placement,
                ..
            }) => {
                imported_placements.push(placement);
                subtitle_deliveries.push((
                    source_video.path().to_path_buf(),
                    stored_path_to_path_buf(&dest_path),
                ));
                imported_count += 1;
                if let Some(size_bytes) = size_bytes {
                    imported_size_bytes =
                        Some(imported_size_bytes.unwrap_or(0).saturating_add(size_bytes));
                }
                if reason_code.as_deref() == Some("upgrade") {
                    imported_upgrade = true;
                    imported_updates.extend(crate::upgrade::upgrade_media_updates(
                        previous_path.as_deref(),
                        &dest_path,
                    ));
                } else {
                    imported_updates.push(created_media_update(dest_path));
                }
                append_unique_episode_ids(&mut imported_episode_ids, &episode_ids);
                append_unique_episode_ids(&mut attributed_episode_ids, &episode_ids);
                if link_type == Some(scryer_domain::ImportStrategy::Move) {
                    imported_link_type = link_type;
                }
            }
            Ok(EpisodeImportOutcome::Skipped {
                message,
                reason_code,
                skip_reason,
                episode_ids,
                already_present_destination,
                refused,
                declared_extent,
                source_fault: member_fault,
                ..
            }) => {
                source_fault = more_pressing_fault(source_fault, member_fault);
                if reason_code.as_deref().and_then(crate::MediaReason::parse)
                    == Some(crate::MediaReason::ProbeContainerTruncated)
                {
                    truncation_hold = Some(declared_extent);
                }
                refused_count += usize::from(refused);
                if let Some(present) = already_present_destination {
                    subtitle_deliveries.push((
                        source_video.path().to_path_buf(),
                        stored_path_to_path_buf(&present.path),
                    ));
                    if let Some(size_bytes) = present.newly_recorded_size_bytes {
                        recorded_size_bytes = recorded_size_bytes.saturating_add(size_bytes);
                        recorded_updates.push(created_media_update(present.path));
                        append_unique_episode_ids(&mut recorded_episode_ids, &episode_ids);
                    }
                }
                skipped_count += 1;
                append_unique_episode_ids(&mut attributed_episode_ids, &episode_ids);
                last_skipped_message = Some(message);
                last_skipped_skip_reason = skip_reason;
            }
            Ok(EpisodeImportOutcome::Ignored {
                message,
                episode_ids,
                ..
            }) => {
                ignored_count += 1;
                append_unique_episode_ids(&mut attributed_episode_ids, &episode_ids);
                last_skipped_message = Some(message);
                last_skipped_skip_reason = None;
            }
            Ok(EpisodeImportOutcome::Rejected {
                rejection,
                disposition,
                episode_ids,
                reason_code,
                ..
            }) => {
                episode_title_hold |= reason_code.as_deref().and_then(crate::ImportReason::parse)
                    == Some(crate::ImportReason::EpisodeTitleNamesAnotherEpisode);
                rejected_count += 1;
                refused_count += usize::from(matches!(
                    disposition,
                    crate::import_decide::RejectionDisposition::Skip
                ));
                release_burned |= matches!(
                    disposition,
                    crate::import_decide::RejectionDisposition::Blocklist
                );
                append_unique_episode_ids(&mut attributed_episode_ids, &episode_ids);
                *rejection_reasons
                    .entry(rejection.message.clone())
                    .or_insert(0) += 1;
                last_error = Some(rejection.message.clone());
                last_rejection_skip_reason = rejection.skip_reason.clone();
            }
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    file = %source_video.path().display(),
                    title = %title.name,
                    "failed to import episode file"
                );
                source_fault = more_pressing_fault(source_fault, err.import_source_fault());
                let code = err.reason().map(str::to_string);
                if err.requires_manual_reconciliation() {
                    needs_reconciliation = true;
                    reconciliation_code = code.or(reconciliation_code);
                } else if code.is_some() {
                    last_failure_code = code;
                }
                last_error = Some(err.to_string());
                failed_count += 1;
            }
        }
    }

    blocklist_ledger.finalize(app, actor, title).await;

    if imported_count > 0 {
        persist_title_folder_path_if_missing(app, title, &full_folder_path).await?;
        write_series_sidecars(app, title, &full_folder_path, nfo_enabled).await;
    }

    let move_import_has_failure =
        import_mode == scryer_domain::ImportMode::Move && failed_count > 0;
    let (decision, status, skip_reason) = aggregate_episode_import_outcome(
        import_mode,
        imported_count,
        rejected_count,
        failed_count,
        last_rejection_skip_reason,
        last_skipped_skip_reason,
    );
    let release_burned = matches!(&decision, ImportDecision::Rejected) && release_burned;
    // Nothing imported, nothing failed, and every member that was not an
    // ignored extra lost to the library.
    let release_refused = imported_count == 0
        && failed_count == 0
        && refused_count > 0
        && refused_count == skipped_count + rejected_count;

    let error_message = episode_import_summary_message(
        EpisodeImportSummaryCounts {
            imported: imported_count,
            ignored: ignored_count,
            skipped: skipped_count,
            rejected: rejected_count,
            failed: failed_count,
        },
        &rejection_reasons,
        last_error.as_deref(),
        last_skipped_message,
    );

    // A download with a member held because it is truncated names that hold,
    // even when other members imported, so the queue can show it with the
    // container's declared extent.
    let (truncation_code, declared_extent) = match truncation_hold {
        Some(declared_extent) => (
            Some(crate::MediaReason::ProbeContainerTruncated.code().to_string()),
            declared_extent,
        ),
        None => (None, None),
    };
    // A refusal only an operator can settle names the result, as it does a
    // single file's; then a truncation hold, then the last failure's code.
    let reason_code = reconciliation_code
        .or(truncation_code)
        .or(last_failure_code)
        .or_else(|| {
            episode_title_hold.then(|| {
                crate::ImportReason::EpisodeTitleNamesAnotherEpisode.code().to_string()
            })
        });
    let result = ImportResult {
        import_id: import_id.to_string(),
        decision,
        skip_reason,
        title_id: Some(title.id.clone()),
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: release_evidence.release_title(None),
        source_path: completed.dest_dir.clone(),
        dest_path: None,
        quality: None,
        episode_ids: attributed_episode_ids,
        file_size_bytes: None,
        link_type: imported_link_type,
        error_message,
        release_burned,
        release_refused,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code,
        needs_reconciliation,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent,
        source_fault,
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    // A refusal an operator must settle is not queued again as a retry.
    let status = if needs_reconciliation {
        status
    } else {
        completed_import_status_for_result(&result, status)
    };
    app.update_import_status_and_notify(import_id, status, result_json)
        .await?;

    if imported_count > 0 && !move_import_has_failure {
        app.append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                title: title_context_snapshot(title),
                media_updates: imported_updates,
                imported_count: imported_count as i32,
                import_id: Some(import_id.to_string()),
                source_system: Some(completed.client_type.clone()),
                source_ref: Some(completed.download_client_item_id.clone()),
                source_title: release_evidence.release_title(None),
                source_path: Some(completed.dest_dir.clone()),
                dest_path: None,
                quality: None,
                episode_ids: imported_episode_ids,
                size_bytes: imported_size_bytes,
                upgrade: imported_upgrade,
                file_placements: imported_placements,
                profile_slot: release_evidence.profile_slot().clone(),
            }),
        ))
        .await?;
    }
    // Nothing was placed for these, so they are reported on their own, whatever
    // the other members did.
    if !recorded_updates.is_empty() {
        app.append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                title: title_context_snapshot(title),
                imported_count: i32::try_from(recorded_updates.len()).unwrap_or(i32::MAX),
                media_updates: recorded_updates,
                import_id: Some(import_id.to_string()),
                source_system: Some(completed.client_type.clone()),
                source_ref: Some(completed.download_client_item_id.clone()),
                source_title: release_evidence.release_title(None),
                source_path: Some(completed.dest_dir.clone()),
                dest_path: None,
                quality: None,
                episode_ids: recorded_episode_ids,
                size_bytes: Some(recorded_size_bytes),
                upgrade: false,
                file_placements: Vec::new(),
                profile_slot: release_evidence.profile_slot().clone(),
            }),
        ))
        .await?;
    }

    Ok(result)
}
enum EpisodeImportOutcome {
    Imported {
        dest_path: String,
        episode_ids: Vec<String>,
        imported_media_file_id: Option<String>,
        reason_code: Option<String>,
        link_type: Option<scryer_domain::ImportStrategy>,
        /// How the file was placed, for the import's record.
        placement: scryer_domain::ImportFilePlacement,
        source_cleanup: Option<Box<scryer_domain::ImportSourceCleanupGuard>>,
        destination_permit: ImportDestinationPermit,
        /// Bytes written for this file, so multi-file imports can report a
        /// total without re-stating the destination paths.
        size_bytes: Option<i64>,
        /// Path of the file this import replaced at a different location
        /// (upgrade only); `None` for a first import or an in-place upgrade.
        previous_path: Option<String>,
        /// The file was imported *and* its release must be burned (D2: an
        /// honest 720p fills an empty scope, but must never come back as an
        /// "upgrade" to the 1080p it advertised).
        ///
        /// Reported rather than carried out, because the write is deduplicated
        /// per download: twelve members of a pack that all trip this must not
        /// write twelve identical blocklist rows. See [`DownloadBlocklistLedger`].
        blocklist_after_import: Option<crate::import_decide::BlocklistDirective>,
        /// Set when an operator imported the file although it is shorter
        /// than its container declares.
        container_truncation: Option<crate::post_download_gate::ContainerTruncation>,
    },
    Skipped {
        message: String,
        reason_code: Option<String>,
        skip_reason: Option<ImportSkipReason>,
        episode_ids: Vec<String>,
        already_present_destination: Option<PresentEpisodeFile>,
        /// The file lost a fair comparison with the library (a `Skip`
        /// disposition), rather than being skipped for a reason an operator
        /// has to resolve.
        refused: bool,
        /// A block on the release name this file earned by losing to the
        /// library. Reported, like `blocklist_after_import`, so a pack writes
        /// one row.
        blocklist: Option<crate::import_decide::BlocklistDirective>,
        /// The container's declared extent when the file was held because it
        /// is shorter than its container declares.
        declared_extent: Option<scryer_media_types::DeclaredExtent>,
        /// Why the source could not be read, when that is why it was skipped.
        source_fault: Option<scryer_domain::ImportSourceFault>,
    },
    Ignored {
        message: String,
        reason_code: String,
        episode_ids: Vec<String>,
    },
    Rejected {
        rejection: crate::post_download_gate::ImportedFileRejection,
        /// What the refusal costs the release (D17). Replaces a
        /// `finalize_before_import: bool` that could only say "blocklist and
        /// reopen" or "do nothing", and so had no way to express a hold — the
        /// third case the import gate genuinely produces.
        disposition: crate::import_decide::RejectionDisposition,
        reason_code: Option<String>,
        episode_ids: Vec<String>,
        /// As on `Skipped`.
        blocklist: Option<crate::import_decide::BlocklistDirective>,
    },
}

/// One blocklist row per completed download, not one per member file.
///
/// A twelve-file season pack that trips a truth verdict used to write twelve
/// identical blocklist entries, each attributed to the one episode its member
/// happened to cover — so the operator saw the same release burned a dozen
/// times and no single row said which season it was. The release is the unit
/// being blocklisted, and a download carries exactly one, so the write is
/// deferred to the end of the file loop and attributed to the *union* of the
/// members' episode ids plus the download's collection scope (review m9).
///
/// The release attempt and the `ImportRejected` domain event ride along with the
/// blocklist for the same reason: one download, one recorded failure.
#[derive(Default)]
pub(super) struct DownloadBlocklistLedger {
    release_title: Option<String>,
    source_path: Option<PathBuf>,
    /// Set by the first member that was *refused*. A refusal outranks an
    /// imported-but-mis-advertised member: it carries the recycle reason and it
    /// is what reopens the scopes.
    rejection: Option<crate::post_download_gate::ImportedFileRejection>,
    /// Reason text from an imported-and-blocklisted member, used only when no
    /// member was refused outright.
    import_reason: Option<String>,
    /// Reason from a member that lost to the library. It blocks the name only
    /// when the download imported nothing: a pack that placed some of its
    /// episodes is not a release that would only be fetched and refused again.
    lost_to_library_reason: Option<String>,
    /// Whether any member of the download imported.
    imported_any: bool,
    episode_ids: Vec<String>,
    /// The members whose import was *refused* — the only scopes a reopen may
    /// touch. `episode_ids` above is the union the blocklist row is attributed
    /// to; a member that imported mis-advertised is in that union but has already
    /// been marked completed and must not be flipped back to `wanted`.
    rejected_episode_ids: Vec<String>,
    collection_id: Option<String>,
}

impl DownloadBlocklistLedger {
    fn for_download(release_evidence: &ReleaseEvidence) -> Self {
        let collection_id = match release_evidence.scope() {
            Some(SubmissionScope::Collection { collection_id }) => Some(collection_id.clone()),
            _ => None,
        };
        Self {
            collection_id,
            ..Self::default()
        }
    }

    fn note_release(&mut self, release_title: &str, source_path: &Path, episode_ids: &[String]) {
        if self.release_title.is_none() {
            self.release_title = Some(release_title.to_string());
            self.source_path = Some(source_path.to_path_buf());
        }
        append_unique_episode_ids(&mut self.episode_ids, episode_ids);
    }

    fn record_rejection(
        &mut self,
        release_title: &str,
        source_path: &Path,
        episode_ids: &[String],
        rejection: &crate::post_download_gate::ImportedFileRejection,
    ) {
        self.note_release(release_title, source_path, episode_ids);
        append_unique_episode_ids(&mut self.rejected_episode_ids, episode_ids);
        if self.rejection.is_none() {
            self.rejection = Some(crate::post_download_gate::ImportedFileRejection {
                message: rejection.message.clone(),
                recycle_reason: rejection.recycle_reason,
                skip_reason: rejection.skip_reason.clone(),
                blocking_rule_codes: rejection.blocking_rule_codes.clone(),
                declared_extent: None,
                source_fault: None,
            });
        }
    }

    fn record_import_blocklist(
        &mut self,
        release_title: &str,
        source_path: &Path,
        episode_ids: &[String],
        reason: String,
    ) {
        self.note_release(release_title, source_path, episode_ids);
        if self.import_reason.is_none() {
            self.import_reason = Some(reason);
        }
    }

    /// A member lost to the library and earned a block on the name, which
    /// stands only if no member of the download imports.
    fn record_lost_to_library(
        &mut self,
        release_title: &str,
        source_path: &Path,
        episode_ids: &[String],
        reason: String,
    ) {
        self.note_release(release_title, source_path, episode_ids);
        if self.lost_to_library_reason.is_none() {
            self.lost_to_library_reason = Some(reason);
        }
    }

    fn note_imported(&mut self) {
        self.imported_any = true;
    }

    /// The one write this download earned, or `None` if it earned none.
    ///
    /// Separated from carrying it out so the accumulation — one release, one
    /// row, the union of the members' episodes — is testable without an app.
    fn planned_write(&self) -> Option<PlannedBlocklistWrite<'_>> {
        let release_title = self.release_title.as_deref()?;
        let source_path = self.source_path.as_deref()?;
        let import_reason = self.import_reason.as_deref().or_else(|| {
            (!self.imported_any)
                .then_some(self.lost_to_library_reason.as_deref())
                .flatten()
        });
        if self.rejection.is_none() && import_reason.is_none() {
            return None;
        }
        Some(PlannedBlocklistWrite {
            release_title,
            source_path,
            rejection: self.rejection.as_ref(),
            import_reason,
            attribution: crate::post_download_gate::BlocklistAttribution {
                episode_ids: &self.episode_ids,
                collection_id: self.collection_id.as_deref(),
                series_movie_link_id: None,
            },
            reopen_episode_ids: &self.rejected_episode_ids,
        })
    }

    /// Write the single entry this download earned, if any.
    async fn finalize(self, app: &AppUseCase, actor: &User, title: &scryer_domain::Title) {
        let Some(write) = self.planned_write() else {
            return;
        };
        if let Some(rejection) = write.rejection {
            crate::post_download_gate::reject_source_file_before_import(
                app,
                crate::domain_events::DomainEventActor::from(actor),
                title,
                write.release_title,
                write.source_path,
                write.attribution,
                // Reopen only the refused members; the row is attributed to
                // the whole union. Empty cannot happen for a recorded
                // rejection, but `None` keeps the default path if it did.
                (!write.reopen_episode_ids.is_empty()).then_some(write.reopen_episode_ids),
                rejection,
            )
            .await;
            return;
        }
        if let Some(reason) = write.import_reason {
            crate::post_download_gate::blocklist_release_for_title(
                app,
                title,
                write.release_title,
                Some(reason.to_string()),
            )
            .await;
        }
    }
}

/// The single blocklist write a download earned, resolved but not yet performed.
pub(super) struct PlannedBlocklistWrite<'a> {
    pub release_title: &'a str,
    pub source_path: &'a Path,
    /// `Some` when a member was refused: the write recycles, reopens and
    /// blocklists. `None` with an `import_reason` means every member imported
    /// and one of them was mis-advertised — blocklist only.
    pub rejection: Option<&'a crate::post_download_gate::ImportedFileRejection>,
    pub import_reason: Option<&'a str>,
    pub attribution: crate::post_download_gate::BlocklistAttribution<'a>,
    /// The refused members — the only scopes the write may reopen. The
    /// attribution above is the union of every member the download covered, so
    /// the blocklist row names the whole release, but a member that imported
    /// mis-advertised has already been marked completed and must not be
    /// flipped back to `wanted` with a file on disk.
    pub reopen_episode_ids: &'a [String],
}

/// A skipped episode file whose destination already holds the identical file
/// (`check_not_already_imported`) is not a rejection: the unit is in place, so
/// the automatic and manual paths both record it as `already_present` and let
/// the download finalize as imported instead of retrying forever.
pub(super) fn episode_skip_is_already_present(skip_reason: Option<&ImportSkipReason>) -> bool {
    matches!(
        skip_reason,
        Some(ImportSkipReason::AlreadyImported | ImportSkipReason::DuplicateFile)
    )
}

fn append_unique_episode_ids(target: &mut Vec<String>, source: &[String]) {
    for episode_id in source {
        if !target.contains(episode_id) {
            target.push(episode_id.clone());
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EpisodeImportSummaryCounts {
    imported: usize,
    ignored: usize,
    skipped: usize,
    rejected: usize,
    failed: usize,
}

/// The one-line summary a mixed-outcome series import records.
///
/// Every rejection reason is listed with how many members it held, most
/// frequent first, so a pack that imported eight members and held eight more
/// says *why* each group was held — not just whatever the last file happened
/// to hit. `Last error` is reserved for members whose import actually failed
/// to execute.
fn episode_import_summary_message(
    counts: EpisodeImportSummaryCounts,
    rejection_reasons: &BTreeMap<String, usize>,
    last_error: Option<&str>,
    last_skipped_message: Option<String>,
) -> Option<String> {
    let EpisodeImportSummaryCounts {
        imported,
        ignored,
        skipped,
        rejected,
        failed,
    } = counts;
    if imported == 0 && failed == 0 && rejected == 0 && skipped > 0 {
        return last_skipped_message;
    }
    if failed == 0 && skipped == 0 && ignored == 0 && rejected == 0 {
        return None;
    }

    let mut summary = format!(
        "{imported} imported, {ignored} ignored, {skipped} skipped, {rejected} rejected, {failed} failed"
    );
    if rejected > 0 {
        let mut reasons: Vec<(&String, &usize)> = rejection_reasons.iter().collect();
        reasons.sort_by(|left, right| right.1.cmp(left.1).then_with(|| left.0.cmp(right.0)));
        let listed = reasons
            .iter()
            .map(|(message, count)| format!("{count} × {message}"))
            .collect::<Vec<_>>()
            .join(" | ");
        if !listed.is_empty() {
            summary.push_str(". Rejected: ");
            summary.push_str(&listed);
        }
    }
    if let Some(error) = last_error
        && (failed > 0 || rejection_reasons.is_empty())
    {
        summary.push_str(". Last error: ");
        summary.push_str(error);
    }
    Some(summary)
}

#[cfg(all(test, unit_test_group = "2"))]
mod episode_import_summary_message_tests {
    use super::*;

    fn counts(
        imported: usize,
        rejected: usize,
        failed: usize,
        skipped: usize,
    ) -> EpisodeImportSummaryCounts {
        EpisodeImportSummaryCounts {
            imported,
            ignored: 0,
            skipped,
            rejected,
            failed,
        }
    }

    #[test]
    fn every_rejection_reason_is_counted_most_frequent_first() {
        let reasons = BTreeMap::from([
            ("could not identify this pack member".to_string(), 1),
            ("outside the seasons declared by this pack".to_string(), 7),
        ]);
        assert_eq!(
            episode_import_summary_message(
                counts(8, 8, 0, 0),
                &reasons,
                Some("could not identify this pack member"),
                None,
            )
            .as_deref(),
            Some(
                "8 imported, 0 ignored, 0 skipped, 8 rejected, 0 failed. Rejected: 7 × outside the seasons declared by this pack | 1 × could not identify this pack member"
            )
        );
    }

    #[test]
    fn execution_failure_keeps_its_last_error() {
        assert_eq!(
            episode_import_summary_message(
                counts(0, 0, 1, 0),
                &BTreeMap::new(),
                Some("unexpected hardlink failure"),
                None,
            )
            .as_deref(),
            Some(
                "0 imported, 0 ignored, 0 skipped, 0 rejected, 1 failed. Last error: unexpected hardlink failure"
            )
        );
    }

    #[test]
    fn rejections_alongside_a_failure_report_both() {
        let reasons = BTreeMap::from([("held for manual import".to_string(), 1)]);
        assert_eq!(
            episode_import_summary_message(counts(1, 1, 1, 0), &reasons, Some("disk full"), None,)
                .as_deref(),
            Some(
                "1 imported, 0 ignored, 0 skipped, 1 rejected, 1 failed. Rejected: 1 × held for manual import. Last error: disk full"
            )
        );
    }

    #[test]
    fn all_skipped_reports_the_skip_message_alone() {
        assert_eq!(
            episode_import_summary_message(
                counts(0, 0, 0, 2),
                &BTreeMap::new(),
                None,
                Some("nothing wanted".to_string()),
            )
            .as_deref(),
            Some("nothing wanted")
        );
    }

    #[test]
    fn clean_import_has_no_summary() {
        assert_eq!(
            episode_import_summary_message(counts(3, 0, 0, 0), &BTreeMap::new(), None, None),
            None
        );
    }
}

fn aggregate_episode_import_outcome(
    import_mode: scryer_domain::ImportMode,
    imported_count: usize,
    rejected_count: usize,
    failed_count: usize,
    last_rejection_skip_reason: Option<ImportSkipReason>,
    last_skipped_skip_reason: Option<ImportSkipReason>,
) -> (ImportDecision, ImportStatus, Option<ImportSkipReason>) {
    if import_mode == scryer_domain::ImportMode::Move && failed_count > 0 {
        (ImportDecision::Failed, ImportStatus::Failed, None)
    } else if rejected_count > 0 {
        (
            ImportDecision::Rejected,
            ImportStatus::Failed,
            last_rejection_skip_reason,
        )
    } else if imported_count > 0 {
        (ImportDecision::Imported, ImportStatus::Completed, None)
    } else if failed_count > 0 {
        (ImportDecision::Failed, ImportStatus::Failed, None)
    } else {
        (
            ImportDecision::Skipped,
            ImportStatus::Skipped,
            last_skipped_skip_reason,
        )
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod aggregate_episode_import_outcome_tests {
    use super::*;

    #[test]
    fn imported_member_wins_over_another_non_move_failure() {
        assert_eq!(
            aggregate_episode_import_outcome(
                scryer_domain::ImportMode::HardlinkOrCopy,
                1,
                0,
                1,
                None,
                None,
            ),
            (ImportDecision::Imported, ImportStatus::Completed, None)
        );
    }

    #[test]
    fn rejected_member_wins_over_another_import() {
        assert_eq!(
            aggregate_episode_import_outcome(
                scryer_domain::ImportMode::HardlinkOrCopy,
                1,
                1,
                0,
                Some(ImportSkipReason::PolicyMismatch),
                None,
            ),
            (
                ImportDecision::Rejected,
                ImportStatus::Failed,
                Some(ImportSkipReason::PolicyMismatch),
            )
        );
    }

    #[test]
    fn move_failure_wins_over_another_import() {
        assert_eq!(
            aggregate_episode_import_outcome(scryer_domain::ImportMode::Move, 1, 0, 1, None, None,),
            (ImportDecision::Failed, ImportStatus::Failed, None)
        );
    }

    #[test]
    fn all_ignored_members_are_skipped() {
        assert_eq!(
            aggregate_episode_import_outcome(
                scryer_domain::ImportMode::HardlinkOrCopy,
                0,
                0,
                0,
                None,
                None,
            ),
            (ImportDecision::Skipped, ImportStatus::Skipped, None)
        );
    }

    #[test]
    fn all_failed_members_fail() {
        assert_eq!(
            aggregate_episode_import_outcome(
                scryer_domain::ImportMode::HardlinkOrCopy,
                0,
                0,
                1,
                None,
                None,
            ),
            (ImportDecision::Failed, ImportStatus::Failed, None)
        );
    }
}

async fn expected_episode_ids_for_completed_download(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
) -> Option<HashSet<String>> {
    if let Some(scope) = release_evidence.scope()
        && let Some(ids) =
            expected_episode_ids_from_submission_scope(app, title, scope, false).await
        && !ids.is_empty()
    {
        return Some(ids);
    }
    let release_title = release_evidence.release_title(None)?;
    expected_episode_ids_from_release_title(app, title, &release_title).await
}
/// The episodes a grab's submission scope names outright, used by the import
/// gate and completion verification when no stronger pack proof applies.
/// A collection (season) scope names every episode of the season: monitoring
/// decides what Scryer searches for, never which downloaded file belongs to
/// the grab. Verification alone passes `monitored_collection_preference` so a
/// season pack that lacks a file for an unmonitored episode still counts as
/// complete; title/series-movie/orphan scopes name none.
pub(crate) async fn expected_episode_ids_from_submission_scope(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    scope: &SubmissionScope,
    monitored_collection_preference: bool,
) -> Option<HashSet<String>> {
    match scope {
        SubmissionScope::Episode { episode_id } => Some(HashSet::from([episode_id.clone()])),
        SubmissionScope::EpisodeSet { episode_ids } => Some(episode_ids.iter().cloned().collect()),
        SubmissionScope::Collection { collection_id } => {
            if monitored_collection_preference
                && let Some(monitored) =
                    episode_ids_for_collection(app, title, collection_id, true).await
            {
                return Some(monitored);
            }
            episode_ids_for_collection(app, title, collection_id, false).await
        }
        SubmissionScope::Title | SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan => {
            None
        }
    }
}
async fn expected_episode_ids_from_release_title(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_title: &str,
) -> Option<HashSet<String>> {
    let parsed = normalize_release_title_signal(parse_release_metadata(release_title));
    let ep_meta = parsed.episode.as_ref()?;
    let season = ep_meta.season.unwrap_or(1).to_string();
    let mut episodes = resolve_target_episodes(app, title, ep_meta, &season).await;

    if episodes.is_empty() {
        None
    } else {
        Some(episodes.drain(..).map(|episode| episode.id).collect())
    }
}
fn resolved_episode_ids_are_within_expected(
    target_episode_ids: &[String],
    expected_episode_ids: &HashSet<String>,
) -> bool {
    // An unresolved file binds to nothing, so it is never "within" the grabbed
    // release; the caller rejects that case first with a more precise reason.
    !target_episode_ids.is_empty()
        && target_episode_ids
            .iter()
            .all(|episode_id| expected_episode_ids.contains(episode_id))
}
async fn episode_ids_for_collection(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    collection_id: &str,
    monitored_only: bool,
) -> Option<HashSet<String>> {
    match app
        .services
        .catalog
        .shows
        .list_episodes_for_collection(collection_id)
        .await
    {
        Ok(episodes) => {
            let ids: HashSet<String> = episodes
                .into_iter()
                .filter(|episode| episode.title_id == title.id)
                .filter(|episode| !monitored_only || episode.monitored)
                .map(|episode| episode.id)
                .collect();
            (!ids.is_empty()).then_some(ids)
        }
        Err(err) => {
            tracing::warn!(
                error = %err,
                collection_id,
                title_id = %title.id,
                "failed to resolve expected grabbed-release episode set"
            );
            None
        }
    }
}
pub(crate) async fn cleanup_superseded_episode_incumbents(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    superseded: &[crate::EpisodeScopedMediaFile],
    replacement_file_id: &str,
    replacement_path: &Path,
    replacement_profile_slot: &scryer_domain::ProfileSlot,
) {
    let depth = app.resolve_verification_depth().await;
    for incumbent in superseded {
        // A file another quality profile keeps is never this upgrade's to
        // recycle, whatever admission handed in.
        if incumbent.media_file.profile_slot != *replacement_profile_slot {
            tracing::warn!(
                file_id = %incumbent.media_file.id,
                replacement_file_id,
                "superseded episode incumbent is kept for another quality profile; leaving it in place"
            );
            continue;
        }
        let mut recycle_result = None;
        let old_path =
            crate::stored_paths::stored_path_to_path_buf(&incumbent.media_file.file_path);
        // Read without following, so a library link whose target is gone
        // still counts as present and is cleaned up as a link.
        let Some(old_present) = Disk::process().fresh(&old_path).await.exists() else {
            tracing::warn!(
                path = %old_path.display(),
                file_id = %incumbent.media_file.id,
                "superseded episode incumbent could not be read; keeping its database record"
            );
            continue;
        };
        if old_present {
            let old_file_recycle_context = match crate::upgrade::resolve_old_file_recycle_context(
                app,
                title,
                &incumbent.media_file,
            )
            .await
            {
                Ok(context) => context,
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        path = %old_path.display(),
                        file_id = %incumbent.media_file.id,
                        "failed to resolve recycle context for superseded episode incumbent; keeping its database record to avoid orphaning the on-disk file"
                    );
                    continue;
                }
            };
            let metadata = crate::recycle_bin::ReplacedMediaRecycleMetadata {
                original_path: &incumbent.media_file.file_path,
                original_file_id: &incumbent.media_file.id,
                size_bytes: incumbent.media_file.size_bytes as u64,
                title_id: &title.id,
                media_root: Some(old_file_recycle_context.media_root.as_str()),
                media_row: Some(
                    crate::recycle_bin::RecycledMediaRowSnapshot::from_media_file(
                        &incumbent.media_file,
                    ),
                ),
                episode_ids: if incumbent.primary_episode_ids.is_empty() {
                    incumbent.episode_ids.clone()
                } else {
                    incumbent.primary_episode_ids.clone()
                },
            };

            match crate::recycle_bin::recycle_replaced_media_file(
                &old_file_recycle_context.recycle_config,
                &old_path,
                metadata,
                true,
                depth,
            )
            .await
            {
                Ok(result) => recycle_result = result,
                // An enabled bin takes a link as a link. With the bin off a
                // link inside the media roots is refused by the bin, and the
                // link alone is removed here, never what it names.
                Err(error)
                    if error.validation_reason().and_then(crate::LibraryReason::parse)
                        == Some(crate::LibraryReason::SymlinkRefused) =>
                {
                    if let Err(error) =
                        crate::upgrade::remove_superseded_library_link(&old_path).await
                    {
                        tracing::warn!(
                            error = %error,
                            path = %old_path.display(),
                            file_id = %incumbent.media_file.id,
                            "failed to remove superseded episode incumbent link; keeping its database record"
                        );
                        continue;
                    }
                }
                Err(error) => {
                    // Physical cleanup failed or was refused for safety. The file is
                    // still on disk, so keep its database record rather than orphaning
                    // the file; a later upgrade can retry cleanup.
                    tracing::warn!(
                        error = %error,
                        path = %old_path.display(),
                        file_id = %incumbent.media_file.id,
                        "failed to recycle superseded episode incumbent; keeping its database record to avoid orphaning the on-disk file"
                    );
                    continue;
                }
            }
        }

        if let Err(error) = app
            .append_domain_event(new_title_domain_event(
                None,
                title,
                DomainEventPayload::MediaFileDeleted(scryer_domain::MediaFileDeletedEventData {
                    title: title_context_snapshot(title),
                    media_updates: vec![deleted_media_update(
                        incumbent.media_file.file_path.clone(),
                    )],
                    file_id: Some(incumbent.media_file.id.clone()),
                    reason: scryer_domain::MediaFileDeletedReason::UpgradeCleanup,
                    episode_ids: incumbent.episode_ids.clone(),
                    profile_slot: incumbent.media_file.profile_slot.clone(),
                }),
            ))
            .await
        {
            tracing::warn!(
                error = %error,
                file_id = %incumbent.media_file.id,
                "failed to emit superseded episode cleanup event"
            );
        }

        let deleted_record = match app
            .delete_media_file_record_with_dependents(&incumbent.media_file.id)
            .await
        {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    file_id = %incumbent.media_file.id,
                    "failed to delete superseded episode media file record"
                );
                false
            }
        };

        if deleted_record
            && let Err(error) = crate::recycle_bin::commit_recycle_entry(
                &recycle_result,
                replacement_file_id,
                replacement_path,
            )
            .await
        {
            tracing::warn!(
                error = %error,
                file_id = %incumbent.media_file.id,
                "superseded recycle entry could not be committed; it will not auto-purge"
            );
        }
    }
}
/// Why an obfuscated video file's episode identity could not be trusted, as an
/// actionable operator message; `None` when the file name carries usable
/// release signal of its own (the generic message then applies).
fn ambiguous_obfuscated_episode_message(
    source_video: &Path,
    release_evidence: &ReleaseEvidence,
    video_file_count: usize,
) -> Option<String> {
    let file_info = parsed_release_from_file_stem(source_video);
    if has_usable_release_title_signal(&file_info) {
        return None;
    }

    if video_file_count > 1 {
        // With other video files in the download each member must identify
        // itself (`build_augmented_episode_import_metadata_for_title`); the
        // release name's numbering was never applied to this file.
        return Some(format!(
            "Automatic import could not identify the episode for this file: this download contains {video_file_count} video files and this file's name is obfuscated. Open Manual Import and assign the correct season and episode."
        ));
    }

    let release_title = release_evidence.release_title(Some(source_video))?;
    let release_info = normalize_release_title_signal(parse_release_metadata(&release_title));
    let episode = release_info.episode.as_ref()?;
    if episode.season.is_some() {
        return None;
    }
    let episode_number = episode
        .episode_numbers
        .first()
        .copied()
        .or(episode.absolute_episode)
        .or_else(|| episode.absolute_episode_numbers.first().copied())?;

    Some(format!(
        "Automatic import could not choose a season for episode {episode_number}: the release name does not include a season and the downloaded filename is obfuscated. Open Manual Import and assign the correct season and episode."
    ))
}

fn sole_submission_episode_id(
    release_evidence: &ReleaseEvidence,
    other_video_files: bool,
) -> Option<&str> {
    if other_video_files {
        return None;
    }

    match release_evidence.scope()? {
        SubmissionScope::Episode { episode_id } => Some(episode_id.as_str()),
        SubmissionScope::EpisodeSet { episode_ids } if episode_ids.len() == 1 => {
            episode_ids.first().map(String::as_str)
        }
        _ => None,
    }
}

async fn grabbed_episode_fallback(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    other_video_files: bool,
) -> AppResult<Option<scryer_domain::Episode>> {
    let Some(episode_id) = sole_submission_episode_id(release_evidence, other_video_files) else {
        return Ok(None);
    };
    let Some(episode) = app
        .services
        .catalog
        .shows
        .get_episode_by_id(episode_id)
        .await?
    else {
        tracing::warn!(
            episode_id,
            title_id = %title.id,
            "import: acquisition episode no longer exists; falling back to artifact parsing"
        );
        return Ok(None);
    };
    if episode.title_id != title.id {
        tracing::warn!(
            episode_id,
            scoped_title_id = %episode.title_id,
            import_title_id = %title.id,
            "import: acquisition episode belongs to another title; falling back to artifact parsing"
        );
        return Ok(None);
    }
    Ok(Some(episode))
}

/// Reconcile alternate numbering only when the file and the original grab
/// independently corroborate the one catalog episode Scryer submitted.
///
/// Scene releases can carry a collection's local numbering while the catalog
/// has that content in a different season. A parseable filename normally wins,
/// but once that filename resolves to no catalog episode, this narrowly admits
/// the scoped episode when the series title matches exactly, its episode title
/// is a near match, and both episode numbers agree.
async fn reconcile_unresolved_scene_episode_from_scoped_release(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    source_video: &Path,
    other_video_files: bool,
) -> AppResult<Option<scryer_domain::Episode>> {
    let Some(scoped_episode) =
        grabbed_episode_fallback(app, title, release_evidence, other_video_files).await?
    else {
        return Ok(None);
    };

    // Read the file with the title's own context first, the same way the pack
    // lanes and the manual preview do, so all three agree on what a member
    // names; the context-free stem parse still backs it up.
    let catalog = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .unwrap_or_default();
    let file_metadata = parsed_pack_member_identity_for_catalog(title, source_video, &catalog);
    let Some(file_episode) = file_metadata.episode.as_ref() else {
        return Ok(None);
    };
    let [file_episode_number] = file_episode.episode_numbers.as_slice() else {
        return Ok(None);
    };
    let Some(scoped_episode_number) = scoped_episode
        .episode_number
        .as_deref()
        .and_then(|number| number.parse::<u32>().ok())
    else {
        return Ok(None);
    };
    if *file_episode_number != scoped_episode_number
        || !parsed_title_matches_catalog_title(&file_metadata, title)
        || !source_fuzzily_matches_catalog_episode_title(title, source_video, &scoped_episode)
    {
        return Ok(None);
    }

    let Some(release_title) = release_evidence.release_title(None) else {
        return Ok(None);
    };
    let release_metadata =
        normalize_release_title_signal(parse_import_release_for_title(&release_title, title));
    let Some(release_episode) = release_metadata.episode.as_ref() else {
        return Ok(None);
    };
    let release_season = release_episode.season.unwrap_or(1).to_string();
    let release_targets =
        resolve_target_episodes(app, title, release_episode, &release_season).await;
    if release_targets.len() != 1 || release_targets[0].id != scoped_episode.id {
        return Ok(None);
    }

    tracing::debug!(
        file = %source_video.display(),
        title_id = %title.id,
        episode_id = %scoped_episode.id,
        "import: reconciled alternate scene numbering from scoped release evidence"
    );
    Ok(Some(scoped_episode))
}

fn parsed_title_matches_catalog_title(
    parsed: &crate::ParsedReleaseMetadata,
    title: &scryer_domain::Title,
) -> bool {
    // A parsed title variant equal to a name the catalog itself carries keeps
    // matching as it always has, even beside a second name the catalog lacks.
    let variants = if parsed.normalized_title_variants.is_empty() {
        std::slice::from_ref(&parsed.normalized_title)
    } else {
        parsed.normalized_title_variants.as_slice()
    };
    let names_catalog_title = variants
        .iter()
        .any(|name| exact_title_name_matches(name, title, &[]));
    let custom_aliases = title.custom_search_aliases();
    if custom_aliases.is_empty()
        && (names_catalog_title
            || !variants
                .iter()
                .any(|name| matches_written_spelling_of_name(name, title)))
    {
        return names_catalog_title;
    }
    // A match that rests on a custom search alias, or on a name written
    // without its apostrophe, must account for the whole title zone, so such
    // a name contained in a longer one is not enough.
    let context = crate::build_release_parse_context(title, None, None, None);
    let analysis = crate::analyze_release_for_target(&parsed.raw_title, &context);
    let Some(candidate) = analysis.best_candidate() else {
        return false;
    };
    if candidate.context_title_matches.is_empty() {
        return std::iter::once(&parsed.normalized_title)
            .chain(parsed.normalized_title_variants.iter())
            .any(|name| exact_catalog_title_name_matches(name, title));
    }
    let matched_spans = candidate
        .context_title_matches
        .iter()
        .filter(|matched| {
            matched.kind != crate::release_parser::ContextTitleMatchKind::EpisodeTitle
                && exact_catalog_title_name_matches(&matched.normalized, title)
        })
        .map(|matched| matched.token_range)
        .collect::<Vec<_>>();
    let Some(first_match_start) = matched_spans.iter().map(|span| span.start_token).min() else {
        return false;
    };
    // The parser also found a name the catalog carries itself, so the match
    // does not rest on the custom alias alone.
    let matches_catalog_name = candidate.context_title_matches.iter().any(|matched| {
        matched.kind != crate::release_parser::ContextTitleMatchKind::EpisodeTitle
            && exact_title_name_matches(&matched.normalized, title, &[])
    });
    let uses_custom_alias = candidate.context_title_matches.iter().any(|matched| {
        custom_aliases.iter().any(|alias| {
            crate::app_usecase_rss::normalize_for_matching(alias)
                == crate::app_usecase_rss::normalize_for_matching(&matched.normalized)
        })
    });
    // An alias-backed absolute parse must not hide an explicit season/episode
    // coordinate outside the alias. Let Manual Import resolve that ambiguity.
    if uses_custom_alias
        && candidate
            .projected
            .episode
            .as_ref()
            .is_some_and(|episode| episode.season.is_none() && episode.absolute_episode.is_some())
        && analysis.tokens.iter().enumerate().any(|(index, token)| {
            token.normalized.starts_with('S')
                && token.normalized.contains('E')
                && !matched_spans
                    .iter()
                    .any(|span| (span.start_token..span.end_token).contains(&index))
                && crate::parse_release_metadata_for_target(&token.raw, &context)
                    .episode
                    .is_some_and(|episode| episode.season.is_some())
        })
    {
        return false;
    }
    // Numeric ordinal/range prefixes are not title words. A known alias must
    // account for the rest of the title zone, never just a contained name.
    // The parser reads a written name past the alias (`Alias 2`) as its own.
    // A name known only by its spelling without an apostrophe is weaker
    // evidence: a number in front of it may be part of another title's name.
    let names_known_spelling =
        |name: &str| exact_title_name_matches(name, title, &custom_aliases);
    let may_follow_number = names_known_spelling(&candidate.projected.normalized_title)
        && candidate.context_title_matches.iter().any(|matched| {
            matched.kind != crate::release_parser::ContextTitleMatchKind::EpisodeTitle
                && matched.token_range.start_token == first_match_start
                && names_known_spelling(&matched.normalized)
        });
    (matches_catalog_name && names_catalog_title)
        || exact_catalog_title_name_matches(&candidate.projected.normalized_title, title)
            && candidate.zones.title_zones.iter().all(|zone| {
            (zone.start_token..zone.end_token).all(|index| {
                (may_follow_number
                    && index < first_match_start
                    && !analysis.tokens[index].raw.chars().any(char::is_alphabetic))
                    || matched_spans
                        .iter()
                        .any(|span| (span.start_token..span.end_token).contains(&index))
            })
        })
}

/// Exact match against the catalog's own names and the custom search aliases.
/// A name with an apostrophe inside a word also matches its spelling without
/// one, as release names usually drop it.
fn exact_catalog_title_name_matches(candidate: &str, title: &scryer_domain::Title) -> bool {
    exact_title_name_matches(candidate, title, &title.custom_search_aliases())
        || matches_written_spelling_of_name(candidate, title)
}

/// Whether `candidate` is one of the title's names, or a custom search alias,
/// in a spelling release names use for it: without the apostrophe the name
/// has inside a word, with its `&` written as the conjunction of the name's
/// language, or both.
fn matches_written_spelling_of_name(candidate: &str, title: &scryer_domain::Title) -> bool {
    use scryer_domain::title_spelling::{
        ampersand_written_forms, title_lookup_form, title_lookup_form_without_apostrophes,
    };
    let custom_aliases = title.custom_search_aliases();
    let normalized = crate::app_usecase_rss::normalize_for_matching(candidate);
    if normalized.is_empty() {
        return false;
    }
    let title_language = title.metadata_language.as_deref();
    std::iter::once((title.name.as_str(), title_language))
        .chain(title.aliases.iter().map(|alias| (alias.as_str(), title_language)))
        .chain(
            title
                .tagged_aliases
                .iter()
                .map(|alias| (alias.name.as_str(), Some(alias.language.as_str()))),
        )
        .chain(custom_aliases.iter().map(|alias| (alias.as_str(), None)))
        .any(|(name, language)| {
            title_lookup_form_without_apostrophes(name).is_some_and(|form| form == normalized)
                || ampersand_written_forms(name, language).iter().any(|written| {
                    title_lookup_form(written) == normalized
                        || title_lookup_form_without_apostrophes(written)
                            .is_some_and(|form| form == normalized)
                })
        })
}

/// The names the catalog itself carries for the title.
fn own_names(title: &scryer_domain::Title) -> impl Iterator<Item = &str> {
    std::iter::once(title.name.as_str())
        .chain(title.aliases.iter().map(String::as_str))
        .chain(title.tagged_aliases.iter().map(|alias| alias.name.as_str()))
}

/// Exact match against the catalog's own names plus `extra_names`.
fn exact_title_name_matches(
    candidate: &str,
    title: &scryer_domain::Title,
    extra_names: &[String],
) -> bool {
    let normalized = crate::app_usecase_rss::normalize_for_matching(candidate);
    !normalized.is_empty()
        && own_names(title)
            .chain(extra_names.iter().map(String::as_str))
            .any(|name| crate::app_usecase_rss::normalize_for_matching(name) == normalized)
}

/// Match only a member's episode-title text with typo tolerance. Series title
/// identity is checked separately and always stays exact (canonical or alias).
fn source_fuzzily_matches_catalog_episode_title(
    title: &scryer_domain::Title,
    source_video: &Path,
    episode: &scryer_domain::Episode,
) -> bool {
    let Some(expected_title) = episode
        .title
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    else {
        return false;
    };
    let Some(stem) = source_video_stem(Some(source_video)) else {
        return false;
    };
    let expected = crate::app_usecase_rss::normalize_for_matching(expected_title);
    if expected.is_empty() {
        return false;
    }

    let context = crate::build_release_parse_context(title, Some(episode), None, None);
    let analysis = crate::analyze_release_for_target(&stem, &context);
    let Some(candidate) = analysis.best_candidate() else {
        return false;
    };
    if candidate.context_title_matches.iter().any(|context_match| {
        context_match.kind == crate::release_parser::ContextTitleMatchKind::EpisodeTitle
            && !candidate.zones.title_zones.iter().any(|title_zone| {
                context_match.token_range.start_token < title_zone.end_token
                    && title_zone.start_token < context_match.token_range.end_token
            })
    }) {
        return true;
    }

    let unmatched_tokens: Vec<_> = candidate
        .unconsumed_tokens
        .iter()
        .filter_map(|span| stem.get(span.start..span.end))
        .filter(|token| token.chars().any(|character| character.is_alphanumeric()))
        .collect();
    let max_window_tokens = expected_title
        .split_whitespace()
        .count()
        .saturating_add(2)
        .max(1);
    for start in 0..unmatched_tokens.len() {
        let mut phrase = String::new();
        for token in unmatched_tokens.iter().skip(start).take(max_window_tokens) {
            if !phrase.is_empty() {
                phrase.push(' ');
            }
            phrase.push_str(token);
            let normalized = crate::app_usecase_rss::normalize_for_matching(&phrase);
            if !normalized.is_empty()
                && normalized_episode_title_matches_or_is_near_match(&normalized, &expected)
            {
                return true;
            }
        }
    }
    false
}

/// The words of the file's name that its series name and numbering do not
/// account for, to compare with other episodes' titles. `None`, before any
/// episode list is read, when there is nothing to compare: the name carries
/// no such words, it is numbered by air date, or it carries `resolved`'s own
/// title, in full, nearly, or by that title's first significant words.
fn episode_title_words_to_check(
    title: &scryer_domain::Title,
    source_video: &Path,
    resolved: &scryer_domain::Episode,
) -> Option<Vec<String>> {
    let resolved_name = resolved.title.as_deref()?.trim();
    let resolved_title = crate::app_usecase_rss::normalize_for_matching(resolved_name);
    if resolved_title.is_empty() {
        return None;
    }
    let stem = source_video_stem(Some(source_video))?;
    let context = crate::build_release_parse_context(title, Some(resolved), None, None);
    let analysis = crate::analyze_release_for_target(&stem, &context);
    let candidate = analysis.best_candidate()?;
    if candidate.context_title_matches.iter().any(|context_match| {
        context_match.kind == crate::release_parser::ContextTitleMatchKind::EpisodeTitle
    }) {
        return None;
    }
    // A daily show's name carries guests and topics, not another episode's
    // number, and its date already names the episode.
    if candidate
        .projected
        .episode
        .as_ref()
        .is_some_and(|episode| episode.air_date.is_some())
    {
        return None;
    }
    let leftover = words_after_episode_marker(&analysis, candidate).unwrap_or_else(|| {
        candidate
            .unconsumed_tokens
            .iter()
            .filter_map(|span| stem.get(span.start..span.end))
            .filter(|token| token.chars().any(char::is_alphanumeric))
            .map(str::to_string)
            .collect()
    });
    if leftover.is_empty() {
        return None;
    }
    // The resolved episode's own title, in full or nearly.
    let resolved_words = resolved_name.split_whitespace().count().max(1);
    for start in 0..leftover.len() {
        let mut phrase = String::new();
        for token in leftover.iter().skip(start).take(resolved_words + 2) {
            if !phrase.is_empty() {
                phrase.push(' ');
            }
            phrase.push_str(token);
            let normalized = crate::app_usecase_rss::normalize_for_matching(&phrase);
            if !normalized.is_empty()
                && normalized_episode_title_matches_or_is_near_match(&normalized, &resolved_title)
            {
                return None;
            }
        }
    }
    // Or its first significant words, as a shortened or reworded title.
    let lead = episode_title_lead(resolved_name);
    if !lead.is_empty() {
        let name = crate::app_usecase_rss::normalize_for_matching(&leftover.join(" "));
        if name.contains(&lead) {
            return None;
        }
    }
    Some(leftover)
}

/// The words of the name between its episode marker and the first metadata
/// after them (`Series - S02E06 - Into the Final Eight [WEBDL-1080p]` gives
/// `Into the Final Eight`). Bracketed text and metadata tokens are left out;
/// the release group is metadata. `None` when the name has no episode
/// marker after the series title, and the parser's leftover words are used
/// instead.
fn words_after_episode_marker(
    analysis: &crate::release_parser::ReleaseParseAnalysis,
    candidate: &scryer_release_parser::ReleaseParseCandidate,
) -> Option<Vec<String>> {
    use scryer_release_parser::TokenRole;
    let tokens = &analysis.tokens;
    let annotations = &analysis.annotations;
    let is_marker = |index: usize| {
        tokens[index].bracket_depth == 0
            && annotations.get(index).is_some_and(|annotation| {
                matches!(
                    annotation.primary_role,
                    TokenRole::EpisodeMarker
                        | TokenRole::AbsoluteEpisodeMarker
                        | TokenRole::SeasonMarker
                )
            })
    };
    // The series title ends where its context match, or else the first
    // observed title segment, ends.
    let title_end = candidate
        .context_title_matches
        .iter()
        .filter(|context_match| {
            context_match.kind != crate::release_parser::ContextTitleMatchKind::EpisodeTitle
        })
        .map(|context_match| context_match.token_range.end_token)
        .min()
        .or_else(|| {
            candidate
                .title_segments
                .first()
                .map(|segment| segment.token_end)
        })
        .unwrap_or(0);
    let marker = (title_end..tokens.len()).find(|&index| is_marker(index))?;
    let after = (marker..tokens.len())
        .find(|&index| !is_marker(index))
        .unwrap_or(tokens.len());
    let mut metadata: HashSet<usize> = candidate.metadata.token_indices.iter().copied().collect();
    if let Some(group) = candidate.zones.release_group_span {
        metadata.extend(group.start_token..group.end_token);
    }
    let mut words = Vec::new();
    for (index, token) in tokens.iter().enumerate().skip(after) {
        if token.bracket_depth > 0 {
            continue;
        }
        let tagged = metadata.contains(&index)
            || annotations.get(index).is_some_and(|annotation| {
                !annotation.may_be_title_word
                    && !matches!(
                        annotation.primary_role,
                        TokenRole::TitleWord | TokenRole::Noise
                    )
            });
        if tagged {
            if words.is_empty() {
                continue;
            }
            break;
        }
        if token.raw.chars().any(char::is_alphanumeric) {
            words.push(token.raw.clone());
        }
    }
    Some(words)
}

/// The one other episode of the series whose title `words` carry, when they
/// do not carry the title of `resolved`, the episode the file's number
/// resolved to (see [`episode_title_words_to_check`]). Only a distinctive
/// title counts: two words or more, or eight normalized characters, unique in
/// the series, and not a generic one such as "Episode 7", "Pilot" or "Part
/// 2". A title that shares its base with the resolved episode's, as the parts
/// of a two-parter do, or that contains it or is contained in it, never
/// counts. `None` when no other episode or more than one matches.
fn episode_title_names_another_episode<'a>(
    words: &[String],
    resolved: &scryer_domain::Episode,
    episodes: &'a [scryer_domain::Episode],
) -> Option<&'a scryer_domain::Episode> {
    let resolved_name = resolved.title.as_deref()?.trim();
    let resolved_title = crate::app_usecase_rss::normalize_for_matching(resolved_name);
    let resolved_base = episode_title_base(resolved_name);
    let mut title_counts: HashMap<String, usize> = HashMap::new();
    for episode in episodes {
        if let Some(name) = episode.title.as_deref() {
            let normalized = crate::app_usecase_rss::normalize_for_matching(name);
            if !normalized.is_empty() {
                *title_counts.entry(normalized).or_insert(0) += 1;
            }
        }
    }
    // Distinctive titles of the other episodes, by normalized length, so each
    // phrase of the name is compared only with titles it could be near.
    let mut by_length: HashMap<usize, Vec<(String, &scryer_domain::Episode)>> = HashMap::new();
    let mut max_words = 1;
    for episode in episodes {
        if episode.id == resolved.id {
            continue;
        }
        let Some(name) = episode.title.as_deref() else {
            continue;
        };
        let normalized = crate::app_usecase_rss::normalize_for_matching(name);
        let word_count = name.split_whitespace().count();
        let base = episode_title_base(name);
        if normalized.is_empty()
            || normalized == resolved_title
            || normalized.contains(&resolved_title)
            || resolved_title.contains(&normalized)
            || (!base.is_empty()
                && !resolved_base.is_empty()
                && (base.contains(&resolved_base) || resolved_base.contains(&base)))
            || title_counts.get(&normalized).copied() != Some(1)
            || (word_count < 2 && normalized.chars().count() < 8)
            || episode_title_is_generic(name)
        {
            continue;
        }
        max_words = max_words.max(word_count);
        by_length
            .entry(normalized.chars().count())
            .or_default()
            .push((normalized, episode));
    }
    if by_length.is_empty() {
        return None;
    }

    let max_window = max_words.saturating_add(2);
    let mut named: Option<&scryer_domain::Episode> = None;
    for start in 0..words.len() {
        let mut phrase = String::new();
        for token in words.iter().skip(start).take(max_window) {
            if !phrase.is_empty() {
                phrase.push(' ');
            }
            phrase.push_str(token);
            let normalized = crate::app_usecase_rss::normalize_for_matching(&phrase);
            let length = normalized.chars().count();
            if length == 0 {
                continue;
            }
            for nearby in length.saturating_sub(3)..=length + 3 {
                for (expected, episode) in by_length.get(&nearby).into_iter().flatten() {
                    if !normalized_episode_title_matches_or_is_near_match(&normalized, expected) {
                        continue;
                    }
                    match named {
                        None => named = Some(*episode),
                        Some(other) if other.id == episode.id => {}
                        Some(_) => return None,
                    }
                }
            }
        }
    }
    named
}

/// Words that carry no meaning of their own at the start of a title.
const EPISODE_TITLE_STOP_WORDS: &[&str] = &["the", "a", "an", "of", "and", "in", "on", "to", "at"];

fn episode_title_words(name: &str) -> impl Iterator<Item = &str> {
    name.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

/// The first two significant words of an episode title, normalized: what a
/// shortened or reworded name of that episode keeps. Empty when the title has
/// no significant word long enough to tell it apart.
fn episode_title_lead(name: &str) -> String {
    let significant: Vec<&str> = episode_title_words(name)
        .filter(|word| {
            !EPISODE_TITLE_STOP_WORDS
                .iter()
                .any(|stop| stop.eq_ignore_ascii_case(word))
        })
        .take(2)
        .collect();
    let lead = crate::app_usecase_rss::normalize_for_matching(&significant.join(" "));
    if lead.chars().count() < 4 {
        String::new()
    } else {
        lead
    }
}

/// An episode title without its trailing part marker, normalized: "The Long
/// Goodbye (2)", "The Long Goodbye, Part Two" and "The Long Goodbye Pt. II"
/// all have the base "thelonggoodbye". Empty when nothing is left.
fn episode_title_base(name: &str) -> String {
    let words: Vec<&str> = episode_title_words(name).collect();
    let mut end = words.len();
    while end > 0 && episode_title_is_generic(words[end - 1]) {
        end -= 1;
    }
    crate::app_usecase_rss::normalize_for_matching(&words[..end].join(" "))
}

/// Whether an episode title says nothing that tells one episode from another:
/// only words such as "Episode", "Part" or "Pilot" and numbers.
fn episode_title_is_generic(name: &str) -> bool {
    const GENERIC_WORDS: &[&str] = &[
        "episode", "ep", "part", "pt", "chapter", "ch", "pilot", "finale", "special",
        "unaired", "untitled", "tba", "tbd", "volume", "vol", "act", "no", "number",
        "the", "a", "of", "one", "two", "three", "four", "five", "six", "seven",
        "eight", "nine", "ten", "eleven", "twelve", "first", "second", "third",
        "final", "i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x",
    ];
    name.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .all(|word| {
            word.chars().all(|character| character.is_ascii_digit())
                || GENERIC_WORDS
                    .iter()
                    .any(|generic| generic.eq_ignore_ascii_case(word))
        })
}

fn episode_label(episode: &scryer_domain::Episode) -> String {
    match (
        episode.season_number.as_deref().map(str::trim),
        episode.episode_number.as_deref().map(str::trim),
    ) {
        (Some(season), Some(number)) => format!("S{season:0>2}E{number:0>2}"),
        _ => episode.id.clone(),
    }
}

fn normalized_episode_title_matches_or_is_near_match(candidate: &str, expected: &str) -> bool {
    if candidate == expected {
        return true;
    }

    let candidate_len = candidate.chars().count();
    let expected_len = expected.chars().count();
    let max_distance = match candidate_len.max(expected_len) {
        0..=5 => 0,
        6..=12 => 1,
        13..=24 => 2,
        _ => 3,
    };
    crate::library::title_matching::bounded_levenshtein_distance(candidate, expected, max_distance)
        .is_some()
}

#[cfg(all(test, unit_test_group = "2"))]
mod alternate_scene_numbering_tests {
    use super::*;

    #[test]
    fn episode_title_match_allows_a_small_typo_but_not_an_unrelated_title() {
        assert!(normalized_episode_title_matches_or_is_near_match(
            "sonofdarkness",
            "sonofdarknes",
        ));
        assert!(!normalized_episode_title_matches_or_is_near_match(
            "sonofdarkness",
            "thenightmareofyou",
        ));
    }
}

fn unresolved_episode_import_message(
    parsed: &crate::ParsedReleaseMetadata,
    source_video: &Path,
    release_evidence: &ReleaseEvidence,
    video_file_count: usize,
) -> String {
    if let Some(absolute_number) = parsed.episode.as_ref().and_then(|episode| {
        episode
            .absolute_episode
            .or_else(|| episode.absolute_episode_numbers.first().copied())
    }) {
        return format!(
            "Automatic import found absolute episode {absolute_number}, but could not map it to a season and episode for this title. Open Manual Import and assign the correct episode."
        );
    }

    ambiguous_obfuscated_episode_message(source_video, release_evidence, video_file_count)
        .unwrap_or_else(|| {
            "Automatic import could not determine a season and episode from the downloaded file. Open Manual Import and assign the correct season and episode."
                .to_string()
        })
}
/// Import a single episode video file: parse, gate, import, and link.
#[expect(
    clippy::too_many_arguments,
    reason = "single-episode imports need the full source, rename, and persistence context together"
)]
async fn import_single_episode_file(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    rename_enabled: bool,
    rename_template: &str,
    season_folder_template: &str,
    specials_folder_template: &str,
    title_folder_path: &Path,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    source_video: &ImportVideoFile,
    quality_profile: &crate::QualityProfile,
    nfo_enabled: bool,
    expected_episode_ids: Option<&HashSet<String>>,
    planned_disposition: Option<&PlannedEpisodeMemberDisposition>,
    video_file_count: usize,
    a_video_names_an_episode: bool,
    several_episode_videos: bool,
    season_episode_counts: &RegularSeasonEpisodeCounts,
    blocklist_ledger: &mut DownloadBlocklistLedger,
    placed_files: &DownloadPlacedFiles,
    bad_files: &crate::post_download_gate::TitleBadFiles,
    title_episodes: &mut Option<Vec<scryer_domain::Episode>>,
) -> AppResult<EpisodeImportOutcome> {
    // The physical path is what every transfer, artifact and cleanup call sees.
    // `parse_video` differs from it only when srrdb recovered the original
    // filename, and only identity parsing ever reads it.
    let parse_video = source_video.parse_path();
    let parse_video = parse_video.as_ref();
    let content_qualified = source_video.content_qualified;
    let source_video = source_video.path();
    // Sonarr's `OtherVideoFiles`: with more than one (non-sample) video in the
    // download, each file must identify itself.
    let other_video_files = video_file_count > 1;
    let parsed = build_augmented_episode_import_metadata_for_title(
        parse_video,
        release_evidence,
        title,
        other_video_files,
    );

    let planned_pack_import = matches!(
        planned_disposition,
        Some(PlannedEpisodeMemberDisposition::Import { .. })
    );
    let planned_episodes = match planned_disposition {
        Some(PlannedEpisodeMemberDisposition::Import { episodes }) => Some(episodes.clone()),
        Some(PlannedEpisodeMemberDisposition::Ignore {
            episodes,
            reason_code,
            message,
        }) => {
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "ignored",
                Some(reason_code.code()),
                None,
                episodes,
            )
            .await?;
            return Ok(EpisodeImportOutcome::Ignored {
                message: message.clone(),
                reason_code: (*reason_code).to_string(),
                episode_ids: episodes.iter().map(|episode| episode.id.clone()).collect(),
            });
        }
        Some(PlannedEpisodeMemberDisposition::Hold {
            episodes,
            reason_code,
            message,
        }) => {
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "rejected",
                Some(reason_code.code()),
                None,
                episodes,
            )
            .await?;
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection: crate::post_download_gate::ImportedFileRejection {
                    message: message.clone(),
                    recycle_reason: (*reason_code).into(),
                    skip_reason: Some(ImportSkipReason::PolicyMismatch),
                    blocking_rule_codes: vec![(*reason_code).to_string()],
                    declared_extent: None,
                    source_fault: None,
                },
                disposition: crate::import_decide::RejectionDisposition::Hold,
                reason_code: Some((*reason_code).to_string()),
                episode_ids: episodes.iter().map(|episode| episode.id.clone()).collect(),
            });
        }
        None => None,
    };

    let episode_is_resolvable = |episode: &crate::ParsedEpisodeMetadata| {
        !episode.episode_numbers.is_empty()
            || (episode.absolute_episode.is_some()
                && crate::facet_definition(&title.facet).uses_absolute_numbering)
            || episode.air_date.is_some()
            || episode.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
    };
    let file_evidence = file_episode_evidence_for_title(source_video, title);
    let identity_episode = file_evidence
        .as_ref()
        .and_then(|evidence| {
            evidence
                .episode
                .as_ref()
                .filter(|episode| episode_is_resolvable(episode))
                .map(|episode| (episode, evidence.normalized_title_variants.as_slice()))
        })
        .or_else(|| {
            parsed
                .episode
                .as_ref()
                .filter(|episode| episode_is_resolvable(episode))
                .map(|episode| (episode, parsed.normalized_title_variants.as_slice()))
        });
    let (target_episodes, uses_catalog_identity) = if let Some(episodes) = planned_episodes {
        // The verified-pack preflight resolves member identity from catalog
        // episodes. Parsed metadata remains release evidence only.
        (episodes, true)
    } else if let Some((ep_meta, title_variants)) = identity_episode {
        // A file that positively identifies itself wins identity resolution.
        // The expected-scope gate below then holds it when that identity is not
        // part of the grabbed release. Acquisition is only an ambiguity
        // fallback; it never overwrites contradictory file evidence.
        let season = ep_meta.season.unwrap_or(1);
        let season_str = season.to_string();
        let (resolved_episodes, numbering) = resolve_target_episodes_with_numbering(
            app,
            title,
            ep_meta,
            &season_str,
            title_variants,
            file_reference_date(source_video),
        )
        .await;
        // Several readings of an anime release resolve equally well: picking
        // one would file the episode under a numbering the user never asked
        // for, so the file is held for a human instead.
        if let Some(summary) = numbering.ambiguity_summary() {
            let message = format!(
                "release numbering has several equally-good readings for this anime: {summary}"
            );
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "rejected",
                Some(crate::post_download_gate::EpisodeResolutionReason::AnimeNumberingAmbiguous.code()),
                None,
                &resolved_episodes,
            )
            .await?;
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection: crate::post_download_gate::ImportedFileRejection {
                    message,
                    recycle_reason: crate::post_download_gate::EpisodeResolutionReason::AnimeNumberingAmbiguous.into(),
                    skip_reason: Some(ImportSkipReason::PolicyMismatch),
                    blocking_rule_codes: vec![crate::post_download_gate::EpisodeResolutionReason::AnimeNumberingAmbiguous.to_string()],
                    declared_extent: None,
                    source_fault: None,
                },
                disposition: crate::import_decide::RejectionDisposition::Hold,
                reason_code: Some(crate::post_download_gate::EpisodeResolutionReason::AnimeNumberingAmbiguous.to_string()),
                episode_ids: resolved_episodes
                    .iter()
                    .map(|episode| episode.id.clone())
                    .collect(),
            });
        }
        if matches!(
            &numbering,
            crate::anime_numbering::NumberingResolution::UnresolvedPack
        ) {
            let reason_code = crate::post_download_gate::EpisodeResolutionReason::UnresolvedPackScope;
            let message = "Automatic import could not prove this pack's exact catalog scope. Open Manual Import and assign the intended episodes.".to_string();
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "rejected",
                Some(reason_code.code()),
                None,
                &resolved_episodes,
            )
            .await?;
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection: crate::post_download_gate::ImportedFileRejection {
                    message,
                    recycle_reason: reason_code.into(),
                    skip_reason: Some(ImportSkipReason::PolicyMismatch),
                    blocking_rule_codes: vec![reason_code.to_string()],
                    declared_extent: None,
                    source_fault: None,
                },
                disposition: crate::import_decide::RejectionDisposition::Hold,
                reason_code: Some(reason_code.to_string()),
                episode_ids: resolved_episodes
                    .iter()
                    .map(|episode| episode.id.clone())
                    .collect(),
            });
        }
        if resolved_episodes.is_empty()
            && let Some(episode) = reconcile_unresolved_scene_episode_from_scoped_release(
                app,
                title,
                release_evidence,
                parse_video,
                other_video_files,
            )
            .await?
        {
            (vec![episode], true)
        } else {
            let translated = matches!(
                numbering,
                crate::anime_numbering::NumberingResolution::Resolved(_)
            );
            (resolved_episodes, translated)
        }
    } else if let Some(episode) =
        grabbed_episode_fallback(app, title, release_evidence, other_video_files).await?
    {
        // Only an ambiguous sole video inherits the exact catalog episode that
        // acquisition admitted. Multi-video downloads never use this fallback.
        (vec![episode], true)
    } else {
        tracing::debug!(
            file = %source_video.display(),
            other_video_files,
            "skipping file with no parseable episode info"
        );
        // An extra video beside the grabbed episode(s) that names no episode
        // of its own is left in the download. Recording it as ignored lets
        // verification settle the download once the grabbed episodes landed;
        // verification still requires every expected episode, so a download
        // missing one is never taken as complete because of this row.
        if other_video_files
            && a_video_names_an_episode
            && expected_episode_ids.is_some_and(|ids| !ids.is_empty())
        {
            let reason_code = crate::ImportReason::UnparseableEpisodeMember.code();
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "ignored",
                Some(reason_code),
                None,
                &[],
            )
            .await?;
            return Ok(EpisodeImportOutcome::Ignored {
                message: unresolved_episode_import_message(
                    &parsed,
                    parse_video,
                    release_evidence,
                    video_file_count,
                ),
                reason_code: reason_code.to_string(),
                episode_ids: Vec::new(),
            });
        }
        return Ok(EpisodeImportOutcome::Skipped {
            refused: false,
            blocklist: None,
            message: unresolved_episode_import_message(
                &parsed,
                parse_video,
                release_evidence,
                video_file_count,
            ),
            reason_code: None,
            skip_reason: Some(ImportSkipReason::UnparseableEpisode),
            episode_ids: Vec::new(),
            already_present_destination: None,
            declared_extent: None,
            source_fault: None,
        });
    };
    let target_episode_ids: Vec<String> = target_episodes
        .iter()
        .map(|episode| episode.id.clone())
        .collect();
    // Fail closed: a parseable episodic file that binds to no episode of this
    // title is not part of what was grabbed and must never reach the library.
    // Ordered ahead of the grabbed-release scope check so the reported reason
    // names the missing episode instead of the broader scope violation, and
    // returned before any destination rendering, scoring, media-file insertion,
    // or source cleanup can run.
    if target_episodes.is_empty() {
        // The early return skips the shared outcome handling below, so record
        // the rejected artifact here: the file must still be visible in the
        // import results even though nothing was transferred.
        persist_file_import_artifact(
            app,
            import_id,
            completed,
            title.id.as_str(),
            source_video,
            "episode",
            "rejected",
            Some(crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle.code()),
            None,
            &target_episodes,
        )
        .await?;
        return Ok(EpisodeImportOutcome::Rejected {
            blocklist: None,
            rejection: crate::post_download_gate::ImportedFileRejection {
                // A release can number an episode the catalog files elsewhere
                // (an OVA named S01E13 that the catalog lists as a special);
                // only Manual Import can place it, so the hold says so.
                message: "file resolves to no episode of this title. Open Manual Import and assign the correct season and episode, including specials."
                    .to_string(),
                recycle_reason: crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle.into(),
                skip_reason: Some(ImportSkipReason::PolicyMismatch),
                blocking_rule_codes: vec![crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle.to_string()],
                declared_extent: None,
                source_fault: None,
            },
            // The file stays in the completed-download directory: leaving the
            // rest of the pack importable is Sonarr-compatible, and burning the
            // release for one stray file would be wrong. An operator decides
            // through Manual Import, so this is a hold rather than a skip.
            disposition: crate::import_decide::RejectionDisposition::Hold,
            reason_code: Some(crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle.to_string()),
            episode_ids: Vec::new(),
        });
    }
    if !planned_pack_import
        && let Some(expected_episode_ids) = expected_episode_ids
        && !resolved_episode_ids_are_within_expected(&target_episode_ids, expected_episode_ids)
    {
        // The obfuscation explainer describes a season guessed from the
        // release name; a file in a multi-video download identified itself,
        // so it simply resolved outside the grabbed release.
        let obfuscated_message = if other_video_files {
            None
        } else {
            ambiguous_obfuscated_episode_message(parse_video, release_evidence, video_file_count)
        };
        persist_file_import_artifact(
            app,
            import_id,
            completed,
            title.id.as_str(),
            source_video,
            "episode",
            "rejected",
            Some(crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideGrabbedRelease.code()),
            None,
            &target_episodes,
        )
        .await?;
        return Ok(EpisodeImportOutcome::Rejected {
            blocklist: None,
            rejection: crate::post_download_gate::ImportedFileRejection {
                message: obfuscated_message.unwrap_or_else(|| {
                    "Automatic import resolved the downloaded file to episode(s) outside the grabbed release. Open Manual Import and assign the correct season and episode."
                        .to_string()
                }),
                recycle_reason: crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideGrabbedRelease.into(),
                skip_reason: Some(ImportSkipReason::PolicyMismatch),
                blocking_rule_codes: vec![crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideGrabbedRelease.to_string()],
                declared_extent: None,
                source_fault: None,
            },
            disposition: crate::import_decide::RejectionDisposition::Hold,
            reason_code: Some(crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideGrabbedRelease.to_string()),
            episode_ids: target_episode_ids.clone(),
        });
    }
    // A file whose number names one episode while its own episode-title text
    // names another is a numbering conflict, never filed by number alone and
    // never remapped: Manual Import decides.
    if !planned_pack_import
        && identity_episode.is_some_and(|(episode, _)| episode.air_date.is_none())
        && let [resolved] = target_episodes.as_slice()
        && let Some(words) = episode_title_words_to_check(title, parse_video, resolved)
    {
        if title_episodes.is_none() {
            // A failed read is not kept: this file goes unchecked, and the
            // next file of the download reads again.
            match app
                .services
                .catalog
                .shows
                .list_episodes_for_title(&title.id)
                .await
            {
                Ok(episodes) => *title_episodes = Some(episodes),
                Err(error) => tracing::debug!(
                    error = %error,
                    title_id = title.id.as_str(),
                    "import: episodes unavailable; episode-title check skipped for this file"
                ),
            }
        }
        if let Some(episodes) = title_episodes.as_deref()
            && let Some(named) = episode_title_names_another_episode(&words, resolved, episodes)
        {
            let reason_code = crate::ImportReason::EpisodeTitleNamesAnotherEpisode;
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "rejected",
                Some(reason_code.code()),
                None,
                &target_episodes,
            )
            .await?;
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection: crate::post_download_gate::ImportedFileRejection {
                    message: format!(
                        "The file is numbered as {} but its name carries the title of {} (\"{}\"). Open Manual Import and assign the correct episode.",
                        episode_label(resolved),
                        episode_label(named),
                        named.title.as_deref().unwrap_or_default().trim(),
                    ),
                    recycle_reason: reason_code.into(),
                    skip_reason: Some(ImportSkipReason::PolicyMismatch),
                    blocking_rule_codes: vec![reason_code.to_string()],
                    declared_extent: None,
                    source_fault: None,
                },
                disposition: crate::import_decide::RejectionDisposition::Hold,
                reason_code: Some(reason_code.to_string()),
                episode_ids: target_episode_ids.clone(),
            });
        }
    }
    // A grab that assigned its episodes names the catalog rows this file is
    // filed under, and the gate above proved the file resolved within them.
    // The destination numbering then comes from those rows: a release or file
    // name that carries only an air date (or a misleading season) must not
    // render a season the linked episode does not have.
    let uses_catalog_identity = uses_catalog_identity
        || (expected_episode_ids.is_some()
            && matches!(
                release_evidence.scope(),
                Some(
                    SubmissionScope::Episode { .. }
                        | SubmissionScope::EpisodeSet { .. }
                        | SubmissionScope::Collection { .. }
                )
            ));
    let resolved_episode = target_episodes.first();
    let (season, ep_num_str, abs_str) = if uses_catalog_identity {
        let season = resolved_episode
            .and_then(|episode| episode.season_number.as_deref())
            .map(str::trim)
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(1);
        let episode_numbers = target_episodes
            .iter()
            .filter_map(|episode| {
                episode
                    .episode_number
                    .as_deref()?
                    .trim()
                    .parse::<u32>()
                    .ok()
            })
            .collect::<Vec<_>>();
        let episode_number = episode_number_token_for_import(
            &episode_numbers,
            resolved_episode.and_then(|episode| episode.episode_number.as_deref()),
        );
        let absolute_number = import_absolute_episode_token(resolved_episode, None);
        (season, episode_number, absolute_number)
    } else {
        let (ep_meta, _) = identity_episode.expect("the parse path resolved episode metadata");
        let season = ep_meta.season.unwrap_or(1);
        let episode_number = episode_number_token_for_import(
            &ep_meta.episode_numbers,
            resolved_episode.and_then(|episode| episode.episode_number.as_deref()),
        );
        let absolute_number =
            import_absolute_episode_token(resolved_episode, ep_meta.absolute_episode);
        (season, episode_number, absolute_number)
    };
    let post_processing_episode = if uses_catalog_identity {
        ep_num_str.parse::<u32>().ok()
    } else {
        identity_episode.and_then(|(episode, _)| episode.episode_numbers.first().copied())
    };
    let episode_title = target_episodes.first().and_then(|ep| ep.title.as_deref());
    let import_purpose = release_evidence.purpose();
    let origin = release_evidence.import_origin();
    let additional_import = import_purpose.is_additional_file();
    let runtime_sample_mode = if import_purpose.is_manual_replacement() {
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck
    } else {
        crate::post_download_gate::RuntimeSampleValidationMode::EnforceAutomatic
    };
    // A member of a pack plan, or one of several episode videos.
    let pack_member = planned_pack_import || several_episode_videos;
    // A pack with fewer videos than the season has episodes may carry two
    // episodes per file under single-episode names; such a file is held when
    // it runs well past one episode, never mapped to a second one.
    let short_pack_single_episode = season_episode_counts.short_pack_single_episode(
        pack_member,
        &target_episodes,
        video_file_count,
    );
    let outcome = execute_resolved_episode_import(
        app,
        actor,
        title,
        import_id,
        Some(completed),
        rename_enabled,
        rename_template,
        season_folder_template,
        specials_folder_template,
        title_folder_path,
        source_video,
        content_qualified,
        &parsed,
        &target_episodes,
        &target_episodes,
        season,
        &ep_num_str,
        abs_str.as_deref(),
        episode_title,
        quality_profile,
        None,
        runtime_sample_mode,
        origin,
        release_evidence.announced_size_bytes(),
        release_evidence.release_listing_json(),
        additional_import,
        None,
        placed_files,
        bad_files,
        release_evidence.profile_slot(),
        pack_member,
        short_pack_single_episode,
    )
    .await?;

    match &outcome {
        EpisodeImportOutcome::Imported {
            dest_path,
            imported_media_file_id,
            reason_code,
            blocklist_after_import,
            source_cleanup,
            ..
        } => {
            blocklist_ledger.note_imported();
            // Imported, but the release lied about its quality: burn it so the
            // next upgrade search cannot re-grab the same lie. Recorded, not
            // written — one row per download, not one per member.
            if let Some(directive) = blocklist_after_import {
                tracing::info!(
                    title_id = %title.id,
                    code = directive.code.code(),
                    "{}",
                    directive.reason
                );
                blocklist_ledger.record_import_blocklist(
                    &release_evidence
                        .release_title(Some(parse_video))
                        .unwrap_or_default(),
                    source_video,
                    &target_episode_ids,
                    directive.reason.clone(),
                );
            }
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "imported",
                reason_code.as_deref(),
                imported_media_file_id.as_deref(),
                &target_episodes,
            )
            .await?;

            finalize_deferred_import_source_cleanup(
                app,
                source_cleanup.as_deref().cloned(),
                &crate::stored_paths::stored_path_to_path_buf(dest_path),
                Some(completed),
            )
            .await?;

            if imported_media_file_id.is_some() && reason_code.as_deref() != Some("additional_file")
            {
                write_imported_media_nfo(
                    app,
                    title,
                    &crate::stored_paths::stored_path_to_path_buf(dest_path),
                    imported_media_file_id.as_deref(),
                    ImportedSidecar::Episodes(&target_episodes),
                    Some(nfo_enabled),
                )
                .await;

                spawn_post_processing(PostProcessingContext {
                    app: app.clone(),
                    actor: crate::domain_events::DomainEventActor::from(actor),
                    title_id: title.id.clone(),
                    title_name: title.name.clone(),
                    facet: title.facet.clone(),
                    dest_path: PathBuf::from(dest_path),
                    year: title.year,
                    imdb_id: title
                        .external_ids
                        .iter()
                        .find(|e| e.source == "imdb")
                        .map(|e| e.value.clone()),
                    tvdb_id: title
                        .external_ids
                        .iter()
                        .find(|e| e.source == "tvdb")
                        .map(|e| e.value.clone()),
                    season: Some(season),
                    episode: post_processing_episode,
                    quality: parsed.quality.clone(),
                });
            }
        }
        EpisodeImportOutcome::Skipped {
            reason_code,
            skip_reason,
            already_present_destination,
            blocklist,
            ..
        } => {
            // Lost to the library: block the name once for the download,
            // recycling and reopening nothing, unless another member imports.
            if let Some(directive) = blocklist {
                blocklist_ledger.record_lost_to_library(
                    &release_evidence
                        .release_title(Some(parse_video))
                        .unwrap_or_default(),
                    source_video,
                    &target_episode_ids,
                    directive.reason.clone(),
                );
            }
            let already_present = episode_skip_is_already_present(skip_reason.as_ref());
            if already_present {
                let release_title = release_evidence.release_title(Some(parse_video));
                complete_already_present_episode_scopes(
                    app,
                    &title.id,
                    &target_episode_ids,
                    release_evidence.profile_slot(),
                    release_title.as_deref(),
                )
                .await;
            }
            let artifact_result = if already_present {
                "already_present"
            } else {
                "rejected"
            };
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                artifact_result,
                reason_code.as_deref(),
                already_present_destination
                    .as_ref()
                    .map(|present| present.media_file_id.as_str()),
                &target_episodes,
            )
            .await?;
        }
        EpisodeImportOutcome::Ignored { reason_code, .. } => {
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "ignored",
                Some(reason_code),
                None,
                &target_episodes,
            )
            .await?;
        }
        EpisodeImportOutcome::Rejected {
            rejection,
            disposition,
            reason_code,
            blocklist,
            ..
        } => {
            // Lost to the library: block the name once for the download,
            // recycling and reopening nothing, unless another member imports.
            if let Some(directive) = blocklist {
                blocklist_ledger.record_lost_to_library(
                    &release_evidence
                        .release_title(Some(parse_video))
                        .unwrap_or_default(),
                    source_video,
                    &target_episode_ids,
                    directive.reason.clone(),
                );
            }
            // Only a release that provably lied is burned, and only once per
            // download. `Skip` and `Hold` record the decision and stop: the
            // download sits in `ImportBlocked` for the operator either way, and
            // reopening a scope whose refusal will repeat is pure churn (D17).
            if matches!(
                disposition,
                crate::import_decide::RejectionDisposition::Blocklist
            ) {
                let source_title = release_evidence
                    .release_title(Some(parse_video))
                    .unwrap_or_default();
                blocklist_ledger.record_rejection(
                    &source_title,
                    source_video,
                    &target_episode_ids,
                    rejection,
                );
            }

            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                source_video,
                "episode",
                "rejected",
                reason_code
                    .as_deref()
                    .or_else(|| rejection.skip_reason.as_ref().map(ImportSkipReason::as_str)),
                None,
                &target_episodes,
            )
            .await?;
        }
    }

    Ok(outcome)
}

fn episode_number_token_for_import(
    parsed_episode_numbers: &[u32],
    resolved_episode_number: Option<&str>,
) -> String {
    parsed_episode_numbers
        .first()
        .map(ToString::to_string)
        .or_else(|| {
            resolved_episode_number
                .map(str::trim)
                .filter(|number| !number.is_empty())
                .map(ToString::to_string)
        })
        .unwrap_or_default()
}

#[cfg(all(test, unit_test_group = "2"))]
mod episode_number_token_for_import_tests {
    use super::*;

    #[test]
    fn parsed_regular_episode_number_takes_precedence() {
        assert_eq!(episode_number_token_for_import(&[7], Some("1")), "7");
    }

    #[test]
    fn resolved_episode_number_fills_an_absolute_only_parse() {
        assert_eq!(episode_number_token_for_import(&[], Some("1")), "1");
    }

    #[test]
    fn episode_number_token_stays_empty_without_a_regular_number() {
        assert_eq!(episode_number_token_for_import(&[], Some("  ")), "");
        assert_eq!(episode_number_token_for_import(&[], None), "");
    }

    #[test]
    fn resolved_episode_number_renders_a_padded_destination_token() {
        let episode = episode_number_token_for_import(&[], Some("1"));
        let tokens = BTreeMap::from([
            ("season".to_string(), "1".to_string()),
            ("episode".to_string(), episode),
        ]);

        assert_eq!(
            render_rename_template("S{season:2}E{episode:2}", &tokens),
            "S01E01"
        );
    }
}
/// Resolve media root path and rename template for a title's facet.
pub(crate) async fn resolve_import_paths(
    app: &AppUseCase,
    title: &scryer_domain::Title,
) -> AppResult<ImportPathSettings> {
    let media_root = app.title_root_folder_path_override(title).await?;

    let rename_enabled = app.resolve_rename_enabled(&title.facet).await?;
    let rename_template = app.resolve_rename_template(&title.facet).await?;
    let folder_template = app
        .read_setting_string_value_for_scope(
            super::SETTINGS_SCOPE_SYSTEM,
            super::FOLDER_TEMPLATE_KEY,
            Some(title.facet.as_str()),
        )
        .await?;
    let folder_template = crate::normalize_title_folder_template_or_default(
        folder_template,
        crate::facet_definition(&title.facet)
            .settings
            .default_folder_template,
        title.facet.as_str(),
    );
    if title
        .folder_path
        .as_deref()
        .is_none_or(|path| path.trim().is_empty())
    {
        let naming_title = app.title_for_naming(title).await;
        crate::library::rename::validate_title_folder_rendering(&naming_title, &folder_template)?;
    }
    let season_folder_template = crate::normalize_season_folder_template_or_default(
        app.read_setting_string_value_for_scope(
            super::SETTINGS_SCOPE_SYSTEM,
            super::SEASON_FOLDER_TEMPLATE_KEY,
            Some(title.facet.as_str()),
        )
        .await?,
    );
    let specials_folder_template = crate::normalize_specials_folder_template_or_default(
        app.read_setting_string_value_for_scope(
            super::SETTINGS_SCOPE_SYSTEM,
            super::SPECIALS_FOLDER_TEMPLATE_KEY,
            Some(title.facet.as_str()),
        )
        .await?,
    );

    Ok(ImportPathSettings {
        media_root,
        rename_enabled,
        rename_template,
        folder_template,
        season_folder_template,
        specials_folder_template,
    })
}

/// Compute the parent directory for an episode import: the season or specials
/// folder beneath the title folder, or the title folder itself when the library
/// is not configured to use season folders.
pub(crate) fn episodic_import_parent_path(
    title: &scryer_domain::Title,
    use_season_folders: bool,
    title_folder_path: &Path,
    season_folder_template: &str,
    specials_folder_template: &str,
    season_num: u32,
    season_name: Option<&str>,
) -> PathBuf {
    if use_season_folders {
        let season_folder = crate::render_episode_folder_name(
            title,
            season_num,
            season_name,
            season_folder_template,
            specials_folder_template,
        );
        title_folder_path.join(season_folder)
    } else {
        title_folder_path.to_path_buf()
    }
}

/// The title's own season-folder choice, if it makes one. The application
/// resolver combines this value with library and facet settings.
pub(crate) fn season_folder_override(title: &scryer_domain::Title) -> Option<bool> {
    title.options.use_season_folders
}

/// The title's own choice with the built-in default, for focused tests.
/// Runtime import, scan, and rename paths use `AppUseCase::resolve_use_season_folders`.
#[cfg(test)]
pub(crate) fn use_season_folders(title: &scryer_domain::Title) -> bool {
    season_folder_override(title).unwrap_or(true)
}

/// Compute the destination path for an episode import using the canonical
/// token set: the same media tokens library rename renders, overridden by the
/// explicit episode values supplied by the caller.
///
/// `analysis` is the import's probe of the file, when it has run; without it
/// the media tokens come from the parsed release name alone.
/// `ep_num_str` may be empty to leave `{episode}` blank (anime absolute-only
/// files where no per-season episode number is known).
/// `quality_override` replaces the filename-parsed quality token when the
/// caller supplies an explicit label (e.g. manual import).
/// The `absolute_episode` token an episode import renders.
///
/// Every renderer writes the catalog episode's *raw* absolute number — the one
/// rename renders too — so an import never writes a name the next rename
/// changes. The parsed absolute may sit on the title's contiguous matching
/// scale, so it is only a fallback for catalog rows that carry no absolute.
pub(crate) fn import_absolute_episode_token(
    resolved_episode: Option<&scryer_domain::Episode>,
    parsed_absolute: Option<u32>,
) -> Option<String> {
    resolved_episode
        .and_then(|episode| episode.absolute_number.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| parsed_absolute.map(|number| number.to_string()))
}

#[expect(
    clippy::too_many_arguments,
    reason = "episode rename rendering uses the full canonical token set explicitly"
)]
pub(crate) fn episode_import_dest_path(
    title: &scryer_domain::Title,
    use_season_folders: bool,
    parsed: &crate::ParsedReleaseMetadata,
    analysis: Option<&crate::MediaFileAnalysis>,
    ext: &str,
    source_path: &Path,
    title_folder_path: &Path,
    rename_enabled: bool,
    rename_template: &str,
    season_folder_template: &str,
    specials_folder_template: &str,
    season_num: u32,
    ep_num_str: &str,
    absolute_number: Option<&str>,
    episode_title: Option<&str>,
    quality_override: Option<&str>,
    season_name: Option<&str>,
    // The `quality_profile` token's value for the quality profile the file is
    // imported for.
    quality_profile_token: &str,
) -> PathBuf {
    let rendered = if rename_enabled {
        let mut tokens = episode_import_rename_tokens(
            title,
            parsed,
            analysis,
            ext,
            season_num,
            ep_num_str,
            absolute_number,
            episode_title,
            quality_override,
            season_name,
        );
        tokens.insert(
            crate::library::rename::QUALITY_PROFILE_RENAME_TOKEN.to_string(),
            quality_profile_token.to_string(),
        );
        render_rename_template(rename_template, &tokens)
    } else {
        preserved_import_filename(source_path)
    };
    episodic_import_parent_path(
        title,
        use_season_folders,
        title_folder_path,
        season_folder_template,
        specials_folder_template,
        season_num,
        season_name,
    )
    .join(rendered)
}

/// The rename tokens of an episode file being imported.
#[expect(
    clippy::too_many_arguments,
    reason = "episode rename tokens combine media evidence with the resolved episode numbering"
)]
pub(crate) fn episode_import_rename_tokens(
    title: &scryer_domain::Title,
    parsed: &crate::ParsedReleaseMetadata,
    analysis: Option<&crate::MediaFileAnalysis>,
    ext: &str,
    season_num: u32,
    ep_num_str: &str,
    absolute_number: Option<&str>,
    episode_title: Option<&str>,
    quality_override: Option<&str>,
    season_name: Option<&str>,
) -> BTreeMap<String, String> {
    let mut tokens = build_rename_tokens(title, parsed, analysis, ext);
    let season = season_num.to_string();
    let absolute_episode = crate::library::rename::normalize_absolute_episode_token(
        absolute_number.map(str::to_string),
    )
    .unwrap_or_default();
    crate::library::rename::insert_series_rename_tokens(
        &mut tokens,
        crate::library::rename::SeriesRenameNumbering {
            season: &season,
            season_order: &season,
            episode: ep_num_str,
            absolute_episode: &absolute_episode,
            episode_title: episode_title.unwrap_or(""),
            season_name: season_name.unwrap_or(""),
        },
    );
    if let Some(q) = quality_override {
        tokens.insert("quality".to_string(), q.to_string());
    }
    tokens
}

/// The title and media rename tokens of a file being imported, rendered by the
/// same builder library rename uses so both passes name a file alike.
pub(crate) fn build_rename_tokens(
    title: &scryer_domain::Title,
    parsed: &crate::ParsedReleaseMetadata,
    analysis: Option<&crate::MediaFileAnalysis>,
    ext: &str,
) -> BTreeMap<String, String> {
    let (mut tokens, edition) = crate::library::rename::title_rename_tokens(
        title,
        analysis.map(crate::library::rename::RenameMediaEvidence::from_analysis),
        parsed,
        ext,
    );
    if crate::facet_definition(&title.facet).naming == crate::NamingFamily::Edition {
        tokens.insert("edition".to_string(), edition);
    }
    tokens
}
/// Resolve a parsed episode block against the catalog, translating community
/// (per-cour) anime numbering into the catalog's own numbering first.
///
/// The translation is inert for a non-anime title and for an anime title with
/// no stored numbering bridge, so every other import keeps today's behaviour.
/// The returned resolution is `Ambiguous` when the release name has several
/// equally-good readings; the caller holds the file rather than picking one.
pub(crate) async fn resolve_target_episodes_with_numbering(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    ep_meta: &crate::ParsedEpisodeMetadata,
    season_str: &str,
    parsed_title_variants: &[String],
    reference_date: Option<chrono::NaiveDate>,
) -> (
    Vec<scryer_domain::Episode>,
    crate::anime_numbering::NumberingResolution,
) {
    use crate::anime_numbering::NumberingResolution;

    let literal = || resolve_target_episodes(app, title, ep_meta, season_str);

    let bridge = match app
        .services
        .catalog
        .shows
        .get_anime_numbering_bridge(&title.id)
        .await
    {
        Ok(bridge) => bridge,
        Err(error) => {
            tracing::warn!(
                error = %error,
                title_id = %title.id,
                "import: anime numbering bridge lookup failed; using literal numbering"
            );
            None
        }
    };
    let Some(bridge) = bridge else {
        return (literal().await, NumberingResolution::Unchanged);
    };
    let catalog_episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .unwrap_or_default();

    let mut translated = ep_meta.clone();
    let resolution = crate::anime_numbering::translate_parsed_episode_numbering(
        &bridge,
        title,
        &catalog_episodes,
        &mut translated,
        parsed_title_variants,
        reference_date,
    );

    match &resolution {
        NumberingResolution::Resolved(candidate) => {
            // The winning candidate was validated against these very episodes,
            // so its ids need no second lookup.
            let episodes: Vec<_> = candidate
                .episode_ids
                .iter()
                .filter_map(|episode_id| {
                    catalog_episodes
                        .iter()
                        .find(|episode| &episode.id == episode_id)
                        .cloned()
                })
                .collect();
            if episodes.is_empty() {
                return (literal().await, NumberingResolution::Unchanged);
            }
            tracing::debug!(
                title_id = %title.id,
                season = candidate.season,
                kind = candidate.kind.as_str(),
                "import: translated community anime numbering"
            );
            (episodes, resolution)
        }
        // An ambiguous or unbounded pack still reports what the literal
        // reading found so the hold message can name it; the caller never
        // imports it.
        NumberingResolution::Ambiguous(_)
        | NumberingResolution::UnresolvedPack
        | NumberingResolution::Unchanged => (literal().await, resolution),
    }
}

pub(crate) async fn resolve_target_episodes(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    ep_meta: &crate::ParsedEpisodeMetadata,
    season_str: &str,
) -> Vec<scryer_domain::Episode> {
    let mut episodes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let target_season = crate::parsed_episode_lookup_season(ep_meta, season_str);

    if let Some(air_date) = ep_meta.air_date {
        let air_date_str = air_date.format("%Y-%m-%d").to_string();
        match app
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await
        {
            Ok(collections) => {
                let mut matches = Vec::new();
                for collection in collections {
                    match app
                        .services
                        .catalog
                        .shows
                        .list_episodes_for_collection(&collection.id)
                        .await
                    {
                        Ok(collection_episodes) => {
                            matches.extend(collection_episodes.into_iter().filter(|episode| {
                                episode.title_id == title.id
                                    && episode.air_date.as_deref() == Some(air_date_str.as_str())
                            }));
                        }
                        Err(err) => {
                            tracing::warn!(error = %err, "daily episode lookup failed during import")
                        }
                    }
                }

                matches.sort_by_key(|episode| {
                    episode
                        .episode_number
                        .as_deref()
                        .and_then(|value| value.parse::<u32>().ok())
                        .unwrap_or(u32::MAX)
                });

                if let Some(part) = ep_meta.daily_part {
                    let part_index = part.saturating_sub(1) as usize;
                    if let Some(episode) = matches.into_iter().nth(part_index)
                        && seen.insert(episode.id.clone())
                    {
                        episodes.push(episode);
                    }
                } else {
                    for episode in matches {
                        if seen.insert(episode.id.clone()) {
                            episodes.push(episode);
                        }
                    }
                }
            }
            Err(err) => {
                tracing::warn!(error = %err, "daily collection lookup failed during import")
            }
        }
    }

    for episode_number in &ep_meta.episode_numbers {
        let episode_str = episode_number.to_string();
        match app
            .services
            .catalog
            .shows
            .find_episode_by_title_and_numbers(&title.id, &target_season, &episode_str)
            .await
        {
            Ok(Some(episode)) => {
                if seen.insert(episode.id.clone()) {
                    episodes.push(episode);
                }
            }
            Ok(None) => {
                tracing::debug!(
                    title_id = %title.id,
                    season = %season_str,
                    episode = %episode_str,
                    "no matching episode found for imported file"
                );
            }
            Err(err) => tracing::warn!(error = %err, "episode lookup failed during import"),
        }
    }

    if episodes.is_empty()
        && ep_meta.season.is_some()
        && ep_meta.episode_numbers.is_empty()
        && ep_meta.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
    {
        match app
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await
        {
            Ok(collections) => {
                for collection in collections
                    .into_iter()
                    .filter(|collection| collection.collection_index == target_season)
                {
                    match app
                        .services
                        .catalog
                        .shows
                        .list_episodes_for_collection(&collection.id)
                        .await
                    {
                        Ok(collection_episodes) => {
                            let mut collection_episodes: Vec<_> = collection_episodes
                                .into_iter()
                                .filter(|episode| {
                                    episode.title_id == title.id
                                        && episode.season_number.as_deref()
                                            == Some(target_season.as_str())
                                })
                                .collect();
                            collection_episodes.sort_by_key(|episode| {
                                episode
                                    .episode_number
                                    .as_deref()
                                    .and_then(|value| value.parse::<u32>().ok())
                                    .unwrap_or(u32::MAX)
                            });
                            for episode in collection_episodes {
                                if seen.insert(episode.id.clone()) {
                                    episodes.push(episode);
                                }
                            }
                        }
                        Err(err) => {
                            tracing::warn!(error = %err, "season episode lookup failed during import")
                        }
                    }
                }
            }
            Err(err) => {
                tracing::warn!(error = %err, "season collection lookup failed during import")
            }
        }
    }

    if episodes.is_empty() && !ep_meta.special_absolute_episode_numbers.is_empty() {
        for special_number in &ep_meta.special_absolute_episode_numbers {
            let episode_str = special_number.to_string();
            match app
                .services
                .catalog
                .shows
                .find_episode_by_title_and_numbers(&title.id, "0", &episode_str)
                .await
            {
                Ok(Some(episode)) => {
                    if seen.insert(episode.id.clone()) {
                        episodes.push(episode);
                    }
                }
                Ok(None) => {
                    tracing::debug!(
                        title_id = %title.id,
                        special = %episode_str,
                        "no matching special episode found during import"
                    );
                }
                Err(err) => {
                    tracing::warn!(error = %err, "special episode lookup failed during import")
                }
            }
        }
    }

    if episodes.is_empty()
        && (ep_meta.absolute_episode.is_some() || !ep_meta.absolute_episode_numbers.is_empty())
    {
        let absolute_numbers: Vec<u32> = if !ep_meta.absolute_episode_numbers.is_empty() {
            ep_meta.absolute_episode_numbers.clone()
        } else if ep_meta.episode_numbers.is_empty() {
            vec![ep_meta.absolute_episode.unwrap_or_default()]
        } else {
            ep_meta.episode_numbers.clone()
        };

        for absolute_number in absolute_numbers {
            let absolute_episode_str = absolute_number.to_string();
            match app
                .services
                .catalog
                .shows
                .find_episode_by_title_and_absolute_number(&title.id, &absolute_episode_str)
                .await
            {
                Ok(Some(episode)) => {
                    if seen.insert(episode.id.clone()) {
                        episodes.push(episode);
                    }
                }
                Ok(None) => {
                    tracing::debug!(
                        title_id = %title.id,
                        absolute = absolute_number,
                        "no matching episode found by absolute number"
                    );
                }
                Err(err) => {
                    tracing::warn!(error = %err, "episode absolute lookup failed during import")
                }
            }
        }
    }

    // `Title - 01 - OVA`: the number beside an OVA marker is the OVA's own. A
    // catalog that does not place it on the absolute track files it as a
    // season 0 special of that number.
    if episodes.is_empty()
        && ep_meta.season.is_none()
        && ep_meta.episode_numbers.is_empty()
        && matches!(
            ep_meta.special_kind,
            Some(crate::ParsedSpecialKind::Ova | crate::ParsedSpecialKind::Oad)
        )
    {
        for special_number in &ep_meta.absolute_episode_numbers {
            let episode_str = special_number.to_string();
            match app
                .services
                .catalog
                .shows
                .find_episode_by_title_and_numbers(&title.id, "0", &episode_str)
                .await
            {
                Ok(Some(episode)) => {
                    if seen.insert(episode.id.clone()) {
                        episodes.push(episode);
                    }
                }
                Ok(None) => {}
                Err(err) => {
                    tracing::warn!(error = %err, "special episode lookup failed during import")
                }
            }
        }
    }

    episodes
}
async fn write_series_sidecars(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    title_folder_path: &Path,
    nfo_enabled: bool,
) {
    if nfo_enabled {
        let tvshow_nfo_path = title_folder_path.join("tvshow.nfo");
        if Disk::process().follow(&tvshow_nfo_path).await.exists() != Some(true) {
            let ratings = app
                .services
                .catalog
                .titles
                .get_title_ratings(&title.id)
                .await
                .unwrap_or_default();
            let credits = app
                .services
                .catalog
                .titles
                .get_title_credits(&title.id)
                .await
                .unwrap_or_default();
            let nfo_content = render_tvshow_nfo(
                title,
                &crate::nfo::NfoContext {
                    ratings: &ratings.external_ratings,
                    credits: &credits,
                    // The series document describes the show, not any one file.
                    media_file: None,
                    date_added: Some(Utc::now()),
                },
            );
            crate::nfo::write_nfo_if_absent(&tvshow_nfo_path, &nfo_content).await;
        }
    }

    let plexmatch_enabled = match app
        .resolve_plexmatch_write_on_import(Some(&title.library_id), &title.facet)
        .await
    {
        Ok(value) => value.unwrap_or(false),
        Err(error) => {
            tracing::warn!(
                error = %error,
                title_id = %title.id,
                "failed to resolve plexmatch sidecar setting"
            );
            false
        }
    };
    if plexmatch_enabled {
        let plexmatch_path = title_folder_path.join(".plexmatch");
        let disk = Disk::process();
        if disk.follow(&plexmatch_path).await.exists() != Some(true) {
            if let Some(parent) = plexmatch_path.parent() {
                let _ = disk.create_dir(parent, crate::disk::Parents::Create).await;
            }
            let content = render_plexmatch(title).into_bytes();
            if let Err(err) = disk
                .write(
                    &plexmatch_path,
                    content,
                    crate::disk::Replace::Allowed,
                    crate::disk::Access::Default,
                )
                .await
            {
                tracing::warn!(
                    error = %err,
                    path = %plexmatch_path.display(),
                    "failed to write .plexmatch hint file"
                );
            }
        }
    }
}
#[expect(
    clippy::too_many_arguments,
    reason = "import artifact persistence records the full import outcome for later inspection"
)]
async fn persist_file_import_artifact(
    app: &AppUseCase,
    import_id: &str,
    completed: &CompletedDownload,
    title_id: &str,
    source_path: &Path,
    media_kind: &str,
    result: &str,
    reason_code: Option<&str>,
    imported_media_file_id: Option<&str>,
    episodes: &[scryer_domain::Episode],
) -> AppResult<()> {
    let relative_path = source_path
        .strip_prefix(&completed.dest_dir)
        .ok()
        .map(path_to_stored_string)
        .filter(|path| !path.is_empty());
    // Kept apart from `relative_path`, which verification matches against the
    // files visible in the download folder.
    let workspace_relative_path =
        crate::archive_extractor::owned_archive_workspace_relative_path(source_path);
    let normalized_file_name = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.to_ascii_lowercase())
        .unwrap_or_else(|| source_path.to_string_lossy().to_ascii_lowercase());
    let canonical_download_id = match app
        .services
        .workflow
        .imports
        .canonical_download_id_for_import(import_id)
        .await
    {
        Ok(canonical_download_id) => canonical_download_id,
        Err(error) => {
            tracing::warn!(
                error = %error,
                import_id,
                source_ref = %completed.download_client_item_id,
                "failed to resolve canonical identity for import artifact; retaining legacy artifact write"
            );
            None
        }
    };

    let episode_rows: Vec<(Option<String>, Option<i32>, Option<i32>)> = if episodes.is_empty() {
        vec![(None, None, None)]
    } else {
        episodes
            .iter()
            .map(|episode| {
                (
                    Some(episode.id.clone()),
                    episode
                        .season_number
                        .as_deref()
                        .and_then(|value| value.parse().ok()),
                    episode
                        .episode_number
                        .as_deref()
                        .and_then(|value| value.parse().ok()),
                )
            })
            .collect()
    };

    let source_identity = ClientJobLocator::for_import_artifact(
        Some(completed.client_id.as_str()),
        &completed.client_type,
        &completed.download_client_item_id,
    );
    let artifacts = episode_rows
        .into_iter()
        .map(
            |(episode_id, season_number, episode_number)| ImportArtifact {
                id: Id::new().0,
                source_client_id: source_identity.client_id.clone(),
                source_system: source_identity.client_type.clone(),
                source_ref: source_identity.item_id.clone(),
                import_id: Some(import_id.to_string()),
                relative_path: relative_path.clone(),
                workspace_relative_path: workspace_relative_path.clone(),
                normalized_file_name: normalized_file_name.clone(),
                media_kind: media_kind.to_string(),
                title_id: Some(title_id.to_string()),
                episode_id,
                season_number,
                episode_number,
                result: result.to_string(),
                reason_code: reason_code.map(str::to_string),
                imported_media_file_id: imported_media_file_id.map(str::to_string),
                created_at: Utc::now(),
            },
        )
        .collect();
    if let Err(error) = app
        .services
        .workflow
        .import_artifacts
        .insert_artifacts_for_download(artifacts, canonical_download_id.as_ref())
        .await
    {
        tracing::warn!(
            error = %error,
            import_id,
            source_ref = %completed.download_client_item_id,
            file = %source_path.display(),
            "failed to persist import artifacts"
        );
        return Err(AppError::ImportEvidenceUnavailable(error.to_string()));
    }
    Ok(())
}

/// The library files earlier passes of one download placed, read once per
/// pass from that download's import artifacts.
///
/// A later pass of the same download must never treat one of them as an
/// incumbent to replace. Something outside the import, such as a
/// post-processing script retagging the file, can rewrite the library copy, so
/// its bytes no longer match the source; replacing it would place the release
/// again on every pass and undo that rewrite.
#[derive(Debug, Default)]
struct DownloadPlacedFiles {
    media_file_ids: HashSet<String>,
    /// Keyed like [`DownloadPlacedFiles::source_key`].
    by_source: HashMap<String, String>,
    /// A manual import is the operator choosing which file goes where, so
    /// only the file placed from the same source counts as already present;
    /// another file of the download may still replace it.
    same_source_only: bool,
}

impl DownloadPlacedFiles {
    async fn load_for_manual_import(
        app: &AppUseCase,
        import_id: &str,
        completed: Option<&CompletedDownload>,
    ) -> AppResult<Self> {
        let mut placed = Self::load(app, import_id, completed).await?;
        placed.same_source_only = true;
        Ok(placed)
    }

    /// Whether `media_file_id`, an incumbent `source_path` would replace, is a
    /// file this download placed and must be left in place.
    fn placed_incumbent(
        &self,
        completed: Option<&CompletedDownload>,
        source_path: &Path,
        media_file_id: &str,
    ) -> bool {
        if !self.media_file_ids.contains(media_file_id) {
            return false;
        }
        !self.same_source_only
            || self.placed_from_source(completed, source_path) == Some(media_file_id)
    }

    async fn load(
        app: &AppUseCase,
        import_id: &str,
        completed: Option<&CompletedDownload>,
    ) -> AppResult<Self> {
        let Some(completed) = completed else {
            return Ok(Self::default());
        };
        let canonical_download_id = app
            .services
            .workflow
            .imports
            .canonical_download_id_for_import(import_id)
            .await
            .map_err(|error| AppError::ImportEvidenceUnavailable(error.to_string()))?;
        let source_identity = ClientJobLocator::for_import_artifact(
            Some(completed.client_id.as_str()),
            &completed.client_type,
            &completed.download_client_item_id,
        );
        let artifacts = &app.services.workflow.import_artifacts;
        let mut rows = artifacts
            .list_by_source_identity_for_download(canonical_download_id.as_ref(), &source_identity)
            .await
            .map_err(|error| AppError::ImportEvidenceUnavailable(error.to_string()))?;
        if canonical_download_id.is_none() {
            rows.extend(
                artifacts
                    .list_by_source_identity(&source_identity)
                    .await
                    .map_err(|error| AppError::ImportEvidenceUnavailable(error.to_string()))?,
            );
        }
        let mut placed = Self::default();
        for artifact in rows {
            let Some(media_file_id) = artifact.imported_media_file_id else {
                continue;
            };
            let source_key = artifact
                .relative_path
                .filter(|path| !path.is_empty())
                .map(|path| format!("relative:{path}"))
                .or_else(|| {
                    artifact
                        .workspace_relative_path
                        .map(|path| format!("workspace:{path}"))
                })
                .unwrap_or_else(|| format!("name:{}", artifact.normalized_file_name));
            placed.by_source.insert(source_key, media_file_id.clone());
            placed.media_file_ids.insert(media_file_id);
        }
        Ok(placed)
    }

    /// The library file an earlier pass placed from this same source file.
    fn placed_from_source(
        &self,
        completed: Option<&CompletedDownload>,
        source_path: &Path,
    ) -> Option<&str> {
        let completed = completed?;
        if self.by_source.is_empty() {
            return None;
        }
        self.by_source
            .get(&Self::source_key(completed, source_path))
            .map(String::as_str)
    }

    /// The same precedence [`persist_file_import_artifact`] records: the path
    /// inside the download folder, then the path inside an extraction
    /// workspace, then the file name.
    fn source_key(completed: &CompletedDownload, source_path: &Path) -> String {
        if let Some(path) = source_path
            .strip_prefix(&completed.dest_dir)
            .ok()
            .map(path_to_stored_string)
            .filter(|path| !path.is_empty())
        {
            return format!("relative:{path}");
        }
        if let Some(path) =
            crate::archive_extractor::owned_archive_workspace_relative_path(source_path)
        {
            return format!("workspace:{path}");
        }
        let name = source_path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.to_ascii_lowercase())
            .unwrap_or_else(|| source_path.to_string_lossy().to_ascii_lowercase());
        format!("name:{name}")
    }
}

/// Explicit sample naming is excluded during discovery. File size alone cannot
/// distinguish a short episode from a sample; that requires the runtime gate.
pub(crate) fn is_sample_named_file(path: &Path) -> bool {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().to_ascii_lowercase())
        .is_some_and(|stem| stem.contains("sample"))
}

pub(crate) fn is_sample_file(path: &Path) -> bool {
    if is_sample_named_file(path) {
        tracing::debug!(path = %path.display(), "excluding explicitly sample-named video");
        return true;
    }

    if scryer_domain::canonical_video_extension(path) != Some("strm")
        && matches!(Disk::process().follow_blocking(path), PathReading::Known { len: Some(len), .. } if len < SAMPLE_SIZE_THRESHOLD)
    {
        tracing::debug!(
            path = %path.display(),
            "small video retained for runtime-aware sample validation"
        );
    }
    false
}

/// The same resolution, asked of the catalog instead of a slice of it.
///
/// The slice form below exists for callers that already hold their candidate
/// set. These callers did not: they read every title in the library to match
/// one release name, which is both the largest read in the import path and a
/// worse answer — the port resolves through the persisted projection and its
/// fuzzy index, so a romanized or natively-scripted name reaches its title,
/// while an in-memory comparison over `Vec<Title>` only ever sees the names
/// the rows happen to carry.
async fn resolve_title_from_release_candidate_via_port(
    matcher: &crate::import_title_resolution::MonitoredTitleMatcher,
    candidate: &ParsedReleaseMetadata,
    facet_hint: Option<&str>,
) -> Option<Title> {
    let resolved = if candidate.episode.is_some() {
        matcher.resolve_episode(candidate, facet_hint).await
    } else {
        matcher.resolve_movie(candidate).await
    };
    match resolved {
        Ok(resolved) => resolved.map(|resolved| resolved.title),
        Err(error) => {
            tracing::warn!(%error, "title resolution from a release candidate failed");
            None
        }
    }
}

/// Canonical import-time release metadata for an episode file: the release
/// evidence parsed with the title's canonical grab-time context (see
/// `parse_import_release_for_title`) supplies every score-bearing fact; the
/// episode identity follows Sonarr's `OtherVideoFiles` rule
/// (`AggregateEpisodes.GetBestEpisodeInfo`).
///
/// The release name's numbering is applied to a file only when that file is
/// the download's sole video and the release names concrete episodes. When
/// the download holds other video files, or the release is a season pack
/// (whole or partial — it has no episode numbers to hand out), every file must
/// identify itself from its own name; a file that cannot gets no episode at
/// all, so the caller parks it for manual import instead of guessing.
fn build_augmented_episode_import_metadata_for_title(
    source_video: &Path,
    release_evidence: &ReleaseEvidence,
    title: &scryer_domain::Title,
    other_video_files: bool,
) -> ParsedReleaseMetadata {
    let Some(release_title) = release_evidence.release_title(Some(source_video)) else {
        return ParsedReleaseMetadata::default();
    };

    let mut parsed =
        normalize_release_title_signal(parse_import_release_for_title(&release_title, title));
    // The title-anchored parse keeps score-bearing facts but drops the release
    // name's own numbering when that name does not match the title's canonical
    // identity (a user-assigned or parameter-matched download); the release
    // name's context-free numbering is still what the release claims.
    let release_episode = parsed
        .episode
        .take()
        .or_else(|| parse_release_metadata(&release_title).episode);
    let release_is_season_pack = release_episode.as_ref().is_some_and(|episode| {
        episode.full_season || episode.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
    });
    parsed.episode = if other_video_files || release_is_season_pack {
        file_episode_identity_for_title(source_video, title)
    } else if let Some(scene_episode) = scene_titled_file_episode(source_video) {
        // Sonarr's `!SceneChecker.IsSceneTitle(fileName)` guard: a sole video
        // that is itself a properly named scene release (dotted, grouped,
        // quality-tagged, episode-numbered) identifies itself; the release
        // name's numbering is not applied over it. A disagreement with the
        // grabbed release then surfaces through the grabbed-release gate
        // rather than being papered over.
        Some(scene_episode)
    } else {
        // Sole video of a non-pack release: the release name is the best
        // episode evidence, and only after it the file name — which may locate
        // an episode but cannot supplement score-bearing release metadata.
        release_episode.or_else(|| file_episode_identity_for_title(source_video, title))
    };
    parsed
}

/// The episode a sole video names when its stem is a scene-style release name
/// (Sonarr `SceneChecker.IsSceneTitle`): dotted, no spaces, and a context-free
/// parse yields a release group, a quality, a title, and episode numbering.
/// Anything less (obfuscated, renamed, "episode 2.mkv") is not scene-titled
/// and does not override the release name.
fn scene_titled_file_episode(source_video: &Path) -> Option<crate::ParsedEpisodeMetadata> {
    let stem = source_video_stem(Some(source_video))?;
    if !stem.contains('.') || stem.contains(' ') {
        return None;
    }
    let parsed = normalize_release_title_signal(parse_release_metadata(&stem));
    if parsed
        .release_group
        .as_deref()
        .is_none_or(|group| group.trim().is_empty())
        || parsed.quality.is_none()
        || parsed.normalized_title.trim().is_empty()
    {
        return None;
    }
    parsed.episode.filter(episode_identifies_file)
}

/// Whether an episode reading names what is in one physical file. A season
/// marker describes release membership, not the episodes in the file; only
/// concrete file numbering or a date can identify it.
fn episode_identifies_file(episode: &crate::ParsedEpisodeMetadata) -> bool {
    !episode.episode_numbers.is_empty()
        || episode.absolute_episode.is_some()
        || !episode.absolute_episode_numbers.is_empty()
        || !episode.special_absolute_episode_numbers.is_empty()
        || episode.air_date.is_some()
}

/// The file's own modified date, used only to break an otherwise dead-even tie
/// between two anime numbering readings. Absent when the file system has no
/// usable timestamp, in which case the tie simply stands.
fn file_reference_date(source_video: &Path) -> Option<chrono::NaiveDate> {
    let PathReading::Known {
        modified: Some(modified),
        ..
    } = Disk::process().follow_blocking(source_video)
    else {
        return None;
    };
    Some(chrono::DateTime::<chrono::Utc>::from(modified).date_naive())
}

/// The parser-produced filename evidence for a video file: its stem parsed
/// with the title's canonical context (so absolute/anime numbering resolves
/// the way the grab path resolves it), then the context-free stem parse the
/// manual preview and obfuscation checks use.
fn file_episode_evidence_for_title(
    source_video: &Path,
    title: &scryer_domain::Title,
) -> Option<crate::ParsedReleaseMetadata> {
    let identifies_file = |evidence: &crate::ParsedReleaseMetadata| {
        evidence
            .episode
            .as_ref()
            .is_some_and(episode_identifies_file)
    };
    source_video_stem(Some(source_video))
        .map(|stem| parse_import_release_for_title(&stem, title))
        .filter(identifies_file)
        .or_else(|| {
            let evidence = parsed_release_from_file_stem(source_video);
            identifies_file(&evidence).then_some(evidence)
        })
}

fn file_episode_identity_for_title(
    source_video: &Path,
    title: &scryer_domain::Title,
) -> Option<crate::ParsedEpisodeMetadata> {
    file_episode_evidence_for_title(source_video, title).and_then(|evidence| evidence.episode)
}

#[cfg(all(test, unit_test_group = "2"))]
mod episode_title_conflict_tests {
    use super::*;

    fn series(name: &str, facet: scryer_domain::MediaFacet) -> scryer_domain::Title {
        scryer_domain::Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".into(),
            library_id: scryer_domain::default_library_id_for_facet(&facet),
            name: name.into(),
            facet,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            root_folder_id: String::new(),
            created_by: None,
            created_at: chrono::Utc::now(),
            year: None,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            canonical_tags: vec![],
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: Some("eng".into()),
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn episode(
        season: &str,
        number: &str,
        absolute: Option<&str>,
        air_date: Option<&str>,
        name: &str,
    ) -> scryer_domain::Episode {
        scryer_domain::Episode {
            id: format!("ep-{season}-{number}"),
            title_id: "title-1".into(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(number.into()),
            season_number: Some(season.into()),
            episode_label: None,
            title: Some(name.into()),
            air_date: air_date.map(str::to_string),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: absolute.map(str::to_string),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
            layout: None,
        }
    }

    /// Both steps as the import runs them: the name first, the episodes only
    /// when the name leaves something to compare.
    fn named_by(
        title: &scryer_domain::Title,
        file: &str,
        resolved: &scryer_domain::Episode,
        episodes: &[scryer_domain::Episode],
    ) -> Option<String> {
        let words = episode_title_words_to_check(title, Path::new(file), resolved)?;
        episode_title_names_another_episode(&words, resolved, episodes)
            .map(|episode| episode.id.clone())
    }

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_string).collect()
    }

    /// The renamed shape: `Series - S01E06 - Words [WEBDL-1080p].mkv`.
    fn renamed(series: &str, marker: &str, words: &str) -> String {
        format!("/downloads/{series} - {marker} - {words} [WEBDL-1080p][EAC3 5.1][h264]-Grouply.mkv")
    }

    #[test]
    fn a_name_carrying_exactly_one_other_episodes_title_is_held() {
        let title = series("Lantern Cove", scryer_domain::MediaFacet::Series);
        let episodes = [
            episode("1", "6", None, None, "Sparks Fly"),
            episode("1", "7", None, None, "Into the Final Eight"),
        ];
        assert_eq!(
            named_by(
                &title,
                "/downloads/Lantern.Cove.S01E06.Into.the.Final.Eight.1080p.WEB-DL.mkv",
                &episodes[0],
                &episodes,
            )
            .as_deref(),
            Some("ep-1-7")
        );
        assert_eq!(
            named_by(
                &title,
                &renamed("Lantern Cove", "S01E06", "Into the Final Eight"),
                &episodes[0],
                &episodes,
            )
            .as_deref(),
            Some("ep-1-7")
        );
        // Its own title in the renamed shape is not held.
        assert_eq!(
            named_by(
                &title,
                &renamed("Lantern Cove", "S01E06", "Sparks Fly"),
                &episodes[0],
                &episodes,
            ),
            None
        );
    }

    #[test]
    fn the_parts_of_a_two_parter_never_name_each_other() {
        let title = series("Lantern Cove", scryer_domain::MediaFacet::Series);
        for (first, second) in [
            ("The Long Goodbye (1)", "The Long Goodbye (2)"),
            ("The Long Goodbye, Part One", "The Long Goodbye, Part Two"),
            ("The Long Goodbye Pt. I", "The Long Goodbye Pt. II"),
        ] {
            let episodes = [
                episode("1", "6", None, None, first),
                episode("1", "7", None, None, second),
            ];
            assert_eq!(
                named_by(
                    &title,
                    "/downloads/Lantern.Cove.S01E06.The.Long.Goodbye.Part.2.1080p.WEB-DL.mkv",
                    &episodes[0],
                    &episodes,
                ),
                None,
                "{first} / {second}"
            );
            assert_eq!(
                named_by(
                    &title,
                    &renamed("Lantern Cove", "S01E06", second),
                    &episodes[0],
                    &episodes,
                ),
                None,
                "renamed: {first} / {second}"
            );
            // Nor by the episode list alone, whatever the name left over.
            assert_eq!(
                episode_title_names_another_episode(
                    &words(second),
                    &episodes[0],
                    &episodes
                ),
                None,
                "{first} / {second}"
            );
        }
    }

    #[test]
    fn a_title_that_extends_or_is_part_of_the_resolved_one_names_nothing() {
        let title = series("Lantern Cove", scryer_domain::MediaFacet::Series);
        // The other title extends the resolved one.
        let longer = [
            episode("1", "6", None, None, "Reunion"),
            episode("1", "7", None, None, "Reunion at Blackwater Lake"),
        ];
        assert_eq!(
            named_by(
                &title,
                "/downloads/Lantern.Cove.S01E06.Reunion.at.Blackwater.Lake.1080p.WEB-DL.mkv",
                &longer[0],
                &longer,
            ),
            None
        );
        assert_eq!(
            named_by(
                &title,
                &renamed("Lantern Cove", "S01E06", "Reunion at Blackwater Lake"),
                &longer[0],
                &longer,
            ),
            None
        );
        assert_eq!(
            episode_title_names_another_episode(
                &words("Reunion at Blackwater Lake"),
                &longer[0],
                &longer
            ),
            None
        );
        // The other title is part of the resolved one.
        let shorter = [
            episode("1", "6", None, None, "Reunion at Blackwater Lake"),
            episode("1", "7", None, None, "Blackwater Lake"),
        ];
        assert_eq!(
            named_by(
                &title,
                "/downloads/Lantern.Cove.S01E06.Blackwater.Lake.1080p.WEB-DL.mkv",
                &shorter[0],
                &shorter,
            ),
            None
        );
        assert_eq!(
            named_by(
                &title,
                &renamed("Lantern Cove", "S01E06", "Blackwater Lake"),
                &shorter[0],
                &shorter,
            ),
            None
        );
    }

    #[test]
    fn a_name_sharing_the_resolved_titles_first_words_is_not_checked() {
        let title = series("Lantern Cove", scryer_domain::MediaFacet::Series);
        let episodes = [
            episode("1", "6", None, None, "Harbor Lights at Dawn"),
            episode("1", "7", None, None, "Lights Revisited"),
        ];
        let resolved = &episodes[0];
        let file = "/downloads/Lantern.Cove.S01E06.Harbor.Lights.Revisited.1080p.WEB-DL.mkv";
        assert_eq!(
            episode_title_words_to_check(&title, Path::new(file), resolved),
            None
        );
        let file = renamed("Lantern Cove", "S01E06", "Harbor Lights Revisited");
        assert_eq!(
            episode_title_words_to_check(&title, Path::new(&file), resolved),
            None
        );
    }

    #[test]
    fn a_daily_show_is_never_held_for_its_guest_list() {
        let title = series("Evening Desk", scryer_domain::MediaFacet::Series);
        let episodes = [
            episode("2024", "45", None, Some("2024-03-05"), "Guest Night"),
            episode("2024", "52", None, Some("2024-03-14"), "Jane Roe and John Doe"),
        ];
        let resolved = &episodes[0];
        assert_eq!(
            named_by(
                &title,
                "/downloads/Evening.Desk.2024.03.05.Jane.Roe.and.John.Doe.1080p.WEB.mkv",
                resolved,
                &episodes,
            ),
            None
        );
        assert_eq!(
            named_by(
                &title,
                &renamed("Evening Desk", "2024-03-05", "Jane Roe and John Doe"),
                resolved,
                &episodes,
            ),
            None
        );
        // The guest list alone would read as the other episode's title.
        assert_eq!(
            episode_title_names_another_episode(
                &words("Jane Roe and John Doe"),
                resolved,
                &episodes
            )
            .map(|episode| episode.id.clone())
            .as_deref(),
            Some("ep-2024-52")
        );
    }

    #[test]
    fn an_absolute_numbered_anime_file_is_held_only_for_another_episodes_title() {
        let title = series("Sample Tides", scryer_domain::MediaFacet::Anime);
        let file = "/downloads/[Fixture] Sample Tides - 07 - Moonlit Harbor [1080p].mkv";
        let own = [
            episode("1", "7", Some("7"), None, "Moonlit Harbor"),
            episode("1", "8", Some("8"), None, "Paper Lanterns Drift"),
        ];
        assert_eq!(named_by(&title, file, &own[0], &own), None);
        let other = [
            episode("1", "7", Some("7"), None, "Paper Lanterns Drift"),
            episode("1", "8", Some("8"), None, "Moonlit Harbor"),
        ];
        assert_eq!(
            named_by(&title, file, &other[0], &other).as_deref(),
            Some("ep-1-8")
        );
        let titled_after_tags = "/downloads/[Fixture] Sample Tides - 07 [1080p] Moonlit Harbor.mkv";
        assert_eq!(named_by(&title, titled_after_tags, &own[0], &own), None);
        assert_eq!(
            named_by(&title, titled_after_tags, &other[0], &other).as_deref(),
            Some("ep-1-8")
        );
    }
}
