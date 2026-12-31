use std::cmp::Reverse;
use std::io::{Cursor, Read};
use std::path::{Component, Path};
use std::sync::Arc;

use flate2::read::GzDecoder;
use scryer_plugin_sdk::{
    ArchiveExtractionLimits, ArchivePluginFormat, ArchivePluginOperation,
    ArchivePluginProcessRequest, ArchivePluginProcessResponse, ArchivePluginStatus,
};

use super::provider::SubtitleFile;
use crate::disk::{Access, Disk, EntryKind, Open, Parents, Remove, Replace};
use crate::{AppError, AppResult, ArchiveExtractorClient, ArchiveExtractorPluginProvider};

const MAX_RECURSION_DEPTH: usize = 3;
const MAX_ARTIFACT_BYTES: usize = 64 * 1024 * 1024;
const MAX_EXPANDED_BYTES: usize = 128 * 1024 * 1024;
const MAX_ARCHIVE_FILES: usize = 512;

pub(crate) const SUPPORTED_SUBTITLE_FORMATS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub", "idx"];

#[derive(Debug, Clone, Default)]
pub struct SubtitleExtractionContext {
    pub language: Option<String>,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub absolute_episode: Option<i32>,
    /// The season number the anime community gives the episode's entry.
    pub community_season: Option<i32>,
    /// The episode's number inside its anime community entry, which is how a
    /// cour's subtitle archive usually numbers its members.
    pub community_episode: Option<i32>,
}

impl SubtitleExtractionContext {
    fn names_an_episode(&self) -> bool {
        self.episode.is_some()
            || self.absolute_episode.is_some()
            || self.community_episode.is_some()
    }
}

/// What an archive member's name says about the requested episode.
#[derive(Debug, Clone, PartialEq, Eq)]
enum MemberEpisode {
    /// It names the requested episode; a higher value is a surer claim.
    Requested(i32),
    /// It names a different season or episode: these.
    Other {
        season: Option<i32>,
        numbers: Vec<i32>,
    },
    /// It names no episode.
    Unnamed,
}

struct ArchiveCandidate {
    filename: String,
    file: SubtitleFile,
}

#[derive(Default)]
struct SubtitleArchiveBudget {
    expanded: usize,
    entries: usize,
    execution_time: std::time::Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArtifactKind {
    Zip,
    Tar,
    SevenZip,
    Rar,
    Gzip,
    Zstd,
    Xz,
}

pub fn is_supported_subtitle_format(format: &str) -> bool {
    SUPPORTED_SUBTITLE_FORMATS.contains(&normalize_extension(format).as_str())
}

pub async fn normalize_downloaded_subtitle(
    file: SubtitleFile,
    context: SubtitleExtractionContext,
) -> AppResult<SubtitleFile> {
    normalize_downloaded_subtitle_with_archive_provider(file, context, None).await
}

pub async fn normalize_downloaded_subtitle_with_archive_provider(
    file: SubtitleFile,
    context: SubtitleExtractionContext,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
) -> AppResult<SubtitleFile> {
    normalize_downloaded_subtitle_with_passwords(file, context, archive_provider, "").await
}

pub async fn normalize_downloaded_subtitle_with_passwords(
    file: SubtitleFile,
    context: SubtitleExtractionContext,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    settings: &str,
) -> AppResult<SubtitleFile> {
    let mut passwords = crate::import::archive_passwords::ArchivePasswordCandidates::default();
    passwords.push_release_name(file.filename.as_deref());
    passwords.extend_settings(settings);
    normalize_recursive(
        file,
        &context,
        archive_provider.as_ref(),
        &passwords,
        0,
        &mut SubtitleArchiveBudget::default(),
    )
    .await
    .map_err(redact_subtitle_archive_error)?
    .ok_or_else(|| {
        AppError::validation_refused(
            crate::SubtitleReason::ArchiveSubtitleNotFound,
            "subtitle archive did not contain a supported subtitle file",
        )
    })
}

fn redact_subtitle_archive_error(error: AppError) -> AppError {
    use crate::import::archive_passwords::redact_archive_diagnostic;
    match error {
        AppError::Repository(message) => AppError::Repository(redact_archive_diagnostic(&message)),
        AppError::RepositoryFailed { message, reason } => AppError::RepositoryFailed {
            message: redact_archive_diagnostic(&message),
            reason,
        },
        AppError::Validation(message) => AppError::Validation(redact_archive_diagnostic(&message)),
        AppError::ValidationRefused {
            message,
            reason,
            facts,
            diagnostics,
        } => AppError::ValidationRefused {
            message: redact_archive_diagnostic(&message),
            reason,
            facts,
            diagnostics,
        },
        AppError::ValidationRefusedWithCount {
            message,
            reason,
            current_count,
        } => AppError::ValidationRefusedWithCount {
            message: redact_archive_diagnostic(&message),
            reason,
            current_count,
        },
        AppError::RepositoryFailure { message, kind } => AppError::RepositoryFailure {
            message: redact_archive_diagnostic(&message),
            kind,
        },
        AppError::ArchiveExtractionFailed { message } => AppError::ArchiveExtractionFailed {
            message: redact_archive_diagnostic(&message),
        },
        other => other,
    }
}

async fn normalize_recursive(
    file: SubtitleFile,
    context: &SubtitleExtractionContext,
    provider: Option<&Arc<dyn ArchiveExtractorPluginProvider>>,
    passwords: &crate::import::archive_passwords::ArchivePasswordCandidates,
    depth: usize,
    budget: &mut SubtitleArchiveBudget,
) -> AppResult<Option<SubtitleFile>> {
    if depth > MAX_RECURSION_DEPTH || file.content.len() > MAX_ARTIFACT_BYTES {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::SubtitleArtifactExceedsNestingInputLimits,
            "subtitle artifact exceeds nesting or input limits",
        ));
    }
    let candidates = if let Some((kind, format)) = plugin_subtitle_archive_format(&file) {
        let selection = provider
            .map(|p| p.select_for_format(format))
            .transpose()?
            .flatten()
            .ok_or_else(|| AppError::archive_extraction_plugin_required(None))?;
        let mut set_passwords = passwords.clone();
        set_passwords.push_release_name(file.filename.as_deref());
        set_passwords.extend(selection.passwords);
        normalize_with_archive_plugin(file, kind, format, selection.client, &set_passwords, budget)
            .await?
    } else {
        let Some(kind) = detect_artifact_kind(&file) else {
            if depth > 0 && final_subtitle_format(&file).is_none() {
                return Ok(None);
            }
            return finalize_subtitle(file).map(Some);
        };
        tokio::task::spawn_blocking(move || -> AppResult<Vec<ArchiveCandidate>> {
            if kind == ArtifactKind::Tar {
                return extract_tar_candidates(file.content);
            }
            let suffix = if kind == ArtifactKind::Gzip {
                ".gz"
            } else {
                ".zst"
            };
            let content =
                if kind == ArtifactKind::Gzip {
                    read_limited_memory(GzDecoder::new(Cursor::new(file.content)))?
                } else {
                    let decoder = zstd::stream::read::Decoder::new(Cursor::new(file.content))
                        .map_err(|_| AppError::ArchiveExtractionFailed {
                            message: "invalid subtitle stream".into(),
                        })?;
                    read_limited_memory(decoder)?
                };
            let inner = inner_file_from_parts(file.filename, file.format, content, suffix);
            Ok(vec![ArchiveCandidate {
                filename: inner.filename.clone().unwrap_or_default(),
                file: inner,
            }])
        })
        .await
        .map_err(|e| AppError::Repository(format!("subtitle extraction task failed: {e}")))??
    };
    let mut normalized = Vec::new();
    let mut refused = None;
    for (ordinal, candidate) in candidates.into_iter().enumerate() {
        budget.expanded = checked_expanded_size(budget.expanded, candidate.file.content.len())?;
        budget.entries += 1;
        if budget.entries > MAX_ARCHIVE_FILES {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::SubtitleArtifactsContainTooManyFiles,
                "subtitle artifacts contain too many files",
            ));
        }
        let file = Box::pin(normalize_recursive(
            candidate.file,
            context,
            provider,
            passwords,
            depth + 1,
            budget,
        ))
        .await;
        let file = match file {
            Ok(file) => file,
            Err(AppError::ArchiveExtractionFailed { .. }) => {
                tracing::warn!(
                    entry_ordinal = ordinal,
                    "corrupt nested subtitle stream skipped"
                );
                continue;
            }
            // A nested archive without the wanted subtitle says nothing about
            // the members beside it.
            Err(error)
                if matches!(
                    error.validation_reason().and_then(crate::SubtitleReason::parse),
                    Some(
                        crate::SubtitleReason::ArchiveSubtitleNotFound
                            | crate::SubtitleReason::SubtitleArchiveMultipleEquallyRankedSubtitleFiles
                    )
                ) =>
            {
                refused = Some(error);
                continue;
            }
            Err(error) => return Err(error),
        };
        if let Some(file) = file {
            normalized.push((candidate.filename, file));
        }
    }
    if normalized.is_empty() {
        refused.map_or(Ok(None), Err)
    } else {
        select_normalized_candidate(normalized, context).map(Some)
    }
}

async fn normalize_with_archive_plugin(
    file: SubtitleFile,
    archive_type: ArtifactKind,
    format: ArchivePluginFormat,
    client: Arc<dyn ArchiveExtractorClient>,
    passwords: &crate::import::archive_passwords::ArchivePasswordCandidates,
    budget: &mut SubtitleArchiveBudget,
) -> AppResult<Vec<ArchiveCandidate>> {
    let disk = Disk::process();
    let temp_dir = disk.scratch_dir("scry-sa-").await.map_err(|error| {
        AppError::Repository(format!(
            "failed to create subtitle archive scratch dir: {error}"
        ))
    })?;
    let input_name = safe_archive_filename(&file, archive_type);
    let input_path = temp_dir.path().join(input_name);
    disk.write(&input_path, file.content, Replace::Never, Access::Default)
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to write subtitle archive scratch file: {error}"
            ))
        })?;
    let mut candidates = passwords.iter();
    let mut password = None;
    let mut attempt = 0usize;
    let output_dir = loop {
        let remaining_time =
            std::time::Duration::from_hours(1).saturating_sub(budget.execution_time);
        if remaining_time.is_zero() {
            return Err(AppError::archive_extraction_timed_out(
                "subtitle execution budget exhausted",
            ));
        }
        let output_dir = temp_dir.path().join(format!("output-{attempt}"));
        disk.create_dir(&output_dir, Parents::MustExist)
            .await
            .map_err(|_| {
                AppError::Repository("failed to create subtitle archive output directory".into())
            })?;
        let (response, elapsed) = client
            .process_with_budget(
                ArchivePluginProcessRequest {
                    operation: ArchivePluginOperation::ExtractArchive {
                        archive_path: input_path.to_string_lossy().into_owned(),
                        output_dir: output_dir.to_string_lossy().into_owned(),
                        format,
                        password: password.clone(),
                    },
                },
                ArchiveExtractionLimits {
                    max_input_bytes: MAX_ARTIFACT_BYTES as u64,
                    max_output_bytes: MAX_EXPANDED_BYTES.saturating_sub(budget.expanded) as u64,
                    max_entries: MAX_ARCHIVE_FILES.saturating_sub(budget.entries) as u64,
                    max_directories: MAX_ARCHIVE_FILES as u64,
                    max_scratch_bytes: MAX_EXPANDED_BYTES as u64,
                },
                remaining_time,
            )
            .await?;
        budget.execution_time = budget.execution_time.saturating_add(elapsed);
        if format != ArchivePluginFormat::Xz
            && matches!(
                response.status,
                ArchivePluginStatus::PasswordRequired | ArchivePluginStatus::PasswordInvalid
            )
            && let Some(candidate) = candidates.next()
        {
            // This directory belongs exclusively to this rejected attempt.
            // Retaining partial plaintext members would multiply scratch use.
            disk.remove(&output_dir, Remove::Tree).await.map_err(|_| {
                AppError::Repository("failed to clear rejected subtitle extraction output".into())
            })?;
            password = Some(candidate.value().to_string());
            attempt += 1;
            continue;
        }
        handle_subtitle_archive_plugin_response(response)?;
        break output_dir;
    };

    let candidates = tokio::task::spawn_blocking({
        let output_dir = output_dir.clone();
        move || collect_plugin_output_candidates(&output_dir)
    })
    .await
    .map_err(|error| {
        AppError::Repository(format!("subtitle archive candidate task failed: {error}"))
    })??;

    Ok(candidates)
}

fn plugin_subtitle_archive_format(
    file: &SubtitleFile,
) -> Option<(ArtifactKind, ArchivePluginFormat)> {
    match detect_artifact_kind(file) {
        Some(ArtifactKind::Zip) => Some((ArtifactKind::Zip, ArchivePluginFormat::Zip)),
        Some(ArtifactKind::SevenZip) => {
            Some((ArtifactKind::SevenZip, ArchivePluginFormat::SevenZip))
        }
        Some(ArtifactKind::Rar) => Some((ArtifactKind::Rar, ArchivePluginFormat::Rar)),
        Some(ArtifactKind::Xz) => Some((ArtifactKind::Xz, ArchivePluginFormat::Xz)),
        _ => None,
    }
}

fn safe_archive_filename(file: &SubtitleFile, archive_type: ArtifactKind) -> String {
    let extension = match archive_type {
        ArtifactKind::Zip => "zip",
        ArtifactKind::SevenZip => "7z",
        ArtifactKind::Rar => "rar",
        ArtifactKind::Xz => "xz",
        _ => "archive",
    };
    let filename = file
        .filename
        .as_deref()
        .and_then(|name| Path::new(name).file_name())
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("subtitle_archive");
    if Path::new(filename).extension().is_some() {
        filename.to_string()
    } else {
        format!("{filename}.{extension}")
    }
}

fn handle_subtitle_archive_plugin_response(
    response: ArchivePluginProcessResponse,
) -> AppResult<()> {
    match response.status {
        ArchivePluginStatus::Ok => Ok(()),
        ArchivePluginStatus::UnsupportedFormat => Err(AppError::validation_refused(
            crate::SubtitleReason::ArchivePluginDoesNotSupportSubtitleArchiveFormat,
            "archive plugin does not support this subtitle archive format".to_string(),
        )),
        ArchivePluginStatus::PasswordRequired => Err(AppError::ArchivePasswordRequired {
            message: "subtitle archive requires a password".to_string(),
        }),
        ArchivePluginStatus::PasswordInvalid => Err(AppError::ArchivePasswordRequired {
            message: "subtitle archive password is invalid".to_string(),
        }),
        ArchivePluginStatus::Failed => {
            let message = response
                .message
                .or(response.error_code)
                .unwrap_or_else(|| "archive plugin subtitle extraction failed".to_string());
            // The plugin read the archive and rejected it: a malformed
            // archive, not a host I/O failure.
            Err(redact_subtitle_archive_error(
                AppError::ArchiveExtractionFailed { message },
            ))
        }
    }
}

fn finalize_subtitle(mut file: SubtitleFile) -> AppResult<SubtitleFile> {
    let Some(format) = final_subtitle_format(&file) else {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::SubtitleArtifactFormatUnsupported,
            format!(
                "unsupported subtitle artifact format: {}",
                file.filename
                    .as_deref()
                    .filter(|value| !value.is_empty())
                    .unwrap_or(file.format.as_str())
            ),
        ));
    };

    if !file.content.iter().any(|byte| !byte.is_ascii_whitespace()) {
        return Err(AppError::Repository(
            "subtitle download returned empty content".to_string(),
        ));
    }

    file.format = format;
    file.content_type = subtitle_content_type(file.format.as_str()).map(str::to_string);
    Ok(file)
}

fn select_normalized_candidate(
    mut normalized: Vec<(String, SubtitleFile)>,
    context: &SubtitleExtractionContext,
) -> AppResult<SubtitleFile> {
    if normalized.is_empty() {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::ArchiveSubtitleNotFound,
            "subtitle archive did not contain a supported subtitle file".to_string(),
        ));
    }
    if normalized.len() > 1 && context.names_an_episode() {
        normalized = members_for_episode(normalized, context)?;
    }

    normalized.sort_by_key(|(filename, file)| Reverse(candidate_rank(filename, file, context)));

    if normalized.len() > 1 {
        let first = candidate_rank(&normalized[0].0, &normalized[0].1, context);
        let second = candidate_rank(&normalized[1].0, &normalized[1].1, context);
        if first == second {
            return Err(equally_ranked_members(&normalized));
        }
    }

    Ok(normalized.remove(0).1)
}

/// The members that may be the requested episode's subtitle.
///
/// Members that name the episode win. When none does, an archive whose members
/// name different episodes is a pack without this one, and is refused. One
/// whose members all name the same episode numbers it differently and holds
/// variants of one subtitle. When no member names an episode at all, only
/// variants of one subtitle may be left in the requested language: nothing
/// says which of several is the right one.
fn members_for_episode(
    members: Vec<(String, SubtitleFile)>,
    context: &SubtitleExtractionContext,
) -> AppResult<Vec<(String, SubtitleFile)>> {
    let claims: Vec<MemberEpisode> = members
        .iter()
        .map(|(filename, file)| member_episode(filename, file, context))
        .collect();
    if claims
        .iter()
        .any(|claim| matches!(claim, MemberEpisode::Requested(_)))
    {
        return Ok(members
            .into_iter()
            .zip(claims)
            .filter(|(_, claim)| matches!(claim, MemberEpisode::Requested(_)))
            .map(|(member, _)| member)
            .collect());
    }
    if claims
        .iter()
        .any(|claim| matches!(claim, MemberEpisode::Other { .. }))
    {
        let one_episode = matches!(&claims[0], MemberEpisode::Other { numbers, .. } if !numbers.is_empty())
            && claims.iter().all(|claim| *claim == claims[0]);
        if one_episode {
            return Ok(members);
        }
        return Err(AppError::validation_refused(
            crate::SubtitleReason::ArchiveSubtitleNotFound,
            "subtitle archive did not contain a subtitle for the requested episode".to_string(),
        ));
    }

    let in_language = |filename: &str| {
        context
            .language
            .as_deref()
            .is_some_and(|language| filename_matches_language(filename, language))
    };
    let narrow = members.iter().any(|(filename, _)| in_language(filename));
    let members: Vec<_> = members
        .into_iter()
        .filter(|(filename, _)| !narrow || in_language(filename))
        .collect();
    let first = variant_name(&members[0].0);
    if members
        .iter()
        .any(|(filename, _)| variant_name(filename) != first)
    {
        return Err(equally_ranked_members(&members));
    }
    Ok(members)
}

/// A member's name without what tells variants of one subtitle apart: its
/// format, forced and hearing impaired marks, and the stream index in front of
/// a language name.
fn variant_name(filename: &str) -> Vec<String> {
    let stem = Path::new(filename)
        .with_extension("")
        .to_string_lossy()
        .to_ascii_lowercase();
    let (folder, name) = stem.rsplit_once(['/', '\\']).unwrap_or(("", &stem));
    let name = strip_stream_index(name).unwrap_or(name);
    std::iter::once(folder.to_string())
        .chain(split_filename_tokens(name).into_iter().filter(|token| {
            !matches!(
                token.as_str(),
                "forced" | "foreign" | "hi" | "cc" | "sdh" | "hoh" | "full"
            )
        }))
        .collect()
}

/// The language of a name such as `2_English`, where the number is the
/// subtitle's stream in the video it came from and not an episode.
fn strip_stream_index(stem: &str) -> Option<&str> {
    let (index, language) = stem.split_once('_')?;
    let first_word = language.split(|ch: char| !ch.is_alphabetic()).next()?;
    (!index.is_empty()
        && index.chars().all(|ch| ch.is_ascii_digit())
        && first_word.len() > 3
        && crate::media::language::normalize_detected_subtitle_language_code(first_word).is_some())
    .then_some(language)
}

fn equally_ranked_members(members: &[(String, SubtitleFile)]) -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::SubtitleArchiveMultipleEquallyRankedSubtitleFiles,
        format!(
            "subtitle archive has multiple equally ranked subtitle files: {}, {}",
            members[0].0, members[1].0
        ),
    )
}

/// What a member says about the requested episode, from its own name and, for
/// a member that was itself an archive, from the subtitle found inside it. An
/// archive named for another season or episode settles it; otherwise the
/// subtitle's own name is the surer of the two.
fn member_episode(
    filename: &str,
    file: &SubtitleFile,
    context: &SubtitleExtractionContext,
) -> MemberEpisode {
    let claim = named_episode(filename, context);
    if matches!(claim, MemberEpisode::Other { .. }) {
        return claim;
    }
    match file.filename.as_deref() {
        Some(inner) if inner != filename => match named_episode(inner, context) {
            MemberEpisode::Unnamed => claim,
            inner => inner,
        },
        _ => claim,
    }
}

fn named_episode(filename: &str, context: &SubtitleExtractionContext) -> MemberEpisode {
    let path = Path::new(filename);
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return MemberEpisode::Unnamed;
    };
    if strip_stream_index(stem).is_some() {
        return MemberEpisode::Unnamed;
    }
    let parsed = crate::parse_release_metadata(stem).episode;
    let to_numbers = |numbers: &[u32]| -> Vec<i32> {
        numbers
            .iter()
            .filter_map(|number| i32::try_from(*number).ok())
            .collect()
    };
    let parsed_season = parsed
        .as_ref()
        .and_then(|episode| episode.season)
        .and_then(|season| i32::try_from(season).ok());
    let parsed_numbers = parsed
        .as_ref()
        .map(|episode| to_numbers(&episode.episode_numbers))
        .unwrap_or_default();

    if let Some(season) = parsed_season
        && !parsed_numbers.is_empty()
    {
        let names = |number: Option<i32>| number.is_some_and(|it| parsed_numbers.contains(&it));
        if names(context.episode) && context.season.is_none_or(|wanted| wanted == season) {
            return MemberEpisode::Requested(8);
        }
        if names(context.community_episode) && context.community_season == Some(season) {
            return MemberEpisode::Requested(7);
        }
        // Absolute numbers, written as one long first season or continued
        // into the community's season.
        if (season == 1 || context.community_season == Some(season))
            && names(context.absolute_episode)
        {
            return MemberEpisode::Requested(6);
        }
        return MemberEpisode::Other {
            season: Some(season),
            numbers: parsed_numbers,
        };
    }

    // Without a season in the name, the folder may still give one.
    let season = parsed_season.or_else(|| folder_season(path));
    let season_is_wanted = season.is_none_or(|season| {
        context.season.is_none_or(|wanted| wanted == season)
            || context.community_season == Some(season)
    });
    let mut numbers = parsed_numbers;
    if let Some(episode) = parsed.as_ref() {
        numbers.extend(to_numbers(&episode.absolute_episode_numbers));
        numbers.extend(
            episode
                .absolute_episode
                .and_then(|number| i32::try_from(number).ok()),
        );
    }
    if !season_is_wanted {
        return MemberEpisode::Other { season, numbers };
    }

    let score = episode_number_score(&numbers, context);
    if score > 0 {
        return MemberEpisode::Requested(score);
    }
    if !numbers.is_empty() {
        return MemberEpisode::Other { season, numbers };
    }
    // The numbers of an air date are not episode numbers.
    if parsed.is_some_and(|episode| episode.air_date.is_some()) {
        return MemberEpisode::Unnamed;
    }
    // The parser found no episode, so a number that fits is weak evidence and
    // one that does not is no evidence of another episode.
    match episode_number_score(&loose_episode_numbers(stem), context) {
        0 => MemberEpisode::Unnamed,
        score => MemberEpisode::Requested(score),
    }
}

/// A cour archive numbers its members from the cour's own episode 1, so the
/// community number weighs the same as the TVDB one: where they disagree, the
/// absolute number (or a tie, which refuses the archive) decides.
fn episode_number_score(numbers: &[i32], context: &SubtitleExtractionContext) -> i32 {
    let names = |number: Option<i32>| number.is_some_and(|number| numbers.contains(&number));
    2 * i32::from(names(context.episode))
        + 2 * i32::from(names(context.community_episode))
        + i32::from(names(context.absolute_episode))
}

/// The season a member's nearest folder names, such as `Season 2`, `S02` or
/// `Show.S02.1080p.WEB-DL`.
fn folder_season(path: &Path) -> Option<i32> {
    path.parent()?
        .components()
        .rev()
        .filter_map(|component| component.as_os_str().to_str())
        .find_map(|folder| {
            let lower = folder.trim().to_ascii_lowercase();
            lower
                .strip_prefix("season")
                .or_else(|| lower.strip_prefix('s'))
                .and_then(|number| {
                    number
                        .trim_matches(|ch: char| matches!(ch, ' ' | '.' | '_' | '-'))
                        .parse()
                        .ok()
                })
                .or_else(|| {
                    crate::parse_release_metadata(folder)
                        .episode
                        .filter(|episode| !episode.is_multi_season && !episode.is_series_pack)
                        .and_then(|episode| i32::try_from(episode.season?).ok())
                })
        })
}

fn candidate_rank(
    filename: &str,
    file: &SubtitleFile,
    context: &SubtitleExtractionContext,
) -> (i32, i32, i32, usize) {
    let episode_score = match member_episode(filename, file, context) {
        MemberEpisode::Requested(score) => score,
        MemberEpisode::Other { .. } | MemberEpisode::Unnamed => 0,
    };
    let language_score = context
        .language
        .as_deref()
        .is_some_and(|language| filename_matches_language(filename, language))
        as i32;
    let format_score = subtitle_format_rank(file.format.as_str());
    let size_score = file.content.len().min(1024 * 1024);

    (episode_score, language_score, format_score, size_score)
}

/// The tar is read from memory, so every read failure means a malformed
/// archive rather than a host I/O failure.
fn extract_tar_candidates(content: Vec<u8>) -> AppResult<Vec<ArchiveCandidate>> {
    let malformed = |message: String| AppError::ArchiveExtractionFailed { message };
    let mut archive = tar::Archive::new(Cursor::new(content));
    let mut candidates = Vec::new();
    let mut expanded_bytes = 0usize;
    let mut entry_count = 0usize;

    for entry in archive
        .entries()
        .map_err(|error| malformed(format!("invalid tar subtitle archive: {error}")))?
    {
        entry_count += 1;
        if entry_count > MAX_ARCHIVE_FILES {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::SubtitleArchiveContainsTooManyFiles,
                "subtitle archive contains too many files".to_string(),
            ));
        }
        let mut entry = entry
            .map_err(|error| malformed(format!("failed to read tar subtitle entry: {error}")))?;
        let path = entry.path().map_err(|error| {
            malformed(format!("failed to read tar subtitle entry path: {error}"))
        })?;
        let name = path.to_string_lossy().to_string();
        if !is_safe_relative_path(&name) || !is_extractable_subtitle_artifact(&name) {
            continue;
        }
        let content = read_limited_memory(&mut entry)?;
        expanded_bytes = checked_expanded_size(expanded_bytes, content.len())?;
        candidates.push(candidate(name, content));
    }

    Ok(candidates)
}

fn collect_plugin_output_candidates(output_dir: &Path) -> AppResult<Vec<ArchiveCandidate>> {
    let mut candidates = Vec::new();
    let mut expanded_bytes = 0usize;
    let mut entry_count = 0usize;
    let mut stack = vec![output_dir.to_path_buf()];
    let disk = Disk::process();

    while let Some(dir) = stack.pop() {
        for entry in disk.list_blocking(&dir).map_err(|error| {
            AppError::Repository(format!(
                "failed to read archive plugin output directory '{}': {error}",
                dir.display()
            ))
        })? {
            match entry.reading.kind() {
                Some(EntryKind::File) => {}
                Some(EntryKind::Directory) => {
                    stack.push(entry.path);
                    continue;
                }
                // Links and special files are skipped.
                Some(EntryKind::Symlink | EntryKind::Other) => continue,
                None => {
                    return Err(AppError::Repository(
                        "failed to read archive plugin output file type".to_string(),
                    ));
                }
            }

            entry_count += 1;
            if entry_count > MAX_ARCHIVE_FILES {
                return Err(AppError::validation_refused(
                    crate::SubtitleReason::SubtitleArchiveContainsTooManyFiles,
                    "subtitle archive contains too many files".to_string(),
                ));
            }

            let path = entry.path;
            let relative = path.strip_prefix(output_dir).map_err(|_| {
                AppError::validation_refused(
                    crate::SubtitleReason::ArchivePluginOutputEscapedOutputRoot,
                    format!(
                        "archive plugin output escaped output root: {}",
                        path.display()
                    ),
                )
            })?;
            let name = relative.to_string_lossy().to_string();
            if !is_safe_relative_path(&name) || !is_extractable_subtitle_artifact(&name) {
                continue;
            }

            let mut file = disk.open_blocking(&path, Open::read()).map_err(|error| {
                AppError::Repository(format!(
                    "failed to open archive plugin subtitle output '{}': {error}",
                    path.display()
                ))
            })?;
            let content = read_limited(&mut file)?;
            expanded_bytes = checked_expanded_size(expanded_bytes, content.len())?;
            candidates.push(candidate(name, content));
        }
    }

    Ok(candidates)
}

fn candidate(filename: String, content: Vec<u8>) -> ArchiveCandidate {
    let format = extension_for_filename(&filename)
        .or_else(|| detect_subtitle_format_from_content(&content))
        .unwrap_or_else(|| "bin".to_string());
    ArchiveCandidate {
        filename: filename.clone(),
        file: SubtitleFile {
            content,
            format,
            filename: Some(filename),
            content_type: None,
        },
    }
}

fn inner_file_from_parts(
    parent_filename: Option<String>,
    parent_format: String,
    content: Vec<u8>,
    suffix: &str,
) -> SubtitleFile {
    let filename = compressed_tar_alias(parent_filename.as_deref(), suffix).or_else(|| {
        parent_filename
            .as_deref()
            .and_then(|name| strip_extension_suffix(name, suffix))
    });
    let format = filename
        .as_deref()
        .and_then(extension_for_filename)
        .filter(|format| format != "gz" && format != "zst" && format != "xz")
        .unwrap_or(parent_format);
    SubtitleFile {
        content,
        format,
        filename,
        content_type: None,
    }
}

fn detect_artifact_kind(file: &SubtitleFile) -> Option<ArtifactKind> {
    if let Some(filename) = file.filename.as_deref()
        && let Some(kind) = artifact_kind_from_filename(filename)
    {
        return Some(kind);
    }
    if let Some(kind) = artifact_kind_from_content_type(file.content_type.as_deref()) {
        return Some(kind);
    }
    artifact_kind_from_magic(&file.content)
}

fn artifact_kind_from_filename(filename: &str) -> Option<ArtifactKind> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        Some(ArtifactKind::Zip)
    } else if lower.ends_with(".tar") {
        Some(ArtifactKind::Tar)
    } else if lower.ends_with(".7z") {
        Some(ArtifactKind::SevenZip)
    } else if lower.ends_with(".rar") {
        Some(ArtifactKind::Rar)
    } else if lower.ends_with(".gz") || lower.ends_with(".tgz") {
        Some(ArtifactKind::Gzip)
    } else if lower.ends_with(".zst") || lower.ends_with(".tzst") {
        Some(ArtifactKind::Zstd)
    } else if lower.ends_with(".xz") || lower.ends_with(".txz") {
        Some(ArtifactKind::Xz)
    } else {
        None
    }
}

fn artifact_kind_from_content_type(content_type: Option<&str>) -> Option<ArtifactKind> {
    let lower = content_type?.to_ascii_lowercase();
    if lower.contains("zip") {
        Some(ArtifactKind::Zip)
    } else if lower.contains("x-tar") || lower.contains("tar") {
        Some(ArtifactKind::Tar)
    } else if lower.contains("7z") {
        Some(ArtifactKind::SevenZip)
    } else if lower.contains("rar") {
        Some(ArtifactKind::Rar)
    } else if lower.contains("gzip") || lower.contains("x-gzip") {
        Some(ArtifactKind::Gzip)
    } else if lower.contains("zstd") || lower.contains("zst") {
        Some(ArtifactKind::Zstd)
    } else if lower.contains("xz") || lower.contains("lzma") {
        Some(ArtifactKind::Xz)
    } else {
        None
    }
}

fn artifact_kind_from_magic(content: &[u8]) -> Option<ArtifactKind> {
    if content.starts_with(b"PK\x03\x04")
        || content.starts_with(b"PK\x05\x06")
        || content.starts_with(b"PK\x07\x08")
    {
        Some(ArtifactKind::Zip)
    } else if content.starts_with(b"7z\xBC\xAF\x27\x1C") {
        Some(ArtifactKind::SevenZip)
    } else if content.starts_with(b"Rar!\x1A\x07\x00")
        || content.starts_with(b"Rar!\x1A\x07\x01\x00")
    {
        Some(ArtifactKind::Rar)
    } else if content.starts_with(b"\x1F\x8B") {
        Some(ArtifactKind::Gzip)
    } else if content.starts_with(b"\x28\xB5\x2F\xFD") {
        Some(ArtifactKind::Zstd)
    } else if content.starts_with(b"\xFD\x37\x7A\x58\x5A\x00") {
        Some(ArtifactKind::Xz)
    } else if content.len() > 262 && &content[257..262] == b"ustar" {
        Some(ArtifactKind::Tar)
    } else {
        None
    }
}

fn final_subtitle_format(file: &SubtitleFile) -> Option<String> {
    file.filename
        .as_deref()
        .and_then(extension_for_filename)
        .filter(|format| is_supported_subtitle_format(format))
        .or_else(|| {
            is_supported_subtitle_format(&file.format).then(|| normalize_extension(&file.format))
        })
        .or_else(|| detect_subtitle_format_from_content(&file.content))
}

fn detect_subtitle_format_from_content(content: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(content)
        .ok()?
        .trim_start_matches('\u{feff}')
        .trim_start();
    if text.starts_with("WEBVTT") {
        return Some("vtt".to_string());
    }
    if text.starts_with("[Script Info]") || text.contains("\nDialogue:") {
        return Some("ass".to_string());
    }
    if text.contains("-->") {
        return Some("srt".to_string());
    }
    None
}

fn subtitle_format_rank(format: &str) -> i32 {
    match normalize_extension(format).as_str() {
        "ass" => 60,
        "ssa" => 55,
        "srt" => 50,
        "vtt" => 40,
        "sub" => 10,
        "idx" => 5,
        _ => 0,
    }
}

fn subtitle_content_type(format: &str) -> Option<&'static str> {
    match normalize_extension(format).as_str() {
        "srt" => Some("application/x-subrip"),
        "ass" | "ssa" => Some("text/x-ssa"),
        "vtt" => Some("text/vtt"),
        "sub" | "idx" => Some("application/octet-stream"),
        _ => None,
    }
}

fn is_extractable_subtitle_artifact(filename: &str) -> bool {
    extension_for_filename(filename)
        .as_deref()
        .is_some_and(is_supported_subtitle_format)
        || artifact_kind_from_filename(filename).is_some()
}

fn extension_for_filename(filename: &str) -> Option<String> {
    Path::new(filename)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(normalize_extension)
}

fn normalize_extension(extension: &str) -> String {
    extension
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase()
}

fn strip_extension_suffix(filename: &str, suffix: &str) -> Option<String> {
    filename
        .to_ascii_lowercase()
        .ends_with(suffix)
        .then(|| filename[..filename.len() - suffix.len()].to_string())
}

/// The numbers in a name that could be an episode: whole tokens, optionally
/// written `e05`, `ep05` or `episode05`. The parts of a decimal such as the
/// `5.1` in `DDP5.1`, and a codec such as `H.264`, are not episode numbers.
fn loose_episode_numbers(stem: &str) -> Vec<i32> {
    let chars: Vec<char> = stem.to_ascii_lowercase().chars().collect();
    let mut numbers = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        if !chars[start].is_ascii_alphanumeric() {
            start += 1;
            continue;
        }
        let end = chars[start..]
            .iter()
            .position(|ch| !ch.is_ascii_alphanumeric())
            .map_or(chars.len(), |length| start + length);
        let token: String = chars[start..end].iter().collect();
        let after_dot = start >= 2 && chars[start - 1] == '.';
        let before_dot = chars.get(end) == Some(&'.');
        let decimal = (after_dot && chars[start - 2].is_ascii_digit() && end - start == 1)
            || (before_dot
                && chars.get(end + 1).is_some_and(char::is_ascii_digit)
                && !chars.get(end + 2).is_some_and(char::is_ascii_alphanumeric));
        let codec = after_dot
            && matches!(chars[start - 2], 'h' | 'x')
            && !(start >= 3 && chars[start - 3].is_ascii_alphanumeric());
        let digits = ["episode", "ep", "e"]
            .iter()
            .find_map(|prefix| token.strip_prefix(prefix))
            .unwrap_or(&token);
        if !decimal
            && !codec
            && digits.chars().all(|ch| ch.is_ascii_digit())
            && let Ok(number) = digits.parse()
        {
            numbers.push(number);
        }
        start = end;
    }
    numbers
}

fn filename_matches_language(filename: &str, language: &str) -> bool {
    let normalized = language.to_ascii_lowercase();
    let fallback = [normalized.as_str()];
    let aliases: &[&str] = match normalized.as_str() {
        "eng" | "en" => &["eng", "en", "english"],
        "jpn" | "ja" => &["jpn", "ja", "japanese"],
        "spa" | "es" => &["spa", "es", "spanish"],
        "fre" | "fr" => &["fre", "fra", "fr", "french"],
        "ger" | "de" => &["ger", "deu", "de", "german"],
        "ita" | "it" => &["ita", "it", "italian"],
        "por" | "pt" => &["por", "pt", "portuguese"],
        _ => &fallback,
    };
    let tokens = split_filename_tokens(&filename.to_ascii_lowercase());
    aliases
        .iter()
        .any(|alias| tokens.iter().any(|token| token == alias))
}

fn compressed_tar_alias(filename: Option<&str>, suffix: &str) -> Option<String> {
    let filename = filename?;
    match suffix {
        ".gz" => strip_extension_suffix(filename, ".tgz").map(|name| format!("{name}.tar")),
        ".zst" => strip_extension_suffix(filename, ".tzst").map(|name| format!("{name}.tar")),
        ".xz" => strip_extension_suffix(filename, ".txz").map(|name| format!("{name}.tar")),
        _ => None,
    }
}

fn split_filename_tokens(filename: &str) -> Vec<String> {
    filename
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

fn is_safe_relative_path(path: &str) -> bool {
    let path = Path::new(path);
    !path.is_absolute()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

fn read_limited<R: Read>(reader: R) -> AppResult<Vec<u8>> {
    read_limited_with_context(reader, false)
}

fn read_limited_memory<R: Read>(reader: R) -> AppResult<Vec<u8>> {
    read_limited_with_context(reader, true)
}

fn read_limited_with_context<R: Read>(reader: R, in_memory: bool) -> AppResult<Vec<u8>> {
    let mut limited = reader.take((MAX_EXPANDED_BYTES + 1) as u64);
    let mut out = Vec::new();
    limited.read_to_end(&mut out).map_err(|error| {
        if in_memory
            && matches!(
                error.kind(),
                std::io::ErrorKind::InvalidData
                    | std::io::ErrorKind::InvalidInput
                    | std::io::ErrorKind::UnexpectedEof
                    | std::io::ErrorKind::Other
            )
        {
            // In-memory decoders can use Other for malformed stream headers.
            AppError::ArchiveExtractionFailed {
                message: "subtitle stream is corrupt or truncated".into(),
            }
        } else {
            AppError::Repository(format!("failed to read subtitle artifact: {error}"))
        }
    })?;
    ensure_expanded_size(out.len())?;
    Ok(out)
}

fn ensure_expanded_size(size: usize) -> AppResult<()> {
    if size > MAX_EXPANDED_BYTES {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::SubtitleArtifactExpandsBeyondByteLimit,
            format!(
                "subtitle artifact expands beyond the {} byte limit",
                MAX_EXPANDED_BYTES
            ),
        ));
    }
    Ok(())
}

fn checked_expanded_size(current: usize, next: usize) -> AppResult<usize> {
    let total = current.saturating_add(next);
    ensure_expanded_size(total)?;
    Ok(total)
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use std::assert_matches;
    use std::fs;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    const ASS_CONTENT: &[u8] = b"[Script Info]\nTitle: Test\n\n[Events]\nDialogue: 0,0:00:01.00,0:00:02.00,Default,,0,0,0,,Hello\n";
    const SRT_CONTENT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nHello\n";

    #[test]
    fn subtitle_archive_failures_redact_password_bearing_member_names() {
        let response = ArchivePluginProcessResponse {
            status: ArchivePluginStatus::Failed,
            files: vec![],
            replaced_source_paths: vec![],
            processed_recovery_paths: vec![],
            expanded_bytes: None,
            copied_bytes: None,
            staged_bytes: None,
            error_code: None,
            message: Some("failed member{{synthetic-secret}}.srt".into()),
        };
        let error = handle_subtitle_archive_plugin_response(response)
            .unwrap_err()
            .to_string();
        assert!(!error.contains("synthetic-secret"));
        assert!(error.contains("member[redacted].srt"));
        let failed = handle_subtitle_archive_plugin_response(ArchivePluginProcessResponse {
            status: ArchivePluginStatus::Failed,
            files: vec![],
            replaced_source_paths: vec![],
            processed_recovery_paths: vec![],
            expanded_bytes: None,
            copied_bytes: None,
            staged_bytes: None,
            error_code: Some("corrupt_archive".into()),
            message: None,
        });
        assert_matches!(
            failed,
            Err(AppError::ArchiveExtractionFailed { .. }),
            "a plugin that rejects an archive reports a malformed archive"
        );
        let error = redact_subtitle_archive_error(AppError::Validation(
            "unsupported release password=synthetic-secret".into(),
        ))
        .to_string();
        assert!(!error.contains("synthetic-secret"));
    }

    fn subtitle_file(filename: &str, content: Vec<u8>) -> SubtitleFile {
        SubtitleFile {
            content,
            format: extension_for_filename(filename).unwrap_or_else(|| "bin".to_string()),
            filename: Some(filename.to_string()),
            content_type: None,
        }
    }

    fn context() -> SubtitleExtractionContext {
        SubtitleExtractionContext {
            language: Some("eng".to_string()),
            season: Some(1),
            episode: Some(17),
            absolute_episode: Some(17),
            community_season: None,
            community_episode: None,
        }
    }

    fn rank(filename: &str, context: &SubtitleExtractionContext) -> (i32, i32, i32, usize) {
        candidate_rank(
            filename,
            &subtitle_file(filename, SRT_CONTENT.to_vec()),
            context,
        )
    }

    #[test]
    fn second_cour_archive_selects_the_cour_numbered_member() {
        // TVDB files the second cour's first episode as S01E13 (absolute 13);
        // the cour's own archive numbers it 01.
        let context = SubtitleExtractionContext {
            language: Some("eng".to_string()),
            season: Some(1),
            episode: Some(13),
            absolute_episode: Some(13),
            community_season: Some(2),
            community_episode: Some(1),
        };

        assert!(
            rank("[Group] Synthetic Show Part 2 - 01.ass", &context)
                > rank("[Group] Synthetic Show Part 2 - 02.ass", &context)
        );
    }

    #[test]
    fn whole_series_archive_still_prefers_the_tvdb_numbered_member() {
        let context = SubtitleExtractionContext {
            language: Some("eng".to_string()),
            season: Some(1),
            episode: Some(13),
            absolute_episode: Some(13),
            community_season: Some(2),
            community_episode: Some(1),
        };

        assert!(
            rank("[Group] Synthetic Show - 13.ass", &context)
                > rank("[Group] Synthetic Show - 01.ass", &context)
        );
    }

    #[test]
    fn long_entry_archive_matches_three_digit_member_numbers() {
        // TVDB S02E01 is episode 59 of one long community entry.
        let context = SubtitleExtractionContext {
            language: Some("eng".to_string()),
            season: Some(2),
            episode: Some(1),
            absolute_episode: Some(59),
            community_season: Some(1),
            community_episode: Some(59),
        };

        assert!(
            rank("[Group] Synthetic Show - 059.ass", &context)
                > rank("[Group] Synthetic Show - 001.ass", &context)
        );
    }

    fn episode_context(season: i32, episode: i32) -> SubtitleExtractionContext {
        SubtitleExtractionContext {
            language: Some("eng".to_string()),
            season: Some(season),
            episode: Some(episode),
            ..Default::default()
        }
    }

    /// Selects from members that each hold a larger file than the one before,
    /// so a choice made by size alone falls on the last of them.
    fn select(names: &[&str], context: &SubtitleExtractionContext) -> AppResult<String> {
        let members = names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let mut content = SRT_CONTENT.to_vec();
                content.resize(SRT_CONTENT.len() + index, b' ');
                (name.to_string(), subtitle_file(name, content))
            })
            .collect();
        select_normalized_candidate(members, context).map(|file| file.filename.unwrap())
    }

    #[test]
    fn season_pack_audio_channels_are_not_an_episode_number() {
        let names: Vec<String> = (1..=10)
            .map(|episode| {
                format!("Synthetic.Show.S01E{episode:02}.1080p.WEB-DL.DDP5.1.H.264-GRP.srt")
            })
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();

        for episode in [1, 5, 10] {
            assert_eq!(
                select(&names, &episode_context(1, episode)).unwrap(),
                names[episode as usize - 1]
            );
        }
    }

    #[test]
    fn multi_season_pack_selects_the_requested_season() {
        let names = [
            "Synthetic.Show.S01E03.srt",
            "Synthetic.Show.S02E03.srt",
            "Synthetic.Show.S03E03.srt",
        ];
        assert_eq!(select(&names, &episode_context(1, 3)).unwrap(), names[0]);
        assert_eq!(select(&names, &episode_context(2, 3)).unwrap(), names[1]);

        let folders = ["Season 1/03.srt", "Season 2/03.srt", "S03/03.srt"];
        assert_eq!(
            select(&folders, &episode_context(1, 3)).unwrap(),
            folders[0]
        );
        assert_eq!(
            select(&folders, &episode_context(2, 3)).unwrap(),
            folders[1]
        );
    }

    #[test]
    fn a_folder_gives_the_season_of_members_that_name_none() {
        for folders in [
            ["Season 1/03.srt", "Season 2/03.srt"],
            ["S01/03.srt", "S02/03.srt"],
            [
                "Synthetic.Show.S01.1080p.WEB-DL/03.srt",
                "Synthetic.Show.S02.1080p.WEB-DL/03.srt",
            ],
        ] {
            assert_eq!(
                select(&folders, &episode_context(1, 3)).unwrap(),
                folders[0]
            );
            assert_eq!(
                select(&folders, &episode_context(2, 3)).unwrap(),
                folders[1]
            );
        }
    }

    /// The provider matched the episode by id and numbers it differently.
    #[test]
    fn variants_of_one_differently_numbered_episode_are_accepted() {
        let names = [
            "Synthetic.Show.S02E01.eng.srt",
            "Synthetic.Show.S02E01.fre.srt",
        ];
        assert_eq!(select(&names, &episode_context(1, 13)).unwrap(), names[0]);
    }

    #[test]
    fn variants_of_one_unnamed_subtitle_are_not_ambiguous() {
        let context = episode_context(1, 3);
        // The members are passed smallest first; the full subtitle is larger.
        for names in [
            ["English.forced.srt", "English.srt"],
            ["3_English.srt", "2_English.srt"],
        ] {
            assert_eq!(select(&names, &context).unwrap(), names[1]);
        }
    }

    #[test]
    fn a_stream_index_is_not_an_episode_number() {
        let names = ["2_English.srt", "3_French.srt", "4_German.srt"];
        for episode in [2, 3, 9] {
            assert_eq!(
                select(&names, &episode_context(1, episode)).unwrap(),
                names[0]
            );
        }
    }

    #[test]
    fn a_community_season_may_continue_the_absolute_numbers() {
        let context = SubtitleExtractionContext {
            absolute_episode: Some(13),
            community_season: Some(2),
            community_episode: Some(1),
            ..episode_context(2, 1)
        };
        let names = [
            "[Group] Synthetic Show S2 - 13.ass",
            "[Group] Synthetic Show S2 - 14.ass",
        ];
        assert_eq!(select(&names, &context).unwrap(), names[0]);
    }

    #[tokio::test]
    async fn a_nested_season_without_the_episode_does_not_hide_the_one_with_it() {
        fn tar_of(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
            let mut builder = tar::Builder::new(Vec::new());
            for (name, content) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_cksum();
                builder
                    .append_data(&mut header, name, content.as_slice())
                    .unwrap();
            }
            builder.into_inner().unwrap()
        }
        let nested = [1, 2].map(|season| {
            let members = [3, 4].map(|episode| {
                let name = format!("Synthetic.Show.S{season:02}E{episode:02}.srt");
                (name, SRT_CONTENT.to_vec())
            });
            (format!("Synthetic.Show.S{season:02}.tar"), tar_of(&members))
        });
        let outer = tar_of(&nested);
        for (season, expected) in [
            (1, "Synthetic.Show.S01E03.srt"),
            (2, "Synthetic.Show.S02E03.srt"),
        ] {
            let file = normalize_downloaded_subtitle(
                subtitle_file("pack.tar", outer.clone()),
                episode_context(season, 3),
            )
            .await
            .unwrap();
            assert_eq!(file.filename.as_deref(), Some(expected));
        }
        let error =
            normalize_downloaded_subtitle(subtitle_file("pack.tar", outer), episode_context(3, 3))
                .await
                .unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::ArchiveSubtitleNotFound)
        );
    }

    #[test]
    fn pack_without_the_requested_episode_is_refused() {
        for names in [
            ["Synthetic.Show.S01E01.srt", "Synthetic.Show.S01E02.srt"],
            ["Synthetic.Show.S02E03.srt", "Synthetic.Show.S02E04.srt"],
            ["Synthetic.Show.S01E02.srt", "Extras.srt"],
        ] {
            let error = select(&names, &episode_context(1, 3)).unwrap_err();
            assert_eq!(
                error
                    .validation_reason()
                    .and_then(crate::SubtitleReason::parse),
                Some(crate::SubtitleReason::ArchiveSubtitleNotFound),
                "{names:?}"
            );
        }
    }

    #[test]
    fn members_naming_no_episode_are_not_chosen_by_size() {
        let context = episode_context(1, 3);
        let error = select(&["Pilot.srt", "Finale.srt"], &context).unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::SubtitleArchiveMultipleEquallyRankedSubtitleFiles)
        );
        let dated = [
            "Synthetic.Show.2024.02.03.srt",
            "Synthetic.Show.2024.03.03.srt",
        ];
        assert!(select(&dated, &context).is_err(), "a day is not an episode");
        // One subtitle in the requested language, or one in two formats, is
        // not ambiguous.
        assert_eq!(
            select(&["English.srt", "French.srt"], &context).unwrap(),
            "English.srt"
        );
        assert_eq!(
            select(&["subtitle.ass", "subtitle.srt"], &context).unwrap(),
            "subtitle.ass"
        );
    }

    #[test]
    fn season_numbered_members_match_community_and_absolute_numbering() {
        let context = SubtitleExtractionContext {
            language: Some("eng".to_string()),
            season: Some(1),
            episode: Some(13),
            absolute_episode: Some(13),
            community_season: Some(2),
            community_episode: Some(1),
        };
        let names = ["Synthetic Show S02E01.srt", "Synthetic Show S02E02.srt"];
        assert_eq!(select(&names, &context).unwrap(), names[0]);

        let context = SubtitleExtractionContext {
            absolute_episode: Some(28),
            ..episode_context(2, 3)
        };
        let names = ["Synthetic Show S01E28.srt", "Synthetic Show S01E29.srt"];
        assert_eq!(select(&names, &context).unwrap(), names[0]);
    }

    #[test]
    fn loose_numbers_leave_out_decimals_and_codecs() {
        assert_eq!(loose_episode_numbers("Show DDP5.1 H.264 e07"), vec![7]);
        assert_eq!(loose_episode_numbers("AAC2.0"), Vec::<i32>::new());
        assert_eq!(loose_episode_numbers("03.eng"), vec![3]);
        assert_eq!(loose_episode_numbers("show.05.06"), vec![5, 6]);
        assert_eq!(loose_episode_numbers("The.Flash.04"), vec![4]);
        assert_eq!(loose_episode_numbers("Phoenix.12"), vec![12]);
    }

    struct RecordingArchiveClient {
        operation: Arc<Mutex<Option<ArchivePluginOperation>>>,
    }

    struct NestedArchiveClient(Arc<Mutex<Vec<(ArchivePluginFormat, ArchiveExtractionLimits)>>>);

    #[async_trait::async_trait]
    impl ArchiveExtractorClient for NestedArchiveClient {
        async fn process(
            &self,
            _: ArchivePluginProcessRequest,
        ) -> AppResult<ArchivePluginProcessResponse> {
            panic!("subtitle extraction must pass its budget")
        }

        async fn process_with_limits(
            &self,
            request: ArchivePluginProcessRequest,
            limits: ArchiveExtractionLimits,
        ) -> AppResult<ArchivePluginProcessResponse> {
            let ArchivePluginOperation::ExtractArchive {
                output_dir, format, ..
            } = request.operation
            else {
                panic!("expected extraction")
            };
            self.0.lock().unwrap().push((format, limits));
            let (name, bytes): (&str, &[u8]) = if format == ArchivePluginFormat::Zip {
                ("subtitles.rar", b"Rar!\x1a\x07\x00")
            } else {
                ("Show.S01E17.eng.srt", SRT_CONTENT)
            };
            fs::write(Path::new(&output_dir).join(name), bytes).unwrap();
            Ok(ArchivePluginProcessResponse {
                status: ArchivePluginStatus::Ok,
                files: Vec::new(),
                replaced_source_paths: Vec::new(),
                processed_recovery_paths: Vec::new(),
                expanded_bytes: Some(bytes.len() as u64),
                copied_bytes: None,
                staged_bytes: None,
                error_code: None,
                message: None,
            })
        }
    }

    #[tokio::test]
    async fn tar_zip_rar_subtitle_retains_provider_and_shared_budget() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let provider = Arc::new(RecordingArchiveProvider {
            client: Arc::new(NestedArchiveClient(calls.clone())),
            formats: vec![ArchivePluginFormat::Zip, ArchivePluginFormat::Rar],
        });
        let file = SubtitleFile {
            content: tar_with_entry("subtitles.zip", b"PK\x03\x04"),
            format: "tar".into(),
            filename: Some("subtitles.tar".into()),
            content_type: None,
        };
        let result = normalize_downloaded_subtitle_with_archive_provider(
            file,
            SubtitleExtractionContext::default(),
            Some(provider),
        )
        .await
        .unwrap();
        assert_eq!(result.content, SRT_CONTENT);
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0, ArchivePluginFormat::Zip);
        assert_eq!(calls[1].0, ArchivePluginFormat::Rar);
        assert!(calls[1].1.max_output_bytes < calls[0].1.max_output_bytes);
        assert!(calls[1].1.max_entries < calls[0].1.max_entries);
    }

    #[tokio::test]
    async fn nested_archive_preserves_missing_provider_diagnosis() {
        let file = SubtitleFile {
            content: tar_with_entry("subtitles.rar", b"Rar!\x1a\x07\x00"),
            format: "tar".into(),
            filename: Some("subtitles.tar".into()),
            content_type: None,
        };
        let error = normalize_downloaded_subtitle(file, SubtitleExtractionContext::default())
            .await
            .unwrap_err();
        assert_matches!(error, AppError::ArchiveExtractionPluginRequired { .. });
    }

    #[async_trait::async_trait]
    impl ArchiveExtractorClient for RecordingArchiveClient {
        async fn process(
            &self,
            request: ArchivePluginProcessRequest,
        ) -> AppResult<ArchivePluginProcessResponse> {
            let output_dir = match &request.operation {
                ArchivePluginOperation::ExtractArchive { output_dir, .. } => output_dir,
                ArchivePluginOperation::Inspect { .. } => {
                    return Ok(ArchivePluginProcessResponse {
                        status: ArchivePluginStatus::Failed,
                        files: Vec::new(),
                        replaced_source_paths: Vec::new(),
                        processed_recovery_paths: Vec::new(),
                        expanded_bytes: None,
                        copied_bytes: None,
                        staged_bytes: None,
                        error_code: Some("unsupported_operation".to_string()),
                        message: Some("operation does not extract archive files".to_string()),
                    });
                }
            };
            let output_dir = Path::new(output_dir);
            fs::create_dir_all(output_dir).unwrap();
            fs::write(output_dir.join("Show.S01E17.eng.srt"), SRT_CONTENT).unwrap();
            *self.operation.lock().unwrap() = Some(request.operation);
            Ok(ArchivePluginProcessResponse {
                status: ArchivePluginStatus::Ok,
                files: Vec::new(),
                replaced_source_paths: Vec::new(),
                processed_recovery_paths: Vec::new(),
                expanded_bytes: Some(SRT_CONTENT.len() as u64),
                copied_bytes: None,
                staged_bytes: None,
                error_code: None,
                message: None,
            })
        }
    }

    #[tokio::test]
    async fn password_retry_discards_only_owned_rejected_subtitle_output() {
        struct PartialClient(std::sync::Mutex<Option<std::path::PathBuf>>);
        #[async_trait::async_trait]
        impl ArchiveExtractorClient for PartialClient {
            async fn process(
                &self,
                request: ArchivePluginProcessRequest,
            ) -> AppResult<ArchivePluginProcessResponse> {
                let ArchivePluginOperation::ExtractArchive {
                    archive_path,
                    output_dir,
                    password,
                    ..
                } = request.operation
                else {
                    panic!("expected extraction")
                };
                assert!(Path::new(&archive_path).is_file());
                let mut previous = self.0.lock().unwrap();
                if let Some(previous) = previous.as_ref() {
                    assert!(!previous.exists());
                }
                let output = std::path::PathBuf::from(output_dir);
                fs::write(output.join("Show.S01E17.eng.srt"), SRT_CONTENT).unwrap();
                let status = if password.is_none() {
                    *previous = Some(output);
                    ArchivePluginStatus::PasswordRequired
                } else {
                    assert_eq!(password.as_deref(), Some("synthetic-subtitle-key"));
                    ArchivePluginStatus::Ok
                };
                Ok(ArchivePluginProcessResponse {
                    status,
                    files: Vec::new(),
                    replaced_source_paths: Vec::new(),
                    processed_recovery_paths: Vec::new(),
                    expanded_bytes: None,
                    copied_bytes: None,
                    staged_bytes: None,
                    error_code: None,
                    message: None,
                })
            }
        }
        let unrelated = tempfile::tempdir().unwrap();
        let unrelated_file = unrelated.path().join("keep.srt");
        fs::write(&unrelated_file, SRT_CONTENT).unwrap();
        let mut passwords = crate::import::archive_passwords::ArchivePasswordCandidates::default();
        passwords.extend_settings("synthetic-subtitle-key");
        let files = normalize_with_archive_plugin(
            subtitle_file("release.zip", b"synthetic archive".to_vec()),
            ArtifactKind::Zip,
            ArchivePluginFormat::Zip,
            Arc::new(PartialClient(std::sync::Mutex::new(None))),
            &passwords,
            &mut SubtitleArchiveBudget::default(),
        )
        .await
        .unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(fs::read(unrelated_file).unwrap(), SRT_CONTENT);
    }

    struct RecordingArchiveProvider {
        client: Arc<dyn ArchiveExtractorClient>,
        formats: Vec<ArchivePluginFormat>,
    }

    impl ArchiveExtractorPluginProvider for RecordingArchiveProvider {
        fn client_for_format(
            &self,
            format: ArchivePluginFormat,
        ) -> Option<Arc<dyn ArchiveExtractorClient>> {
            self.formats
                .contains(&format)
                .then(|| Arc::clone(&self.client))
        }

        fn available_provider_types(&self) -> Vec<String> {
            vec!["recording".to_string()]
        }
    }

    fn tar_with_entry(name: &str, content: &[u8]) -> Vec<u8> {
        let mut tar = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar);
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_cksum();
            builder.append_data(&mut header, name, content).unwrap();
            builder.finish().unwrap();
        }
        tar
    }

    #[tokio::test]
    async fn raw_subtitle_passes_through() {
        let normalized = normalize_downloaded_subtitle(
            subtitle_file("release.ass", ASS_CONTENT.to_vec()),
            context(),
        )
        .await
        .unwrap();

        assert_eq!(normalized.format, "ass");
        assert_eq!(normalized.content, ASS_CONTENT);
    }

    #[tokio::test]
    async fn gzip_subtitle_decompresses() {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(SRT_CONTENT).unwrap();
        let gz = encoder.finish().unwrap();

        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.srt.gz", gz), context())
                .await
                .unwrap();

        assert_eq!(normalized.format, "srt");
        assert_eq!(normalized.content, SRT_CONTENT);
    }

    #[tokio::test]
    async fn zstd_subtitle_decompresses() {
        let zst = zstd::encode_all(Cursor::new(SRT_CONTENT), 0).unwrap();
        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.srt.zst", zst), context())
                .await
                .unwrap();

        assert_eq!(normalized.format, "srt");
        assert_eq!(normalized.content, SRT_CONTENT);
    }

    #[tokio::test]
    async fn xz_subtitle_requires_archive_plugin() {
        let err = normalize_downloaded_subtitle(
            subtitle_file("release.ass.xz", b"xz".to_vec()),
            context(),
        )
        .await
        .unwrap_err();

        assert_matches!(err, AppError::ArchiveExtractionPluginRequired { .. });
    }

    #[tokio::test]
    async fn xz_subtitle_uses_archive_plugin_when_supported() {
        let operation = Arc::new(Mutex::new(None));
        let client: Arc<dyn ArchiveExtractorClient> = Arc::new(RecordingArchiveClient {
            operation: Arc::clone(&operation),
        });
        let provider: Arc<dyn ArchiveExtractorPluginProvider> =
            Arc::new(RecordingArchiveProvider {
                client,
                formats: vec![ArchivePluginFormat::Xz],
            });

        let normalized = normalize_downloaded_subtitle_with_archive_provider(
            subtitle_file("release.ass.xz", b"xz".to_vec()),
            context(),
            Some(provider),
        )
        .await
        .unwrap();

        assert_eq!(normalized.format, "srt");
        assert_eq!(normalized.content, SRT_CONTENT);
        let recorded = operation.lock().unwrap().clone().unwrap();
        assert_matches!(
            recorded,
            ArchivePluginOperation::ExtractArchive {
                format: ArchivePluginFormat::Xz,
                ..
            }
        );
    }

    #[tokio::test]
    async fn zip_subtitle_requires_archive_plugin() {
        let err =
            normalize_downloaded_subtitle(subtitle_file("release.zip", b"zip".to_vec()), context())
                .await
                .unwrap_err();

        assert_matches!(err, AppError::ArchiveExtractionPluginRequired { .. });
    }

    #[tokio::test]
    async fn sevenz_subtitle_requires_archive_plugin() {
        let err =
            normalize_downloaded_subtitle(subtitle_file("release.7z", b"7z".to_vec()), context())
                .await
                .unwrap_err();

        assert_matches!(err, AppError::ArchiveExtractionPluginRequired { .. });
    }

    #[tokio::test]
    async fn sevenz_subtitle_uses_archive_plugin_when_supported() {
        let operation = Arc::new(Mutex::new(None));
        let client: Arc<dyn ArchiveExtractorClient> = Arc::new(RecordingArchiveClient {
            operation: Arc::clone(&operation),
        });
        let provider: Arc<dyn ArchiveExtractorPluginProvider> =
            Arc::new(RecordingArchiveProvider {
                client,
                formats: vec![ArchivePluginFormat::SevenZip],
            });

        let normalized = normalize_downloaded_subtitle_with_archive_provider(
            subtitle_file("release.7z", b"7z".to_vec()),
            context(),
            Some(provider),
        )
        .await
        .unwrap();

        assert_eq!(normalized.format, "srt");
        assert_eq!(normalized.content, SRT_CONTENT);
        let recorded = operation.lock().unwrap().clone().unwrap();
        assert_matches!(
            recorded,
            ArchivePluginOperation::ExtractArchive {
                format: ArchivePluginFormat::SevenZip,
                ..
            }
        );
    }

    #[tokio::test]
    async fn tar_archive_extracts_subtitle() {
        let tar = tar_with_entry("Show.S01E17.eng.srt", SRT_CONTENT);

        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.tar", tar), context())
                .await
                .unwrap();

        assert_eq!(normalized.format, "srt");
        assert_eq!(normalized.content, SRT_CONTENT);
    }

    #[tokio::test]
    async fn nested_archive_without_subtitles_does_not_hide_supported_sibling() {
        let fonts = tar_with_entry("font.ttf", b"font data");
        let mut outer = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut outer);
            for (name, content) in [
                ("Show.S01E17.eng.srt", SRT_CONTENT),
                ("fonts.tar", fonts.as_slice()),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_cksum();
                builder.append_data(&mut header, name, content).unwrap();
            }
            builder.finish().unwrap();
        }
        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.tar", outer), context())
                .await
                .unwrap();
        assert_eq!(normalized.content, SRT_CONTENT);
        assert!(
            normalize_downloaded_subtitle(subtitle_file("fonts.tar", fonts), context())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn corrupt_nested_subtitle_stream_does_not_hide_supported_sibling() {
        let mut outer = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut outer);
            for (name, content) in [
                ("broken.srt.gz", b"\x1f\x8btruncated".as_slice()),
                ("Show.S01E17.eng.srt", SRT_CONTENT),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_cksum();
                builder.append_data(&mut header, name, content).unwrap();
            }
            builder.finish().unwrap();
        }
        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.tar", outer), context())
                .await
                .unwrap();
        assert_eq!(normalized.content, SRT_CONTENT);
    }

    #[tokio::test]
    async fn malformed_nested_tar_does_not_hide_supported_sibling() {
        let broken = vec![0xFF_u8; 1024];
        let mut outer = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut outer);
            for (name, content) in [
                ("broken.tar", broken.as_slice()),
                ("Show.S01E17.eng.srt", SRT_CONTENT),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_cksum();
                builder.append_data(&mut header, name, content).unwrap();
            }
            builder.finish().unwrap();
        }
        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.tar", outer), context())
                .await
                .unwrap();
        assert_eq!(normalized.content, SRT_CONTENT);

        let alone = normalize_downloaded_subtitle(subtitle_file("broken.tar", broken), context())
            .await
            .unwrap_err();
        assert_matches!(
            alone,
            AppError::ArchiveExtractionFailed { .. },
            "a malformed archive with nothing usable is still an error: {alone}"
        );
    }

    #[tokio::test]
    async fn compressed_tar_archive_extracts_subtitle() {
        let tar = tar_with_entry("Show.S01E17.eng.ass", ASS_CONTENT);
        let zst = zstd::encode_all(Cursor::new(tar), 0).unwrap();

        let normalized =
            normalize_downloaded_subtitle(subtitle_file("release.tar.zst", zst), context())
                .await
                .unwrap();

        assert_eq!(normalized.format, "ass");
        assert_eq!(normalized.content, ASS_CONTENT);
    }

    #[test]
    fn review_regression_tgz_aliases_to_tar_when_unwrapping_gzip() {
        let file = inner_file_from_parts(
            Some("release.tgz".to_string()),
            "gz".to_string(),
            Vec::new(),
            ".gz",
        );

        assert_eq!(file.filename.as_deref(), Some("release.tar"));
        assert_eq!(file.format, "tar");
    }

    #[tokio::test]
    async fn rar_subtitle_requires_archive_plugin() {
        let err =
            normalize_downloaded_subtitle(subtitle_file("release.rar", b"rar".to_vec()), context())
                .await
                .unwrap_err();

        assert_matches!(err, AppError::ArchiveExtractionPluginRequired { .. });
    }
}
