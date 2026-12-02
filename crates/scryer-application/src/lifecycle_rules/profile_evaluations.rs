//! How a title is evaluated when it keeps files under more than one quality
//! profile.
//!
//! A title with its main quality profile alone is evaluated once, exactly as
//! it always was. A title with added quality profiles is evaluated once for
//! the whole title, over every file, deciding only the actions that act on
//! the whole title, and once for each of its quality profiles, over that
//! profile's files alone, deciding only the actions that act per profile
//! (deleting files, searching, changing the quality profile, fetching
//! subtitles).

use std::borrow::Cow;
use std::collections::HashMap;

use scryer_domain::{EffectiveProfileSlot, LifecycleEvaluationKey, ProfileSlot};
use scryer_rules::lifecycle::{LifecycleEvaluationKind, LifecycleQualityProfileDoc};
use scryer_rules::lifecycle_actions::LifecycleActions;

use crate::types::TitleMediaFile;
use crate::{AppResult, AppUseCase};

impl AppUseCase {
    /// Every quality profile's name by id, read once per pass so a rule can
    /// tell an evaluation's profile by name.
    pub(crate) async fn lifecycle_quality_profile_names(
        &self,
    ) -> AppResult<HashMap<String, String>> {
        Ok(self
            .load_quality_profiles()
            .await?
            .into_iter()
            .map(|profile| (profile.id, profile.name))
            .collect())
    }

    /// The title's evaluation stored under `key`, as the title stands now,
    /// or `None` when it no longer has that evaluation. The title's quality
    /// profiles are read only when some library adds one, or when the key is
    /// not the main one.
    pub(crate) async fn lifecycle_title_evaluation_now(
        &self,
        title: &scryer_domain::Title,
        key: &str,
        names: &HashMap<String, String>,
    ) -> AppResult<Option<LifecycleTitleEvaluation>> {
        let key = LifecycleEvaluationKey::from_stored(key);
        let effective = if key == LifecycleEvaluationKey::main()
            && self.added_profile_keys().await?.is_empty()
        {
            None
        } else {
            self.services
                .library
                .quality_profile_slots
                .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
                .await?
                .remove(&title.id)
        };
        Ok(title_evaluations(&title.tags, effective.as_deref(), names)
            .into_iter()
            .find(|evaluation| evaluation.key == key))
    }

    /// Whether `profile` is one of the title's added quality profiles now.
    pub(crate) async fn lifecycle_added_profile_is_effective(
        &self,
        title_id: &str,
        profile: &ProfileSlot,
    ) -> AppResult<Option<String>> {
        Ok(self
            .services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(&[title_id.to_string()])
            .await?
            .remove(title_id)
            .unwrap_or_default()
            .into_iter()
            .find_map(|slot| match slot {
                EffectiveProfileSlot::Added {
                    profile_slot,
                    quality_profile_id,
                    ..
                } if profile_slot == *profile => Some(quality_profile_id),
                _ => None,
            }))
    }

    /// Whether the title has `profile` switched off: its library still adds
    /// that quality profile and the title's own choice for it is off. A
    /// profile the title merely does not keep for another reason (its
    /// library dropped it, or another of its profiles uses the same quality
    /// profile) is not switched off.
    pub(crate) async fn lifecycle_added_profile_switched_off(
        &self,
        title: &scryer_domain::Title,
        profile: &ProfileSlot,
    ) -> AppResult<bool> {
        let slots = &self.services.library.quality_profile_slots;
        let library_adds = slots
            .list_library_profile_slots(&title.library_id)
            .await?
            .iter()
            .any(|slot| slot.profile_slot == *profile);
        if !library_adds {
            return Ok(false);
        }
        Ok(slots
            .list_title_profile_slot_overrides(&title.id)
            .await?
            .iter()
            .any(|choice| choice.profile_slot == *profile && !choice.enabled))
    }

    /// The evaluation of an added quality profile that the candidate's own
    /// completed step switched off for the title, as it stood before the
    /// switch, so the steps after it are judged on the profile they act for.
    /// `None` unless such a step completed and the title still has that
    /// profile switched off.
    pub(crate) async fn lifecycle_switched_off_profile_evaluation(
        &self,
        candidate: &scryer_domain::LifecycleCandidate,
        title: &scryer_domain::Title,
        completed_steps: &[scryer_domain::LifecycleActionStepRun],
        names: &HashMap<String, String>,
    ) -> AppResult<Option<LifecycleTitleEvaluation>> {
        let Some(profile) = ProfileSlot::parse_added(&candidate.profile_slot) else {
            return Ok(None);
        };
        let Some(quality_profile_id) = completed_steps
            .iter()
            .find_map(|run| own_profile_switch_off(run, &profile))
        else {
            return Ok(None);
        };
        if !self
            .lifecycle_added_profile_switched_off(title, &profile)
            .await?
        {
            return Ok(None);
        }
        Ok(Some(added_quality_profile_evaluation(
            profile,
            &quality_profile_id,
            names,
        )))
    }
}

/// The quality profile id a completed step recorded when it switched
/// `profile` off for its title, or `None` when `run` is not such a step.
pub(crate) fn own_profile_switch_off(
    run: &scryer_domain::LifecycleActionStepRun,
    profile: &ProfileSlot,
) -> Option<String> {
    if run.step_kind != crate::lifecycle_rules::LifecycleActionStepKind::Unmonitor.as_wire_str()
        || !run.state.is_completion_success()
    {
        return None;
    }
    let provenance = serde_json::from_str::<serde_json::Value>(&run.provenance_json).ok()?;
    if provenance
        .get("profile_switched_off")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        return None;
    }
    let before = serde_json::from_str::<serde_json::Value>(&run.before_state_json).ok()?;
    if before
        .get("profile_slot")
        .and_then(serde_json::Value::as_str)
        != Some(profile.as_str())
    {
        return None;
    }
    before
        .get("quality_profile_id")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

/// Which actions an evaluation may decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LifecycleEvaluationHeads {
    /// Every action: the single evaluation of a title with one quality
    /// profile.
    All,
    /// The actions that act on the whole title.
    WholeTitle,
    /// The actions that act on one quality profile's files.
    QualityProfile,
}

/// One evaluation of a title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LifecycleTitleEvaluation {
    /// The key its candidates are stored under.
    pub(crate) key: LifecycleEvaluationKey,
    pub(crate) heads: LifecycleEvaluationHeads,
    /// The files it sees: every file of the title, or one profile's.
    pub(crate) files: Option<ProfileSlot>,
    /// What the rule reads as `input.quality_profile`.
    pub(crate) quality_profile: LifecycleQualityProfileDoc,
}

impl LifecycleTitleEvaluation {
    /// The single evaluation of a title with only its main quality profile.
    pub(crate) fn only(main: LifecycleQualityProfileDoc) -> Self {
        Self {
            key: LifecycleEvaluationKey::main(),
            heads: LifecycleEvaluationHeads::All,
            files: None,
            quality_profile: main,
        }
    }

    /// The key as candidates, runs and memberships store it.
    pub(crate) fn stored_key(&self) -> &str {
        self.key.as_stored()
    }

    /// Whether this evaluation sees `file`.
    pub(crate) fn sees(&self, file: &TitleMediaFile) -> bool {
        self.files
            .as_ref()
            .is_none_or(|profile| file.profile_slot == *profile)
    }

    /// The files of `files` this evaluation sees, borrowed when it sees all.
    pub(crate) fn files_of<'a>(&self, files: &'a [TitleMediaFile]) -> Cow<'a, [TitleMediaFile]> {
        if self.files.is_none() {
            Cow::Borrowed(files)
        } else {
            Cow::Owned(
                files
                    .iter()
                    .filter(|file| self.sees(file))
                    .cloned()
                    .collect(),
            )
        }
    }

    /// Keep only the actions this evaluation may decide.
    pub(crate) fn retain_heads(&self, actions: &mut LifecycleActions) {
        match self.heads {
            LifecycleEvaluationHeads::All => {}
            LifecycleEvaluationHeads::WholeTitle => actions.retain_whole_title(),
            LifecycleEvaluationHeads::QualityProfile => actions.retain_per_quality_profile(),
        }
    }

    /// Whether the rule declares an action this evaluation may decide. An
    /// evaluation that could decide nothing the rule declares is skipped.
    pub(crate) fn may_decide(
        &self,
        declared: &super::declared_actions::LifecycleDeclaredActions,
    ) -> bool {
        match self.heads {
            LifecycleEvaluationHeads::All => true,
            LifecycleEvaluationHeads::WholeTitle => declared
                .heads
                .iter()
                .any(|head| !head.acts_per_quality_profile()),
            LifecycleEvaluationHeads::QualityProfile => declared
                .heads
                .iter()
                .any(|head| head.acts_per_quality_profile()),
        }
    }
}

/// The main quality profile as an evaluation describes it: the profile the
/// title names, the same value as `facts.quality_profile_id`.
pub(crate) fn main_quality_profile_doc(
    title_tags: &[String],
    names: &HashMap<String, String>,
    evaluation: LifecycleEvaluationKind,
) -> LifecycleQualityProfileDoc {
    let id = super::facts::title_quality_profile_id(title_tags);
    LifecycleQualityProfileDoc {
        name: id.as_ref().and_then(|id| names.get(id).cloned()),
        id,
        main: true,
        evaluation,
    }
}

/// An added quality profile as its evaluation describes it.
pub(crate) fn added_quality_profile_evaluation(
    profile_slot: ProfileSlot,
    quality_profile_id: &str,
    names: &HashMap<String, String>,
) -> LifecycleTitleEvaluation {
    LifecycleTitleEvaluation {
        key: LifecycleEvaluationKey::Profile(profile_slot.clone()),
        heads: LifecycleEvaluationHeads::QualityProfile,
        files: Some(profile_slot),
        quality_profile: LifecycleQualityProfileDoc {
            id: Some(quality_profile_id.to_string()),
            name: names.get(quality_profile_id).cloned(),
            main: false,
            evaluation: LifecycleEvaluationKind::QualityProfile,
        },
    }
}

/// A title's evaluations. `effective` is the title's quality profiles as the
/// resolver reads them; `None`, or the main profile alone, is a title with
/// one evaluation.
pub(crate) fn title_evaluations(
    title_tags: &[String],
    effective: Option<&[EffectiveProfileSlot]>,
    names: &HashMap<String, String>,
) -> Vec<LifecycleTitleEvaluation> {
    let added: Vec<(&ProfileSlot, &str)> = effective
        .unwrap_or_default()
        .iter()
        .filter_map(|slot| match slot {
            EffectiveProfileSlot::Added {
                profile_slot,
                quality_profile_id,
                ..
            } => Some((profile_slot, quality_profile_id.as_str())),
            EffectiveProfileSlot::Main => None,
        })
        .collect();
    if added.is_empty() {
        return vec![LifecycleTitleEvaluation::only(main_quality_profile_doc(
            title_tags,
            names,
            LifecycleEvaluationKind::Title,
        ))];
    }
    let mut evaluations = Vec::with_capacity(added.len() + 2);
    evaluations.push(LifecycleTitleEvaluation {
        key: LifecycleEvaluationKey::WholeTitle,
        heads: LifecycleEvaluationHeads::WholeTitle,
        files: None,
        quality_profile: main_quality_profile_doc(
            title_tags,
            names,
            LifecycleEvaluationKind::Title,
        ),
    });
    evaluations.push(LifecycleTitleEvaluation {
        key: LifecycleEvaluationKey::main(),
        heads: LifecycleEvaluationHeads::QualityProfile,
        files: Some(ProfileSlot::main()),
        quality_profile: main_quality_profile_doc(
            title_tags,
            names,
            LifecycleEvaluationKind::QualityProfile,
        ),
    });
    for (profile_slot, quality_profile_id) in added {
        evaluations.push(added_quality_profile_evaluation(
            profile_slot.clone(),
            quality_profile_id,
            names,
        ));
    }
    evaluations
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_domain::ProfileSlotPlacement;

    fn added_key() -> ProfileSlot {
        ProfileSlot::parse_added("q0123456789abcdef").expect("a valid added key")
    }

    fn names() -> HashMap<String, String> {
        HashMap::from([
            ("profile-main".to_string(), "Main Fixture".to_string()),
            ("profile-extra".to_string(), "Extra Fixture".to_string()),
        ])
    }

    fn tags() -> Vec<String> {
        vec![format!(
            "{}profile-main",
            super::super::facts::QUALITY_PROFILE_TAG_PREFIX
        )]
    }

    #[test]
    fn a_title_with_its_main_profile_alone_has_one_evaluation_of_every_head() {
        for effective in [None, Some(vec![EffectiveProfileSlot::Main])] {
            let evaluations = title_evaluations(&tags(), effective.as_deref(), &names());
            assert_eq!(evaluations.len(), 1);
            let only = &evaluations[0];
            assert_eq!(only.stored_key(), "");
            assert_eq!(only.heads, LifecycleEvaluationHeads::All);
            assert_eq!(only.files, None);
            assert_eq!(
                only.quality_profile,
                LifecycleQualityProfileDoc {
                    id: Some("profile-main".to_string()),
                    name: Some("Main Fixture".to_string()),
                    main: true,
                    evaluation: LifecycleEvaluationKind::Title,
                }
            );
        }
    }

    #[test]
    fn a_title_with_an_added_profile_has_a_whole_title_and_one_per_profile() {
        let effective = [
            EffectiveProfileSlot::Main,
            EffectiveProfileSlot::Added {
                profile_slot: added_key(),
                quality_profile_id: "profile-extra".to_string(),
                placement: ProfileSlotPlacement::SameFolder,
            },
        ];
        let evaluations = title_evaluations(&tags(), Some(&effective), &names());
        let summary: Vec<_> = evaluations
            .iter()
            .map(|evaluation| {
                (
                    evaluation.stored_key().to_string(),
                    evaluation.heads,
                    evaluation.quality_profile.name.clone(),
                    evaluation.quality_profile.main,
                    evaluation.quality_profile.evaluation,
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (
                    "*".to_string(),
                    LifecycleEvaluationHeads::WholeTitle,
                    Some("Main Fixture".to_string()),
                    true,
                    LifecycleEvaluationKind::Title,
                ),
                (
                    String::new(),
                    LifecycleEvaluationHeads::QualityProfile,
                    Some("Main Fixture".to_string()),
                    true,
                    LifecycleEvaluationKind::QualityProfile,
                ),
                (
                    "q0123456789abcdef".to_string(),
                    LifecycleEvaluationHeads::QualityProfile,
                    Some("Extra Fixture".to_string()),
                    false,
                    LifecycleEvaluationKind::QualityProfile,
                ),
            ]
        );
        // The whole-title key is never a quality profile key.
        assert!(ProfileSlot::parse_added("*").is_none());
        assert_eq!(
            LifecycleEvaluationKey::from_stored("*"),
            LifecycleEvaluationKey::WholeTitle
        );
    }
}
