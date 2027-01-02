//! The transcode a lifecycle rule decided for one subject: one transcode job
//! per file of the subject, for the quality profile its evaluation was for.
//!
//! The step only queues jobs. Each job carries the rule's keep or replace
//! choice; placing the output, and replacing the source when the rule said
//! replace, is the job's own work once the output is verified.
//!
//! A file is left out when Scryer made it, by any profile at any revision,
//! when this profile already made an encode of it that was kept beside it,
//! or when it already has a job that has not ended. A person can still
//! queue any of these by hand. An encode Scryer did not run, which a scan
//! found in its original's place, is the library's own file and is queued
//! like any other. Nothing is
//! queued when the subject's quality profile, or a job another rule queued,
//! names the same transcode profile with the other choice for the original:
//! the candidate holds as a conflict instead.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use scryer_domain::{LifecycleCandidate, LifecycleRuleSubjectKind as Scope, Title};

use super::action_execution::execution_reason::ExecutionReason;
use super::scoped_deletion::candidate_deletion_profile;
use crate::transcode_profiles::{
    QualityProfileTranscoding, TranscodeOriginal, TranscodeProfile, TranscodeProfileRepository,
};
use crate::transcoding::jobs::TranscodeJobOrigin;
use crate::transcoding::jobs::refusal::TranscodeReason;
use crate::{AppResult, AppUseCase, JobTriggerSource, TitleMediaFile};

/// The transcode profiles and the quality profiles' transcode choices, as a
/// transcode step reads them.
#[derive(Debug)]
pub(super) struct LifecycleTranscodeProfiles {
    profiles: Vec<TranscodeProfile>,
    transcodings: Vec<QualityProfileTranscoding>,
}

/// [`LifecycleTranscodeProfiles`], read once per execution pass on the first
/// transcode step that needs them. A read that fails is not kept: the next
/// step reads again.
pub(super) type LifecycleTranscodeProfilesOnce =
    Arc<tokio::sync::OnceCell<LifecycleTranscodeProfiles>>;

/// The pass's transcode profiles, read on the first call.
pub(super) async fn pass_transcode_profiles<'a>(
    once: &'a LifecycleTranscodeProfilesOnce,
    repository: &dyn TranscodeProfileRepository,
) -> AppResult<&'a LifecycleTranscodeProfiles> {
    once.get_or_try_init(|| async {
        Ok(LifecycleTranscodeProfiles {
            profiles: repository.list().await?,
            transcodings: repository.list_quality_profile_transcodings().await?,
        })
    })
    .await
}

/// What the selection reads of a job that has not ended.
#[derive(Clone, Copy, Debug)]
pub(super) struct OpenTranscode<'a> {
    pub(super) media_file_id: &'a str,
    pub(super) profile_id: &'a str,
    pub(super) original: Option<TranscodeOriginal>,
}

/// What the step did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LifecycleTranscodeOutcome {
    /// Jobs were queued; the provenance names them.
    Queued(serde_json::Value),
    /// Every file is already produced by the profile or has a job.
    AlreadySatisfied(serde_json::Value),
    /// A file could not be queued: the step holds with the first file's
    /// refusal code, and the provenance names every file. A retry queues
    /// only what has no job yet.
    Refused {
        provenance: serde_json::Value,
        cause: TranscodeReason,
    },
    Held(ExecutionReason),
}

/// The outcome of queuing: held while any file was refused, since a refused
/// file is neither produced nor queued, otherwise queued or satisfied.
pub(super) fn queued_outcome(
    queued_any: bool,
    refused: &[(String, TranscodeReason)],
    provenance: serde_json::Value,
) -> LifecycleTranscodeOutcome {
    if let Some((_, cause)) = refused.first() {
        LifecycleTranscodeOutcome::Refused {
            provenance,
            cause: *cause,
        }
    } else if queued_any {
        LifecycleTranscodeOutcome::Queued(provenance)
    } else {
        LifecycleTranscodeOutcome::AlreadySatisfied(provenance)
    }
}

/// The original-file choice a head makes: replace removes the source once
/// the output is verified and placed, keep never touches it.
pub(super) const fn original_for(replace: bool) -> TranscodeOriginal {
    if replace {
        TranscodeOriginal::Delete
    } else {
        TranscodeOriginal::Keep
    }
}

/// Whether the quality profile the subject is evaluated for names the same
/// transcode profile with the other choice for the original.
pub(super) fn quality_profile_disagrees(
    transcodings: &[QualityProfileTranscoding],
    quality_profile_id: Option<&str>,
    transcode_profile_id: &str,
    original: TranscodeOriginal,
) -> bool {
    let Some(quality_profile_id) = quality_profile_id else {
        return false;
    };
    transcodings.iter().any(|transcoding| {
        crate::settings::runtime::quality_profile_ids_equal(
            &transcoding.quality_profile_id,
            quality_profile_id,
        ) && transcoding.transcode_profile_id == transcode_profile_id
            && transcoding.original != original
    })
}

/// Whether Scryer made `file` from another file, with any profile.
fn made_by_scryer(file: &TitleMediaFile) -> bool {
    file.source.as_deref().is_some_and(|source| {
        matches!(
            source.kind,
            crate::MediaFileSourceKind::Transcode | crate::MediaFileSourceKind::KeptTranscode
        )
    })
}

/// What a kept encode records of the original it was made from, when that
/// original is no longer at the recorded path: its size, and the slot and
/// episode the encode was placed for, which it took from its original.
type RenamedOriginalKey<'a> = (i64, &'a scryer_domain::ProfileSlot, Option<&'a str>);

/// The originals `profile` already made a kept encode of, among `siblings`.
///
/// A record names its original by the recorded path and size together: a
/// file upgraded in place keeps the path, not the size. When no file of the
/// recorded size is at the recorded path, the original was renamed since,
/// and the record stands only for a file with the recorded size in the
/// encode's own slot and episode, whose release identity does not
/// contradict the record's. A record whose original was replaced stands for
/// no file.
struct KeptEncodeOriginals<'a> {
    paths: HashSet<&'a str>,
    renamed: HashMap<RenamedOriginalKey<'a>, Vec<&'a crate::MediaFileSourceFacts>>,
}

impl<'a> KeptEncodeOriginals<'a> {
    fn of(siblings: &'a [TitleMediaFile], profile: &TranscodeProfile) -> Self {
        let size_at: HashMap<&str, i64> = siblings
            .iter()
            .map(|file| (file.file_path.as_str(), file.size_bytes))
            .collect();
        let mut paths = HashSet::new();
        let mut renamed: HashMap<RenamedOriginalKey<'a>, Vec<&'a crate::MediaFileSourceFacts>> =
            HashMap::new();
        for kept in siblings {
            let Some(source) = kept.source.as_deref() else {
                continue;
            };
            if source.kind != crate::MediaFileSourceKind::KeptTranscode
                || source.original_replaced
                || source.transcode_profile_id.as_deref() != Some(profile.id.as_str())
            {
                continue;
            }
            match size_at.get_key_value(source.file_path.as_str()) {
                Some((path, size)) if *size == source.size_bytes => {
                    paths.insert(*path);
                }
                _ => renamed
                    .entry((
                        source.size_bytes,
                        &kept.profile_slot,
                        kept.episode_id.as_deref(),
                    ))
                    .or_default()
                    .push(source),
            }
        }
        Self { paths, renamed }
    }

    /// Whether a kept encode stands for `file`.
    fn stand_for(&self, file: &TitleMediaFile) -> bool {
        if self.paths.contains(file.file_path.as_str()) {
            return true;
        }
        self.renamed
            .get(&(
                file.size_bytes,
                &file.profile_slot,
                file.episode_id.as_deref(),
            ))
            .is_some_and(|records| records.iter().any(|source| same_release(source, file)))
    }
}

/// Whether nothing the record holds of its original's release contradicts
/// `file`: a release hash or scene name both sides hold must agree.
fn same_release(source: &crate::MediaFileSourceFacts, file: &TitleMediaFile) -> bool {
    fn agree(recorded: Option<&str>, now: Option<&str>) -> bool {
        match (recorded, now) {
            (Some(recorded), Some(now)) => recorded == now,
            _ => true,
        }
    }
    agree(source.release_hash.as_deref(), file.release_hash.as_deref())
        && agree(source.scene_name.as_deref(), file.scene_name.as_deref())
}

/// The files to queue, or `Err(())` when an open job of the same transcode
/// profile carries the other choice for the original. `open` is read for
/// `files` once; `siblings` are all the subject's files, whatever their
/// slot, where a kept encode of one of `files` would be.
pub(super) fn files_to_transcode<'a>(
    files: &'a [TitleMediaFile],
    siblings: &[TitleMediaFile],
    profile: &TranscodeProfile,
    original: TranscodeOriginal,
    open: &[OpenTranscode<'_>],
) -> Result<TranscodeSelection<'a>, ()> {
    let open_by_file: HashMap<&str, &OpenTranscode<'_>> =
        open.iter().map(|job| (job.media_file_id, job)).collect();
    let kept = KeptEncodeOriginals::of(siblings, profile);
    let mut selection = TranscodeSelection::default();
    for file in files {
        if made_by_scryer(file) || kept.stand_for(file) {
            selection.already_produced.push(file.id.as_str());
            continue;
        }
        if let Some(job) = open_by_file.get(file.id.as_str()) {
            if job.profile_id == profile.id && job.original.is_some_and(|held| held != original) {
                return Err(());
            }
            selection.already_open.push(file.id.as_str());
            continue;
        }
        selection.queue.push(file);
    }
    Ok(selection)
}

#[derive(Debug, Default)]
pub(super) struct TranscodeSelection<'a> {
    pub(super) queue: Vec<&'a TitleMediaFile>,
    pub(super) already_produced: Vec<&'a str>,
    pub(super) already_open: Vec<&'a str>,
}

impl AppUseCase {
    /// Queue the transcodes `candidate`'s rule decided, with `profile_name`
    /// and the keep or replace choice. The profiles and the quality
    /// profiles' choices are read once per pass, in `profiles`; the
    /// subject's files (with what produced each) and their open jobs once
    /// each; the jobs are written in one transaction.
    pub(super) async fn lifecycle_queue_transcodes(
        &self,
        candidate: &LifecycleCandidate,
        title: &Title,
        quality_profile_id: Option<&str>,
        profile_name: &str,
        replace: bool,
        profiles: &LifecycleTranscodeProfilesOnce,
    ) -> AppResult<LifecycleTranscodeOutcome> {
        // While the host turned transcoding off, the step queues nothing and
        // reads nothing: it holds with that refusal, as a refused file does.
        if self.transcoding_disabled_by_environment() {
            return Ok(LifecycleTranscodeOutcome::Refused {
                provenance: serde_json::json!({
                    "transcode_profile_name": profile_name,
                    "original": original_for(replace).as_str(),
                }),
                cause: crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment.into(),
            });
        }
        let original = original_for(replace);
        let pass_profiles =
            pass_transcode_profiles(profiles, self.services.config.transcode_profiles.as_ref())
                .await?;
        let Some(profile) = pass_profiles
            .profiles
            .iter()
            .find(|profile| profile.name == profile_name)
        else {
            return Ok(LifecycleTranscodeOutcome::Held(
                ExecutionReason::TranscodeProfileUnresolved,
            ));
        };
        if quality_profile_disagrees(
            &pass_profiles.transcodings,
            quality_profile_id,
            &profile.id,
            original,
        ) {
            return Ok(LifecycleTranscodeOutcome::Held(
                ExecutionReason::ActionsConflict,
            ));
        }
        let profile_slot = candidate_deletion_profile(candidate)?;
        let siblings: Vec<TitleMediaFile> =
            if candidate.subject_kind == Scope::Title.as_storage_str() {
                self.services
                    .library
                    .media_files
                    .list_media_files_for_title(&title.id)
                    .await?
            } else {
                let subject = self
                    .lifecycle_resolve_subject_files(
                        &candidate.subject_kind,
                        &candidate.subject_id,
                        title,
                    )
                    .await?;
                if subject.ambiguous_files {
                    return Ok(LifecycleTranscodeOutcome::Held(
                        ExecutionReason::AmbiguousEpisodeFileCoverage,
                    ));
                }
                subject.files
            };
        let files: Vec<TitleMediaFile> = siblings
            .iter()
            .filter(|file| file.profile_slot == profile_slot)
            .cloned()
            .collect();
        let file_ids: Vec<String> = files.iter().map(|file| file.id.clone()).collect();
        let open = self
            .services
            .config
            .transcode_jobs
            .open_choices_for_media_files(&file_ids)
            .await?;
        let open: Vec<OpenTranscode<'_>> = open
            .iter()
            .map(|job| OpenTranscode {
                media_file_id: &job.media_file_id,
                profile_id: &job.profile_id,
                original: job.original,
            })
            .collect();
        let Ok(selection) = files_to_transcode(&files, &siblings, profile, original, &open) else {
            return Ok(LifecycleTranscodeOutcome::Held(
                ExecutionReason::ActionsConflict,
            ));
        };
        let to_queue: Vec<TitleMediaFile> =
            selection.queue.iter().map(|file| (*file).clone()).collect();
        let queued = self
            .queue_rule_transcode_jobs(
                &to_queue,
                profile,
                TranscodeJobOrigin {
                    queued_by: None,
                    original: Some(original),
                    trigger: JobTriggerSource::Rule,
                    trigger_ref_id: Some(candidate.rule_set_id.clone()),
                },
            )
            .await?;
        let provenance = serde_json::json!({
            "transcode_profile_id": profile.id,
            "transcode_profile_revision": profile.revision,
            "original": original.as_str(),
            "queued_media_file_ids": queued.queued,
            "already_produced_media_file_ids": selection.already_produced,
            "unchanged_media_file_ids": queued.unchanged,
            "already_open_media_file_ids": selection
                .already_open
                .iter()
                .copied()
                .chain(queued.already_open.iter().map(String::as_str))
                .collect::<Vec<_>>(),
            "refused": queued
                .refused
                .iter()
                .map(|(file_id, code)| serde_json::json!({"media_file_id": file_id, "code": code.code()}))
                .collect::<Vec<_>>(),
        });
        Ok(queued_outcome(
            !queued.queued.is_empty(),
            &queued.refused,
            provenance,
        ))
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn profile(id: &str, revision: i64) -> TranscodeProfile {
        let at = chrono::Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        TranscodeProfile {
            id: id.to_string(),
            name: format!("Synthetic {id}"),
            kind: crate::transcode_profiles::TranscodeProfileKind::Remux,
            level: None,
            video: None,
            audio: None,
            expert: None,
            revision,
            created_at: at,
            updated_at: at,
        }
    }

    fn file(id: &str) -> TitleMediaFile {
        TitleMediaFile {
            id: id.to_string(),
            ..TitleMediaFile::default()
        }
    }

    fn encoded(id: &str, profile: &str, revision: i64) -> TitleMediaFile {
        let mut source = crate::MediaFileSourceFacts::of(
            &file("f-source"),
            crate::MediaFileSourceKind::Transcode,
        );
        source.transcode_profile_id = Some(profile.to_string());
        source.transcode_profile_revision = Some(revision);
        TitleMediaFile {
            id: id.to_string(),
            source: Some(Box::new(source)),
            ..TitleMediaFile::default()
        }
    }

    fn open_job<'a>(
        file: &'a str,
        profile: &'a str,
        original: Option<TranscodeOriginal>,
    ) -> OpenTranscode<'a> {
        OpenTranscode {
            media_file_id: file,
            profile_id: profile,
            original,
        }
    }

    #[test]
    fn a_file_scryer_made_is_never_queued_by_a_rule() {
        let mut external = file("f-external");
        external.source = Some(Box::new(crate::MediaFileSourceFacts::of(
            &file("f-before"),
            crate::MediaFileSourceKind::ExternalEncode,
        )));
        let files = [
            encoded("f-done", "p-arch", 3),
            encoded("f-old", "p-arch", 2),
            encoded("f-other", "p-small", 3),
            external,
            file("f-new"),
        ];
        let selection = files_to_transcode(
            &files,
            &files,
            &profile("p-arch", 3),
            TranscodeOriginal::Keep,
            &[],
        )
        .unwrap();
        let queued: Vec<&str> = selection
            .queue
            .iter()
            .map(|file| file.id.as_str())
            .collect();
        assert_eq!(queued, ["f-external", "f-new"]);
        assert_eq!(selection.already_produced, ["f-done", "f-old", "f-other"]);
    }

    fn sized(id: &str, path: &str, size: i64) -> TitleMediaFile {
        TitleMediaFile {
            id: id.to_string(),
            file_path: path.to_string(),
            size_bytes: size,
            ..TitleMediaFile::default()
        }
    }

    /// A kept encode `profile` made of `original` as it was then.
    fn kept_of(id: &str, original: &TitleMediaFile, profile: &str) -> TitleMediaFile {
        let mut source =
            crate::MediaFileSourceFacts::of(original, crate::MediaFileSourceKind::KeptTranscode);
        source.transcode_profile_id = Some(profile.to_string());
        source.transcode_profile_revision = Some(1);
        TitleMediaFile {
            id: id.to_string(),
            file_path: format!("/synthetic/{id}.enc.mkv"),
            size_bytes: 1_000,
            source: Some(Box::new(source)),
            ..TitleMediaFile::default()
        }
    }

    #[test]
    fn an_original_with_a_kept_encode_of_the_profile_is_not_queued_again() {
        let kept = sized("f-kept", "/synthetic/kept.mkv", 7_000);
        let renamed = sized("f-renamed", "/synthetic/renamed.mkv", 8_000);
        let other = sized("f-other", "/synthetic/other.mkv", 9_000);
        let fresh = sized("f-fresh", "/synthetic/fresh.mkv", 10_000);
        let mut renamed_before = renamed.clone();
        renamed_before.file_path = "/synthetic/renamed-before.mkv".to_string();
        let originals = [kept.clone(), renamed.clone(), other.clone(), fresh];
        let mut siblings = originals.to_vec();
        siblings.push(kept_of("e-kept", &kept, "p-arch"));
        siblings.push(kept_of("e-renamed", &renamed_before, "p-arch"));
        siblings.push(kept_of("e-other", &other, "p-small"));
        // The profile was edited since: its revision moved on.
        let selection = files_to_transcode(
            &originals,
            &siblings,
            &profile("p-arch", 4),
            TranscodeOriginal::Keep,
            &[],
        )
        .unwrap();
        let queued: Vec<&str> = selection
            .queue
            .iter()
            .map(|file| file.id.as_str())
            .collect();
        assert_eq!(queued, ["f-other", "f-fresh"]);
        assert_eq!(selection.already_produced, ["f-kept", "f-renamed"]);
    }

    /// A kept encode stands for the file of its recorded size: at its
    /// recorded path when one is there, by size alone only when none is.
    #[test]
    fn a_kept_encode_stands_only_for_the_original_it_was_made_of() {
        // Upgraded in place: the path stayed, the size did not.
        let upgraded = sized("f-upgraded", "/synthetic/upgraded.mkv", 12_000);
        let upgraded_before = sized("f-upgraded", "/synthetic/upgraded.mkv", 7_000);
        let unchanged = sized("f-unchanged", "/synthetic/unchanged.mkv", 8_000);
        // Another file of the title with the unchanged original's size.
        let same_size = sized("f-same-size", "/synthetic/same-size.mkv", 8_000);
        let renamed = sized("f-renamed", "/synthetic/renamed.mkv", 9_000);
        let renamed_before = sized("f-renamed", "/synthetic/renamed-before.mkv", 9_000);
        // A record whose original was replaced names no file, even by size.
        let gone = sized("f-gone", "/synthetic/gone.mkv", 11_000);
        let mut replaced = kept_of("e-replaced", &gone, "p-arch");
        replaced.source.as_mut().unwrap().original_replaced = true;
        let gone_size = sized("f-gone-size", "/synthetic/gone-size.mkv", 11_000);
        let originals = [upgraded, unchanged.clone(), same_size, renamed, gone_size];
        let mut siblings = originals.to_vec();
        siblings.push(kept_of("e-upgraded", &upgraded_before, "p-arch"));
        siblings.push(kept_of("e-unchanged", &unchanged, "p-arch"));
        siblings.push(kept_of("e-renamed", &renamed_before, "p-arch"));
        siblings.push(replaced);
        let selection = files_to_transcode(
            &originals,
            &siblings,
            &profile("p-arch", 1),
            TranscodeOriginal::Keep,
            &[],
        )
        .unwrap();
        let queued: Vec<&str> = selection
            .queue
            .iter()
            .map(|file| file.id.as_str())
            .collect();
        assert_eq!(queued, ["f-upgraded", "f-same-size", "f-gone-size"]);
        assert_eq!(selection.already_produced, ["f-unchanged", "f-renamed"]);
    }

    /// A kept encode whose original was renamed stands only for a file of
    /// its slot and episode whose release does not contradict its record,
    /// never for any file of the recorded size.
    #[test]
    fn a_renamed_original_is_matched_by_more_than_its_size() {
        let episode = |mut file: TitleMediaFile, id: &str| {
            file.episode_id = Some(id.to_string());
            file
        };
        let mut renamed_before = episode(
            sized("f-renamed", "/synthetic/renamed-before.mkv", 9_000),
            "ep-1",
        );
        renamed_before.release_hash = Some("hash-one".to_string());
        let mut renamed = renamed_before.clone();
        renamed.file_path = "/synthetic/renamed.mkv".to_string();
        let mut kept = kept_of("e-renamed", &renamed_before, "p-arch");
        kept.episode_id = Some("ep-1".to_string());
        // Same size: another episode, another slot of the same episode, and
        // another release of the same episode in the same slot.
        let other_episode = episode(sized("f-ep-2", "/synthetic/ep-2.mkv", 9_000), "ep-2");
        let mut other_slot = episode(sized("f-slot", "/synthetic/slot.mkv", 9_000), "ep-1");
        other_slot.profile_slot =
            scryer_domain::ProfileSlot::from_stored("synthetic-slot".to_string());
        let mut other_release =
            episode(sized("f-release", "/synthetic/release.mkv", 9_000), "ep-1");
        other_release.release_hash = Some("hash-two".to_string());
        let originals = [renamed, other_episode, other_slot, other_release];
        let mut siblings = originals.to_vec();
        siblings.push(kept);
        let selection = files_to_transcode(
            &originals,
            &siblings,
            &profile("p-arch", 1),
            TranscodeOriginal::Keep,
            &[],
        )
        .unwrap();
        let queued: Vec<&str> = selection
            .queue
            .iter()
            .map(|file| file.id.as_str())
            .collect();
        assert_eq!(queued, ["f-ep-2", "f-slot", "f-release"]);
        assert_eq!(selection.already_produced, ["f-renamed"]);
    }

    #[test]
    fn an_agreeing_open_job_is_the_one_job_and_a_disagreeing_one_holds() {
        let files = [file("f-a"), file("f-b")];
        let agreeing = [open_job("f-a", "p-arch", Some(TranscodeOriginal::Delete))];
        let selection = files_to_transcode(
            &files,
            &files,
            &profile("p-arch", 1),
            TranscodeOriginal::Delete,
            &agreeing,
        )
        .unwrap();
        assert_eq!(selection.already_open, ["f-a"]);
        assert_eq!(selection.queue.len(), 1);

        let disagreeing = [open_job("f-a", "p-arch", Some(TranscodeOriginal::Keep))];
        assert!(
            files_to_transcode(
                &files,
                &files,
                &profile("p-arch", 1),
                TranscodeOriginal::Delete,
                &disagreeing,
            )
            .is_err()
        );
        // A job of another profile, or one queued by hand without a choice,
        // only leaves its file out.
        let unrelated = [
            open_job("f-a", "p-small", Some(TranscodeOriginal::Keep)),
            open_job("f-b", "p-arch", None),
        ];
        let selection = files_to_transcode(
            &files,
            &files,
            &profile("p-arch", 1),
            TranscodeOriginal::Delete,
            &unrelated,
        )
        .unwrap();
        assert!(selection.queue.is_empty());
        assert_eq!(selection.already_open, ["f-a", "f-b"]);
    }

    #[test]
    fn the_quality_profile_disagrees_only_on_the_same_profile_with_the_other_choice() {
        let transcodings = [QualityProfileTranscoding {
            quality_profile_id: "qp-main".to_string(),
            transcode_profile_id: "p-arch".to_string(),
            original: TranscodeOriginal::Keep,
        }];
        let disagrees = |qp: Option<&str>, profile: &str, original| {
            quality_profile_disagrees(&transcodings, qp, profile, original)
        };
        assert!(disagrees(
            Some("qp-main"),
            "p-arch",
            TranscodeOriginal::Delete
        ));
        assert!(!disagrees(
            Some("qp-main"),
            "p-arch",
            TranscodeOriginal::Keep
        ));
        assert!(!disagrees(
            Some("qp-main"),
            "p-small",
            TranscodeOriginal::Delete
        ));
        assert!(!disagrees(
            Some("qp-other"),
            "p-arch",
            TranscodeOriginal::Delete
        ));
        assert!(!disagrees(None, "p-arch", TranscodeOriginal::Delete));
    }

    #[test]
    fn a_refused_file_holds_the_step_and_nothing_else_does() {
        use crate::transcoding::jobs::refusal::JobReason;
        let provenance = serde_json::json!({"synthetic": true});
        let refused = [
            ("f-a".to_string(), JobReason::QueueFull.into()),
            ("f-b".to_string(), JobReason::SourceNotAnalyzed.into()),
        ];
        // Every file refused, or some queued and one refused: held, with
        // the first refusal's code.
        for queued_any in [false, true] {
            assert_eq!(
                queued_outcome(queued_any, &refused, provenance.clone()),
                LifecycleTranscodeOutcome::Refused {
                    provenance: provenance.clone(),
                    cause: JobReason::QueueFull.into(),
                }
            );
        }
        assert_eq!(
            queued_outcome(true, &[], provenance.clone()),
            LifecycleTranscodeOutcome::Queued(provenance.clone())
        );
        // Nothing to queue and nothing refused: every file is produced or
        // has a job.
        assert_eq!(
            queued_outcome(false, &[], provenance.clone()),
            LifecycleTranscodeOutcome::AlreadySatisfied(provenance)
        );
    }

    /// The in-memory profiles, counting the reads a transcode step makes.
    #[derive(Default)]
    struct CountingProfiles {
        inner: crate::transcode_profiles::InMemoryTranscodeProfileRepository,
        lists: std::sync::atomic::AtomicUsize,
        transcoding_lists: std::sync::atomic::AtomicUsize,
        /// Makes the next read of the profiles fail.
        fail_next: std::sync::atomic::AtomicBool,
    }

    #[async_trait::async_trait]
    impl TranscodeProfileRepository for CountingProfiles {
        async fn list(&self) -> AppResult<Vec<TranscodeProfile>> {
            self.lists.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if self
                .fail_next
                .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                return Err(crate::AppError::Repository("synthetic".into()));
            }
            self.inner.list().await
        }
        async fn get(&self, id: &str) -> AppResult<Option<TranscodeProfile>> {
            self.inner.get(id).await
        }
        async fn create(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile> {
            self.inner.create(profile).await
        }
        async fn update(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile> {
            self.inner.update(profile).await
        }
        async fn delete(&self, id: &str) -> AppResult<()> {
            self.inner.delete(id).await
        }
        async fn list_quality_profile_transcodings(
            &self,
        ) -> AppResult<Vec<QualityProfileTranscoding>> {
            self.transcoding_lists
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.inner.list_quality_profile_transcodings().await
        }
        async fn set_quality_profile_transcoding(
            &self,
            transcoding: QualityProfileTranscoding,
        ) -> AppResult<()> {
            self.inner
                .set_quality_profile_transcoding(transcoding)
                .await
        }
        async fn clear_quality_profile_transcoding(
            &self,
            quality_profile_id: &str,
        ) -> AppResult<()> {
            self.inner
                .clear_quality_profile_transcoding(quality_profile_id)
                .await
        }
    }

    #[tokio::test]
    async fn a_pass_reads_the_transcode_profiles_once_for_every_step() {
        let repository = CountingProfiles::default();
        repository
            .create(profile("p-arch", 3))
            .await
            .expect("created");
        let once = LifecycleTranscodeProfilesOnce::default();
        // A failed read is not kept: the next step reads again.
        repository
            .fail_next
            .store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(pass_transcode_profiles(&once, &repository).await.is_err());
        assert!(once.get().is_none());
        assert_eq!(
            repository.lists.load(std::sync::atomic::Ordering::SeqCst),
            1
        );
        for _ in 0..3 {
            let read = pass_transcode_profiles(&once, &repository)
                .await
                .expect("read");
            assert_eq!(read.profiles.len(), 1);
            assert_eq!(read.profiles[0].id, "p-arch");
            assert!(read.transcodings.is_empty());
        }
        assert_eq!(
            repository.lists.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "the failed read and the one kept"
        );
        assert_eq!(
            repository
                .transcoding_lists
                .load(std::sync::atomic::Ordering::SeqCst),
            1
        );
        // The next pass reads again.
        pass_transcode_profiles(&LifecycleTranscodeProfilesOnce::default(), &repository)
            .await
            .expect("read");
        assert_eq!(
            repository.lists.load(std::sync::atomic::Ordering::SeqCst),
            3
        );
    }

    #[tokio::test]
    async fn a_step_on_a_disabled_instance_queues_nothing_and_reads_nothing() {
        use crate::transcoding::jobs::TranscodeJobRepository;
        let (app, _) = crate::lib_tests::bootstrap();
        let jobs = std::sync::Arc::new(
            crate::transcoding::jobs::InMemoryTranscodeJobRepository::default(),
        );
        let app = app.with_test_overrides(|services| {
            services.with_transcoding_disabled_by_environment(true)
        });
        let mut app = app;
        app.services.config.transcode_jobs = jobs.clone();
        let repository = std::sync::Arc::new(CountingProfiles::default());
        repository
            .create(profile("p-arch", 3))
            .await
            .expect("created");
        app.services.config.transcode_profiles = repository.clone();
        let now = chrono::Utc::now();
        let candidate = LifecycleCandidate {
            id: "candidate-synthetic".to_string(),
            rule_set_id: "rule-synthetic".to_string(),
            revision_number: 1,
            source_content_hash: "hash".to_string(),
            title_id: "title-synthetic".to_string(),
            library_id: "library-synthetic".to_string(),
            facet: "movie".to_string(),
            subject_kind: Scope::Title.as_storage_str().to_string(),
            subject_id: "title-synthetic".to_string(),
            profile_slot: String::new(),
            match_generation: 1,
            state: scryer_domain::LifecycleCandidateState::Due,
            state_reason: "due".to_string(),
            state_cause_code: None,
            reason_codes: vec![],
            action_kind: "sequence".to_string(),
            decided_actions_json: None,
            actions_conflict: None,
            grace_days: 0,
            first_matched_at: now,
            last_matched_at: now,
            due_at: now,
            last_evaluated_at: now,
            held_since: None,
            action_attempts: 0,
            created_at: now,
            updated_at: now,
        };
        let title = crate::lib_tests::make_due_hydration_title(
            "title-synthetic",
            scryer_domain::MediaFacet::Movie,
            1,
        );
        let outcome = app
            .lifecycle_queue_transcodes(
                &candidate,
                &title,
                None,
                "Synthetic p-arch",
                true,
                &LifecycleTranscodeProfilesOnce::default(),
            )
            .await
            .expect("the step answers");
        match outcome {
            LifecycleTranscodeOutcome::Refused { cause, .. } => assert_eq!(
                cause,
                crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment.into()
            ),
            other => panic!("expected a refusal, got {other:?}"),
        }
        assert_eq!(
            repository.lists.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "no profile is read"
        );
        assert!(
            jobs.list_open(10).await.expect("open jobs").is_empty(),
            "no job is queued"
        );
    }

    #[test]
    fn replace_removes_the_original_and_keep_never_does() {
        assert_eq!(original_for(true), TranscodeOriginal::Delete);
        assert_eq!(original_for(false), TranscodeOriginal::Keep);
    }
}
