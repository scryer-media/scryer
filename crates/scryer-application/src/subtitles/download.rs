use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::encoding::utf8_subtitle_content;
use super::extraction::{
    SubtitleExtractionContext, is_supported_subtitle_format,
    normalize_downloaded_subtitle_with_passwords,
};
use super::language::normalize_subtitle_language_code;
use super::provider::{SubtitleFile, SubtitleProvider};
use crate::disk::{Access, Disk, Parents, Replace};
use crate::{AppError, AppResult, ArchiveExtractorPluginProvider};

#[derive(Clone, Default)]
pub struct SubtitleDownloadSelection {
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub absolute_episode: Option<i32>,
    pub community_season: Option<i32>,
    pub community_episode: Option<i32>,
    pub archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    /// Subtitle paths Scryer downloaded for this video and may overwrite. Any
    /// other file already at the destination is left alone and the download is
    /// refused with `SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED`.
    pub replaceable_paths: Vec<PathBuf>,
    /// A plugin with cleanup rules for the language. Set when the operator
    /// turned on cleaning downloads: an SRT is cleaned before it is written.
    pub cleaner: Option<Arc<dyn crate::SubtitleProviderClient>>,
}

impl std::fmt::Debug for SubtitleDownloadSelection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubtitleDownloadSelection")
            .field("season", &self.season)
            .field("episode", &self.episode)
            .field("absolute_episode", &self.absolute_episode)
            .field("community_season", &self.community_season)
            .field("community_episode", &self.community_episode)
            .field("archive_provider", &self.archive_provider.is_some())
            .field("replaceable_paths", &self.replaceable_paths)
            .field("cleaner", &self.cleaner.is_some())
            .finish()
    }
}

/// Normalize a language code and ensure it's safe for use in filenames.
fn normalize_language(lang: &str) -> AppResult<String> {
    let normalized = normalize_subtitle_language_code(lang).ok_or_else(|| {
        AppError::validation_refused(
            crate::SubtitleReason::SubtitleLanguageCodeInvalid,
            format!("invalid subtitle language code: {lang:?}"),
        )
    })?;

    if normalized.len() < 2
        || normalized.len() > 3
        || !normalized.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::SubtitleLanguageCodeInvalid,
            format!("invalid subtitle language code: {lang:?}"),
        ));
    }

    Ok(normalized)
}

/// Validate that a subtitle format is safe for use in filenames.
fn validate_format(fmt: &str) -> AppResult<()> {
    if !is_supported_subtitle_format(fmt) {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::SubtitleFormatUnsupported,
            format!("unsupported subtitle format: {fmt:?}"),
        ));
    }
    Ok(())
}

/// Save a downloaded subtitle file to disk next to the video file.
///
/// Naming convention: `{video_stem}.{language}.{format}`
/// e.g., `Movie.2024.1080p.BluRay.eng.srt`
///
/// If `forced` is true: `{video_stem}.{language}.forced.{format}`
/// If `hearing_impaired` is true: `{video_stem}.{language}.hi.{format}`
pub fn build_subtitle_path(
    video_path: &Path,
    language: &str,
    format: &str,
    forced: bool,
    hearing_impaired: bool,
) -> PathBuf {
    let stem = video_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("video");
    let parent = video_path.parent().unwrap_or(Path::new("."));

    let suffix = if forced {
        format!("{language}.forced")
    } else if hearing_impaired {
        format!("{language}.hi")
    } else {
        language.to_string()
    };

    parent.join(format!("{stem}.{suffix}.{format}"))
}

/// The refusal for a download whose destination holds a subtitle Scryer did
/// not download.
pub(crate) fn existing_subtitle_refusal(dest: &Path) -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::ExistingSubtitleNotDownloaded,
        format!(
            "a subtitle Scryer did not download already exists at {}",
            dest.display()
        ),
    )
}

/// Download a subtitle from a provider and save it to disk.
pub async fn download_and_save(
    provider: &dyn SubtitleProvider,
    provider_file_id: &str,
    video_path: &Path,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
) -> AppResult<(PathBuf, SubtitleFile)> {
    download_and_save_with_selection(
        provider,
        provider_file_id,
        video_path,
        language,
        forced,
        hearing_impaired,
        SubtitleDownloadSelection::default(),
    )
    .await
}

/// Download a subtitle from a provider, normalize raw/compressed artifacts,
/// and save the final subtitle next to the video file.
pub async fn download_and_save_with_selection(
    provider: &dyn SubtitleProvider,
    provider_file_id: &str,
    video_path: &Path,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
    selection: SubtitleDownloadSelection,
) -> AppResult<(PathBuf, SubtitleFile)> {
    download_and_save_staged(
        provider,
        provider_file_id,
        video_path,
        language,
        forced,
        hearing_impaired,
        selection,
    )
    .await
    .map_err(|failure| failure.error)
}

/// The step of a subtitle download that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitleDownloadStage {
    /// The provider's own download call.
    Provider,
    /// Unpacking and checking what the provider returned.
    Extraction,
    /// Naming and writing the subtitle next to the video.
    Save,
}

/// A failed subtitle download and the step it failed at, so a caller can tell
/// a provider failure from a problem with the file it returned.
#[derive(Debug)]
pub struct SubtitleDownloadFailure {
    pub stage: SubtitleDownloadStage,
    pub error: AppError,
}

impl SubtitleDownloadFailure {
    fn at(stage: SubtitleDownloadStage) -> impl FnOnce(AppError) -> Self {
        move |error| Self { stage, error }
    }
}

/// [`download_and_save_with_selection`], reporting which step failed.
pub async fn download_and_save_staged(
    provider: &dyn SubtitleProvider,
    provider_file_id: &str,
    video_path: &Path,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
    mut selection: SubtitleDownloadSelection,
) -> Result<(PathBuf, SubtitleFile), SubtitleDownloadFailure> {
    let replaceable_paths = std::mem::take(&mut selection.replaceable_paths);
    let (language, file) =
        fetch_subtitle_file(provider, provider_file_id, language, selection).await?;
    save_subtitle_file(
        provider,
        video_path,
        &language,
        forced,
        hearing_impaired,
        file,
        &replaceable_paths,
    )
    .map_err(SubtitleDownloadFailure::at(SubtitleDownloadStage::Save))
}

/// Download a subtitle and make it a supported UTF-8 subtitle file, without
/// writing it anywhere. Returns the normalized language code with the file.
pub(crate) async fn fetch_subtitle_file(
    provider: &dyn SubtitleProvider,
    provider_file_id: &str,
    language: &str,
    mut selection: SubtitleDownloadSelection,
) -> Result<(String, SubtitleFile), SubtitleDownloadFailure> {
    let cleaner = selection.cleaner.take();
    let language = normalize_language(language)
        .map_err(SubtitleDownloadFailure::at(SubtitleDownloadStage::Save))?;
    let downloaded = provider
        .download(provider_file_id)
        .await
        .map_err(SubtitleDownloadFailure::at(SubtitleDownloadStage::Provider))?;
    let file = normalize_downloaded_subtitle_with_passwords(
        downloaded,
        SubtitleExtractionContext {
            language: Some(language.clone()),
            season: selection.season,
            episode: selection.episode,
            absolute_episode: selection.absolute_episode,
            community_season: selection.community_season,
            community_episode: selection.community_episode,
        },
        selection.archive_provider,
        "",
    )
    .await
    .map_err(SubtitleDownloadFailure::at(
        SubtitleDownloadStage::Extraction,
    ))?;
    validate_format(&file.format).map_err(SubtitleDownloadFailure::at(
        SubtitleDownloadStage::Extraction,
    ))?;
    let mut file = file;
    if let Some(utf8) = utf8_subtitle_content(&file.format, &language, &file.content) {
        tracing::debug!(
            language = %language,
            format = %file.format,
            "converted downloaded subtitle to UTF-8"
        );
        file.content = utf8;
    }
    if let Some(cleaner) = cleaner {
        file = clean_downloaded(cleaner.as_ref(), &language, file).await;
    }
    Ok((language, file))
}

/// Runs a downloaded SRT through `cleaner`. A failed or empty cleanup keeps
/// the subtitle as downloaded: cleaning is an improvement, never a reason to
/// lose a download.
pub(crate) async fn clean_downloaded(
    cleaner: &dyn crate::SubtitleProviderClient,
    language: &str,
    mut file: SubtitleFile,
) -> SubtitleFile {
    if !file.format.eq_ignore_ascii_case("srt") {
        return file;
    }
    let request = crate::SubtitleCleanupInput {
        content: std::mem::take(&mut file.content).into(),
        format: file.format.clone(),
        language: language.to_string(),
        source: crate::SubtitleCleanupOrigin::Download,
    };
    match cleaner.cleanup(&request).await {
        Ok(cleaned)
            if !cleaned.content.is_empty() && cleaned.format.eq_ignore_ascii_case("srt") =>
        {
            tracing::debug!(
                language,
                changes = cleaned.changes,
                "cleaned downloaded subtitle"
            );
            SubtitleFile {
                content: cleaned.content,
                ..file
            }
        }
        Ok(_) => SubtitleFile {
            content: request.content.into(),
            ..file
        },
        Err(error) => {
            tracing::warn!(language, %error, "subtitle cleanup failed; keeping the download as is");
            SubtitleFile {
                content: request.content.into(),
                ..file
            }
        }
    }
}

fn save_subtitle_file(
    provider: &dyn SubtitleProvider,
    video_path: &Path,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
    file: SubtitleFile,
    replaceable_paths: &[PathBuf],
) -> AppResult<(PathBuf, SubtitleFile)> {
    let dest = build_subtitle_path(video_path, language, &file.format, forced, hearing_impaired);

    let disk = Disk::process();
    if let Some(parent) = dest.parent() {
        disk.create_dir_blocking(parent, Parents::Create)
            .map_err(|e| {
                AppError::Repository(format!(
                    "cannot create subtitle directory {}: {e}",
                    parent.display()
                ))
            })?;
    }

    // Only a subtitle Scryer downloaded is overwritten. Anything else at the
    // destination (the operator's own file, one another tool wrote) is kept,
    // and the write is refused instead.
    let replace = if replaceable_paths.iter().any(|path| path == &dest) {
        Replace::Allowed
    } else {
        Replace::Never
    };
    disk.write_blocking(&dest, &file.content, replace, Access::Default)
        .map_err(|e| {
            if e.reason() == crate::disk::reason::DISK_DESTINATION_EXISTS {
                return existing_subtitle_refusal(&dest);
            }
            AppError::Repository(format!(
                "cannot write subtitle file {}: {e}",
                dest.display()
            ))
        })?;

    tracing::info!(
        path = %dest.display(),
        language = %language,
        provider = provider.name(),
        "subtitle downloaded and saved"
    );

    Ok((dest, file))
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    struct FakeCleaner {
        fail: bool,
    }

    #[async_trait::async_trait]
    impl crate::SubtitleProviderClient for FakeCleaner {
        async fn search(
            &self,
            _query: &crate::subtitles::SubtitleQuery,
        ) -> AppResult<Vec<crate::subtitles::SubtitleMatch>> {
            unreachable!("not searched")
        }
        async fn download(&self, _id: &str) -> AppResult<SubtitleFile> {
            unreachable!("not downloaded")
        }
        async fn validate_connection(&self) -> AppResult<crate::SubtitleProviderValidationResult> {
            unreachable!("not validated")
        }
        async fn cleanup(
            &self,
            request: &crate::SubtitleCleanupInput,
        ) -> AppResult<crate::SubtitleCleanupOutput> {
            assert_eq!(request.source, crate::SubtitleCleanupOrigin::Download);
            if self.fail {
                return Err(AppError::Repository("synthetic cleanup failure".into()));
            }
            let text = String::from_utf8(request.content.to_vec()).unwrap();
            Ok(crate::SubtitleCleanupOutput {
                content: text.replace("Iike", "like").into_bytes(),
                format: request.format.clone(),
                changes: 1,
            })
        }
        fn name(&self) -> &str {
            "fake-cleaner"
        }
    }

    fn srt(text: &str, format: &str) -> SubtitleFile {
        SubtitleFile {
            content: format!("1\n00:00:01,000 --> 00:00:02,000\n{text}\n").into_bytes(),
            format: format.into(),
            filename: None,
            content_type: None,
        }
    }

    #[tokio::test]
    async fn downloads_are_cleaned_and_a_failed_cleanup_keeps_the_download() {
        let cleaned =
            clean_downloaded(&FakeCleaner { fail: false }, "eng", srt("I Iike it", "srt")).await;
        assert_eq!(cleaned.content, srt("I like it", "srt").content);

        let kept =
            clean_downloaded(&FakeCleaner { fail: true }, "eng", srt("I Iike it", "srt")).await;
        assert_eq!(kept.content, srt("I Iike it", "srt").content);

        // Only SRT is handed to cleanup.
        let ass =
            clean_downloaded(&FakeCleaner { fail: false }, "eng", srt("I Iike it", "ass")).await;
        assert_eq!(ass.content, srt("I Iike it", "ass").content);
    }
    #[cfg(feature = "runtime-archives")]
    use crate::subtitles::{SubtitleMatch, SubtitleQuery};
    #[cfg(feature = "runtime-archives")]
    use std::io::Write;

    #[cfg(feature = "runtime-archives")]
    struct StaticProvider {
        content: Vec<u8>,
        format: String,
        filename: Option<String>,
        content_type: Option<String>,
    }

    #[cfg(feature = "runtime-archives")]
    #[async_trait::async_trait]
    impl SubtitleProvider for StaticProvider {
        async fn search(&self, _query: &SubtitleQuery) -> AppResult<Vec<SubtitleMatch>> {
            unreachable!("search is not used in these tests")
        }

        async fn download(&self, _provider_file_id: &str) -> AppResult<SubtitleFile> {
            Ok(SubtitleFile {
                content: self.content.clone(),
                format: self.format.clone(),
                filename: self.filename.clone(),
                content_type: self.content_type.clone(),
            })
        }

        fn name(&self) -> &str {
            "static"
        }
    }

    #[cfg(feature = "runtime-archives")]
    #[tokio::test]
    async fn download_and_save_extracts_compressed_subtitle_before_writing() {
        let subtitle_content =
            b"[Script Info]\nTitle: Test\n\n[Events]\nDialogue: 0,0:00:01.00,0:00:02.00,Default,,0,0,0,,Hello\n";
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(subtitle_content).unwrap();
        let gzip_content = encoder.finish().unwrap();

        let provider = StaticProvider {
            content: gzip_content,
            format: "ass".to_string(),
            filename: Some("release.ass.gz".to_string()),
            content_type: Some("application/gzip".to_string()),
        };
        let temp = tempfile::tempdir().unwrap();
        let video_path = temp.path().join("Movie.mkv");
        std::fs::write(&video_path, b"fake video").unwrap();

        let (dest, file) =
            download_and_save(&provider, "provider-file", &video_path, "eng", false, false)
                .await
                .unwrap();

        assert_eq!(
            dest.file_name().and_then(|name| name.to_str()),
            Some("Movie.eng.ass")
        );
        assert_eq!(file.format, "ass");
        assert_eq!(std::fs::read(dest).unwrap(), subtitle_content);
    }

    #[cfg(feature = "runtime-archives")]
    fn srt_provider(content: &[u8]) -> StaticProvider {
        StaticProvider {
            content: content.to_vec(),
            format: "srt".to_string(),
            filename: Some("release.srt".to_string()),
            content_type: Some("application/x-subrip".to_string()),
        }
    }

    #[cfg(feature = "runtime-archives")]
    const NEW_SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nNew line\n";

    #[cfg(feature = "runtime-archives")]
    #[tokio::test]
    async fn download_refuses_to_overwrite_a_subtitle_scryer_did_not_download() {
        let temp = tempfile::tempdir().unwrap();
        let video_path = temp.path().join("Fixture Movie.mkv");
        std::fs::write(&video_path, b"fake video").unwrap();
        let operator_file = temp.path().join("Fixture Movie.eng.srt");
        std::fs::write(&operator_file, b"operator subtitle").unwrap();
        let neighbour = temp.path().join("Fixture Movie.fra.srt");
        std::fs::write(&neighbour, b"neighbour subtitle").unwrap();

        let failure = download_and_save_staged(
            &srt_provider(NEW_SRT),
            "provider-file",
            &video_path,
            "eng",
            false,
            false,
            SubtitleDownloadSelection::default(),
        )
        .await
        .unwrap_err();

        assert_eq!(failure.stage, SubtitleDownloadStage::Save);
        assert_eq!(
            failure
                .error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::ExistingSubtitleNotDownloaded)
        );
        assert_eq!(std::fs::read(&operator_file).unwrap(), b"operator subtitle");
        assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour subtitle");
        assert_eq!(std::fs::read(&video_path).unwrap(), b"fake video");
    }

    #[cfg(feature = "runtime-archives")]
    #[tokio::test]
    async fn download_overwrites_a_subtitle_scryer_downloaded() {
        let temp = tempfile::tempdir().unwrap();
        let video_path = temp.path().join("Fixture Movie.mkv");
        std::fs::write(&video_path, b"fake video").unwrap();
        let earlier_download = temp.path().join("Fixture Movie.eng.srt");
        std::fs::write(&earlier_download, b"earlier download").unwrap();
        let neighbour = temp.path().join("Fixture Movie.fra.srt");
        std::fs::write(&neighbour, b"neighbour subtitle").unwrap();

        let (dest, _) = download_and_save_staged(
            &srt_provider(NEW_SRT),
            "provider-file",
            &video_path,
            "eng",
            false,
            false,
            SubtitleDownloadSelection {
                replaceable_paths: vec![earlier_download.clone()],
                ..SubtitleDownloadSelection::default()
            },
        )
        .await
        .unwrap();

        assert_eq!(dest, earlier_download);
        assert_eq!(std::fs::read(&dest).unwrap(), NEW_SRT);
        assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour subtitle");
    }

    #[cfg(all(feature = "runtime-archives", feature = "runtime-media-analysis"))]
    #[tokio::test]
    async fn download_saves_legacy_code_page_subtitle_as_utf8() {
        let text = "1\n00:00:01,000 --> 00:00:02,000\nПривет, как у тебя дела сегодня? Всё хорошо, спасибо.\n\n2\n00:00:03,000 --> 00:00:04,000\nМы встретимся завтра вечером у старого моста.\n";
        let (bytes, _, _) = encoding_rs::WINDOWS_1251.encode(text);
        let temp = tempfile::tempdir().unwrap();
        let video_path = temp.path().join("Fixture Movie.mkv");
        std::fs::write(&video_path, b"fake video").unwrap();

        let (dest, _) = download_and_save(
            &srt_provider(&bytes),
            "provider-file",
            &video_path,
            "rus",
            false,
            false,
        )
        .await
        .unwrap();

        assert_eq!(std::fs::read_to_string(dest).unwrap(), text);
    }

    #[test]
    fn subtitle_path_basic() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.2024.1080p.BluRay.mkv"),
            "eng",
            "srt",
            false,
            false,
        );
        assert_eq!(
            path,
            PathBuf::from("/data/movies/Movie.2024.1080p.BluRay.eng.srt")
        );
    }

    #[test]
    fn subtitle_path_forced() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.mkv"),
            "spa",
            "srt",
            true,
            false,
        );
        assert_eq!(path, PathBuf::from("/data/movies/Movie.spa.forced.srt"));
    }

    #[test]
    fn subtitle_path_hi() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.mkv"),
            "eng",
            "ass",
            false,
            true,
        );
        assert_eq!(path, PathBuf::from("/data/movies/Movie.eng.hi.ass"));
    }

    // ── Spaces in filename ──────────────────────────────────────────

    #[test]
    fn subtitle_path_with_spaces() {
        let path = build_subtitle_path(
            Path::new("/data/movies/My Great Movie 2024.mkv"),
            "eng",
            "srt",
            false,
            false,
        );
        assert_eq!(
            path,
            PathBuf::from("/data/movies/My Great Movie 2024.eng.srt")
        );
    }

    #[test]
    fn subtitle_path_with_spaces_forced() {
        let path = build_subtitle_path(
            Path::new("/data/series/My Show S01E02.mkv"),
            "spa",
            "srt",
            true,
            false,
        );
        assert_eq!(
            path,
            PathBuf::from("/data/series/My Show S01E02.spa.forced.srt")
        );
    }

    // ── Periods in filename (release-style names) ───────────────────

    #[test]
    fn subtitle_path_with_periods_in_filename() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.2024.1080p.BluRay.x264-GROUP.mkv"),
            "eng",
            "srt",
            false,
            false,
        );
        // file_stem takes everything before the last dot
        assert_eq!(
            path,
            PathBuf::from("/data/movies/Movie.2024.1080p.BluRay.x264-GROUP.eng.srt")
        );
    }

    #[test]
    fn subtitle_path_with_periods_hi() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Some.Movie.2024.2160p.WEB-DL.DDP5.1.DV.HDR.H.265-NTb.mkv"),
            "eng",
            "srt",
            false,
            true,
        );
        assert_eq!(
            path,
            PathBuf::from(
                "/data/movies/Some.Movie.2024.2160p.WEB-DL.DDP5.1.DV.HDR.H.265-NTb.eng.hi.srt"
            )
        );
    }

    // ── No parent directory ─────────────────────────────────────────

    #[test]
    fn subtitle_path_no_parent_directory() {
        // Path::new("video.mkv").parent() returns Some("") not None,
        // so the result is just "video.eng.srt" without "./" prefix.
        let path = build_subtitle_path(Path::new("video.mkv"), "eng", "srt", false, false);
        assert_eq!(path, PathBuf::from("video.eng.srt"));
    }

    #[test]
    fn subtitle_path_no_parent_forced() {
        let path = build_subtitle_path(Path::new("video.mkv"), "jpn", "ass", true, false);
        assert_eq!(path, PathBuf::from("video.jpn.forced.ass"));
    }

    // ── Forced + hearing_impaired (forced takes precedence) ─────────

    #[test]
    fn subtitle_path_forced_takes_precedence_over_hi() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.mkv"),
            "spa",
            "srt",
            true,
            true,
        );
        // When both forced and HI are true, forced wins (checked first in the if-else)
        assert_eq!(path, PathBuf::from("/data/movies/Movie.spa.forced.srt"));
        // Verify it does NOT contain ".hi."
        let path_str = path.to_string_lossy();
        assert!(
            !path_str.contains(".hi."),
            "forced should take precedence, got: {path_str}"
        );
    }

    #[test]
    fn subtitle_path_forced_precedence_different_language() {
        let path = build_subtitle_path(
            Path::new("/data/series/Show.S01E01.mkv"),
            "fre",
            "srt",
            true,
            true,
        );
        assert_eq!(
            path,
            PathBuf::from("/data/series/Show.S01E01.fre.forced.srt")
        );
    }

    // ── Various formats ─────────────────────────────────────────────

    #[test]
    fn subtitle_path_sub_format() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.mkv"),
            "eng",
            "sub",
            false,
            false,
        );
        assert_eq!(path, PathBuf::from("/data/movies/Movie.eng.sub"));
    }

    #[test]
    fn subtitle_path_ssa_format() {
        let path = build_subtitle_path(
            Path::new("/data/movies/Movie.mkv"),
            "jpn",
            "ssa",
            false,
            false,
        );
        assert_eq!(path, PathBuf::from("/data/movies/Movie.jpn.ssa"));
    }
}
