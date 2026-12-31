//! Stable names for the conditions a move of a library file to another
//! quality profile of its title is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason` on a
//! `VALIDATION_ERROR`, so a client can say the same thing in its own language
//! instead of showing or matching the sentence. A name states the condition,
//! never the wording, and is API once released: reword a sentence freely, but
//! do not rename or reuse its reason.
//!
//! The values a client needs to act on a refusal travel as their own
//! extensions, named by the `*_FACT` keys below.

crate::reason_codes! {
    /// Why a file cannot move to another of its title's quality profiles.
    pub enum MediaFileProfileMoveRefusal {
        /// The file is already kept for the requested quality profile.
        SameProfile => "MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE",
        /// The title does not have the requested quality profile, or it is switched
        /// off. Carries [`PROFILE_SLOT_FACT`].
        ProfileNotOnTitle => "MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE",
        /// The requested quality profile keeps its files under another root folder,
        /// which moves do not support yet.
        SecondRootUnsupported => "MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED",
        /// The file is shared with a linked film of another title.
        SharedFilmFile => "MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE",
        /// The file changed while the move was being made; nothing was moved.
        FileChanged => "MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED",
        /// The name the file renders under the requested quality profile is already
        /// taken by another file on disk.
        DestinationOccupied => "MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED",
        /// The renamer could not plan a name for the file under the requested quality
        /// profile. Carries [`RENAME_REASON_FACT`].
        RenameRefused => "MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED",
        /// Moving the file to its new name failed. The file was left as it was.
        RenameFailed => "MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED",
    }
}

/// The file a refusal is about.
pub const MEDIA_FILE_ID_FACT: &str = "mediaFileId";
/// The quality profile key a refusal is about; empty for the main profile.
pub const PROFILE_SLOT_FACT: &str = "profileSlot";
/// The renamer's own reason code for a plan it would not make.
pub const RENAME_REASON_FACT: &str = "renameReason";
/// Present, as `"true"`, when a refused move put the file back as an
/// additional file: its quality profile gained a primary file meanwhile.
pub const RETURNED_AS_ADDITIONAL_FACT: &str = "returnedAsAdditional";

pub const ALL_FACTS: &[&str] = &[
    MEDIA_FILE_ID_FACT,
    PROFILE_SLOT_FACT,
    RENAME_REASON_FACT,
    RETURNED_AS_ADDITIONAL_FACT,
];

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_is_a_distinct_media_file_profile_move_name_in_screaming_snake() {
        let distinct = MediaFileProfileMoveRefusal::CODES
            .iter()
            .collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            MediaFileProfileMoveRefusal::CODES.len(),
            "a reason is listed twice"
        );
        for reason in MediaFileProfileMoveRefusal::CODES {
            assert!(reason.starts_with("MEDIA_FILE_PROFILE_MOVE_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
            assert!(!reason.ends_with('_') && !reason.contains("__"), "{reason}");
        }
    }

    #[test]
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            ALL_FACTS.len(),
            "a fact key is listed twice"
        );
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(
                key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                "{key}"
            );
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }
}
