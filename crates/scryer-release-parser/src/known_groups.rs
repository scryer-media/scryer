//! Known release groups handed to the parser by its caller.
//!
//! The list is one process-wide value, replaced whole by
//! [`set_known_release_groups`]. Each parse reads the list current when it
//! starts. With no list, or an empty one, every group pick stays with the
//! general rules.

use std::sync::{Arc, RwLock};

use crate::convention::groups::{
    GroupPlace, KnownGroup, KnownGroups, UNMEASURED_WORD_RISK, fold_known_key,
};

/// Where a known group usually sits in a release name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownReleaseGroupPlace {
    /// The opening bracket.
    Lead,
    /// After the last hyphen of the last word.
    AfterLastDash,
    /// The last dotted word, or a trailing bracket.
    Tail,
    /// Anywhere.
    Inside,
}

/// One entry of the known-group list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnownReleaseGroupEntry<'a> {
    /// The group as written.
    pub key: &'a str,
    pub place: KnownReleaseGroupPlace,
    /// Share of names in which the same text is an ordinary word rather than
    /// the group, from 0 to 1. `None` when it was not measured.
    pub word_risk: Option<f64>,
}

static KNOWN: RwLock<Option<Arc<KnownGroups>>> = RwLock::new(None);

/// Replaces the known-group list. A key given twice keeps the entry with the
/// lower word risk.
pub fn set_known_release_groups<'a>(entries: impl IntoIterator<Item = KnownReleaseGroupEntry<'a>>) {
    let groups = build_known_groups(entries);
    let mut known = KNOWN
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *known = Some(Arc::new(groups));
}

/// The list current now; empty when none was set.
pub(crate) fn current_known_groups() -> Arc<KnownGroups> {
    KNOWN
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
        .unwrap_or_default()
}

pub(crate) fn build_known_groups<'a>(
    entries: impl IntoIterator<Item = KnownReleaseGroupEntry<'a>>,
) -> KnownGroups {
    let mut out = KnownGroups::new();
    for entry in entries {
        let key = fold_known_key(entry.key);
        if key.is_empty() {
            continue;
        }
        let place = match entry.place {
            KnownReleaseGroupPlace::Lead => GroupPlace::Lead,
            KnownReleaseGroupPlace::AfterLastDash => GroupPlace::AfterLastDash,
            KnownReleaseGroupPlace::Tail => GroupPlace::Tail,
            KnownReleaseGroupPlace::Inside => GroupPlace::Inside,
        };
        #[allow(clippy::cast_possible_truncation)]
        let word_risk = entry
            .word_risk
            .filter(|risk| risk.is_finite())
            .map_or(UNMEASURED_WORD_RISK, |risk| risk as f32)
            .clamp(0.0, 1.0);
        out.entry(key)
            .and_modify(|known: &mut KnownGroup| {
                if word_risk < known.word_risk {
                    *known = KnownGroup { word_risk, place };
                }
            })
            .or_insert(KnownGroup { word_risk, place });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_keys_keep_the_lower_word_risk_and_fold_case() {
        let groups = build_known_groups([
            KnownReleaseGroupEntry {
                key: "Kettle",
                place: KnownReleaseGroupPlace::Tail,
                word_risk: Some(0.3),
            },
            KnownReleaseGroupEntry {
                key: "KETTLE",
                place: KnownReleaseGroupPlace::Lead,
                word_risk: Some(0.1),
            },
            KnownReleaseGroupEntry {
                key: "Ｃｏｐｐｅｒ",
                place: KnownReleaseGroupPlace::Inside,
                word_risk: None,
            },
            KnownReleaseGroupEntry {
                key: "  ",
                place: KnownReleaseGroupPlace::Inside,
                word_risk: Some(0.0),
            },
        ]);
        assert_eq!(groups.len(), 2);
        let kettle = groups["kettle"];
        assert_eq!(kettle.place, GroupPlace::Lead);
        assert!((kettle.word_risk - 0.1).abs() < f32::EPSILON);
        let copper = groups["copper"];
        assert!((copper.word_risk - UNMEASURED_WORD_RISK).abs() < f32::EPSILON);
    }
}
