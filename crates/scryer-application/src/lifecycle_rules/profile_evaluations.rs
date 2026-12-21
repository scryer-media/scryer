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

/// What a pass knows about quality profiles to describe a title's
/// evaluations: every quality profile's name by id, and the quality profile
/// main falls back to for a title that names none, by library and by facet.
#[derive(Clone, Debug, Default)]
pub(crate) struct LifecycleQualityProfiles {
    names: HashMap<String, String>,
    /// A library's own default by library id; `None` when it names a quality
    /// profile that no longer exists.
    by_library: HashMap<String, Option<String>>,
    /// A facet's own default by facet; `None` as for a library.
    by_facet: HashMap<String, Option<String>>,
    /// The global default, when one is set; `None` inside as for a library.
    global: Option<Option<String>>,
    /// What main is when no scope names a quality profile: the built-in one
    /// while no quality profile exists, else nothing.
    fallback: Option<String>,
}

impl LifecycleQualityProfiles {
    /// The quality profile's name, when `id` names one.
    pub(crate) fn name(&self, id: &str) -> Option<String> {
        self.names.get(id).cloned()
    }

    /// The quality profile main resolves to for a title whose own quality
    /// profile tag holds `title_value`, in the order acquisition resolves it:
    /// the title's own, else its library's default, its facet's, the global
    /// one. `None` when the one that applies no longer exists, where
    /// acquisition refuses to resolve one.
    pub(crate) fn main_id(
        &self,
        title_value: Option<&str>,
        library_id: &str,
        facet: &str,
    ) -> Option<String> {
        if let Some(own) = title_value
            .map(str::trim)
            .filter(|value| !value.is_empty() && *value != crate::QUALITY_PROFILE_INHERIT_VALUE)
        {
            return self.known_id(own);
        }
        if let Some(configured) = self.by_library.get(library_id) {
            return configured.clone();
        }
        if let Some(configured) = self.by_facet.get(facet) {
            return configured.clone();
        }
        if let Some(configured) = &self.global {
            return configured.clone();
        }
        self.fallback.clone()
    }

    /// `id` as the catalog spells it, matched the way acquisition matches a
    /// configured id: exactly, else by ASCII case when only one profile
    /// matches that way. `None` when no profile, or more than one, matches.
    fn known_id(&self, id: &str) -> Option<String> {
        if self.names.contains_key(id) {
            return Some(id.to_string());
        }
        let mut matches = self
            .names
            .keys()
            .filter(|known| crate::settings::runtime::quality_profile_ids_equal(known, id));
        let found = matches.next()?;
        matches.next().is_none().then(|| found.clone())
    }

    /// [`Self::main_id`] for `title` as it stands.
    pub(crate) fn main_id_of(&self, title: &scryer_domain::Title) -> Option<String> {
        self.main_id(
            title
                .tags
                .iter()
                .find_map(|tag| tag.strip_prefix(super::facts::QUALITY_PROFILE_TAG_PREFIX)),
            &title.library_id,
            title.facet.as_str(),
        )
    }
}

impl AppUseCase {
    /// The quality profiles as a pass describes them, read once per pass with
    /// a fixed number of reads: the catalog, the global and each facet's
    /// default, and every library's default in one read.
    pub(crate) async fn lifecycle_quality_profiles(&self) -> AppResult<LifecycleQualityProfiles> {
        use crate::settings::runtime::quality_profile_by_id;
        let catalog = self.load_quality_profiles().await?;
        // A configured id as the catalog spells it, or `None` when the
        // catalog no longer has it, which acquisition refuses.
        let known = |configured: String| {
            quality_profile_by_id(&catalog, &configured)
                .ok()
                .flatten()
                .map(|profile| profile.id.clone())
        };
        let mut by_facet = HashMap::new();
        for facet in [
            scryer_domain::MediaFacet::Movie,
            scryer_domain::MediaFacet::Series,
            scryer_domain::MediaFacet::Anime,
        ] {
            if let Some(configured) = self
                .read_setting_string_value_explicit(
                    crate::QUALITY_PROFILE_ID_KEY,
                    Some(facet.as_str()),
                )
                .await?
            {
                by_facet.insert(facet.as_str().to_string(), known(configured));
            }
        }
        let library_ids: Vec<String> = self
            .services
            .catalog
            .libraries
            .list(None)
            .await?
            .into_iter()
            .map(|library| library.id)
            .collect();
        let by_library = if library_ids.is_empty() {
            HashMap::new()
        } else {
            self.services
                .config
                .settings
                .list_setting_json_explicit_for_scope_ids(
                    crate::SETTINGS_SCOPE_SYSTEM,
                    crate::QUALITY_PROFILE_ID_KEY,
                    &library_ids,
                )
                .await?
                .into_iter()
                .filter_map(|(library_id, raw_value)| {
                    crate::catalog::release_search::normalize_setting_string_value(&raw_value)
                        .map(|configured| (library_id, known(configured)))
                })
                .collect()
        };
        let global = self
            .read_setting_string_value(crate::QUALITY_PROFILE_ID_KEY, None)
            .await?
            .map(known);
        let fallback = catalog
            .is_empty()
            .then(|| crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID.to_string());
        Ok(LifecycleQualityProfiles {
            names: catalog
                .into_iter()
                .map(|profile| (profile.id, profile.name))
                .collect(),
            by_library,
            by_facet,
            global,
            fallback,
        })
    }

    /// The title's evaluation stored under `key`, as the title stands now,
    /// or `None` when it no longer has that evaluation. The title's quality
    /// profiles are read only when some library adds one, or when the key is
    /// not the main one.
    pub(crate) async fn lifecycle_title_evaluation_now(
        &self,
        title: &scryer_domain::Title,
        key: &str,
        profiles: &LifecycleQualityProfiles,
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
        Ok(title_evaluations(
            profiles.main_id_of(title).as_deref(),
            effective.as_deref(),
            profiles,
        )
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
        profiles: &LifecycleQualityProfiles,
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
            profiles,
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
    let provenance =
        scryer_codec::json::from_str::<serde_json::Value>(&run.provenance_json).ok()?;
    if provenance
        .get("profile_switched_off")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        return None;
    }
    let before = scryer_codec::json::from_str::<serde_json::Value>(&run.before_state_json).ok()?;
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

    /// Keep only the actions this evaluation may decide. A decision whose
    /// actions conflict is kept whole, so every evaluation of the title holds
    /// it exactly as the single evaluation of a main-only title does, rather
    /// than each running its own half.
    pub(crate) fn retain_heads(&self, actions: &mut LifecycleActions) {
        if actions.conflict().is_some() {
            return;
        }
        match self.heads {
            LifecycleEvaluationHeads::All => {}
            LifecycleEvaluationHeads::WholeTitle => actions.retain_whole_title(),
            LifecycleEvaluationHeads::QualityProfile => actions.retain_per_quality_profile(),
        }
    }

    /// The evaluation keys whose finished sequences a confirmed no-match of
    /// this evaluation ends. The single evaluation of a main-only title also
    /// ends the whole-title evaluation's, latched while the title kept an
    /// added quality profile: the whole title no longer matches either.
    pub(crate) fn released_on_no_match(&self) -> Vec<&str> {
        match self.heads {
            LifecycleEvaluationHeads::All => {
                vec![
                    self.stored_key(),
                    LifecycleEvaluationKey::WHOLE_TITLE_STORED,
                ]
            }
            _ => vec![self.stored_key()],
        }
    }

    /// The keys of the finished sequences whose steps this evaluation owns
    /// part of, on a title that adds a quality profile: the whole-title
    /// evaluation owns the whole-title steps under its own key and under the
    /// main key, where the single evaluation of the title while it was
    /// main-only recorded them; a quality profile's evaluation owns its own.
    pub(crate) fn owned_completion_keys(&self) -> Vec<&str> {
        match self.heads {
            LifecycleEvaluationHeads::All => self.released_on_no_match(),
            LifecycleEvaluationHeads::WholeTitle => {
                vec!["", LifecycleEvaluationKey::WHOLE_TITLE_STORED]
            }
            LifecycleEvaluationHeads::QualityProfile => vec![self.stored_key()],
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

/// A finished sequence's steps split into the whole-title ones and the ones
/// that act per quality profile, each in their order. Unmonitoring is the
/// first step of deleting files, so beside a delete it acts per profile too.
pub(crate) fn completed_steps_by_class(steps: &[String]) -> (Vec<String>, Vec<String>) {
    use super::action_sequence::LifecycleActionStepKind as Step;
    let is = |step: &String, kind: Step| step.as_str() == kind.descriptor().id;
    let deletes = steps.iter().any(|step| is(step, Step::DeleteFiles));
    steps.iter().cloned().partition(|step| {
        // A step acts per profile when the head it runs for does.
        let per_profile = Step::ALL
            .iter()
            .find(|kind| is(step, **kind))
            .is_some_and(|kind| {
                super::declared_actions::step_head(*kind).acts_per_quality_profile()
            })
            || (deletes && is(step, Step::Unmonitor));
        !per_profile
    })
}

/// The main quality profile as an evaluation describes it: `main_id` is the
/// quality profile main resolves to, from
/// [`LifecycleQualityProfiles::main_id_of`].
pub(crate) fn main_quality_profile_doc(
    main_id: Option<&str>,
    profiles: &LifecycleQualityProfiles,
    evaluation: LifecycleEvaluationKind,
) -> LifecycleQualityProfileDoc {
    LifecycleQualityProfileDoc {
        id: main_id.map(str::to_string),
        name: main_id.and_then(|id| profiles.name(id)),
        main: true,
        evaluation,
    }
}

/// An added quality profile as its evaluation describes it.
pub(crate) fn added_quality_profile_evaluation(
    profile_slot: ProfileSlot,
    quality_profile_id: &str,
    profiles: &LifecycleQualityProfiles,
) -> LifecycleTitleEvaluation {
    LifecycleTitleEvaluation {
        key: LifecycleEvaluationKey::Profile(profile_slot.clone()),
        heads: LifecycleEvaluationHeads::QualityProfile,
        files: Some(profile_slot),
        quality_profile: LifecycleQualityProfileDoc {
            id: Some(quality_profile_id.to_string()),
            name: profiles.name(quality_profile_id),
            main: false,
            evaluation: LifecycleEvaluationKind::QualityProfile,
        },
    }
}

/// The whole-title evaluation of a title that adds a quality profile: every
/// file of the title, judged with the main quality profile.
pub(crate) fn whole_title_evaluation(
    main_id: Option<&str>,
    profiles: &LifecycleQualityProfiles,
) -> LifecycleTitleEvaluation {
    LifecycleTitleEvaluation {
        key: LifecycleEvaluationKey::WholeTitle,
        heads: LifecycleEvaluationHeads::WholeTitle,
        files: None,
        quality_profile: main_quality_profile_doc(
            main_id,
            profiles,
            LifecycleEvaluationKind::Title,
        ),
    }
}

/// A title's evaluations. `main_id` is the quality profile main resolves to;
/// `effective` is the title's quality profiles as the resolver reads them.
/// `None`, or the main profile alone, is a title with one evaluation.
pub(crate) fn title_evaluations(
    main_id: Option<&str>,
    effective: Option<&[EffectiveProfileSlot]>,
    profiles: &LifecycleQualityProfiles,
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
            main_id,
            profiles,
            LifecycleEvaluationKind::Title,
        ))];
    }
    let mut evaluations = Vec::with_capacity(added.len() + 2);
    evaluations.push(whole_title_evaluation(main_id, profiles));
    evaluations.push(LifecycleTitleEvaluation {
        key: LifecycleEvaluationKey::main(),
        heads: LifecycleEvaluationHeads::QualityProfile,
        files: Some(ProfileSlot::main()),
        quality_profile: main_quality_profile_doc(
            main_id,
            profiles,
            LifecycleEvaluationKind::QualityProfile,
        ),
    });
    for (profile_slot, quality_profile_id) in added {
        evaluations.push(added_quality_profile_evaluation(
            profile_slot.clone(),
            quality_profile_id,
            profiles,
        ));
    }
    evaluations
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_domain::ProfileSlotPlacement;

    /// Every step is classed as the head it runs for acts; unmonitoring
    /// beside a delete acts per profile too.
    #[test]
    fn each_step_is_classed_as_the_head_it_runs_for() {
        use super::super::action_sequence::LifecycleActionStepKind as Step;
        use super::super::declared_actions::step_head;
        for kind in Step::ALL {
            let id = kind.descriptor().id.to_string();
            let (whole, per_profile) = completed_steps_by_class(std::slice::from_ref(&id));
            let acts = step_head(*kind).acts_per_quality_profile();
            assert_eq!(per_profile == [id.clone()], acts, "{id}");
            assert_eq!(whole == [id.clone()], !acts, "{id}");
        }
        let id = |kind: Step| kind.descriptor().id.to_string();
        let (whole, per_profile) =
            completed_steps_by_class(&[id(Step::TranscodeKeep), id(Step::TranscodeReplace)]);
        assert!(whole.is_empty());
        assert_eq!(per_profile.len(), 2);
        let (whole, per_profile) =
            completed_steps_by_class(&[id(Step::Unmonitor), id(Step::DeleteFiles)]);
        assert!(whole.is_empty());
        assert_eq!(per_profile.len(), 2);
    }

    fn added_key() -> ProfileSlot {
        ProfileSlot::parse_added("q0123456789abcdef").expect("a valid added key")
    }

    fn profiles() -> LifecycleQualityProfiles {
        LifecycleQualityProfiles {
            names: HashMap::from([
                ("profile-main".to_string(), "Main Fixture".to_string()),
                ("profile-extra".to_string(), "Extra Fixture".to_string()),
                ("profile-library".to_string(), "Library Fixture".to_string()),
                ("profile-anime".to_string(), "Anime Fixture".to_string()),
                ("profile-global".to_string(), "Global Fixture".to_string()),
            ]),
            by_library: HashMap::from([
                (
                    "library-own".to_string(),
                    Some("profile-library".to_string()),
                ),
                ("library-stale".to_string(), None),
            ]),
            by_facet: HashMap::from([("anime".to_string(), Some("profile-anime".to_string()))]),
            global: Some(Some("profile-global".to_string())),
            fallback: None,
        }
    }

    #[test]
    fn main_resolves_as_acquisition_does_for_a_title_that_names_no_profile() {
        let profiles = profiles();
        let main =
            |own: Option<&str>, library: &str, facet: &str| profiles.main_id(own, library, facet);
        assert_eq!(
            main(Some(" profile-main "), "library-own", "movie").as_deref(),
            Some("profile-main"),
            "the title's own profile comes first"
        );
        assert_eq!(
            main(
                Some(crate::QUALITY_PROFILE_INHERIT_VALUE),
                "library-own",
                "movie"
            )
            .as_deref(),
            Some("profile-library"),
            "a title that inherits takes its library's default"
        );
        assert_eq!(
            main(None, "library-other", "anime").as_deref(),
            Some("profile-anime"),
            "then its facet's"
        );
        assert_eq!(
            main(Some(""), "library-other", "movie").as_deref(),
            Some("profile-global"),
            "then the global one"
        );
        assert_eq!(
            main(None, "library-stale", "anime"),
            None,
            "a library default that no longer exists is not passed over"
        );
        let unset = LifecycleQualityProfiles::default();
        assert_eq!(unset.main_id(None, "library-own", "movie"), None);
    }

    #[test]
    fn a_title_with_its_main_profile_alone_has_one_evaluation_of_every_head() {
        for effective in [None, Some(vec![EffectiveProfileSlot::Main])] {
            let evaluations =
                title_evaluations(Some("profile-main"), effective.as_deref(), &profiles());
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
        let evaluations = title_evaluations(Some("profile-main"), Some(&effective), &profiles());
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
