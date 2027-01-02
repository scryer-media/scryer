//! Stable names for the conditions a set of storage mappings is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released. Which mapping and which side a refusal is about
//! travel as facts.

crate::reason_codes! {
    /// Why a storage mapping was refused.
    pub enum StorageMappingReason {
        /// More mappings than one executor may hold.
        TooMany => "TRANSCODE_STORAGE_MAPPING_TOO_MANY",
        /// A mapping's path is empty.
        PathRequired => "TRANSCODE_STORAGE_MAPPING_PATH_REQUIRED",
        /// A mapping's path is longer than a path may be.
        PathTooLong => "TRANSCODE_STORAGE_MAPPING_PATH_TOO_LONG",
        /// A mapping's path is not an absolute POSIX or Windows path.
        PathNotAbsolute => "TRANSCODE_STORAGE_MAPPING_PATH_NOT_ABSOLUTE",
        /// A mapping's path holds a control character, a `.` or `..` component, or
        /// a name Windows cannot hold, or is a Windows device path.
        PathInvalid => "TRANSCODE_STORAGE_MAPPING_PATH_INVALID",
        /// Two mappings of the executor have the same Scryer path.
        DuplicateScryerPrefix => "TRANSCODE_STORAGE_MAPPING_DUPLICATE_SCRYER_PREFIX",
    }
}

/// The most mappings one executor may hold.
pub const MAX_MAPPINGS_FACT: &str = "maxMappings";
/// The longest a mapping's path may be, in characters.
pub const MAX_PATH_CHARS_FACT: &str = "maxPathChars";
/// Which mapping, counted from 0 in the order sent.
pub const MAPPING_INDEX_FACT: &str = "mappingIndex";
/// Which side of the mapping: a code of [`MappingSide`].
pub const SIDE_FACT: &str = "side";

crate::reason_codes! {
    /// A side of a mapping, as [`SIDE_FACT`] names it.
    pub enum MappingSide {
        /// The path as Scryer sees it.
        Scryer => "scryer",
        /// The path as the executor sees it.
        Host => "host",
    }
}

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[
    MAX_MAPPINGS_FACT,
    MAX_PATH_CHARS_FACT,
    MAPPING_INDEX_FACT,
    SIDE_FACT,
];

/// Why a pass gets no mapped source and reads its source over the link. These
/// are not refusals of an operator's request: they travel with the pass, so a
/// log or a worker report can say why the mapping was not used.
pub mod unavailable {
    crate::reason_codes! {
        /// Why a job reads its source over the link and not through a storage mapping.
        pub enum MappedSourceReason {
            /// No mapping of the executor holds the source, or a name below the
            /// mapped prefix cannot be written on the executor's side.
            NoMapping => "TRANSCODE_MAPPED_SOURCE_NO_MAPPING",
            /// Scryer could not open or read the source to take its content proof.
            SourceUnreadable => "TRANSCODE_MAPPED_SOURCE_SOURCE_UNREADABLE",
            /// The stored content proof's digest is not 64 hex digits.
            ProofMalformed => "TRANSCODE_MAPPED_SOURCE_PROOF_MALFORMED",
        }
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn unavailable_reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in unavailable::MappedSourceReason::CODES {
            assert!(reason.starts_with("TRANSCODE_MAPPED_SOURCE_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in StorageMappingReason::CODES {
            assert!(reason.starts_with("TRANSCODE_STORAGE_MAPPING_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }

    #[test]
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL_FACTS.len());
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }
}
