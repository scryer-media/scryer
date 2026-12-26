use crate::types::quality_profiles::*;

impl From<scryer_domain::ProfileSlotPlacement> for QualityProfilePlacementValue {
    fn from(value: scryer_domain::ProfileSlotPlacement) -> Self {
        match value {
            scryer_domain::ProfileSlotPlacement::SameFolder => Self::SameFolder,
            scryer_domain::ProfileSlotPlacement::SecondRoot => Self::SecondRoot,
        }
    }
}

impl From<QualityProfilePlacementValue> for scryer_domain::ProfileSlotPlacement {
    fn from(value: QualityProfilePlacementValue) -> Self {
        match value {
            QualityProfilePlacementValue::SameFolder => Self::SameFolder,
            QualityProfilePlacementValue::SecondRoot => Self::SecondRoot,
        }
    }
}

impl From<scryer_application::LibraryProfileSlotView> for LibraryQualityProfilePayload {
    fn from(view: scryer_application::LibraryProfileSlotView) -> Self {
        Self {
            key: view.slot.profile_slot.as_str().to_string(),
            quality_profile_id: view.slot.quality_profile_id.into(),
            quality_profile_name: view.quality_profile_name,
            placement: view.slot.placement.into(),
            position: view.slot.position,
        }
    }
}

impl From<scryer_application::TitleQualityProfileOrigin> for TitleQualityProfileOriginValue {
    fn from(value: scryer_application::TitleQualityProfileOrigin) -> Self {
        match value {
            scryer_application::TitleQualityProfileOrigin::Main => Self::Main,
            scryer_application::TitleQualityProfileOrigin::Library => Self::Library,
            scryer_application::TitleQualityProfileOrigin::Title => Self::Title,
        }
    }
}

impl From<scryer_application::TitleQualityProfileView> for TitleQualityProfilePayload {
    fn from(view: scryer_application::TitleQualityProfileView) -> Self {
        Self {
            is_main: view.profile_slot.is_main(),
            key: view.profile_slot.as_str().to_string(),
            quality_profile_id: view.quality_profile_id.map(Into::into),
            quality_profile_name: view.quality_profile_name,
            origin: view.origin.into(),
            enabled: view.enabled,
            has_title_choice: view.has_title_choice,
        }
    }
}

impl From<scryer_application::BulkQualityProfileSwitchOutcome> for BulkQualityProfileSwitchPayload {
    fn from(outcome: scryer_application::BulkQualityProfileSwitchOutcome) -> Self {
        let count = |value: usize| i64::try_from(value).unwrap_or(i64::MAX);
        Self {
            changed: count(outcome.changed),
            unchanged: count(outcome.unchanged),
            skipped: outcome
                .skipped
                .into_iter()
                .map(|skip| BulkQualityProfileSwitchSkipPayload {
                    reason: skip.reason.code().to_string(),
                    count: count(skip.count),
                })
                .collect(),
        }
    }
}

impl QualityProfileAssignmentPayload {
    /// The assignment of `key` among a title's quality profiles, as
    /// [`scryer_application::AppUseCase::title_quality_profiles`] lists them.
    pub fn from_title_profiles(
        key: &scryer_domain::ProfileSlot,
        profiles: Option<&[scryer_application::TitleQualityProfileView]>,
    ) -> Self {
        let profile = profiles
            .and_then(|profiles| profiles.iter().find(|profile| &profile.profile_slot == key));
        Self {
            key: key.as_str().to_string(),
            is_main: key.is_main(),
            quality_profile_id: profile
                .and_then(|profile| profile.quality_profile_id.clone())
                .map(Into::into),
            quality_profile_name: profile.and_then(|profile| profile.quality_profile_name.clone()),
            title_has_multiple_quality_profiles: title_has_multiple_quality_profiles(key, profiles),
        }
    }
}

/// Whether a file or row of `key` sits among more than one quality profile:
/// the title's enabled profiles, plus `key` itself when it is an added one
/// the title no longer keeps files under.

pub(crate) fn title_has_multiple_quality_profiles(
    key: &scryer_domain::ProfileSlot,
    profiles: Option<&[scryer_application::TitleQualityProfileView]>,
) -> bool {
    let profiles = profiles.unwrap_or_default();
    let enabled = profiles
        .iter()
        .filter(|profile| profile.enabled || profile.profile_slot.is_main())
        .count()
        .max(1);
    let key_counted = key.is_main()
        || profiles
            .iter()
            .any(|profile| profile.enabled && &profile.profile_slot == key);
    enabled + usize::from(!key_counted) > 1
}

#[cfg(test)]
mod tests {
    use super::title_has_multiple_quality_profiles;
    use scryer_application::{TitleQualityProfileOrigin, TitleQualityProfileView};
    use scryer_domain::ProfileSlot;

    fn view(profile_slot: &ProfileSlot, enabled: bool) -> TitleQualityProfileView {
        TitleQualityProfileView {
            profile_slot: profile_slot.clone(),
            quality_profile_id: None,
            quality_profile_name: None,
            origin: if profile_slot.is_main() {
                TitleQualityProfileOrigin::Main
            } else {
                TitleQualityProfileOrigin::Library
            },
            enabled,
            has_title_choice: false,
        }
    }

    #[test]
    fn only_enabled_quality_profiles_and_the_files_own_count() {
        let main = ProfileSlot::main();
        let added = ProfileSlot::parse_added("q00000000000000a1").expect("generated form");
        let switched_off = [view(&main, true), view(&added, false)];
        assert!(
            !title_has_multiple_quality_profiles(&main, Some(&switched_off)),
            "a profile switched off is not another profile of a main file"
        );
        assert!(
            title_has_multiple_quality_profiles(&added, Some(&switched_off)),
            "a file of a switched-off profile sits beside the main one"
        );
        let both = [view(&main, true), view(&added, true)];
        assert!(title_has_multiple_quality_profiles(&main, Some(&both)));
        assert!(title_has_multiple_quality_profiles(&added, Some(&both)));
        assert!(!title_has_multiple_quality_profiles(&main, None));
        assert!(
            title_has_multiple_quality_profiles(&added, None),
            "an added key the title no longer lists still sits beside the main one"
        );
    }
}
