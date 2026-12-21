use async_graphql::{Enum, ID, InputObject, SimpleObject};

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where an added quality profile keeps its files.
pub enum QualityProfilePlacementValue {
    /// In the title's own folder, beside the main quality profile's files.
    SameFolder,
    /// Under a second root folder. Not available yet; adding one is refused.
    SecondRoot,
}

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

#[derive(SimpleObject, Clone)]
/// A quality profile a library adds to every title it holds, beside each
/// title's main quality profile.
pub struct LibraryQualityProfilePayload {
    /// Opaque key of this added quality profile. Files, searches and imports
    /// name it to address this profile.
    pub key: String,
    /// The quality profile titles keep files under.
    pub quality_profile_id: ID,
    /// Name of the quality profile, or null when it no longer exists.
    pub quality_profile_name: Option<String>,
    /// Where the profile's files are kept.
    pub placement: QualityProfilePlacementValue,
    /// Order among the library's added quality profiles, lowest first.
    pub position: i64,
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

#[derive(InputObject, Clone)]
/// Add a quality profile to a library's titles, or change an added one.
pub struct SetLibraryAddedQualityProfileInput {
    /// Library whose titles get the quality profile.
    pub library_id: ID,
    /// Key of the added quality profile to change; omit to add a new one.
    pub key: Option<String>,
    /// The quality profile titles keep files under.
    pub quality_profile_id: ID,
    /// Order among the library's added quality profiles; omit to keep the
    /// current order, or to add after the others.
    pub position: Option<i64>,
    /// Where the profile's files are kept; defaults to the title's own folder.
    pub placement: Option<QualityProfilePlacementValue>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where a title's quality profile comes from.
pub enum TitleQualityProfileOriginValue {
    /// The title's main quality profile.
    Main,
    /// An added quality profile as the title's library defines it.
    Library,
    /// An added quality profile the title fills with a quality profile of its
    /// own choosing.
    Title,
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

#[derive(SimpleObject, Clone)]
/// One quality profile a title keeps files under.
pub struct TitleQualityProfilePayload {
    /// Opaque key of this quality profile on the title; empty for the main
    /// quality profile.
    pub key: String,
    /// Whether this is the title's main quality profile.
    pub is_main: bool,
    /// The quality profile behind the key. Null for the main quality profile
    /// of a title whose library adds none, and when it cannot be resolved.
    pub quality_profile_id: Option<ID>,
    /// Name of the quality profile, under the same conditions as its id.
    pub quality_profile_name: Option<String>,
    /// Where the quality profile comes from.
    pub origin: TitleQualityProfileOriginValue,
    /// Whether the title keeps files under this quality profile now. False
    /// when the title switched it off, or when another of its quality
    /// profiles already uses the same profile.
    pub enabled: bool,
    /// Whether the title has its own choice for this added quality profile.
    pub has_title_choice: bool,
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

#[derive(InputObject, Clone)]
/// A title's own choice for one of its added quality profiles.
pub struct SetTitleQualityProfileChoiceInput {
    /// Title the choice applies to.
    pub title_id: ID,
    /// Key of the added quality profile.
    pub key: String,
    /// Whether the title keeps files under this quality profile.
    pub enabled: bool,
    /// Quality profile the title uses in place of the library's; omit to keep
    /// the library's.
    pub quality_profile_id: Option<ID>,
}

#[derive(InputObject, Clone)]
/// Switch one added quality profile on or off for many titles at once.
pub struct SetTitlesAddedQualityProfileEnabledInput {
    /// Titles to change; at most 100000. Titles may belong to different
    /// libraries.
    #[graphql(validator(max_items = 100000))]
    pub title_ids: Vec<ID>,
    /// The quality profile the titles' libraries add. Each title is changed
    /// under the key that holds it for that title; a title that chose another
    /// quality profile for that key is left alone.
    pub quality_profile_id: ID,
    /// Whether the titles keep files under this quality profile.
    pub enabled: bool,
}

#[derive(SimpleObject, Clone)]
/// Titles a bulk change left alone for one reason.
pub struct BulkQualityProfileSwitchSkipPayload {
    /// Stable reason code, such as PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY when a
    /// title's library does not add the quality profile, or
    /// PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE when the title chose another
    /// quality profile for that key.
    pub reason: String,
    /// How many titles were left alone for this reason.
    pub count: i64,
}

#[derive(SimpleObject, Clone)]
/// What switching an added quality profile for many titles did.
pub struct BulkQualityProfileSwitchPayload {
    /// Titles whose choice changed.
    pub changed: i64,
    /// Titles that already had the quality profile switched as asked.
    pub unchanged: i64,
    /// Titles left alone, counted by reason.
    pub skipped: Vec<BulkQualityProfileSwitchSkipPayload>,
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

#[derive(SimpleObject, Clone)]
/// The quality profile a file, wanted item or decision belongs to.
pub struct QualityProfileAssignmentPayload {
    /// Opaque key of the quality profile on its title; empty for the main
    /// quality profile.
    pub key: String,
    /// Whether this is the title's main quality profile.
    pub is_main: bool,
    /// The quality profile behind the key. Null for the main quality profile
    /// of a title whose library adds none, and for a key the title no longer
    /// has.
    pub quality_profile_id: Option<ID>,
    /// Name of the quality profile, under the same conditions as its id.
    pub quality_profile_name: Option<String>,
    /// Whether the title has more than one quality profile, so the profile is
    /// worth showing.
    pub title_has_multiple_quality_profiles: bool,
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
fn title_has_multiple_quality_profiles(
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

#[derive(InputObject, Clone)]
/// Move a file to another of its title's quality profiles.
pub struct MoveMediaFileToQualityProfileInput {
    /// File to move.
    pub media_file_id: ID,
    /// Key of the quality profile to move it to; empty for the main one.
    pub quality_profile_key: String,
}
