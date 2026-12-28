//! Subtitle tools a library user starts by hand: upload a subtitle, read
//! one, work out a timing shift or a re-sync against a chosen audio track
//! or subtitle, and fix recognition errors with a plugin's cleanup rules.
//!
//! An upload is saved under the name Scryer gives subtitles and never
//! replaces a file. The shift, re-sync and cleanup previews work the change
//! out and return it; they write nothing.

use std::io::Read;
use std::path::{Path, PathBuf};

use scryer_domain::{ExternalSubtitleSourceKind, LibraryPermission, SubtitleDownload, Title, User};

use crate::disk::{Access, Disk, Open, Remove, Replace};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::subtitles::download::build_subtitle_path;
use crate::subtitles::sync;
use crate::subtitles::timing::{CueTiming, MAX_SUBTITLE_SHIFT_MS, shift_subtitle};
use crate::{AppError, AppResult, AppUseCase, TitleMediaFile};

/// The largest subtitle an upload or a tool reads: 8 MiB.
pub const MAX_MANUAL_SUBTITLE_BYTES: usize = 8 * 1024 * 1024;

/// The most text a preview returns: 256 KiB.
pub const MAX_SUBTITLE_PREVIEW_BYTES: usize = 256 * 1024;

/// A subtitle a user uploads for one media file.
#[derive(Debug, Clone)]
pub struct UploadSubtitleRequest {
    pub media_file_id: String,
    pub language: String,
    pub forced: bool,
    pub hearing_impaired: bool,
    /// The uploaded file's own name; only its extension is used.
    pub file_name: String,
    pub content: Vec<u8>,
}

/// The text of a subtitle, cut to [`MAX_SUBTITLE_PREVIEW_BYTES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleTextPreview {
    pub subtitle_id: String,
    /// The file's extension, lower case.
    pub format: String,
    pub size_bytes: u64,
    pub text: String,
    pub truncated: bool,
    /// Cues the tool moved; `None` for a plain preview.
    pub shifted_cues: Option<u32>,
    /// Replacements the cleanup rules made; `None` unless this is a cleanup.
    pub cleanup_changes: Option<u64>,
    /// BLAKE3 of the whole content previewed, not only the text shown. An
    /// apply names it, so only what was previewed is written.
    pub content_hash: String,
}

/// What a re-sync aligns a subtitle against. With neither set, the engine
/// takes the default audio track.
#[derive(Debug, Clone, Default)]
pub struct SubtitleResyncRequest {
    pub subtitle_id: String,
    /// Position in the media file's audio streams, as the catalog lists them.
    pub audio_stream: Option<usize>,
    /// Another recorded subtitle of the same media file.
    pub reference_subtitle_id: Option<String>,
    /// Position in the media file's subtitle streams, as the catalog lists
    /// them; a text track of a Matroska file.
    pub embedded_subtitle_stream: Option<usize>,
}

/// A re-sync worked out but not written.
#[derive(Debug, Clone)]
pub struct SubtitleResyncPreview {
    pub subtitle_id: String,
    pub aligned: bool,
    pub offset_ms: i64,
    /// Why the engine did not re-time the subtitle.
    pub skipped_reason: Option<sync::SyncSkipReason>,
    /// The re-timed subtitle, cut to [`MAX_SUBTITLE_PREVIEW_BYTES`].
    pub preview: Option<SubtitleTextPreview>,
}

/// Where the container keeps the audio stream the catalog lists at `index`.
/// The catalog's list follows the last scan's streams; when the two differ
/// in length, as for a file whose list was imported, no position is taken.
fn audio_container_index(media_file: &TitleMediaFile, index: usize) -> Option<u32> {
    let streams = media_file
        .analysis_details
        .program_streams(scryer_media_types::StreamKind::Audio)
        .collect::<Vec<_>>();
    if streams.len() != media_file.audio_streams.len() {
        return None;
    }
    streams.get(index)?.metadata.container_index
}

struct ManualSubtitle {
    record: SubtitleDownload,
    media_file: TitleMediaFile,
    title: Title,
    path: PathBuf,
}

impl AppUseCase {
    /// Saves an uploaded subtitle beside the video under Scryer's subtitle
    /// name and records it as found on disk, so no upgrade ever replaces it.
    pub async fn upload_subtitle(
        &self,
        actor: &User,
        request: UploadSubtitleRequest,
    ) -> AppResult<SubtitleDownload> {
        let (media_file, title) = self
            .manual_media_file(actor, &request.media_file_id)
            .await?;
        if request.content.is_empty() {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::UploadEmpty,
                "the uploaded subtitle is empty",
            ));
        }
        if request.content.len() > MAX_MANUAL_SUBTITLE_BYTES {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::UploadTooLarge,
                format!("an uploaded subtitle may be at most {MAX_MANUAL_SUBTITLE_BYTES} bytes"),
            ));
        }
        let format = upload_format(&request.file_name, &request.content)?;
        let language = crate::subtitles::normalize_subtitle_language_code(&request.language)
            .filter(|code| {
                (2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphanumeric())
            })
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::SubtitleLanguageCodeInvalid,
                    format!("invalid subtitle language code: {:?}", request.language),
                )
            })?;
        let content = self
            .clean_uploaded(&language, format, request.content)
            .await?;
        let mut media_file = media_file;
        media_file.episode_id =
            super::orchestration::subtitle_episode_id(self, &media_file, None).await?;
        let video_path = stored_path_to_path_buf(&media_file.file_path);
        let dest = build_subtitle_path(
            &video_path,
            &language,
            format,
            request.forced,
            request.hearing_impaired,
        );
        // Kept to recognise this call's own file if recording it fails.
        let written_hash = blake3::hash(&content);
        // Never replaces anything: a file already at the name refuses the upload.
        Disk::process()
            .write_atomic(&dest, content, Replace::Never, Access::Default)
            .await
            .map_err(|error| {
                if error.reason() == crate::disk::reason::DISK_DESTINATION_EXISTS {
                    return AppError::validation_refused(
                        crate::SubtitleReason::UploadDestinationTaken,
                        format!("a file already exists at {}", dest.display()),
                    );
                }
                AppError::Repository(format!(
                    "cannot write subtitle file {}: {error}",
                    dest.display()
                ))
            })?;

        let record = SubtitleDownload {
            id: scryer_domain::Id::new().0,
            media_file_id: media_file.id.clone(),
            title_id: media_file.title_id.clone(),
            episode_id: media_file.episode_id.clone(),
            source_kind: ExternalSubtitleSourceKind::Discovered,
            language,
            provider: None,
            provider_file_id: None,
            file_path: path_to_stored_string(&dest),
            score: None,
            hearing_impaired: request.hearing_impaired,
            forced: request.forced,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            release_info: None,
            synced: false,
            downloaded_at: chrono::Utc::now().to_rfc3339(),
        };
        if let Err(error) = self
            .services
            .workflow
            .subtitle_downloads
            .insert(&record)
            .await
        {
            // The file this call wrote is unrecorded: take it back out, so a
            // retry is not refused by its own file.
            let removed = remove_unrecorded_upload(dest.clone(), written_hash).await;
            tracing::warn!(
                media_file_id = %media_file.id,
                path = %dest.display(),
                removed,
                error = %error,
                "uploaded subtitle could not be recorded"
            );
            return Err(AppError::validation_refused(
                crate::SubtitleReason::UploadNotRecorded,
                format!("the uploaded subtitle could not be recorded: {error}"),
            ));
        }
        tracing::info!(
            media_file_id = %media_file.id,
            subtitle_id = %record.id,
            path = %dest.display(),
            "subtitle uploaded"
        );
        self.mark_subtitle_missing_titles(std::slice::from_ref(&title.id))
            .await;
        // The event a downloaded subtitle raises: it reaches the activity
        // feed and the notifications that refresh media servers.
        self.emit_subtitle_downloaded_event(
            Some(actor),
            &title,
            scryer_domain::SubtitleDownloadedEventData {
                title: crate::domain_events::title_context_snapshot(&title),
                subtitle_path: Some(dest.display().to_string()),
                language: Some(record.language.clone()),
                provider: None,
                media_file_id: Some(media_file.id.clone()),
                episode_ids: media_file.episode_id.clone().into_iter().collect(),
                sync_applied: None,
                sync_offset_ms: None,
            },
        )
        .await;
        Ok(record)
    }

    /// The text of a recorded subtitle.
    pub async fn preview_subtitle(
        &self,
        actor: &User,
        subtitle_id: &str,
    ) -> AppResult<SubtitleTextPreview> {
        let subtitle = self.manual_subtitle(actor, subtitle_id).await?;
        let content = read_subtitle(&subtitle.path).await?;
        Ok(text_preview(&subtitle, &content, None))
    }

    /// A recorded subtitle with every cue moved by `offset_ms`, worked out
    /// and returned; the file is not changed.
    pub async fn preview_subtitle_shift(
        &self,
        actor: &User,
        subtitle_id: &str,
        offset_ms: i64,
    ) -> AppResult<SubtitleTextPreview> {
        check_shift(offset_ms)?;
        let subtitle = self.manual_subtitle(actor, subtitle_id).await?;
        let content = read_subtitle(&subtitle.path).await?;
        let shifted = shifted_content(&subtitle.path, &content, offset_ms)?;
        Ok(text_preview(
            &subtitle,
            &shifted.content,
            Some(u32::try_from(shifted.cues).unwrap_or(u32::MAX)),
        ))
    }

    /// A recorded subtitle run through the cleanup rules a plugin has for its
    /// language, worked out and returned; the file is not changed.
    pub async fn preview_subtitle_cleanup(
        &self,
        actor: &User,
        subtitle_id: &str,
    ) -> AppResult<SubtitleTextPreview> {
        let subtitle = self.manual_subtitle(actor, subtitle_id).await?;
        let content = read_subtitle(&subtitle.path).await?;
        let (cleaned, changes) = self.cleaned_subtitle(&subtitle, &content).await?;
        let mut preview = text_preview(&subtitle, &cleaned, None);
        preview.cleanup_changes = Some(changes);
        Ok(preview)
    }

    /// Runs a recorded subtitle through the cleanup rules for its language
    /// and puts the result in place of the file, which goes to the recycle
    /// bin. The rules run again on the file as it is now, as the preview did.
    pub async fn apply_subtitle_cleanup(
        &self,
        actor: &User,
        subtitle_id: &str,
        previewed_hash: &str,
    ) -> AppResult<SubtitleDownload> {
        let subtitle = self.manual_subtitle(actor, subtitle_id).await?;
        let adjustment = self.begin_adjustment(&subtitle).await?;
        let (cleaned, _) = self
            .cleaned_subtitle(&subtitle, &adjustment.content)
            .await?;
        check_previewed(&cleaned, previewed_hash)?;
        self.finish_adjustment(actor, &subtitle, adjustment, cleaned, None, None)
            .await
    }

    /// `content` through the cleanup rules a plugin has for the subtitle's
    /// language, with the number of replacements made. Only UTF-8 SRT is
    /// cleaned.
    async fn cleaned_subtitle(
        &self,
        subtitle: &ManualSubtitle,
        content: &[u8],
    ) -> AppResult<(Vec<u8>, u64)> {
        if extension_of(&subtitle.path).as_deref() != Some("srt")
            || std::str::from_utf8(content).is_err()
        {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::CleanupFormatUnsupported,
                "only UTF-8 SRT subtitles can be cleaned",
            ));
        }
        let language =
            crate::subtitles::normalize_subtitle_language_code(&subtitle.record.language);
        let cleaner = language.as_deref().and_then(|language| {
            self.services
                .integrations
                .subtitle_plugin_provider
                .available()?
                .text_cleanup_client(language)
        });
        let (Some(language), Some(cleaner)) = (language, cleaner) else {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::CleanupLanguageUnsupported,
                format!(
                    "no installed plugin has cleanup rules for {}",
                    subtitle.record.language
                ),
            ));
        };
        let cleaned = cleaner
            .cleanup(&crate::SubtitleCleanupInput {
                content: bytes::Bytes::copy_from_slice(content),
                format: "srt".to_string(),
                language,
                source: crate::SubtitleCleanupOrigin::Ocr,
            })
            .await
            .map_err(|error| {
                AppError::validation_refused(
                    crate::SubtitleReason::CleanupFailed,
                    format!("the cleanup plugin failed: {error}"),
                )
            })?;
        if cleaned.content.is_empty() || !cleaned.format.trim().eq_ignore_ascii_case("srt") {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::CleanupFailed,
                "the cleanup plugin answered nothing usable",
            ));
        }
        Ok((cleaned.content, cleaned.changes))
    }

    /// An uploaded SRT through the cleanup rules for its language, when the
    /// operator turned cleaning on and a plugin has rules for it. A failed
    /// cleanup keeps the upload as it came.
    async fn clean_uploaded(
        &self,
        language: &str,
        format: &str,
        content: Vec<u8>,
    ) -> AppResult<Vec<u8>> {
        if format != "srt"
            || std::str::from_utf8(&content).is_err()
            || !self.clean_downloaded_subtitles().await?
        {
            return Ok(content);
        }
        let Some(cleaner) = self
            .services
            .integrations
            .subtitle_plugin_provider
            .available()
            .and_then(|provider| provider.text_cleanup_client(language))
        else {
            return Ok(content);
        };
        let file = crate::subtitles::provider::SubtitleFile {
            content,
            format: format.to_string(),
            filename: None,
            content_type: None,
        };
        Ok(
            crate::subtitles::download::clean_downloaded(cleaner.as_ref(), language, file)
                .await
                .content,
        )
    }

    /// Asks the sync engine to align a recorded subtitle against a chosen
    /// audio track, another subtitle, or the video's own text track, and
    /// returns the result; the file is not changed.
    pub async fn preview_subtitle_resync(
        &self,
        actor: &User,
        request: SubtitleResyncRequest,
    ) -> AppResult<SubtitleResyncPreview> {
        let subtitle = self.manual_subtitle(actor, &request.subtitle_id).await?;
        let content = read_subtitle(&subtitle.path).await?;
        let preview = self.run_resync(&subtitle, &request, content).await?;
        Ok(SubtitleResyncPreview {
            subtitle_id: subtitle.record.id.clone(),
            aligned: preview.result.applied,
            offset_ms: preview.result.offset_ms,
            skipped_reason: preview.result.skipped_reason,
            preview: preview
                .rewritten
                .map(|bytes| text_preview(&subtitle, &bytes, None)),
        })
    }

    /// Runs the sync engine on a recorded subtitle as `request` says and
    /// returns what it found; nothing is written.
    async fn run_resync(
        &self,
        subtitle: &ManualSubtitle,
        request: &SubtitleResyncRequest,
        content: Vec<u8>,
    ) -> AppResult<sync::SyncPreview> {
        let targets = self.resync_targets(subtitle, request).await?;

        let plugin_provider = self
            .services
            .integrations
            .subtitle_plugin_provider
            .available();
        let Some(client) = plugin_provider.and_then(|provider| provider.subtitle_sync_client())
        else {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::SyncPluginUnavailable,
                "the subtitle sync plugin is not installed or too old",
            ));
        };
        let settings = self.subtitle_settings().await?;
        let video_path = stored_path_to_path_buf(&subtitle.media_file.file_path);
        sync::preview_subtitle_sync(
            &video_path,
            &subtitle.path,
            content,
            settings.sync_max_offset_seconds as i64,
            Some(client),
            true,
            targets,
            Some(super::orchestration::media_file_to_subtitle_sync_metadata(
                &subtitle.media_file,
            )),
        )
        .await
    }

    /// Moves every cue of a recorded subtitle by `offset_ms` and puts the
    /// result in place of the file, which goes to the recycle bin. The shift
    /// is worked out again from the file as it is now, as the preview was.
    pub async fn apply_subtitle_shift(
        &self,
        actor: &User,
        subtitle_id: &str,
        offset_ms: i64,
        previewed_hash: &str,
    ) -> AppResult<SubtitleDownload> {
        check_shift(offset_ms)?;
        let subtitle = self.manual_subtitle(actor, subtitle_id).await?;
        let adjustment = self.begin_adjustment(&subtitle).await?;
        let shifted = shifted_content(&subtitle.path, &adjustment.content, offset_ms)?;
        check_previewed(&shifted.content, previewed_hash)?;
        self.finish_adjustment(actor, &subtitle, adjustment, shifted.content, None, None)
            .await
    }

    /// Re-syncs a recorded subtitle as `request` says and puts the result in
    /// place of the file, which goes to the recycle bin. The engine runs
    /// again on the file as it is now, with the inputs the preview took.
    pub async fn apply_subtitle_resync(
        &self,
        actor: &User,
        request: SubtitleResyncRequest,
        previewed_hash: &str,
    ) -> AppResult<SubtitleDownload> {
        let subtitle = self.manual_subtitle(actor, &request.subtitle_id).await?;
        let adjustment = self.begin_adjustment(&subtitle).await?;
        let resynced = self
            .run_resync(&subtitle, &request, adjustment.content.clone())
            .await?;
        let Some(content) = resynced.rewritten.filter(|_| resynced.result.applied) else {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::ApplyResyncNotAligned,
                format!(
                    "the sync engine found no new timing ({})",
                    resynced
                        .result
                        .skipped_reason
                        .map_or("not aligned", |reason| reason.label())
                ),
            ));
        };
        check_previewed(&content, previewed_hash)?;
        let offset_ms = resynced.result.offset_ms;
        self.finish_adjustment(
            actor,
            &subtitle,
            adjustment,
            content,
            Some(true),
            Some(offset_ms),
        )
        .await
    }

    /// Takes the media file's subtitle lock, finds the recycle bin the old
    /// file will go to, and reads the file. Refused, with nothing touched,
    /// when another subtitle operation holds the file, the bin is off or
    /// cannot take files, or the subtitle is a link or not a regular file.
    async fn begin_adjustment(&self, subtitle: &ManualSubtitle) -> AppResult<Adjustment> {
        let guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("subtitle-file:{}", subtitle.media_file.id))
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::ApplyBusy,
                    "another subtitle operation is working on this media file",
                )
            })?;
        let depth = self.resolve_verification_depth().await;
        let mut pass = super::orchestration::SubtitleUpgradePass::new(depth);
        let Some((root, config)) = pass
            .usable_bin(self, &subtitle.title, &subtitle.path)
            .await?
        else {
            return Err(bin_unavailable());
        };
        let (content, access) = read_subtitle_with_access(&subtitle.path).await?;
        Ok(Adjustment {
            _guard: guard,
            root,
            config,
            depth,
            content,
            access,
        })
    }

    /// Puts `new_content` in place of the subtitle read by `adjustment`,
    /// records the change on the same record, and raises the subtitle event
    /// that refreshes media servers.
    async fn finish_adjustment(
        &self,
        actor: &User,
        subtitle: &ManualSubtitle,
        adjustment: Adjustment,
        new_content: Vec<u8>,
        synced: Option<bool>,
        sync_offset_ms: Option<i64>,
    ) -> AppResult<SubtitleDownload> {
        use super::upgrade::{
            SUBTITLE_ADJUSTED_RECYCLE_REASON, SubtitleSwap, SubtitleSwapRequest,
            subtitle_content_hash, swap_subtitle_file,
        };
        if new_content == adjustment.content {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::ApplyUnchanged,
                "the subtitle would stay exactly as it is",
            ));
        }
        // The episode the event names: the record's own, or else the one the
        // file is linked to, read before anything is replaced.
        let episode_id = match &subtitle.record.episode_id {
            Some(episode_id) => Some(episode_id.clone()),
            None => {
                super::orchestration::subtitle_episode_id(self, &subtitle.media_file, None).await?
            }
        };
        // The swap places the new file only while the old one still holds
        // the bytes read here, with the same version before and after.
        let read_hash = subtitle_content_hash(&adjustment.content);
        let swap = swap_subtitle_file(SubtitleSwapRequest {
            config: &adjustment.config,
            old_path: &subtitle.path,
            recorded_hash: &read_hash,
            new_path: &subtitle.path,
            new_content: &new_content,
            title_id: &subtitle.title.id,
            media_root: Some(path_to_stored_string(&adjustment.root)),
            depth: adjustment.depth,
            reason: SUBTITLE_ADJUSTED_RECYCLE_REASON,
            access: adjustment.access,
        })
        .await?;
        match swap {
            SubtitleSwap::Replaced => {}
            SubtitleSwap::BinUnavailable => return Err(bin_unavailable()),
            SubtitleSwap::Edited | SubtitleSwap::DestinationTaken => {
                return Err(AppError::validation_refused(
                    crate::SubtitleReason::ApplyFileChanged,
                    "the subtitle file changed while the change was applied; nothing was replaced",
                ));
            }
        }
        // The file no longer holds what Scryer downloaded: never upgrade it.
        self.services
            .workflow
            .subtitle_downloads
            .record_adjusted(&subtitle.record.id, synced)
            .await?;
        let mut record = subtitle.record.clone();
        if let Some(synced) = synced {
            record.synced = synced;
        }
        tracing::info!(
            media_file_id = %subtitle.media_file.id,
            subtitle_id = %record.id,
            path = %subtitle.path.display(),
            "subtitle changed in place; the old file is in the recycle bin"
        );
        self.emit_subtitle_downloaded_event(
            Some(actor),
            &subtitle.title,
            scryer_domain::SubtitleDownloadedEventData {
                title: crate::domain_events::title_context_snapshot(&subtitle.title),
                subtitle_path: Some(subtitle.path.display().to_string()),
                language: Some(record.language.clone()),
                provider: record.provider.clone(),
                media_file_id: Some(subtitle.media_file.id.clone()),
                episode_ids: episode_id.into_iter().collect(),
                sync_applied: synced,
                sync_offset_ms,
            },
        )
        .await;
        drop(adjustment);
        Ok(record)
    }

    async fn resync_targets(
        &self,
        subtitle: &ManualSubtitle,
        request: &SubtitleResyncRequest,
    ) -> AppResult<sync::SyncTargets> {
        let audio = match request.audio_stream {
            None => None,
            Some(index) => {
                let stream = subtitle
                    .media_file
                    .audio_streams
                    .get(index)
                    .filter(|stream| {
                        stream
                            .language
                            .as_deref()
                            .is_some_and(|language| !language.trim().is_empty())
                    })
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            crate::SubtitleReason::ResyncAudioTrackInvalid,
                            "the chosen audio track does not exist or has no language tag",
                        )
                    })?;
                Some(sync::SyncAudioTrack {
                    container_index: audio_container_index(&subtitle.media_file, index),
                    language: stream.language.clone().unwrap_or_default(),
                    codec: stream.codec.clone(),
                    profile: stream.profile.clone(),
                })
            }
        };
        let invalid_reference = || {
            AppError::validation_refused(
                crate::SubtitleReason::ResyncReferenceInvalid,
                "the reference must be another subtitle of the same media file",
            )
        };
        let reference = match (
            request.reference_subtitle_id.as_deref(),
            request.embedded_subtitle_stream,
        ) {
            (Some(_), Some(_)) => return Err(invalid_reference()),
            (Some(reference_id), None) => {
                if reference_id == subtitle.record.id {
                    return Err(invalid_reference());
                }
                let reference = self
                    .services
                    .workflow
                    .subtitle_downloads
                    .get(reference_id)
                    .await?
                    .filter(|record| record.media_file_id == subtitle.record.media_file_id)
                    .ok_or_else(invalid_reference)?;
                Some(sync::SyncReference::File(stored_path_to_path_buf(
                    &reference.file_path,
                )))
            }
            (None, Some(ordinal)) => {
                if !super::orchestration::is_embedded_text_reference(&subtitle.media_file, ordinal)
                {
                    return Err(invalid_reference());
                }
                Some(sync::SyncReference::Embedded { ordinal })
            }
            (None, None) => None,
        };
        Ok(sync::SyncTargets { reference, audio })
    }

    pub(crate) async fn manual_media_file(
        &self,
        actor: &User,
        media_file_id: &str,
    ) -> AppResult<(TitleMediaFile, Title)> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::MediaFileNotFound,
                    "media file not found",
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(crate::SubtitleReason::TitleNotFound, "title not found")
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            LibraryPermission::ManageSubtitles,
        )
        .await?;
        Ok((media_file, title))
    }

    async fn manual_subtitle(&self, actor: &User, subtitle_id: &str) -> AppResult<ManualSubtitle> {
        let record = self
            .services
            .workflow
            .subtitle_downloads
            .get(subtitle_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::SubtitleNotFound,
                    "subtitle not found",
                )
            })?;
        let (media_file, title) = self.manual_media_file(actor, &record.media_file_id).await?;
        let path = stored_path_to_path_buf(&record.file_path);
        Ok(ManualSubtitle {
            record,
            media_file,
            title,
            path,
        })
    }
}

/// What an apply holds between reading the subtitle and replacing it.
struct Adjustment {
    /// The media file's subtitle lock, held until the apply ends.
    _guard: tokio::sync::OwnedMutexGuard<()>,
    root: PathBuf,
    config: crate::recycle_bin::RecycleBinConfig,
    depth: crate::VerificationDepth,
    content: Vec<u8>,
    access: Access,
}

fn bin_unavailable() -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::ApplyRecycleBinUnavailable,
        "the recycle bin is off or cannot take files, so the old subtitle cannot be kept; nothing was changed",
    )
}

fn check_shift(offset_ms: i64) -> AppResult<()> {
    if offset_ms.abs() > MAX_SUBTITLE_SHIFT_MS {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::ShiftOutOfRange,
            format!("a shift may be at most {MAX_SUBTITLE_SHIFT_MS} ms either way"),
        ));
    }
    Ok(())
}

fn shifted_content(
    path: &Path,
    content: &[u8],
    offset_ms: i64,
) -> AppResult<super::timing::ShiftedSubtitle> {
    let extension = extension_of(path);
    let timing = CueTiming::detect(extension.as_deref(), content).ok_or_else(|| {
        AppError::validation_refused(
            crate::SubtitleReason::TimingFormatUnsupported,
            "this subtitle's timing format cannot be shifted",
        )
    })?;
    Ok(shift_subtitle(content, timing, offset_ms))
}

fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
}

/// The extension an upload is saved with: one of the text formats Scryer
/// reads, named by the upload's own name and borne out by its content.
fn upload_format(file_name: &str, content: &[u8]) -> AppResult<&'static str> {
    let unsupported = || {
        AppError::validation_refused(
            crate::SubtitleReason::UploadFormatUnsupported,
            "only SRT, ASS, SSA and WebVTT subtitles can be uploaded",
        )
    };
    let extension = extension_of(Path::new(file_name)).ok_or_else(unsupported)?;
    let format = match extension.as_str() {
        "srt" => "srt",
        "ass" => "ass",
        "ssa" => "ssa",
        "vtt" => "vtt",
        _ => return Err(unsupported()),
    };
    // The extension alone would accept anything; the content must hold cues.
    // UTF-16 text, marked by its byte order mark, is decoded to look.
    let decoded;
    let text = if is_utf16(content) {
        decoded = utf16_text(content).ok_or_else(unsupported)?;
        decoded.as_bytes()
    } else {
        content
    };
    let looks_right = match format {
        "srt" | "vtt" => text.windows(3).any(|window| window == b"-->"),
        _ => text
            .windows(b"Dialogue:".len())
            .any(|window| window.eq_ignore_ascii_case(b"Dialogue:")),
    };
    if !looks_right {
        return Err(unsupported());
    }
    Ok(format)
}

/// Removes the file an upload wrote at `path` when recording it failed.
/// Only a regular file holding exactly the uploaded bytes is removed, so a
/// file anything else put there since is kept: the file hashed is the one
/// open, and right before the removal `path` must still name that file,
/// unwritten since it was opened. Where the volume's file numbers cannot
/// say so, the file is kept. Returns whether it was removed.
pub(crate) async fn remove_unrecorded_upload(path: PathBuf, written_hash: blake3::Hash) -> bool {
    tokio::task::spawn_blocking(move || {
        let disk = Disk::process();
        let Ok(file) = disk.open_blocking(&path, Open::read().without_following_links()) else {
            return false;
        };
        let Ok(opened) = file.mark() else {
            return false;
        };
        let mut content = Vec::new();
        if file
            .take(MAX_MANUAL_SUBTITLE_BYTES as u64 + 1)
            .read_to_end(&mut content)
            .is_err()
            || blake3::hash(&content) != written_hash
        {
            return false;
        }
        let Ok(now) = disk.fingerprint_blocking(&path) else {
            return false;
        };
        if !opened.numbers_say_one_file(&now) {
            return false;
        }
        disk.remove_blocking(&path, Remove::File).is_ok()
    })
    .await
    .unwrap_or(false)
}

fn is_utf16(content: &[u8]) -> bool {
    content.starts_with(&[0xFF, 0xFE]) || content.starts_with(&[0xFE, 0xFF])
}

/// The text of UTF-16 content after its byte order mark, or `None` when it
/// is not valid UTF-16.
fn utf16_text(content: &[u8]) -> Option<String> {
    let little_endian = content.starts_with(&[0xFF, 0xFE]);
    let body = content.get(2..)?;
    if body.len() % 2 != 0 {
        return None;
    }
    let units = body.as_chunks::<2>().0.iter().map(|pair| {
        if little_endian {
            u16::from_le_bytes(*pair)
        } else {
            u16::from_be_bytes(*pair)
        }
    });
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .ok()
}

/// Refuses `content` unless it is exactly what the operator previewed.
fn check_previewed(content: &[u8], previewed_hash: &str) -> AppResult<()> {
    if super::upgrade::subtitle_content_hash(content) != previewed_hash.trim() {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::ApplyPreviewChanged,
            "the result is no longer what was previewed; preview it again",
        ));
    }
    Ok(())
}

/// Reads a recorded subtitle, refusing a link, anything but a regular file,
/// and a file over [`MAX_MANUAL_SUBTITLE_BYTES`].
pub(crate) async fn read_subtitle(path: &Path) -> AppResult<Vec<u8>> {
    read_subtitle_with_access(path)
        .await
        .map(|(content, _)| content)
}

/// [`read_subtitle`], with the permissions of the file it read, taken from
/// the open file.
async fn read_subtitle_with_access(path: &Path) -> AppResult<(Vec<u8>, Access)> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let file = Disk::process()
            .open_blocking(&path, Open::read().without_following_links())
            .map_err(|error| match error.reason() {
                crate::disk::reason::DISK_LINK_NOT_FOLLOWED => AppError::validation_refused(
                    crate::SubtitleReason::SidecarSymlinkForbidden,
                    "subtitle sidecar must not be a symlink",
                ),
                crate::disk::reason::DISK_WRONG_KIND => AppError::validation_refused(
                    crate::SubtitleReason::SubtitleSidecarInvalid,
                    "subtitle sidecar must be a regular file",
                ),
                crate::disk::reason::DISK_PATH_MISSING => AppError::not_found_reason(
                    crate::SubtitleReason::SubtitleNotFound,
                    "the subtitle file is missing",
                ),
                _ => AppError::Repository(format!("cannot read subtitle file: {error}")),
            })?;
        let access = match file.permissions() {
            Ok(Some(permissions)) => Access::like(&permissions),
            Ok(None) | Err(_) => Access::Default,
        };
        let mut content = Vec::new();
        file.take(MAX_MANUAL_SUBTITLE_BYTES as u64 + 1)
            .read_to_end(&mut content)
            .map_err(|error| AppError::Repository(format!("cannot read subtitle file: {error}")))?;
        if content.len() > MAX_MANUAL_SUBTITLE_BYTES {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::SubtitleSidecarExceedsContentProbeSizeLimit,
                "the subtitle is too large to read",
            ));
        }
        Ok((content, access))
    })
    .await
    .map_err(|error| AppError::Repository(format!("subtitle read task failed: {error}")))?
}

fn text_preview(
    subtitle: &ManualSubtitle,
    content: &[u8],
    shifted_cues: Option<u32>,
) -> SubtitleTextPreview {
    let format = extension_of(&subtitle.path).unwrap_or_default();
    let text = match std::str::from_utf8(content) {
        Ok(text) => text.to_string(),
        Err(_) => {
            super::encoding::utf8_subtitle_content(&format, &subtitle.record.language, content)
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .unwrap_or_else(|| String::from_utf8_lossy(content).into_owned())
        }
    };
    let text = text.trim_start_matches('\u{feff}');
    let (text, truncated) = if text.len() > MAX_SUBTITLE_PREVIEW_BYTES {
        let mut end = MAX_SUBTITLE_PREVIEW_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        (text[..end].to_string(), true)
    } else {
        (text.to_string(), false)
    };
    SubtitleTextPreview {
        subtitle_id: subtitle.record.id.clone(),
        format,
        size_bytes: content.len() as u64,
        text,
        truncated,
        shifted_cues,
        cleanup_changes: None,
        content_hash: super::upgrade::subtitle_content_hash(content),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_format_needs_a_text_extension_and_cues() {
        assert_eq!(
            upload_format("Synthetic.SRT", b"1\n00:00:01,000 --> 00:00:02,000\nx\n").unwrap(),
            "srt"
        );
        assert_eq!(
            upload_format(
                "synthetic.ass",
                b"[Events]\nDialogue: 0,0:00:01.00,0:00:02.00,,x"
            )
            .unwrap(),
            "ass"
        );
        let utf16 = |text: &str, little_endian: bool| {
            let mut bytes = if little_endian {
                vec![0xFF, 0xFE]
            } else {
                vec![0xFE, 0xFF]
            };
            for unit in text.encode_utf16() {
                bytes.extend(if little_endian {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                });
            }
            bytes
        };
        let srt = "1\n00:00:01,000 --> 00:00:02,000\nx\n";
        assert_eq!(
            upload_format("synthetic.srt", &utf16(srt, true)).unwrap(),
            "srt"
        );
        assert_eq!(
            upload_format("synthetic.srt", &utf16(srt, false)).unwrap(),
            "srt"
        );
        let utf16_without_cues = utf16("no cues here", true);
        let mut odd_utf16 = utf16(srt, true);
        odd_utf16.push(0);
        for (name, content) in [
            ("synthetic.srt", &utf16_without_cues[..]),
            ("synthetic.srt", &odd_utf16[..]),
            ("synthetic.srt", &b"no cues here"[..]),
            ("synthetic.sub", &b"{1}{2}x"[..]),
            ("synthetic", &b"1\n00:00:01,000 --> 00:00:02,000\n"[..]),
            ("synthetic.exe", &b"-->"[..]),
        ] {
            let error = upload_format(name, content).unwrap_err();
            assert_eq!(
                error
                    .validation_reason()
                    .and_then(crate::SubtitleReason::parse),
                Some(crate::SubtitleReason::UploadFormatUnsupported),
                "{name}"
            );
        }
    }
}
