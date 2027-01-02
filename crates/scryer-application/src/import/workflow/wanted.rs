/// The library file that already holds what an episode import would place.
struct PresentEpisodeFile {
    path: String,
    media_file_id: String,
    /// The file's size when this import gave it its release details; `None`
    /// when it already had them.
    newly_recorded_size_bytes: Option<i64>,
}

impl PresentEpisodeFile {
    fn already_recorded(file: &crate::TitleMediaFile) -> Self {
        Self {
            path: file.file_path.clone(),
            media_file_id: file.id.clone(),
            newly_recorded_size_bytes: None,
        }
    }
}

/// The release whose bytes a library file was found to hold already.
struct PresentFileRelease<'a> {
    parsed: &'a crate::ParsedReleaseMetadata,
    /// The name the release was grabbed under, where the import records it.
    grabbed_title: Option<&'a str>,
    announced_size_bytes: Option<i64>,
    release_listing_json: Option<&'a str>,
    quality_profile: &'a crate::QualityProfile,
    episode_ids: &'a [String],
    size_basis: crate::quality_profile::CoverageSizeBasis,
    is_filler: bool,
}

/// Whether nothing on the row says which release the file came from, as on one
/// the library scan catalogued. The scan names the scene after the library
/// file, so that name is no evidence of a release.
fn media_file_lacks_release_details(file: &crate::TitleMediaFile) -> bool {
    file.acquisition_score.is_none()
        && file.grabbed_release_title.is_none()
        && file.indexer_source.is_none()
        && file.release_listing_json.is_none()
        && file.arr_file_evidence.is_none()
        && file.source.is_none()
}

/// Record the release on a library file proven to hold its bytes, when the
/// file has no release details yet. Only the catalog row changes: the file,
/// its role and its links stay as they are. Returns whether the release was
/// recorded, which happens once per file.
async fn record_release_of_present_file(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    file: &crate::TitleMediaFile,
    release: &PresentFileRelease<'_>,
) -> AppResult<bool> {
    if !media_file_lacks_release_details(file) {
        return Ok(false);
    }
    let parsed = release.parsed;
    let mut input = crate::InsertMediaFileInput {
        title_id: file.title_id.clone(),
        file_path: file.file_path.clone(),
        size_bytes: file.size_bytes,
        profile_slot: file.profile_slot.clone(),
        announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
            file.size_bytes,
            release.announced_size_bytes,
        ),
        quality_label: parsed.quality.clone(),
        scene_name: Some(parsed.raw_title.clone()),
        release_group: parsed.release_group.clone(),
        edition: parsed.edition.clone(),
        source_type: crate::release_parser::parsed_release_source_type(parsed),
        resolution: parsed.quality.clone(),
        video_codec_parsed: parsed.video_codec,
        audio_codec_parsed: parsed.audio.as_ref().map(ToString::to_string),
        audio_channels_parsed: parsed.audio_channels.clone(),
        grabbed_release_title: release.grabbed_title.map(str::to_string),
        grabbed_at: Some(Utc::now().to_rfc3339()),
        release_listing_json: release.release_listing_json.map(str::to_string),
        ..Default::default()
    };

    // The row as it will read once the release is on it, so the stored score
    // is the one every later comparison derives.
    let mut recorded = file.clone();
    recorded.announced_size_bytes = input.announced_size_bytes.or(recorded.announced_size_bytes);
    recorded.scene_name.clone_from(&input.scene_name);
    recorded
        .grabbed_release_title
        .clone_from(&input.grabbed_release_title);
    recorded
        .release_listing_json
        .clone_from(&input.release_listing_json);
    recorded.grabbed_at.clone_from(&input.grabbed_at);
    recorded.release_group = input.release_group.clone().or(recorded.release_group);
    recorded.edition = input.edition.clone().or(recorded.edition);
    recorded.source_type = input.source_type.clone().or(recorded.source_type);
    recorded.quality_label = recorded.quality_label.or_else(|| input.quality_label.clone());
    recorded.resolution = recorded.resolution.or_else(|| input.resolution.clone());
    recorded.video_codec_parsed = recorded.video_codec_parsed.or(input.video_codec_parsed);
    recorded.audio_codec_parsed = recorded
        .audio_codec_parsed
        .or_else(|| input.audio_codec_parsed.clone());
    recorded.audio_channels_parsed = recorded
        .audio_channels_parsed
        .or_else(|| input.audio_channels_parsed.clone());
    let scoring_context = app
        .resolve_canonical_scoring_context(title, release.quality_profile)
        .await
        .for_profile_slot(file.profile_slot.clone());
    let view = scoring_context
        .view(release.size_basis, release.is_filler)
        .without_rules();
    let scored = scoring_context.with_rule_batch(|rules| {
        crate::canonical_scoring::score_media_file_in_batch(
            &recorded,
            release.episode_ids,
            &view,
            rules,
        )
    });
    input.acquisition_score = Some(scored.total);
    input.scoring_log = crate::post_download_gate::serialize_post_download_scoring_log(
        scored
            .analyzed_decision
            .as_ref()
            .unwrap_or(&scored.announced_decision),
        &[],
    );

    let written = app
        .services
        .library
        .media_files
        .attach_release_to_scanned_media_file(&file.id, &input)
        .await?;
    if written {
        tracing::info!(
            title_id = %title.id,
            file_id = %file.id,
            "recorded the grabbed release on the library file that already holds it"
        );
    }
    Ok(written)
}

/// The library file a duplicate refusal was judged against, with the release
/// recorded on it when it had none. Only a file kept for this import's title
/// and quality profile settles its scope; another profile's file at the same
/// path never completes it.
async fn present_file_at_destination(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    profile_slot: &scryer_domain::ProfileSlot,
    code: crate::import_checks::ImportCheckCode,
    destination: &Path,
    release: &PresentFileRelease<'_>,
) -> AppResult<Option<PresentEpisodeFile>> {
    if !code.is_duplicate_file() {
        return Ok(None);
    }
    let Some(file) = app
        .services
        .library
        .media_files
        .get_media_file_by_path(&path_to_stored_string(destination))
        .await?
        .filter(|file| file.title_id == title.id && file.profile_slot == *profile_slot)
    else {
        return Ok(None);
    };
    present_episode_file(app, title, &file, release)
        .await
        .map(Some)
}

/// `file` as the present file of an import, with the release recorded on it
/// when it had none.
async fn present_episode_file(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    file: &crate::TitleMediaFile,
    release: &PresentFileRelease<'_>,
) -> AppResult<PresentEpisodeFile> {
    let recorded = record_release_of_present_file(app, title, file, release).await?;
    Ok(PresentEpisodeFile {
        newly_recorded_size_bytes: recorded.then_some(file.size_bytes),
        ..PresentEpisodeFile::already_recorded(file)
    })
}

/// Report a film whose release was just recorded on a library file that was
/// already in place. The file did not move, so there is no placement.
#[expect(
    clippy::too_many_arguments,
    reason = "the event carries the import's identity, source and destination"
)]
async fn append_present_movie_recorded_event(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    source_title: Option<&str>,
    source_video: &Path,
    present: &PresentEpisodeFile,
    quality: Option<String>,
    episode_ids: &[String],
    profile_slot: &scryer_domain::ProfileSlot,
) -> AppResult<()> {
    if present.newly_recorded_size_bytes.is_none() {
        return Ok(());
    }
    app.append_domain_event(new_title_domain_event(
        actor,
        title,
        DomainEventPayload::ImportCompleted(ImportCompletedEventData {
            title: title_context_snapshot(title),
            media_updates: vec![created_media_update(present.path.clone())],
            imported_count: 1,
            import_id: Some(import_id.to_string()),
            source_system: Some(completed.client_type.clone()),
            source_ref: Some(completed.download_client_item_id.clone()),
            source_title: source_title.map(str::to_string),
            source_path: Some(path_to_stored_string(source_video)),
            dest_path: Some(present.path.clone()),
            quality,
            episode_ids: episode_ids.to_vec(),
            size_bytes: present.newly_recorded_size_bytes,
            upgrade: false,
            file_placements: Vec::new(),
            profile_slot: profile_slot.clone(),
        }),
    ))
    .await
    .map(|_| ())
}

/// The catalogued file at `destination` that another quality profile of the
/// title keeps, read from rows already in hand. An import never lands on, nor
/// settles as already present against, another profile's file.
pub(crate) fn destination_kept_for_other_profile<'a>(
    rows: impl IntoIterator<Item = &'a crate::TitleMediaFile>,
    destination: &Path,
    profile_slot: &scryer_domain::ProfileSlot,
) -> Option<&'a crate::TitleMediaFile> {
    let destination = path_to_stored_string(destination);
    rows.into_iter()
        .find(|file| file.file_path == destination && file.profile_slot != *profile_slot)
}

/// The refusal for an import whose destination another quality profile
/// keeps. It is held for an operator: nothing is placed and the scope stays
/// wanted.
pub(crate) fn destination_other_profile_message(destination: &Path) -> String {
    format!(
        "{} is already kept for another quality profile of this title, so the import is held for manual import. Add the quality profile to the file name template to keep both.",
        destination.display()
    )
}

fn destination_other_profile_outcome(
    destination: &Path,
    target_episode_ids: &[String],
) -> EpisodeImportOutcome {
    EpisodeImportOutcome::Skipped {
        refused: false,
        blocklist: None,
        message: destination_other_profile_message(destination),
        reason_code: Some(
            crate::ImportReason::DestinationOtherQualityProfile.code().to_string(),
        ),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        episode_ids: target_episode_ids.to_vec(),
        already_present_destination: None,
        declared_extent: None,
        source_fault: None,
    }
}

pub(crate) fn expected_runtime_seconds_for_episode_import(
    title: &scryer_domain::Title,
    target_episodes: &[scryer_domain::Episode],
) -> Option<i32> {
    let positive_episode_durations = target_episodes
        .iter()
        .filter_map(|episode| episode.duration_seconds.filter(|duration| *duration > 0))
        .collect::<Vec<_>>();
    if !target_episodes.is_empty() && positive_episode_durations.len() == target_episodes.len() {
        let total_seconds = positive_episode_durations
            .into_iter()
            .sum::<i64>()
            .min(i64::from(i32::MAX));
        return Some(total_seconds as i32);
    }

    // Specials routinely run far shorter (or longer) than the series' nominal
    // runtime; falling back to it would put legitimate season-0 files outside
    // the plausibility band. Without a real per-episode duration they stay
    // permissive.
    let targets_special = target_episodes.iter().any(|episode| {
        episode
            .season_number
            .as_deref()
            .map(str::trim)
            .and_then(|season| season.parse::<u32>().ok())
            == Some(0)
    });
    if targets_special {
        return None;
    }

    let episode_count = i32::try_from(target_episodes.len().max(1)).unwrap_or(i32::MAX);
    title
        .runtime_minutes
        .filter(|runtime_minutes| *runtime_minutes > 0)
        .map(|runtime_minutes| {
            runtime_minutes
                .saturating_mul(60)
                .saturating_mul(episode_count)
        })
}

fn episode_import_size_basis(
    title: &scryer_domain::Title,
    target_episodes: &[scryer_domain::Episode],
    target_episode_ids: &[String],
) -> crate::quality_profile::CoverageSizeBasis {
    crate::acquisition_coverage::episode_span_size_basis(
        target_episodes,
        target_episode_ids,
        title.runtime_minutes,
    )
    .or_runtime(title.runtime_minutes)
}

#[expect(
    clippy::too_many_arguments,
    reason = "resolved episode imports coordinate rename tokens, coverage, and scoring in one step"
)]
async fn execute_resolved_episode_import(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    // The client-side download this file came from, when there is one. Only
    // used to decide whether a configured `Move` is safe: a still-seeding
    // torrent forces hardlink-or-copy.
    completed: Option<&CompletedDownload>,
    rename_enabled: bool,
    rename_template: &str,
    season_folder_template: &str,
    specials_folder_template: &str,
    title_folder_path: &Path,
    source_video: &Path,
    // Set for an extensionless source a content probe qualified as video.
    content_qualified: Option<ContentQualifiedVideo>,
    parsed: &crate::ParsedReleaseMetadata,
    target_episodes: &[scryer_domain::Episode],
    coverage_episodes: &[scryer_domain::Episode],
    rename_season: u32,
    rename_episode_number: &str,
    rename_absolute_number: Option<&str>,
    rename_episode_title: Option<&str>,
    quality_profile: &crate::QualityProfile,
    quality_override: Option<String>,
    runtime_sample_mode: crate::post_download_gate::RuntimeSampleValidationMode,
    origin: crate::import_decide::ImportOrigin,
    announced_size_bytes: Option<i64>,
    release_listing_json: Option<&str>,
    additional_import: bool,
    disc_selection: Option<&scryer_media_types::DiscSelection>,
    // Library files earlier passes of this same download placed; never
    // replaced by this pass.
    placed_files: &DownloadPlacedFiles,
    // The title's bad files, read once for the whole download.
    bad_files: &crate::post_download_gate::TitleBadFiles,
    // The quality profile of the title the file is imported for. Only files
    // kept for it are incumbents, replaced or completed.
    profile_slot: &scryer_domain::ProfileSlot,
    // The file is one of several videos in an automatic download: a member
    // the archival cap refuses leaves its episodes to the library copy
    // instead of holding the whole download.
    pack_member: bool,
    // The file is a member of a pack with fewer videos than its regular
    // season has episodes, and is named as one episode: an automatic import
    // holds it to the tighter upper runtime limit.
    short_pack_single_episode: bool,
) -> AppResult<EpisodeImportOutcome> {
    // One file for several episodes is named the way rename names a file
    // linked to all of them, so a rename right after the import changes
    // nothing. A single-episode file keeps the caller's tokens.
    let span_collections =
        crate::library::rename::multi_episode_rename_collections(app, target_episodes).await?;
    let span =
        crate::library::rename::multi_episode_rename_tokens(target_episodes, &span_collections);
    let span = span.as_ref();
    let quality_profile_token =
        crate::library::rename::quality_profile_rename_token(profile_slot, &quality_profile.name);
    let rename_episode_number = span
        .and_then(|span| span.episode.as_deref())
        .unwrap_or(rename_episode_number);
    let rename_absolute_number = span
        .and_then(|span| span.absolute_episode.as_deref())
        .or(rename_absolute_number);
    let rename_episode_title = span
        .and_then(|span| span.episode_title.as_deref())
        .or(rename_episode_title);
    // A Community title names and places the file by the library layout when
    // every target episode has one; matching above still used the official
    // numbers.
    let layout_targets = target_episodes.iter().collect::<Vec<_>>();
    let layout = scryer_domain::layout_placement(
        title.options.effective_library_numbering(),
        &layout_targets,
    );
    let layout_episode_token = layout
        .as_ref()
        .map(crate::library::rename::layout_episode_token);
    let rename_season = layout
        .as_ref()
        .map_or(rename_season, |placement| placement.season_number);
    let rename_episode_number = layout_episode_token
        .as_deref()
        .unwrap_or(rename_episode_number);
    let rename_season_name = layout.as_ref().and_then(|placement| placement.season_name);
    let use_season_folders = app.resolve_use_season_folders(title).await?;
    let source_size = import_source_size(source_video).await?;
    let target_episode_ids = target_episodes
        .iter()
        .map(|episode| episode.id.clone())
        .collect::<Vec<_>>();
    if let Some(selection) = disc_selection {
        let mapped: std::collections::BTreeSet<_> = selection
            .episode_mappings
            .iter()
            .flat_map(|mapping| mapping.episode_ids.iter())
            .collect();
        let targets: std::collections::BTreeSet<_> = target_episode_ids.iter().collect();
        if mapped.is_empty() || mapped != targets {
            return Err(AppError::validation_refused(
                crate::ImportReason::DiscImportTargetsInvalid,
                "disc import targets must exactly match its explicit episode mappings",
            ));
        }
    }
    let is_filler = target_episodes.iter().any(|episode| episode.is_filler);
    let all_profile_incumbents = app
        .services
        .library
        .media_files
        .list_live_media_files_for_episode_ids(&title.id, &target_episode_ids)
        .await?;
    // Another quality profile's files are never this import's incumbents.
    let (existing_incumbents, other_profile_incumbents): (Vec<_>, Vec<_>) = all_profile_incumbents
        .into_iter()
        .partition(|incumbent| incumbent.media_file.profile_slot == *profile_slot);
    let existing_files = existing_incumbents
        .iter()
        .map(|incumbent| incumbent.media_file.clone())
        .collect::<Vec<_>>();
    if additional_import {
        if target_episode_ids.len() != 1 {
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection: crate::post_download_gate::ImportedFileRejection {
                    message: "additional-file episode imports support exactly one episode"
                        .to_string(),
                    recycle_reason: crate::post_download_gate::ImportGateReason::AdditionalFileMultiEpisode.into(),
                    skip_reason: Some(ImportSkipReason::PolicyMismatch),
                    blocking_rule_codes: vec![crate::post_download_gate::ImportGateReason::AdditionalFileMultiEpisode.to_string()],
                    declared_extent: None,
                    source_fault: None,
                },
                disposition: crate::import_decide::RejectionDisposition::Hold,
                reason_code: Some(crate::post_download_gate::ImportGateReason::AdditionalFileMultiEpisode.to_string()),
                episode_ids: target_episode_ids.clone(),
            });
        }

        let ext = import_video_destination_extension(source_video, content_qualified).to_string();
        let effective_quality_label = quality_override
            .as_deref()
            .and_then(|value| non_empty_string(Some(value.to_string())))
            .or_else(|| parsed.quality.clone());
        let effective_parsed =
            parsed_with_quality_override(parsed, effective_quality_label.as_deref());
        let prepared =
            match crate::post_download_gate::prepare_import_candidate_with_disc_selection(
                app,
                title,
                &effective_parsed,
                quality_profile,
                source_video,
                source_size,
                !existing_files.is_empty(),
                None,
                is_filler,
                crate::post_download_gate::RuntimeSampleValidation::manual_override(
                    expected_runtime_seconds_for_episode_import(title, target_episodes),
                ),
                disc_selection,
                release_listing_json,
                bad_files,
                profile_slot,
            )
            .await
            {
                Ok(prepared) => prepared,
                Err(rejection) => {
                    return Ok(EpisodeImportOutcome::Rejected {
                        blocklist: None,
                        reason_code: Some(rejection.recycle_reason.to_string()),
                        rejection,
                        disposition: crate::import_decide::RejectionDisposition::Hold,
                        episode_ids: target_episode_ids.clone(),
                    });
                }
            };
        let effective_quality_label = quality_override
            .as_deref()
            .and_then(|value| non_empty_string(Some(value.to_string())))
            .or_else(|| prepared.parsed.quality.clone());
        let effective_parsed =
            parsed_with_quality_override(&prepared.parsed, effective_quality_label.as_deref());
        let canonical_dest_path = episode_import_dest_path(
            title,
            use_season_folders,
            &effective_parsed,
            prepared.accepted.analysis.as_ref(),
            &ext,
            source_video,
            title_folder_path,
            rename_enabled,
            rename_template,
            season_folder_template,
            specials_folder_template,
            rename_season,
            rename_episode_number,
            rename_absolute_number,
            rename_episode_title,
            effective_quality_label.as_deref(),
            rename_season_name,
            &quality_profile_token,
        );
        // Same guard as the movie additional path: a retried import of a
        // source this title already holds as an additional copy must resolve
        // that copy as its destination so the duplicate check refuses it,
        // instead of minting the next " (N)" name and copying again.
        let prior_additional_file = existing_additional_import_media_file(
            app,
            title,
            source_video,
            source_size,
            placed_files.placed_from_source(completed, source_video),
            profile_slot,
        )
        .await?;
        if let Some(prior) = prior_additional_file
            .as_ref()
            .filter(|prior| prior.placed_by_this_download)
        {
            let rejection = crate::import_decide::placed_by_this_download_rejection(
                "this episode",
                &prior.file.file_path,
            );
            return Ok(EpisodeImportOutcome::Skipped {
                refused: false,
                blocklist: None,
                message: rejection.message,
                reason_code: Some(rejection.recycle_reason.to_string()),
                skip_reason: rejection.skip_reason,
                episode_ids: target_episode_ids.clone(),
                already_present_destination: Some(PresentEpisodeFile::already_recorded(
                    &prior.file,
                )),
                declared_extent: None,
                source_fault: None,
            });
        }
        let prior_additional_file = prior_additional_file.map(|prior| prior.file);
        let dest_path = match prior_additional_file.as_ref() {
            Some(prior) => PathBuf::from(&prior.file_path),
            None => additional_import_dest_path(&canonical_dest_path, &effective_parsed),
        };
        let existing_files = match prior_additional_file.as_ref() {
            Some(prior) if !existing_files.iter().any(|file| file.id == prior.id) => {
                let mut files = existing_files.clone();
                files.push(prior.clone());
                files
            }
            _ => existing_files.clone(),
        };
        if destination_kept_for_other_profile(
            other_profile_incumbents
                .iter()
                .map(|incumbent| &incumbent.media_file),
            &dest_path,
            profile_slot,
        )
        .is_some()
        {
            return Ok(destination_other_profile_outcome(
                &dest_path,
                &target_episode_ids,
            ));
        }
        let import_mode = crate::seeding_gate::resolve_seeding_safe_import_mode(
            app,
            Some(&title.library_id),
            &title.facet,
            completed,
        )
        .await?;
        let check_ctx = crate::import_checks::ImportCheckContext {
            import_mode,
            source_path: source_video,
            dest_path: &dest_path,
            source_size: source_size as u64,
            parsed: &effective_parsed,
            existing_files: &existing_files,
            content_qualified_video: content_qualified.is_some(),
        };
        if let crate::import_checks::ImportVerdict::Reject { reason, code } =
            crate::import_checks::run_import_checks_and_report(app, &check_ctx, completed, title)
                .await
        {
            return Ok(EpisodeImportOutcome::Skipped {
                refused: false,
                blocklist: None,
                message: reason,
                reason_code: Some(code.as_str().to_string()),
                skip_reason: Some(
                    skip_reason_for_import_check_rejection(
                        app,
                        import_id,
                        completed,
                        code,
                        source_video,
                        &dest_path,
                    )
                    .await?,
                ),
                episode_ids: target_episode_ids.clone(),
                already_present_destination: present_file_at_destination(
                    app,
                    title,
                    profile_slot,
                    code,
                    &dest_path,
                    &PresentFileRelease {
                        parsed: &effective_parsed,
                        grabbed_title: Some(&effective_parsed.raw_title),
                        announced_size_bytes,
                        release_listing_json,
                        quality_profile,
                        episode_ids: &target_episode_ids,
                        size_basis: episode_import_size_basis(
                            title,
                            target_episodes,
                            &target_episode_ids,
                        ),
                        is_filler,
                    },
                )
                .await?,
                declared_extent: None,
                source_fault: None,
            });
        }

        persist_title_folder_path_if_missing(app, title, title_folder_path).await?;
        let destination_ownership =
            ImportDestinationOwnership::episodes(&target_episode_ids).in_profile_slot(profile_slot);
        let file_result = import_file_with_record_progress(
            app,
            import_id,
            &title.library_id,
            &title.facet,
            &destination_ownership,
            source_video,
            &dest_path,
            import_mode,
            Some(&prepared.source_snapshot),
            completed,
        )
        .await?;
        let media_file_input = crate::InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path_to_stored_string(&dest_path),
            size_bytes: file_result.size_bytes as i64,
            announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
                file_result.size_bytes as i64,
                announced_size_bytes,
            ),
            role: crate::MediaFileRole::Additional,
            quality_label: effective_quality_label.clone(),
            scene_name: Some(effective_parsed.raw_title.clone()),
            release_group: effective_parsed.release_group.clone(),
            source_type: crate::release_parser::parsed_release_source_type(&effective_parsed),
            resolution: effective_quality_label,
            video_codec_parsed: effective_parsed.video_codec,
            audio_codec_parsed: effective_parsed.audio.as_ref().map(ToString::to_string),
            audio_channels_parsed: effective_parsed.audio_channels.clone(),
            original_file_path: Some(path_to_stored_string(source_video)),
            grabbed_release_title: Some(effective_parsed.raw_title.clone()),
            edition: effective_parsed.edition.clone(),
            release_listing_json: release_listing_json.map(str::to_string),
            ..Default::default()
        };
        let media_file_id = file_result
            .insert_or_reuse_media_file(app, &media_file_input)
            .await?
            .media_file_id;
        crate::post_download_gate::persist_media_analysis_result(
            &app.services.library.media_files,
            &media_file_id,
            &prepared.accepted,
        )
        .await?;
        if let Err(error) = crate::subtitles::reconcile_external_subtitles_for_media_file(
            app,
            &title.id,
            &media_file_id,
            target_episode_ids.first().map(String::as_str),
            &dest_path,
        )
        .await
        {
            tracing::warn!(
                error = %error,
                title_id = %title.id,
                file_id = %media_file_id,
                dest_path = %dest_path.display(),
                "failed to reconcile external subtitles after additional episode import"
            );
        }
        maybe_trigger_subtitle_search(app, &title.id, &media_file_id);

        let link_type = if import_mode == scryer_domain::ImportMode::Move {
            scryer_domain::ImportStrategy::Move
        } else {
            file_result.strategy
        };

        return Ok(EpisodeImportOutcome::Imported {
            dest_path: path_to_stored_string(&dest_path),
            episode_ids: target_episode_ids,
            imported_media_file_id: Some(media_file_id),
            reason_code: Some("additional_file".to_string()),
            link_type: Some(link_type),
            placement: file_result.file_placement(path_to_stored_string(&dest_path)),
            source_cleanup: file_result.source_cleanup.clone().map(Box::new),
            destination_permit: file_result.destination_permit(),
            size_bytes: Some(file_result.size_bytes as i64),
            previous_path: None,
            // An additional file never reaches the gate, so it never earns one.
            blocklist_after_import: None,
            container_truncation: None,
        });
    }
    let existing_incumbents = existing_incumbents
        .into_iter()
        .filter(|incumbent| incumbent.media_file.role.is_primary())
        .collect::<Vec<_>>();
    let existing_files = existing_incumbents
        .iter()
        .map(|incumbent| incumbent.media_file.clone())
        .collect::<Vec<_>>();
    let expected_runtime_seconds =
        expected_runtime_seconds_for_episode_import(title, target_episodes);
    let runtime_sample_validation = match runtime_sample_mode {
        crate::post_download_gate::RuntimeSampleValidationMode::EnforceAutomatic => {
            crate::post_download_gate::RuntimeSampleValidation::automatic(expected_runtime_seconds)
                .with_short_pack_single_episode(short_pack_single_episode)
        }
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck => {
            crate::post_download_gate::RuntimeSampleValidation::manual_override(
                expected_runtime_seconds,
            )
        }
    };
    let precheck_ext =
        import_video_destination_extension(source_video, content_qualified).to_string();
    let precheck_quality_label = quality_override
        .as_deref()
        .and_then(|value| non_empty_string(Some(value.to_string())))
        .or_else(|| parsed.quality.clone());
    let precheck_parsed = parsed_with_quality_override(parsed, precheck_quality_label.as_deref());
    let precheck_dest_path = episode_import_dest_path(
        title,
        use_season_folders,
        &precheck_parsed,
        None,
        &precheck_ext,
        source_video,
        title_folder_path,
        rename_enabled,
        rename_template,
        season_folder_template,
        specials_folder_template,
        rename_season,
        rename_episode_number,
        rename_absolute_number,
        rename_episode_title,
        precheck_quality_label.as_deref(),
        rename_season_name,
        &quality_profile_token,
    );
    if destination_kept_for_other_profile(
        other_profile_incumbents
            .iter()
            .map(|incumbent| &incumbent.media_file),
        &precheck_dest_path,
        profile_slot,
    )
    .is_some()
    {
        return Ok(destination_other_profile_outcome(
            &precheck_dest_path,
            &target_episode_ids,
        ));
    }

    let import_mode = crate::seeding_gate::resolve_seeding_safe_import_mode(
        app,
        Some(&title.library_id),
        &title.facet,
        completed,
    )
    .await?;
    let check_ctx = crate::import_checks::ImportCheckContext {
        import_mode,
        source_path: source_video,
        dest_path: &precheck_dest_path,
        source_size: source_size as u64,
        parsed: &precheck_parsed,
        existing_files: &existing_files,
        content_qualified_video: content_qualified.is_some(),
    };
    if let crate::import_checks::ImportVerdict::Reject { reason, code } =
        crate::import_checks::run_import_checks_and_report(app, &check_ctx, completed, title).await
    {
        tracing::debug!(file = %precheck_dest_path.display(), %code, %reason, "skipping episode file");
        return Ok(EpisodeImportOutcome::Skipped {
            refused: false,
            blocklist: None,
            message: reason,
            reason_code: Some(code.as_str().to_string()),
            skip_reason: Some(
                skip_reason_for_import_check_rejection(
                    app,
                    import_id,
                    completed,
                    code,
                    source_video,
                    &precheck_dest_path,
                )
                .await?,
            ),
            episode_ids: target_episode_ids.clone(),
            already_present_destination: present_file_at_destination(
                app,
                title,
                profile_slot,
                code,
                &precheck_dest_path,
                &PresentFileRelease {
                    parsed: &precheck_parsed,
                    grabbed_title: None,
                    announced_size_bytes,
                    release_listing_json,
                    quality_profile,
                    episode_ids: &target_episode_ids,
                    size_basis: episode_import_size_basis(
                        title,
                        target_episodes,
                        &target_episode_ids,
                    ),
                    is_filler,
                },
            )
            .await?,
            declared_extent: None,
            source_fault: None,
        });
    }

    // **One runtime basis per scope** (D4): the episodes this file actually
    // holds, not the series average. Size scoring is runtime-derived, so scoring
    // a double-length premiere or a 7-minute special against the average puts it
    // in a different size band than the grab decision used — the same file,
    // scored two ways. The grab lane has always used the covered episodes'
    // runtime (`coverage_size_basis`); this is the same derivation, and it
    // carries the member count and per-member runtime a pack is judged by.
    let scope_size_basis =
        episode_import_size_basis(title, target_episodes, &target_episode_ids);
    let scoring_context = app
        .resolve_canonical_scoring_context(title, quality_profile)
        .await
        .for_profile_slot(profile_slot.clone());
    let episode_scope = crate::SubmissionScope::EpisodeSet {
        episode_ids: target_episode_ids.clone(),
    };
    let existing_score = app
        .current_incumbent_score_for_import_scope(
            title,
            &episode_scope,
            &scoring_context,
            scope_size_basis.total_runtime_minutes,
        )
        .await;
    let prepared = match crate::post_download_gate::prepare_import_candidate_with_disc_selection(
        app,
        title,
        parsed,
        quality_profile,
        source_video,
        source_size,
        !existing_files.is_empty(),
        existing_score,
        is_filler,
        runtime_sample_validation,
        disc_selection,
        release_listing_json,
        bad_files,
        profile_slot,
    )
    .await
    {
        Ok(prepared) => prepared,
        Err(rejection) => {
            // A band miss is held for the operator (ImportBlocked), not
            // burned: expected runtimes are estimates and legitimate outliers
            // must stay grabbable after review.
            if rejection.requires_review() {
                return Ok(EpisodeImportOutcome::Skipped {
                    refused: false,
                    blocklist: None,
                    message: rejection.message.clone(),
                    reason_code: Some(rejection.recycle_reason.to_string()),
                    skip_reason: Some(rejection.review_hold_skip_reason()),
                    episode_ids: target_episode_ids.clone(),
                    already_present_destination: None,
                    declared_extent: rejection.declared_extent,
                    source_fault: rejection.source_fault,
                });
            }
            // The probe refused the bytes outright. A corrupt container or a
            // source that changed under the import means the release is not
            // what it claimed, so it is burned and the scope reopened. A
            // user/system rule veto on the file is also an import failure.
            let rejection = origin.held_rejection(rejection);
            let disposition =
                crate::import_decide::prepare_rejection_disposition_for_origin(&rejection, origin);
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection,
                disposition,
                reason_code: None,
                episode_ids: target_episode_ids.clone(),
            });
        }
    };

    if disc_selection.is_none()
        && let Err(issue) = super::coverage_validation::validate_broad_episode_coverage(
            title,
            &prepared.parsed,
            coverage_episodes,
            prepared.accepted.as_ref(),
        )
    {
        tracing::info!(
            code = issue.code.code(),
            expected_runtime_minutes = issue.expected_runtime_minutes,
            actual_runtime_minutes = issue.actual_runtime_minutes,
            covered_episode_count = issue.covered_episode_count,
            real_runtime_coverage_count = issue.real_runtime_coverage_count,
            file = %source_video.display(),
            "rejecting implausible episode coverage during import"
        );
        let rejection = crate::post_download_gate::ImportedFileRejection {
            message: issue.message,
            recycle_reason: crate::post_download_gate::ImportGateReason::CoverageRuntimeMismatch.into(),
            skip_reason: Some(ImportSkipReason::PolicyMismatch),
            blocking_rule_codes: Vec::new(),
            declared_extent: None,
            source_fault: None,
        };
        let rejection = origin.held_rejection(rejection);
        return Ok(EpisodeImportOutcome::Rejected {
            blocklist: None,
            disposition: crate::import_decide::prepare_rejection_disposition_for_origin(
                &rejection, origin,
            ),
            rejection,
            reason_code: Some(
                crate::post_download_gate::ImportGateReason::CoverageRuntimeMismatch.to_string(),
            ),
            episode_ids: target_episode_ids.clone(),
        });
    }

    // Replace guard: overwriting a library file is stricter than filling a gap.
    // With no catalog runtime the band could not run at the gate, so compare the
    // probed duration against what the incumbent file(s) actually hold and park
    // an implausible replacement for manual resolution instead of burning it.
    if !existing_incumbents.is_empty()
        && let Some(message) = crate::post_download_gate::replace_runtime_band_block(
            runtime_sample_validation,
            prepared.accepted.as_ref(),
            crate::post_download_gate::incumbent_replace_runtime_seconds(
                existing_incumbents
                    .iter()
                    .map(|incumbent| incumbent.media_file.duration_seconds),
            ),
        )
    {
        tracing::info!(
            title_id = %title.id,
            file = %source_video.display(),
            code = crate::post_download_gate::ImportGateReason::ReplaceBlockedRuntimeMismatch.code(),
            "holding episode replacement for manual resolution"
        );
        return Ok(EpisodeImportOutcome::Skipped {
            refused: false,
            blocklist: None,
            message,
            reason_code: Some(
                crate::post_download_gate::ImportGateReason::ReplaceBlockedRuntimeMismatch.to_string(),
            ),
            skip_reason: Some(ImportSkipReason::PolicyMismatch),
            episode_ids: target_episode_ids.clone(),
            already_present_destination: None,
            declared_extent: None,
            source_fault: None,
        });
    }

    // The announced half of the evidence: the canonical import parse *before*
    // the probe merged its findings in, with only the operator's explicit
    // quality override applied. `prepared.parsed` already carries the analysis,
    // so handing that in would make both scoring passes identical and no
    // release could ever be caught contradicting itself.
    let announced_parsed = match quality_override
        .as_deref()
        .and_then(|value| non_empty_string(Some(value.to_string())))
    {
        Some(label) => parsed_with_quality_override(parsed, Some(label.as_str())),
        None => parsed.clone(),
    };

    let ext = precheck_ext;
    let effective_quality_label = quality_override
        .as_deref()
        .and_then(|value| non_empty_string(Some(value.to_string())))
        .or_else(|| prepared.parsed.quality.clone());
    let effective_parsed =
        parsed_with_quality_override(&prepared.parsed, effective_quality_label.as_deref());
    let dest_path = episode_import_dest_path(
        title,
        use_season_folders,
        &effective_parsed,
        prepared.accepted.analysis.as_ref(),
        &ext,
        source_video,
        title_folder_path,
        rename_enabled,
        rename_template,
        season_folder_template,
        specials_folder_template,
        rename_season,
        rename_episode_number,
        rename_absolute_number,
        rename_episode_title,
        effective_quality_label.as_deref(),
        rename_season_name,
        &quality_profile_token,
    );
    let manual_replacement = matches!(
        runtime_sample_mode,
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck
    );

    // **The one import decision**. Subject, landed score, truth
    // verdict and admission all live in `decide_import`; what is left here is
    // carrying out its plan.
    let decision_input = crate::import_decide::ImportDecisionInput {
        title,
        scoring_context: &scoring_context,
        scope: &episode_scope,
        scope_size_basis,
        parsed: &announced_parsed,
        accepted: prepared.accepted.as_ref(),
        prior_rescore_changes: &prepared.rescore_changes,
        release_listing_json: prepared.release_listing_json.as_deref(),
        landed_size_bytes: source_size,
        announced_size_bytes,
        is_filler,
        origin,
        operator_intent: manual_replacement,
        incumbent_rows: crate::import_decide::IncumbentRows::Episodes(&existing_incumbents),
        scope_label: "this episode",
    };
    let plan = match crate::import_decide::decide_import(app, &decision_input).await {
        crate::import_decide::ImportDecisionOutcome::Admit(plan) => plan,
        crate::import_decide::ImportDecisionOutcome::Reject {
            rejection,
            disposition,
            better_library_copy,
            capped_library_copy,
            blocklist,
        } => {
            // Losing to a file an earlier pass of this same download placed
            // says nothing against the release: it already imported. Settle it
            // the way the admitted path does, never with a block on the name.
            if blocklist.is_some()
                && let Some(own) = better_library_copy.as_ref().and_then(|copy| {
                    existing_incumbents.iter().find(|incumbent| {
                        incumbent.media_file.id == copy.file_id
                            && placed_files.placed_incumbent(
                                completed,
                                source_video,
                                &incumbent.media_file.id,
                            )
                    })
                })
            {
                let rejection = crate::import_decide::placed_by_this_download_rejection(
                    "this episode",
                    &own.media_file.file_path,
                );
                tracing::info!(
                    title_id = %title.id,
                    file_id = %own.media_file.id,
                    source = %source_video.display(),
                    "import source lost to a library file this download placed; leaving the library file in place"
                );
                let covers_every_target = target_episode_ids
                    .iter()
                    .all(|episode_id| own.episode_ids.contains(episode_id));
                return Ok(EpisodeImportOutcome::Skipped {
                    refused: false,
                    blocklist: None,
                    message: rejection.message,
                    reason_code: Some(rejection.recycle_reason.to_string()),
                    skip_reason: rejection.skip_reason,
                    episode_ids: target_episode_ids.clone(),
                    already_present_destination: covers_every_target
                        .then(|| PresentEpisodeFile::already_recorded(&own.media_file)),
                    declared_extent: None,
                    source_fault: None,
                });
            }
            tracing::info!(
                title_id = %title.id,
                code = rejection.recycle_reason.code(),
                ?disposition,
                "{}",
                rejection.message
            );
            let reason_code = Some(rejection.recycle_reason.to_string());
            if disposition == crate::import_decide::RejectionDisposition::Skip
                && let Some(copy) = better_library_copy.as_ref()
                && library_copy_holds_episodes(copy, &existing_incumbents, &target_episode_ids)
                    .await
            {
                // The library already holds every episode this file covers at
                // least as well, so the episodes are in place and the file has
                // nothing to add. The existing file is left exactly as it is.
                return Ok(EpisodeImportOutcome::Skipped {
                    refused: true,
                    blocklist,
                    message: rejection.message,
                    reason_code,
                    skip_reason: rejection.skip_reason,
                    episode_ids: target_episode_ids.clone(),
                    already_present_destination: None,
                    declared_extent: None,
                    source_fault: None,
                });
            }
            if pack_member
                && let Some(copy) = capped_library_copy.as_ref()
                && library_copy_holds_episodes(copy, &existing_incumbents, &target_episode_ids)
                    .await
            {
                // A pack admitted for its missing members also carries the
                // episodes the library holds. The archival cap keeps those
                // library files, so the member settles as already present,
                // like one that lost the comparison, with the cap's code as
                // its reason. Nothing blocks the release and the member's
                // source stays where it is. It is not counted as refused: a
                // pack that imports nothing else is not failed for it.
                return Ok(EpisodeImportOutcome::Skipped {
                    refused: false,
                    blocklist: None,
                    message: rejection.message,
                    reason_code,
                    skip_reason: Some(ImportSkipReason::AlreadyImported),
                    episode_ids: target_episode_ids.clone(),
                    already_present_destination: None,
                    declared_extent: None,
                    source_fault: None,
                });
            }
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist,
                rejection,
                disposition,
                reason_code,
                episode_ids: target_episode_ids.clone(),
            });
        }
    };
    // Reported to the caller rather than written here: a pack's members share
    // one release, so the blocklist row is deduplicated at the file loop.
    let blocklist_after_import = plan.blocklist_after_import.clone();
    let new_score = plan.score;

    if let crate::import_decide::SupersededIncumbents::Episodes(superseded) = &plan.superseded
        && let Some((primary_incumbent, additional_superseded)) = superseded.split_first()
    {
        // A source that ties with its own earlier import is not an upgrade.
        // Replacing it would recycle the library copy and write the same bytes
        // again on every retried pass. Every superseded file is compared, and
        // one that could not be compared is never replaced. Only an identical
        // file holding every target episode settles the source; one holding
        // only some of them leaves the others to the upgrade.
        let covers_every_target: std::collections::HashSet<&str> = superseded
            .iter()
            .filter(|incumbent| {
                target_episode_ids
                    .iter()
                    .all(|episode_id| incumbent.episode_ids.contains(episode_id))
            })
            .map(|incumbent| incumbent.media_file.id.as_str())
            .collect();
        // A file an earlier pass of this same download placed is never an
        // incumbent to replace, whatever its bytes are now.
        if let Some(own) = superseded.iter().find(|incumbent| {
            placed_files.placed_incumbent(completed, source_video, &incumbent.media_file.id)
        }) {
            let rejection = crate::import_decide::placed_by_this_download_rejection(
                "this episode",
                &own.media_file.file_path,
            );
            tracing::info!(
                title_id = %title.id,
                file_id = %own.media_file.id,
                source = %source_video.display(),
                "import source would replace a library file this download placed; leaving the library file in place"
            );
            return Ok(EpisodeImportOutcome::Skipped {
                refused: false,
                blocklist: None,
                message: rejection.message,
                reason_code: Some(rejection.recycle_reason.to_string()),
                skip_reason: rejection.skip_reason,
                episode_ids: target_episode_ids.clone(),
                already_present_destination: covers_every_target
                    .contains(own.media_file.id.as_str())
                    .then(|| PresentEpisodeFile::already_recorded(&own.media_file)),
                declared_extent: None,
                source_fault: None,
            });
        }
        match crate::upgrade::superseded_source_identity(
            superseded
                .iter()
                .map(|incumbent| &incumbent.media_file)
                .collect(),
            source_video,
            source_size,
            crate::import_checks::verification_disk_depth(app),
            |file| covers_every_target.contains(file.id.as_str()),
        )
        .await
        {
            crate::upgrade::SupersededSourceIdentity::NoneIdentical => {}
            crate::upgrade::SupersededSourceIdentity::Undecided(existing_file) => {
                return Err(crate::upgrade::incumbent_identity_undecided_error(
                    existing_file,
                    source_video,
                ));
            }
            crate::upgrade::SupersededSourceIdentity::Identical(existing_file) => {
                let rejection = crate::import_decide::identical_incumbent_rejection(
                    "this episode",
                    &existing_file.file_path,
                );
                tracing::info!(
                    title_id = %title.id,
                    file_id = %existing_file.id,
                    source = %source_video.display(),
                    "import source is identical to the library file it would replace; leaving the library file in place"
                );
                return Ok(EpisodeImportOutcome::Skipped {
                    refused: false,
                    blocklist: None,
                    message: rejection.message,
                    reason_code: Some(rejection.recycle_reason.to_string()),
                    skip_reason: rejection.skip_reason,
                    episode_ids: target_episode_ids.clone(),
                    already_present_destination: Some(
                        present_episode_file(
                            app,
                            title,
                            existing_file,
                            &PresentFileRelease {
                                parsed: &announced_parsed,
                                grabbed_title: None,
                                announced_size_bytes,
                                release_listing_json: prepared.release_listing_json.as_deref(),
                                quality_profile,
                                episode_ids: &target_episode_ids,
                                size_basis: scope_size_basis,
                                is_filler,
                            },
                        )
                        .await?,
                    ),
                    declared_extent: None,
                    source_fault: None,
                });
            }
        }
        // The upgrade itself holds over a marked primary incumbent; the
        // other files it supersedes are checked here, before anything moves.
        if let Some(rejection) = bad_files
            .upgrade_refusal(
                app,
                &additional_superseded
                    .iter()
                    .map(|incumbent| &incumbent.media_file)
                    .collect::<Vec<_>>(),
            )
            .await
        {
            return Ok(EpisodeImportOutcome::Rejected {
                blocklist: None,
                rejection,
                disposition: crate::import_decide::RejectionDisposition::Hold,
                reason_code: None,
                episode_ids: target_episode_ids.clone(),
            });
        }
        let replacement_media_root = title_folder_path
            .parent()
            .and_then(|path| path.to_str())
            .ok_or_else(|| {
                AppError::validation_refused(crate::ImportReason::MediaRootRequired, format!(
                    "cannot safely upgrade {} because no configured media root could be resolved",
                    title.name
                ))
            })?;
        let old_file_recycle_context = crate::upgrade::resolve_old_file_recycle_context(
            app,
            title,
            &primary_incumbent.media_file,
        )
        .await?;

        persist_title_folder_path_if_missing(app, title, title_folder_path).await?;
        let superseded_file_ids = additional_superseded
            .iter()
            .map(|incumbent| incumbent.media_file.id.clone())
            .collect::<Vec<_>>();
        match crate::upgrade::execute_upgrade(
            app,
            actor,
            import_id,
            title,
            &primary_incumbent.media_file,
            profile_slot,
            source_video,
            &dest_path,
            &prepared,
            plan.parsed.quality.as_deref(),
            new_score,
            plan.previous_best_score,
            plan.scoring_log.clone(),
            &target_episode_ids,
            &superseded_file_ids,
            Some(replacement_media_root),
            Some(old_file_recycle_context.media_root.as_str()),
            &old_file_recycle_context.recycle_config,
            import_mode,
            announced_size_bytes,
            completed,
            bad_files,
        )
        .await
        {
            Ok(crate::upgrade::UpgradeResult::Upgraded(outcome)) => {
                if outcome.recycle_entry_committed {
                    cleanup_superseded_episode_incumbents(
                        app,
                        title,
                        additional_superseded,
                        &outcome.new_file_id,
                        &dest_path,
                        profile_slot,
                    )
                    .await;
                } else if !additional_superseded.is_empty() {
                    tracing::warn!(
                        title_id = %title.id,
                        replacement_file_id = %outcome.new_file_id,
                        superseded_files = additional_superseded.len(),
                        "skipping superseded episode cleanup because primary recycle entry was not committed"
                    );
                }
                tracing::info!(
                    title = %title.name,
                    old_score = outcome.old_score,
                    new_score = outcome.new_score,
                    superseded_files = additional_superseded.len() + 1,
                    "episode file upgraded"
                );
                for episode_id in &target_episode_ids {
                    mark_wanted_completed_in_slot(
                        app,
                        &title.id,
                        Some(episode_id),
                        profile_slot,
                        true,
                    )
                    .await;
                }
                return Ok(EpisodeImportOutcome::Imported {
                    dest_path: path_to_stored_string(&dest_path),
                    episode_ids: target_episode_ids,
                    imported_media_file_id: Some(outcome.new_file_id.clone()),
                    reason_code: Some("upgrade".to_string()),
                    link_type: (import_mode == scryer_domain::ImportMode::Move)
                        .then_some(scryer_domain::ImportStrategy::Move),
                    placement: outcome.placement.clone(),
                    source_cleanup: outcome.source_cleanup.clone(),
                    destination_permit: outcome.destination_permit.clone(),
                    size_bytes: Some(outcome.new_size_bytes),
                    previous_path: outcome.previous_path.clone(),
                    blocklist_after_import,
                    container_truncation: prepared.accepted.container_truncation,
                });
            }
            Ok(crate::upgrade::UpgradeResult::Rejected(rejection)) => {
                // The transfer itself failed a safety check; nothing was judged
                // about the release, so it keeps its place in the search space.
                return Ok(EpisodeImportOutcome::Rejected {
                    blocklist: None,
                    rejection,
                    disposition: crate::import_decide::RejectionDisposition::Hold,
                    reason_code: None,
                    episode_ids: target_episode_ids.clone(),
                });
            }
            Err(err) => {
                tracing::error!(error = %err, "episode upgrade failed");
                return Err(err);
            }
        }
    }

    persist_title_folder_path_if_missing(app, title, title_folder_path).await?;
    let destination_ownership =
        ImportDestinationOwnership::episodes(&target_episode_ids).in_profile_slot(profile_slot);
    let file_result = import_file_with_record_progress(
        app,
        import_id,
        &title.library_id,
        &title.facet,
        &destination_ownership,
        source_video,
        &dest_path,
        import_mode,
        Some(&prepared.source_snapshot),
        completed,
    )
    .await?;

    // The persisted bar must be the score of the bytes that actually landed
    // (I7), and the transfer can change the size. Same context, same pipeline,
    // one number different — no second profile resolution.
    let post_download_score =
        crate::import_decide::rescore_landed_size(&decision_input, file_result.size_bytes as i64);
    let acq_score = post_download_score.score;

    let media_file_input = crate::InsertMediaFileInput {
        title_id: title.id.clone(),
        file_path: path_to_stored_string(&dest_path),
        size_bytes: file_result.size_bytes as i64,
        announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
            file_result.size_bytes as i64,
            announced_size_bytes,
        ),
        quality_label: post_download_score.parsed.quality.clone(),
        scene_name: Some(prepared.parsed.raw_title.clone()),
        release_group: post_download_score.parsed.release_group.clone(),
        source_type: crate::release_parser::parsed_release_source_type(&post_download_score.parsed),
        resolution: post_download_score.parsed.quality.clone(),
        video_codec_parsed: post_download_score.parsed.video_codec,
        audio_codec_parsed: post_download_score
            .parsed
            .audio
            .as_ref()
            .map(ToString::to_string),
        audio_channels_parsed: post_download_score.parsed.audio_channels.clone(),
        original_file_path: Some(path_to_stored_string(source_video)),
        acquisition_score: Some(acq_score),
        scoring_log: post_download_score.scoring_log.clone(),
        release_listing_json: prepared.release_listing_json.clone(),
        ..Default::default()
    };
    let media_file_id = file_result
        .insert_or_reuse_media_file(app, &media_file_input)
        .await?
        .media_file_id;
    crate::post_download_gate::persist_media_analysis_result(
        &app.services.library.media_files,
        &media_file_id,
        prepared.accepted.as_ref(),
    )
    .await?;
    if let Err(error) = crate::subtitles::reconcile_external_subtitles_for_media_file(
        app,
        &title.id,
        &media_file_id,
        if target_episodes.len() == 1 {
            target_episodes.first().map(|episode| episode.id.as_str())
        } else {
            None
        },
        &dest_path,
    )
    .await
    {
        tracing::warn!(
            error = %error,
            title_id = %title.id,
            file_id = %media_file_id,
            dest_path = %dest_path.display(),
            "failed to reconcile external subtitles after import"
        );
    }
    maybe_trigger_subtitle_search(app, &title.id, &media_file_id);

    let mut episode_role_failed = false;
    // One write for every episode of the file. If it fails nothing was kept,
    // and each episode is written on its own, so the end state is the one
    // per-episode writes leave.
    let roles_batched = target_episodes.len() > 1
        && app
            .services
            .library
            .media_files
            .set_primary_media_file_for_episodes(&title.id, &target_episode_ids, &media_file_id)
            .await
            .is_ok();
    for episode in target_episodes.iter().filter(|_| !roles_batched) {
        if let Err(err) = app
            .services
            .library
            .media_files
            .set_media_file_roles_for_episode(&title.id, &episode.id, &media_file_id, &[])
            .await
        {
            tracing::warn!(
                error = %err,
                episode_id = %episode.id,
                file_id = %media_file_id,
                "failed to promote imported file for episode"
            );
            episode_role_failed = true;
        }
    }
    if episode_role_failed && import_mode == scryer_domain::ImportMode::Move {
        return Err(AppError::Repository(format!(
            "move import source cleanup blocked because episode role assignment failed for {}",
            dest_path.display()
        )));
    }

    let link_type = if import_mode == scryer_domain::ImportMode::Move {
        scryer_domain::ImportStrategy::Move
    } else {
        file_result.strategy
    };

    // One write for every episode of the file, replayed per episode on failure.
    let completion_batched = target_episodes.len() > 1
        && app
            .services
            .workflow
            .acquisition_scope_states
            .complete_acquisition_scopes_for_episodes_in_slot(
                &title.id,
                &target_episode_ids,
                profile_slot,
                Some(&Utc::now().to_rfc3339()),
                true,
            )
            .await
            .is_ok();
    for episode in target_episodes.iter().filter(|_| !completion_batched) {
        mark_wanted_completed_in_slot(app, &title.id, Some(&episode.id), profile_slot, true).await;
    }

    Ok(EpisodeImportOutcome::Imported {
        dest_path: path_to_stored_string(&dest_path),
        episode_ids: target_episode_ids,
        imported_media_file_id: Some(media_file_id),
        reason_code: None,
        link_type: Some(link_type),
        placement: file_result.file_placement(path_to_stored_string(&dest_path)),
        source_cleanup: file_result.source_cleanup.clone().map(Box::new),
        destination_permit: file_result.destination_permit(),
        size_bytes: Some(file_result.size_bytes as i64),
        previous_path: None,
        blocklist_after_import,
        container_truncation: prepared.accepted.container_truncation,
    })
}
/// Mark an existing acquisition-state row completed for a title scope.
/// If no row exists, leave it absent: convergence derives target-ness from
/// library state, so passive scans/imports must not synthesize wanted rows.
/// `landed_import` is whether a file actually landed for this scope: `true` from
/// the import paths, `false` from a passive library scan or a manual completion
/// that only observed a file already on disk. It decides whether the in-flight
/// grab is cleared, and it replaces reading `Option<score>` as a flag.
pub(crate) async fn mark_wanted_completed(
    app: &AppUseCase,
    title_id: &str,
    episode_id: Option<&str>,
    landed_import: bool,
) {
    mark_wanted_completed_in_slot(
        app,
        title_id,
        episode_id,
        &scryer_domain::ProfileSlot::main(),
        landed_import,
    )
    .await;
}

/// [`mark_wanted_completed`] for the row one of the title's quality profiles
/// keeps: a file filed under one profile completes only that profile's scope.
pub(crate) async fn mark_wanted_completed_in_slot(
    app: &AppUseCase,
    title_id: &str,
    episode_id: Option<&str>,
    profile_slot: &scryer_domain::ProfileSlot,
    landed_import: bool,
) {
    let now = Utc::now().to_rfc3339();
    let states = &app.services.workflow.acquisition_scope_states;
    let completed = if profile_slot.is_main() {
        states
            .complete_acquisition_scope_for_title(title_id, episode_id, Some(&now), landed_import)
            .await
    } else {
        let scope = episode_id.map_or(crate::AcquisitionScopeKey::Title, |episode_id| {
            crate::AcquisitionScopeKey::Episode(episode_id)
        });
        states
            .complete_acquisition_scope_for_key_in_slot(
                title_id,
                scope,
                profile_slot,
                Some(&now),
                landed_import,
            )
            .await
    };
    match completed {
        Ok(true) => {}
        Ok(false) => {}
        Err(err) => {
            tracing::warn!(error = %err, title_id = %title_id, "failed to mark wanted item completed");
        }
    }
}

/// Completes the episode scopes a download settled without importing, because
/// the library already holds them. Only a row still `grabbed` for this
/// download's release is completed: a row grabbed for another release belongs
/// to that download, and a download whose release name cannot be read releases
/// only rows whose own recorded grab cannot be read either.
pub(crate) async fn complete_already_present_episode_scopes(
    app: &AppUseCase,
    title_id: &str,
    episode_ids: &[String],
    profile_slot: &scryer_domain::ProfileSlot,
    release_title: Option<&str>,
) {
    let download_key = release_title.and_then(crate::admission::release_key);
    for episode_id in episode_ids {
        let states = &app.services.workflow.acquisition_scope_states;
        let row = if profile_slot.is_main() {
            states
                .get_acquisition_scope_state_for_title(title_id, Some(episode_id))
                .await
        } else {
            states
                .get_acquisition_scope_state_for_scope_in_slot(
                    title_id,
                    crate::AcquisitionScopeKey::Episode(episode_id),
                    profile_slot,
                )
                .await
        };
        let row = match row {
            Ok(Some(row)) => row,
            Ok(None) => continue,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id = %title_id,
                    episode_id = %episode_id,
                    "failed to read episode scope for an already-present episode"
                );
                continue;
            }
        };
        if row.status != crate::AcquisitionScopeStatus::Grabbed {
            continue;
        }
        let recorded_key = crate::quality::canonical_context::grabbed_release_record(&row)
            .and_then(|record| crate::admission::release_key(&record.title));
        let claimed_by_this_download = match (download_key, recorded_key) {
            (Some(download), Some(recorded)) => download == recorded,
            (_, None) => true,
            (None, Some(_)) => false,
        };
        if claimed_by_this_download {
            mark_wanted_completed_in_slot(app, title_id, Some(episode_id), profile_slot, true)
                .await;
        }
    }
}

/// Whether `copy` is still on disk and covers every one of `target_episode_ids`.
///
/// Admission refuses a multi-episode file when any one member already has a
/// better copy, so the refusal alone says nothing about the other members; only
/// a copy that covers them all shows the library holds the whole scope.
async fn library_copy_holds_episodes(
    copy: &crate::import_decide::BetterLibraryCopy,
    incumbents: &[crate::EpisodeScopedMediaFile],
    target_episode_ids: &[String],
) -> bool {
    if target_episode_ids.is_empty() {
        return false;
    }
    let Some(incumbent) = incumbents
        .iter()
        .find(|incumbent| incumbent.media_file.id == copy.file_id)
    else {
        return false;
    };
    if !target_episode_ids
        .iter()
        .all(|episode_id| incumbent.episode_ids.contains(episode_id))
    {
        return false;
    }
    Disk::process()
        .follow(crate::stored_paths::stored_path_to_path_buf(&copy.path))
        .await
        .exists()
        == Some(true)
}
