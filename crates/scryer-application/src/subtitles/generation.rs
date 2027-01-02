//! Text subtitles made from a video's image subtitles: a PGS or VobSub track
//! of a Matroska video, a `.sup` file beside it, or a recorded `.idx` and
//! `.sub` pair.
//!
//! An operator starts it for one media file. The source is copied into a
//! private scratch directory (see [`super::image_input`]) and handed to an
//! installed generator plugin; the text it returns always goes through a
//! plugin's cleanup rules for the language when one is installed. The result
//! is saved beside the video under Scryer's subtitle name, never over an
//! existing file, and recorded as generated, so no download or upgrade
//! replaces it. Sources are only read.

use std::path::{Path, PathBuf};

use scryer_domain::{ExternalSubtitleSourceKind, SubtitleDownload, User};
use serde::Serialize;

use super::image_input::{
    ImageSubtitleCodec, ImageSubtitleSource, idx_streams_blocking, stage_image_input_blocking,
};
use super::orchestration::SubtitleFileFacts;
use crate::disk::{Access, Disk, Replace};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::subtitles::download::build_subtitle_path;
use crate::subtitles::manual::{MAX_MANUAL_SUBTITLE_BYTES, remove_unrecorded_upload};
use crate::{
    AppError, AppResult, AppUseCase, DomainEventActor, JobKey, JobRun, JobRunRegistration,
    JobTriggerSource, SubtitleCleanupInput, SubtitleCleanupOrigin, SubtitleGenerationImage,
    SubtitleGenerationInput, TitleMediaFile,
};

/// The catalog's codec names for image subtitle tracks.
fn embedded_codec(codec: &str) -> Option<ImageSubtitleCodec> {
    match codec.to_ascii_lowercase().as_str() {
        "hdmv_pgs_subtitle" | "pgssub" | "pgs" | "s_hdmv/pgs" => Some(ImageSubtitleCodec::Pgs),
        "dvd_subtitle" | "dvdsub" | "vobsub" | "s_vobsub" => Some(ImageSubtitleCodec::Vobsub),
        _ => None,
    }
}

/// An image subtitle of a media file that a generator can read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImageSubtitleSourceOption {
    /// Names the source to [`AppUseCase::start_subtitle_generation`].
    pub source_id: String,
    pub kind: ImageSubtitleSourceKind,
    pub codec: ImageSubtitleCodec,
    /// The track title, or the file name of a sidecar.
    pub label: Option<String>,
    /// As the track or `.idx` names it, if it does.
    pub language: Option<String>,
    pub forced: bool,
    pub hearing_impaired: bool,
    /// An installed generator reads this codec.
    pub generator_available: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageSubtitleSourceKind {
    Embedded,
    Sup,
    IdxSub,
}

impl ImageSubtitleSourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Embedded => "embedded",
            Self::Sup => "sup",
            Self::IdxSub => "idx_sub",
        }
    }
}

/// A source id, as [`ImageSubtitleSourceOption::source_id`] spells it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum SourceId {
    Embedded(usize),
    Sup(String),
    IdxSub { subtitle_id: String, stream: u8 },
}

impl SourceId {
    fn parse(raw: &str) -> Option<Self> {
        let (kind, rest) = raw.split_once(':')?;
        match kind {
            "embedded" => rest.parse().ok().map(Self::Embedded),
            "sup" if is_plain_name(rest) => Some(Self::Sup(rest.to_string())),
            "idx" => {
                let (stream, subtitle_id) = rest.split_once(':')?;
                Some(Self::IdxSub {
                    subtitle_id: subtitle_id.to_string(),
                    stream: stream.parse().ok()?,
                })
            }
            _ => None,
        }
    }

    fn spell(&self) -> String {
        match self {
            Self::Embedded(ordinal) => format!("embedded:{ordinal}"),
            Self::Sup(name) => format!("sup:{name}"),
            Self::IdxSub {
                subtitle_id,
                stream,
            } => format!("idx:{stream}:{subtitle_id}"),
        }
    }
}

/// A file name with no directory part.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', '\0'])
        && Path::new(name).file_name().is_some_and(|file| file == name)
}

fn is_matroska<F: SubtitleFileFacts + ?Sized>(media_file: &F) -> bool {
    match media_file.container_format() {
        Some(format) => {
            let format = format.to_ascii_lowercase();
            format.contains("matroska") || format == "webm" || format == "mkv"
        }
        None => Path::new(media_file.file_path())
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("mkv") || extension.eq_ignore_ascii_case("webm")
            }),
    }
}

/// The first embedded PGS or VobSub track of a Matroska file that OCR could
/// turn into `wanted`, by its ordinal among the subtitle tracks, with its
/// codec. Loose `.sup` files and `.idx` pairs are never chosen here: the
/// first are not recorded, and a recorded pair already counts as its
/// language.
pub(crate) fn ocr_source_for<F: SubtitleFileFacts + ?Sized>(
    media_file: &F,
    wanted: &crate::subtitles::wanted::SubtitleLanguagePref,
) -> Option<(usize, ImageSubtitleCodec)> {
    if !is_matroska(media_file) {
        return None;
    }
    media_file
        .subtitle_streams()
        .iter()
        .enumerate()
        .find_map(|(ordinal, stream)| {
            let codec = stream.codec.as_deref().and_then(embedded_codec)?;
            crate::subtitles::wanted::image_stream_serves(stream, wanted)
                .then_some((ordinal, codec))
        })
}

fn source_invalid(message: impl Into<String>) -> AppError {
    AppError::validation_refused(crate::SubtitleReason::GenerateSourceInvalid, message.into())
}

/// Whether `name` is a `.sup` file of the video `stem`: the stem, then
/// nothing or a `.`-separated suffix, then `.sup`.
fn is_sup_of(name: &str, stem: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let Some(base) = lower.strip_suffix(".sup") else {
        return false;
    };
    let stem = stem.to_ascii_lowercase();
    base == stem
        || base
            .strip_prefix(&stem)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// What one source resolves to.
struct ResolvedSource {
    source: ImageSubtitleSource,
    codec: ImageSubtitleCodec,
    language: Option<String>,
    title: Option<String>,
    forced: bool,
    hearing_impaired: bool,
}

impl AppUseCase {
    /// The image subtitles of a media file a generator could read.
    pub async fn image_subtitle_sources(
        &self,
        actor: &User,
        media_file_id: &str,
    ) -> AppResult<Vec<ImageSubtitleSourceOption>> {
        let (media_file, _title) = self.manual_media_file(actor, media_file_id).await?;
        let generators = self.image_generators();
        let available = |codec: ImageSubtitleCodec| {
            generators
                .iter()
                .any(|generator| generator.codecs.contains(&codec))
        };
        let mut options = Vec::new();
        if is_matroska(&media_file) {
            for (ordinal, stream) in media_file.subtitle_streams.iter().enumerate() {
                let Some(codec) = stream.codec.as_deref().and_then(embedded_codec) else {
                    continue;
                };
                options.push(ImageSubtitleSourceOption {
                    source_id: SourceId::Embedded(ordinal).spell(),
                    kind: ImageSubtitleSourceKind::Embedded,
                    codec,
                    label: stream.name.clone(),
                    language: stream.language.clone(),
                    forced: stream.forced,
                    hearing_impaired: stream.hearing_impaired,
                    generator_available: available(codec),
                });
            }
        }

        let video = stored_path_to_path_buf(&media_file.file_path);
        // `.idx` files beside the video are recorded as found on disk; each
        // with a recorded `.sub` of the same name is a source.
        let recorded = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_media_file(&media_file.id)
            .await?;
        for (idx_record, _sub) in idx_sub_pairs(&recorded) {
            let idx = stored_path_to_path_buf(&idx_record.file_path);
            let label = idx
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            let streams = tokio::task::spawn_blocking(move || idx_streams_blocking(&idx))
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?
                .unwrap_or_default();
            for (stream, language) in streams {
                options.push(ImageSubtitleSourceOption {
                    source_id: SourceId::IdxSub {
                        subtitle_id: idx_record.id.clone(),
                        stream,
                    }
                    .spell(),
                    kind: ImageSubtitleSourceKind::IdxSub,
                    codec: ImageSubtitleCodec::Vobsub,
                    label: label.clone(),
                    language,
                    forced: idx_record.forced,
                    hearing_impaired: idx_record.hearing_impaired,
                    generator_available: available(ImageSubtitleCodec::Vobsub),
                });
            }
        }

        // `.sup` files are not subtitles Scryer records; one listing of the
        // video's folder finds them.
        for name in sup_names_beside(&video).await {
            options.push(ImageSubtitleSourceOption {
                source_id: SourceId::Sup(name.clone()).spell(),
                kind: ImageSubtitleSourceKind::Sup,
                codec: ImageSubtitleCodec::Pgs,
                label: Some(name),
                language: None,
                forced: false,
                hearing_impaired: false,
                generator_available: available(ImageSubtitleCodec::Pgs),
            });
        }
        Ok(options)
    }

    /// Starts making a text subtitle from one image subtitle of a media
    /// file, in the background. `language` defaults to the source's own.
    pub async fn start_subtitle_generation(
        &self,
        actor: &User,
        media_file_id: &str,
        source_id: &str,
        language: Option<String>,
    ) -> AppResult<JobRun> {
        let (mut media_file, title) = self.manual_media_file(actor, media_file_id).await?;
        if !self.subtitle_ocr_enabled().await? {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::GenerateDisabled,
                "image subtitle OCR is turned off in the subtitle settings",
            ));
        }
        media_file.episode_id =
            super::orchestration::subtitle_episode_id(self, &media_file, None).await?;
        let source_key =
            SourceId::parse(source_id).ok_or_else(|| source_invalid("unknown source"))?;
        let resolved = self.resolve_source(&media_file, &source_key).await?;
        let language = language
            .or_else(|| resolved.language.clone())
            .and_then(|code| crate::subtitles::normalize_subtitle_language_code(&code))
            .filter(|code| {
                (2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphanumeric())
            })
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::GenerateLanguageRequired,
                    "choose the subtitle's language",
                )
            })?;
        self.refuse_recorded_destination(&media_file, &resolved, &language)
            .await?;
        let generator = self.generator_for(resolved.codec, &language)?;
        let guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("subtitle-generation:{}", media_file.id))
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::GenerateAlreadyRunning,
                    "subtitles are already being made for this file",
                )
            })?;

        let kind = "subtitle_generation";
        let event_actor = DomainEventActor::from(actor);
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::SubtitleSearch,
                    JobTriggerSource::Manual,
                    event_actor.clone(),
                )
                .operation_type(
                    super::run_scope::SubtitleRunScope::Generation {
                        library_id: title.library_id.clone(),
                        media_file_id: media_file.id.clone(),
                    }
                    .to_stored(),
                )
                .owner(Some(actor.id.clone()))
                .progress_json(Some(
                    serde_json::json!({
                        "kind": kind, "status": "running", "phase": "queued",
                        "media_file_id": media_file.id, "language": language,
                    })
                    .to_string(),
                ))
                .summary_json(Some(
                    serde_json::json!({"kind": kind, "media_file_id": media_file.id}).to_string(),
                ))
                .cancellation(self.restore_coordinator().shutdown_workers.child_token()),
            )
            .await?;
        let accepted = self.registered_run_payload(&handle).await;

        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(async move {
            let run = handle.record().clone();
            let result = async {
                let _permit = app.subtitle_generation_permit().await?;
                app.generate_subtitle(
                    Some(&actor),
                    &media_file,
                    &title,
                    &resolved,
                    &language,
                    &generator.provider_type,
                )
                .await
            }
            .await;
            drop(guard);
            handle.release();
            match result {
                Ok(record) => {
                    let summary = serde_json::json!({
                        "kind": kind, "media_file_id": media_file.id,
                        "subtitle_id": record.id, "language": record.language,
                        "provider": generator.provider_type,
                    });
                    if let Err(error) = app
                        .finish_job_run(
                            run,
                            event_actor,
                            Some(format!("Subtitle generated: {}", record.language)),
                            Some(summary.to_string()),
                            None,
                            None,
                        )
                        .await
                    {
                        tracing::warn!(%error, "failed to finish subtitle generation");
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, run_id = %run.id, media_file_id = %media_file.id, "subtitle generation failed");
                    let mut run = run;
                    run.activity.outcome_reason =
                        Some(generation_failure_reason(&error).to_string());
                    if let Err(error) = app
                        .fail_job_run(run, event_actor, format!("Subtitle generation failed: {error}"))
                        .await
                    {
                        tracing::warn!(%error, "failed to record subtitle generation failure");
                    }
                }
            }
        });
        Ok(accepted)
    }

    /// Refuses, before any work, a generation whose result would land on a
    /// subtitle Scryer already records for the file. Every generator writes
    /// SRT today, so that is the name checked; the write itself still never
    /// replaces a file, whatever is on disk.
    async fn refuse_recorded_destination(
        &self,
        media_file: &TitleMediaFile,
        resolved: &ResolvedSource,
        language: &str,
    ) -> AppResult<()> {
        let dest = build_subtitle_path(
            &stored_path_to_path_buf(&media_file.file_path),
            language,
            "srt",
            resolved.forced,
            resolved.hearing_impaired,
        );
        let recorded = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_media_file(&media_file.id)
            .await?;
        if recorded
            .iter()
            .any(|record| stored_path_to_path_buf(&record.file_path) == dest)
        {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::GenerateDestinationTaken,
                format!("a file already exists at {}", dest.display()),
            ));
        }
        Ok(())
    }

    /// The installed generator that reads `codec` and writes `language`.
    fn generator_for(
        &self,
        codec: ImageSubtitleCodec,
        language: &str,
    ) -> AppResult<crate::ImageSubtitleGenerator> {
        self.image_generators()
            .into_iter()
            .find(|generator| generator_serves(generator, codec, language))
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::GenerateGeneratorUnavailable,
                    format!(
                        "no installed plugin makes {language} subtitles from {} pictures",
                        codec.as_str()
                    ),
                )
            })
    }

    /// Whether an installed generator could make `wanted` for this file
    /// from one of its image tracks.
    pub(crate) fn ocr_generator_serves(
        &self,
        generators: &[crate::ImageSubtitleGenerator],
        media_file: &TitleMediaFile,
        wanted: &crate::subtitles::wanted::SubtitleLanguagePref,
    ) -> bool {
        ocr_generator_for(generators, media_file, wanted).is_some()
    }

    /// Waits for the one generation the process runs at a time.
    pub(crate) async fn subtitle_generation_permit(
        &self,
    ) -> AppResult<tokio::sync::OwnedSemaphorePermit> {
        self.runtime
            .plugins
            .subtitle_generation_permit
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| generator_gone())
    }

    /// Makes the subtitle `wanted` names from the file's first image track
    /// that serves it, without being asked: the background OCR lanes. The
    /// caller holds the generation permit.
    pub(crate) async fn generate_ocr_subtitle(
        &self,
        media_file: &TitleMediaFile,
        title: &scryer_domain::Title,
        wanted: &crate::subtitles::wanted::SubtitleLanguagePref,
    ) -> AppResult<SubtitleDownload> {
        let (ordinal, _) = ocr_source_for(media_file, wanted).ok_or_else(|| {
            source_invalid("the video has no image subtitle track in this language")
        })?;
        let resolved = self
            .resolve_source(media_file, &SourceId::Embedded(ordinal))
            .await?;
        let language = crate::subtitles::normalize_subtitle_language_code(&wanted.code)
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::GenerateLanguageRequired,
                    "the wanted language has no subtitle code",
                )
            })?;
        self.refuse_recorded_destination(media_file, &resolved, &language)
            .await?;
        let generator = self.generator_for(resolved.codec, &language)?;
        self.generate_subtitle(
            None,
            media_file,
            title,
            &resolved,
            &language,
            &generator.provider_type,
        )
        .await
    }

    /// The installed plugins that make text subtitles from image subtitles,
    /// with the codecs and languages each serves.
    pub async fn list_subtitle_ocr_generators(
        &self,
        actor: &User,
    ) -> AppResult<Vec<crate::ImageSubtitleGenerator>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        Ok(self.image_generators())
    }

    pub(crate) fn image_generators(&self) -> Vec<crate::ImageSubtitleGenerator> {
        self.services
            .integrations
            .subtitle_plugin_provider
            .available()
            .map(|provider| provider.image_subtitle_generators())
            .unwrap_or_default()
    }

    /// Checks a source against the catalog and what Scryer recorded, and
    /// says where it is read.
    async fn resolve_source(
        &self,
        media_file: &TitleMediaFile,
        source: &SourceId,
    ) -> AppResult<ResolvedSource> {
        let video = stored_path_to_path_buf(&media_file.file_path);
        match source {
            SourceId::Embedded(ordinal) => {
                let stream = media_file
                    .subtitle_streams
                    .get(*ordinal)
                    .filter(|_| is_matroska(media_file))
                    .ok_or_else(|| source_invalid("the video has no such image subtitle track"))?;
                let codec = stream
                    .codec
                    .as_deref()
                    .and_then(embedded_codec)
                    .ok_or_else(|| source_invalid("the track is not a PGS or VobSub track"))?;
                Ok(ResolvedSource {
                    source: ImageSubtitleSource::Embedded {
                        video,
                        ordinal: *ordinal,
                        expected_bytes: u64::try_from(media_file.size_bytes)
                            .ok()
                            .filter(|bytes| *bytes > 0),
                    },
                    codec,
                    language: stream.language.clone(),
                    title: stream.name.clone(),
                    forced: stream.forced,
                    hearing_impaired: stream.hearing_impaired,
                })
            }
            SourceId::Sup(name) => {
                if !sup_names_beside(&video).await.contains(name) {
                    return Err(source_invalid("no such .sup file beside the video"));
                }
                let dir = video
                    .parent()
                    .ok_or_else(|| source_invalid("the video has no folder"))?;
                Ok(ResolvedSource {
                    source: ImageSubtitleSource::Sup {
                        path: dir.join(name),
                    },
                    codec: ImageSubtitleCodec::Pgs,
                    language: None,
                    title: Some(name.clone()),
                    forced: false,
                    hearing_impaired: false,
                })
            }
            SourceId::IdxSub {
                subtitle_id,
                stream,
            } => {
                let recorded = self
                    .services
                    .workflow
                    .subtitle_downloads
                    .list_for_media_file(&media_file.id)
                    .await?;
                let (idx_record, sub_record) = idx_sub_pairs(&recorded)
                    .into_iter()
                    .find(|(idx, _)| idx.id == *subtitle_id)
                    .ok_or_else(|| source_invalid("no such recorded .idx and .sub pair"))?;
                let idx = stored_path_to_path_buf(&idx_record.file_path);
                let sub = stored_path_to_path_buf(&sub_record.file_path);
                let idx_for_read = idx.clone();
                let streams =
                    tokio::task::spawn_blocking(move || idx_streams_blocking(&idx_for_read))
                        .await
                        .map_err(|error| AppError::Repository(error.to_string()))??;
                let language = streams
                    .iter()
                    .find(|(index, _)| index == stream)
                    .map(|(_, language)| language.clone())
                    .ok_or_else(|| source_invalid("the .idx names no such stream"))?;
                Ok(ResolvedSource {
                    title: idx
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned()),
                    source: ImageSubtitleSource::IdxSub {
                        idx,
                        sub,
                        stream: *stream,
                    },
                    codec: ImageSubtitleCodec::Vobsub,
                    language: language.or_else(|| Some(idx_record.language.clone())),
                    forced: idx_record.forced,
                    hearing_impaired: idx_record.hearing_impaired,
                })
            }
        }
    }

    /// Stages the source, runs the generator and cleanup, and saves and
    /// records the result.
    async fn generate_subtitle(
        &self,
        actor: Option<&User>,
        media_file: &TitleMediaFile,
        title: &scryer_domain::Title,
        resolved: &ResolvedSource,
        language: &str,
        provider_type: &str,
    ) -> AppResult<SubtitleDownload> {
        let provider = self
            .services
            .integrations
            .subtitle_plugin_provider
            .available()
            .ok_or_else(generator_gone)?;
        let client = provider
            .generator_client(provider_type)
            .ok_or_else(generator_gone)?;

        let source = resolved.source.clone();
        let staged = tokio::task::spawn_blocking(move || stage_image_input_blocking(&source))
            .await
            .map_err(|error| AppError::Repository(error.to_string()))??;
        // The track was chosen from the catalog; what was read must be it.
        if staged.codec != resolved.codec {
            return Err(source_invalid(
                "the video's tracks are not as they were last scanned; scan it again",
            ));
        }
        let input = SubtitleGenerationInput {
            media_kind: if media_file.episode_id.is_some() {
                "episode".to_string()
            } else {
                "movie".to_string()
            },
            facet: Some(title.facet.as_str().to_string()),
            input_path: staged.stream_path.clone(),
            mime_type: "application/octet-stream".to_string(),
            duration_seconds: media_file.duration_seconds.map_or(0, i64::from),
            size_bytes: i64::try_from(staged.stream_bytes).unwrap_or(i64::MAX),
            checksum: staged.checksum.clone(),
            languages: vec![language.to_string()],
            image: Some(SubtitleGenerationImage {
                codec: staged.codec,
                header_path: staged.header_path.clone(),
                header_size_bytes: staged
                    .header_bytes
                    .map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX)),
                track_language: resolved.language.clone(),
                track_title: resolved.title.clone(),
                forced: resolved.forced,
                hearing_impaired: resolved.hearing_impaired,
            }),
        };
        let generated = client.generate(&input).await?;
        // The staged copy is no longer needed.
        drop(staged);

        let mut content = generated.content;
        let format = generated.format.trim().to_ascii_lowercase();
        // Recognised text always goes through the cleanup rules for its
        // language, when a plugin has them.
        if let Some(cleaner) = provider.text_cleanup_client(language) {
            // Recognition is the long part and its text is usable as it is,
            // so a cleanup that fails does not throw it away: the subtitle
            // is saved uncleaned and can be cleaned later.
            let recognised = SubtitleCleanupInput {
                content: std::mem::take(&mut content).into(),
                format: format.clone(),
                language: language.to_string(),
                source: SubtitleCleanupOrigin::Ocr,
            };
            let cleanup = cleaner.cleanup(&recognised).await;
            content = recognised.content.into();
            match cleanup {
                Ok(cleaned)
                    if !cleaned.content.is_empty()
                        && cleaned.format.trim().eq_ignore_ascii_case(&format) =>
                {
                    content = cleaned.content;
                }
                Ok(cleaned) => tracing::warn!(
                    media_file_id = media_file.id.as_str(),
                    cleaner = cleaner.name(),
                    format = cleaned.format.as_str(),
                    "subtitle cleanup answered nothing usable; saving the recognised text as it is"
                ),
                Err(error) => tracing::warn!(
                    media_file_id = media_file.id.as_str(),
                    cleaner = cleaner.name(),
                    error = %error,
                    "subtitle cleanup failed; saving the recognised text as it is"
                ),
            }
        }
        if content.is_empty() {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::GenerateInputEmpty,
                "the generator returned no text",
            ));
        }
        if content.len() > MAX_MANUAL_SUBTITLE_BYTES {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::GenerateOutputTooLarge,
                format!("the generated subtitle is larger than {MAX_MANUAL_SUBTITLE_BYTES} bytes"),
            ));
        }
        if !matches!(format.as_str(), "srt" | "ass" | "ssa" | "vtt") {
            return Err(AppError::Repository(format!(
                "the generator returned an unsupported subtitle format: {format}"
            )));
        }

        self.save_generated_subtitle(
            actor,
            media_file,
            title,
            content,
            &format,
            language,
            resolved,
            provider_type,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn save_generated_subtitle(
        &self,
        actor: Option<&User>,
        media_file: &TitleMediaFile,
        title: &scryer_domain::Title,
        content: Vec<u8>,
        format: &str,
        language: &str,
        resolved: &ResolvedSource,
        provider_type: &str,
    ) -> AppResult<SubtitleDownload> {
        let video_path = stored_path_to_path_buf(&media_file.file_path);
        let dest = build_subtitle_path(
            &video_path,
            language,
            format,
            resolved.forced,
            resolved.hearing_impaired,
        );
        let written_hash = blake3::hash(&content);
        Disk::process()
            .write_atomic(&dest, content, Replace::Never, Access::Default)
            .await
            .map_err(|error| {
                if error.reason() == crate::disk::reason::DISK_DESTINATION_EXISTS {
                    return AppError::validation_refused(
                        crate::SubtitleReason::GenerateDestinationTaken,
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
            source_kind: ExternalSubtitleSourceKind::Generated,
            language: language.to_string(),
            provider: Some(provider_type.to_string()),
            provider_file_id: None,
            file_path: path_to_stored_string(&dest),
            score: None,
            hearing_impaired: resolved.hearing_impaired,
            forced: resolved.forced,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            release_info: resolved.title.clone(),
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
            let removed = remove_unrecorded_upload(dest.clone(), written_hash).await;
            tracing::warn!(
                media_file_id = %media_file.id,
                path = %dest.display(),
                removed,
                error = %error,
                "generated subtitle could not be recorded"
            );
            return Err(AppError::validation_refused(
                crate::SubtitleReason::GenerateNotRecorded,
                format!("the generated subtitle could not be recorded: {error}"),
            ));
        }
        tracing::info!(
            media_file_id = %media_file.id,
            subtitle_id = %record.id,
            path = %dest.display(),
            provider = provider_type,
            "subtitle generated"
        );
        self.mark_subtitle_missing_titles(std::slice::from_ref(&title.id))
            .await;
        self.emit_subtitle_downloaded_event(
            actor,
            title,
            scryer_domain::SubtitleDownloadedEventData {
                title: crate::domain_events::title_context_snapshot(title),
                subtitle_path: Some(dest.display().to_string()),
                language: Some(record.language.clone()),
                provider: record.provider.clone(),
                media_file_id: Some(media_file.id.clone()),
                episode_ids: media_file.episode_id.clone().into_iter().collect(),
                sync_applied: None,
                sync_offset_ms: None,
            },
        )
        .await;
        Ok(record)
    }
}

/// Whether `generator` reads `codec` and writes `language`. A generator
/// that names no languages writes any.
fn generator_serves(
    generator: &crate::ImageSubtitleGenerator,
    codec: ImageSubtitleCodec,
    language: &str,
) -> bool {
    generator.codecs.contains(&codec)
        && (generator.languages.is_empty()
            || generator
                .languages
                .iter()
                .any(|code| code.eq_ignore_ascii_case(language)))
}

/// The generator [`AppUseCase::generate_ocr_subtitle`] asks for `wanted`, and
/// the language it asks it for.
pub(super) fn ocr_generator_for<'a>(
    generators: &'a [crate::ImageSubtitleGenerator],
    media_file: &TitleMediaFile,
    wanted: &crate::subtitles::wanted::SubtitleLanguagePref,
) -> Option<(&'a crate::ImageSubtitleGenerator, String)> {
    let (_, codec) = ocr_source_for(media_file, wanted)?;
    let language = crate::subtitles::normalize_subtitle_language_code(&wanted.code)?;
    generators
        .iter()
        .find(|generator| generator_serves(generator, codec, &language))
        .map(|generator| (generator, language))
}

/// The codes the image subtitle generator plugins send beside the
/// well-known ones, and the reason each one is.
const GENERATOR_PLUGIN_CODES: &[(&str, crate::SubtitleReason)] = &[
    (
        "ocr_language_unsupported",
        crate::SubtitleReason::GenerateGeneratorUnavailable,
    ),
    (
        "ocr_language_missing",
        crate::SubtitleReason::GenerateLanguageRequired,
    ),
    (
        "ocr_model_missing",
        crate::SubtitleReason::GenerateResourceUnavailable,
    ),
    (
        "ocr_model_invalid",
        crate::SubtitleReason::GenerateResourceUnavailable,
    ),
    (
        "ocr_input_invalid",
        crate::SubtitleReason::GenerateInputUnreadable,
    ),
    (
        "ocr_input_too_large",
        crate::SubtitleReason::GenerateInputTooLarge,
    ),
    ("ocr_no_text", crate::SubtitleReason::GenerateNoText),
    (
        "output_too_large",
        crate::SubtitleReason::GenerateOutputTooLarge,
    ),
];

/// Why a generation failed, as a subtitle reason. A refusal keeps its own
/// code, whichever area it is from; a plugin failure is classified by the
/// code the plugin sent, once, here.
pub(crate) fn generation_failure_reason(
    error: &AppError,
) -> crate::reason_codes::StoredReason<crate::SubtitleReason> {
    use crate::plugin_failure::PluginFailureReason;
    if let Some(reason) = error.validation_reason() {
        return crate::reason_codes::StoredReason::parse(reason);
    }
    let Some(failure) = error.plugin_failure() else {
        return crate::SubtitleReason::GenerateFailed.into();
    };
    let reason = match &failure.reason {
        PluginFailureReason::TimedOut => crate::SubtitleReason::GenerateTimedOut,
        PluginFailureReason::Unsupported => crate::SubtitleReason::GenerateGeneratorUnavailable,
        PluginFailureReason::PluginCode(_) => GENERATOR_PLUGIN_CODES
            .iter()
            .find(|(code, _)| {
                PluginFailureReason::from_code(&scryer_plugin_sdk::PluginErrorCode::from(*code))
                    == failure.reason
            })
            .map_or(crate::SubtitleReason::GenerateFailed, |(_, reason)| *reason),
        _ => crate::SubtitleReason::GenerateFailed,
    };
    reason.into()
}

fn generator_gone() -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::GenerateGeneratorUnavailable,
        "the subtitle generator plugin is no longer installed",
    )
}

/// Recorded `.idx` files, each with the recorded `.sub` of the same name.
fn idx_sub_pairs(recorded: &[SubtitleDownload]) -> Vec<(&SubtitleDownload, &SubtitleDownload)> {
    let subs: std::collections::HashMap<PathBuf, &SubtitleDownload> = recorded
        .iter()
        .filter_map(|record| {
            let path = stored_path_to_path_buf(&record.file_path);
            has_extension(&path, "sub").then(|| (path.with_extension(""), record))
        })
        .collect();
    recorded
        .iter()
        .filter_map(|record| {
            let path = stored_path_to_path_buf(&record.file_path);
            if !has_extension(&path, "idx") {
                return None;
            }
            subs.get(&path.with_extension("")).map(|sub| (record, *sub))
        })
        .collect()
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(extension))
}

/// The names of `.sup` files of `video` in its folder, from one listing.
async fn sup_names_beside(video: &Path) -> Vec<String> {
    let (Some(dir), Some(stem)) = (
        video.parent(),
        video.file_stem().and_then(|stem| stem.to_str()),
    ) else {
        return Vec::new();
    };
    let Ok(listing) = Disk::process().list(dir.to_path_buf()).await else {
        return Vec::new();
    };
    let mut names: Vec<String> = listing
        .into_iter()
        .filter(|entry| {
            entry
                .reading
                .kind()
                .is_none_or(|kind| kind == crate::disk::EntryKind::File)
        })
        .filter_map(|entry| {
            let name = entry.path.file_name()?.to_str()?.to_string();
            is_sup_of(&name, stem).then_some(name)
        })
        .collect();
    names.sort();
    names
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn source_ids_round_trip_and_refuse_paths() {
        for id in [
            SourceId::Embedded(3),
            SourceId::Sup("Movie.en.sup".into()),
            SourceId::IdxSub {
                subtitle_id: "abc".into(),
                stream: 2,
            },
        ] {
            assert_eq!(SourceId::parse(&id.spell()), Some(id));
        }
        for bad in [
            "sup:../x.sup",
            "sup:a/b.sup",
            "sup:..",
            "sup:",
            "embedded:x",
            "idx:300:a",
            "other:1",
            "nothing",
        ] {
            assert_eq!(SourceId::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn generator_failures_map_to_subtitle_reasons() {
        use crate::plugin_failure::PluginFailureReason;
        let plugin = |code: &str| {
            AppError::plugin_host_failed(
                PluginFailureReason::from_code(&scryer_plugin_sdk::PluginErrorCode::from(code)),
                "generator failed",
            )
        };
        assert_eq!(
            generation_failure_reason(&plugin("ocr_no_text")),
            crate::SubtitleReason::GenerateNoText.into()
        );
        assert_eq!(
            generation_failure_reason(&plugin("ocr_model_missing")),
            crate::SubtitleReason::GenerateResourceUnavailable.into()
        );
        assert_eq!(
            generation_failure_reason(&plugin("ocr_language_unsupported")),
            crate::SubtitleReason::GenerateGeneratorUnavailable.into()
        );
        assert_eq!(
            generation_failure_reason(&plugin("something_new")),
            crate::SubtitleReason::GenerateFailed.into()
        );
        assert_eq!(
            generation_failure_reason(&AppError::plugin_host_failed(
                PluginFailureReason::TimedOut,
                "timed out"
            )),
            crate::SubtitleReason::GenerateTimedOut.into()
        );
        assert_eq!(
            generation_failure_reason(&AppError::validation_refused(
                crate::SubtitleReason::GenerateInputTooLarge,
                "too large"
            )),
            crate::SubtitleReason::GenerateInputTooLarge.into()
        );
        assert_eq!(
            generation_failure_reason(&AppError::Repository("disk".into())),
            crate::SubtitleReason::GenerateFailed.into()
        );
    }

    #[test]
    fn sup_files_match_the_video_stem() {
        assert!(is_sup_of("Movie (2001).sup", "Movie (2001)"));
        assert!(is_sup_of("movie (2001).en.forced.SUP", "Movie (2001)"));
        assert!(!is_sup_of("Movie (2001) extras.sup", "Movie (2001)"));
        assert!(!is_sup_of("Movie (2001).en.srt", "Movie (2001)"));
    }

    #[test]
    fn image_codecs_are_read_from_catalog_names() {
        assert_eq!(
            embedded_codec("hdmv_pgs_subtitle"),
            Some(ImageSubtitleCodec::Pgs)
        );
        assert_eq!(
            embedded_codec("dvd_subtitle"),
            Some(ImageSubtitleCodec::Vobsub)
        );
        assert_eq!(embedded_codec("subrip"), None);
        assert_eq!(embedded_codec("dvb_subtitle"), None);
    }

    fn record(id: &str, path: &str) -> SubtitleDownload {
        SubtitleDownload {
            id: id.into(),
            media_file_id: "m".into(),
            title_id: "t".into(),
            episode_id: None,
            source_kind: ExternalSubtitleSourceKind::Discovered,
            language: "eng".into(),
            provider: None,
            provider_file_id: None,
            file_path: path.into(),
            score: None,
            hearing_impaired: false,
            forced: false,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            release_info: None,
            synced: false,
            downloaded_at: String::new(),
        }
    }

    #[test]
    fn idx_files_pair_with_their_recorded_sub() {
        let recorded = vec![
            record("i1", "/media/Show/E01.en.idx"),
            record("s1", "/media/Show/E01.en.sub"),
            record("i2", "/media/Show/E02.en.idx"),
            record("s3", "/media/Show/E03.en.sub"),
        ];
        let pairs: Vec<_> = idx_sub_pairs(&recorded)
            .into_iter()
            .map(|(idx, sub)| (idx.id.as_str(), sub.id.as_str()))
            .collect();
        assert_eq!(pairs, vec![("i1", "s1")]);
    }
}
