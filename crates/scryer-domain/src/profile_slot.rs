//! The key under which a title keeps the files, searches and decisions of one
//! of its quality profiles.
//!
//! Every title has its main quality profile, whose key is the empty string. A
//! library can add further quality profiles; each one has its own non-empty
//! key, stable for as long as the library keeps it, so swapping the quality
//! profile behind a key never orphans the files filed under it. The key is
//! internal: operators only ever see the quality profile's own name.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Longest key an added quality profile may have.
const MAX_ADDED_KEY_LEN: usize = 64;

/// Separates a scope key from the profile key it is suffixed with. Scope keys
/// never contain it (`episode:<id>`, `title:<id>`, `episode_set:b3:<hex>`).
const SCOPE_KEY_SEPARATOR: char = '#';

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProfileSlot(String);

impl ProfileSlot {
    /// The key of a title's main quality profile.
    pub fn main() -> Self {
        Self(String::new())
    }

    pub fn is_main(&self) -> bool {
        self.0.is_empty()
    }

    /// The key of an added quality profile. `None` when `key` is empty or is
    /// not a lowercase ASCII letter or digit followed by letters, digits, `_`
    /// or `-`, at most 64 characters long.
    pub fn added(key: &str) -> Option<Self> {
        let valid = key.len() <= MAX_ADDED_KEY_LEN
            && key
                .bytes()
                .next()
                .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
            && key.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
            });
        valid.then(|| Self(key.to_string()))
    }

    /// A new, random key for a quality profile being added to a library.
    pub fn new_added() -> Self {
        Self(format!(
            "q{}",
            &uuid::Uuid::new_v4().simple().to_string()[..16]
        ))
    }

    /// A key read back from storage. Storage only holds keys written through
    /// [`ProfileSlot::main`], [`ProfileSlot::added`] or
    /// [`ProfileSlot::new_added`], so the value is taken as it is.
    pub fn from_stored(key: String) -> Self {
        Self(key)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `base` scoped to this profile: the main profile keeps `base` unchanged,
    /// so existing coverage, pending and history keys stay as they are; an
    /// added profile appends `#<key>`.
    pub fn scope_key(&self, base: &str) -> String {
        if self.is_main() {
            base.to_string()
        } else {
            format!("{base}{SCOPE_KEY_SEPARATOR}{}", self.0)
        }
    }

    /// Split a key built by [`ProfileSlot::scope_key`] into its base and its
    /// profile. A key without a valid profile suffix is the main profile's.
    pub fn split_scope_key(key: &str) -> (&str, Self) {
        if let Some((base, suffix)) = key.rsplit_once(SCOPE_KEY_SEPARATOR)
            && let Some(slot) = Self::added(suffix)
        {
            return (base, slot);
        }
        (key, Self::main())
    }
}

impl fmt::Display for ProfileSlot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Where the files of an added quality profile live.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileSlotPlacement {
    /// Beside the main quality profile's files, in the title's own folder.
    #[default]
    SameFolder,
    /// Under a second root folder of the library.
    SecondRoot,
}

impl ProfileSlotPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SameFolder => "same_folder",
            Self::SecondRoot => "second_root",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "same_folder" => Some(Self::SameFolder),
            "second_root" => Some(Self::SecondRoot),
            _ => None,
        }
    }
}

/// A quality profile a library adds to every title it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryProfileSlot {
    pub library_id: String,
    /// Never the main key.
    pub profile_slot: ProfileSlot,
    pub quality_profile_id: String,
    /// Order among the library's added quality profiles, lowest first.
    pub position: i64,
    pub placement: ProfileSlotPlacement,
}

/// One title's own choice for one of its library's added quality profiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleProfileSlotOverride {
    pub title_id: String,
    /// Never the main key.
    pub profile_slot: ProfileSlot,
    /// `false` switches the added quality profile off for this title.
    pub enabled: bool,
    /// Fills the added quality profile with another quality profile for this
    /// title; `None` keeps the library's.
    pub quality_profile_id: Option<String>,
}

/// One quality profile a title keeps files under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectiveProfileSlot {
    /// The main quality profile, resolved from the title and its library as
    /// it always has been.
    Main,
    Added {
        profile_slot: ProfileSlot,
        quality_profile_id: String,
        placement: ProfileSlotPlacement,
    },
}

impl EffectiveProfileSlot {
    pub fn profile_slot(&self) -> ProfileSlot {
        match self {
            Self::Main => ProfileSlot::main(),
            Self::Added { profile_slot, .. } => profile_slot.clone(),
        }
    }
}

/// A title's quality profiles in order: the main one first, then each of its
/// library's added quality profiles as the title's own choices leave them.
///
/// `library_slots` are taken in `(position, profile_slot)` order. A title
/// choice that switches an added quality profile off drops it, and one that
/// names another quality profile fills it with that one. A choice for a key
/// the library does not hold is ignored, and a quality profile that would
/// appear twice among the added ones keeps only its first place.
pub fn effective_profile_slots(
    library_slots: &[LibraryProfileSlot],
    title_overrides: &[TitleProfileSlotOverride],
) -> Vec<EffectiveProfileSlot> {
    let mut ordered = library_slots.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| {
        (left.position, &left.profile_slot).cmp(&(right.position, &right.profile_slot))
    });
    let mut effective = Vec::with_capacity(ordered.len() + 1);
    effective.push(EffectiveProfileSlot::Main);
    let mut seen_profiles = Vec::with_capacity(ordered.len());
    for slot in ordered {
        if slot.profile_slot.is_main() {
            continue;
        }
        let title_choice = title_overrides
            .iter()
            .find(|choice| choice.profile_slot == slot.profile_slot);
        if title_choice.is_some_and(|choice| !choice.enabled) {
            continue;
        }
        let quality_profile_id = title_choice
            .and_then(|choice| choice.quality_profile_id.clone())
            .unwrap_or_else(|| slot.quality_profile_id.clone());
        if seen_profiles.contains(&quality_profile_id) {
            continue;
        }
        seen_profiles.push(quality_profile_id.clone());
        effective.push(EffectiveProfileSlot::Added {
            profile_slot: slot.profile_slot.clone(),
            quality_profile_id,
            placement: slot.placement,
        });
    }
    effective
}

#[cfg(test)]
mod tests {
    use super::{
        EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement,
        TitleProfileSlotOverride, effective_profile_slots,
    };

    fn library_slot(key: &str, profile: &str, position: i64) -> LibraryProfileSlot {
        LibraryProfileSlot {
            library_id: "library-a".to_string(),
            profile_slot: ProfileSlot::added(key).expect("valid key"),
            quality_profile_id: profile.to_string(),
            position,
            placement: ProfileSlotPlacement::SameFolder,
        }
    }

    fn title_choice(key: &str, enabled: bool, profile: Option<&str>) -> TitleProfileSlotOverride {
        TitleProfileSlotOverride {
            title_id: "title-a".to_string(),
            profile_slot: ProfileSlot::added(key).expect("valid key"),
            enabled,
            quality_profile_id: profile.map(str::to_string),
        }
    }

    fn added(key: &str, profile: &str) -> EffectiveProfileSlot {
        EffectiveProfileSlot::Added {
            profile_slot: ProfileSlot::added(key).expect("valid key"),
            quality_profile_id: profile.to_string(),
            placement: ProfileSlotPlacement::SameFolder,
        }
    }

    #[test]
    fn a_library_without_added_profiles_keeps_only_the_main_one() {
        assert_eq!(
            effective_profile_slots(&[], &[title_choice("ignored", false, None)]),
            vec![EffectiveProfileSlot::Main]
        );
    }

    #[test]
    fn added_profiles_follow_the_main_one_in_library_order() {
        let slots = [
            library_slot("second", "profile-uhd", 2),
            library_slot("first", "profile-small", 1),
        ];
        assert_eq!(
            effective_profile_slots(&slots, &[]),
            vec![
                EffectiveProfileSlot::Main,
                added("first", "profile-small"),
                added("second", "profile-uhd"),
            ]
        );
    }

    #[test]
    fn a_title_can_switch_an_added_profile_off_or_fill_it_with_another() {
        let slots = [
            library_slot("first", "profile-small", 1),
            library_slot("second", "profile-uhd", 2),
        ];
        assert_eq!(
            effective_profile_slots(&slots, &[title_choice("first", false, None)]),
            vec![EffectiveProfileSlot::Main, added("second", "profile-uhd")]
        );
        assert_eq!(
            effective_profile_slots(
                &slots,
                &[
                    title_choice("second", true, Some("profile-remux")),
                    title_choice("unknown", true, Some("profile-other")),
                ]
            ),
            vec![
                EffectiveProfileSlot::Main,
                added("first", "profile-small"),
                added("second", "profile-remux"),
            ]
        );
        // A title choice that names a profile already in use keeps it once.
        assert_eq!(
            effective_profile_slots(
                &slots,
                &[title_choice("second", true, Some("profile-small"))]
            ),
            vec![EffectiveProfileSlot::Main, added("first", "profile-small")]
        );
    }

    #[test]
    fn the_main_profile_is_the_empty_key_and_the_default() {
        assert!(ProfileSlot::main().is_main());
        assert_eq!(ProfileSlot::main().as_str(), "");
        assert_eq!(ProfileSlot::default(), ProfileSlot::main());
        assert!(!ProfileSlot::new_added().is_main());
    }

    #[test]
    fn added_keys_are_validated() {
        assert_eq!(
            ProfileSlot::added("streaming").map(|slot| slot.as_str().to_string()),
            Some("streaming".to_string())
        );
        assert!(ProfileSlot::added("q0123abcd_x-y").is_some());
        for invalid in ["", "Upper", "-lead", "_lead", "has space", "a#b", "ä"] {
            assert!(ProfileSlot::added(invalid).is_none(), "{invalid:?}");
        }
        assert!(ProfileSlot::added(&"a".repeat(64)).is_some());
        assert!(ProfileSlot::added(&"a".repeat(65)).is_none());
        let generated = ProfileSlot::new_added();
        assert_eq!(ProfileSlot::added(generated.as_str()), Some(generated));
    }

    #[test]
    fn scope_keys_are_suffixed_for_added_profiles_only() {
        let main = ProfileSlot::main();
        let added = ProfileSlot::added("streaming").expect("valid key");
        assert_eq!(main.scope_key("episode:e1"), "episode:e1");
        assert_eq!(added.scope_key("episode:e1"), "episode:e1#streaming");

        for (base, slot) in [
            ("episode:e1", &main),
            ("episode:e1", &added),
            ("episode_set:b3:00ff", &added),
            ("title:t1", &main),
        ] {
            let key = slot.scope_key(base);
            assert_eq!(ProfileSlot::split_scope_key(&key), (base, slot.clone()));
        }
        // A suffix that is not a valid key is part of the base.
        assert_eq!(
            ProfileSlot::split_scope_key("episode:e1#Not Valid"),
            ("episode:e1#Not Valid", ProfileSlot::main())
        );
    }
}
