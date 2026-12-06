//! Stable names for the conditions a set of storage mappings is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released. Which mapping and which side a refusal is about
//! travel as facts.

/// More mappings than one executor may hold.
pub const TOO_MANY: &str = "TRANSCODE_STORAGE_MAPPING_TOO_MANY";
/// A mapping's path is empty.
pub const PATH_REQUIRED: &str = "TRANSCODE_STORAGE_MAPPING_PATH_REQUIRED";
/// A mapping's path is longer than a path may be.
pub const PATH_TOO_LONG: &str = "TRANSCODE_STORAGE_MAPPING_PATH_TOO_LONG";
/// A mapping's path is not an absolute POSIX or Windows path.
pub const PATH_NOT_ABSOLUTE: &str = "TRANSCODE_STORAGE_MAPPING_PATH_NOT_ABSOLUTE";
/// A mapping's path holds a control character, a `.` or `..` component, or
/// a name Windows cannot hold, or is a Windows device path.
pub const PATH_INVALID: &str = "TRANSCODE_STORAGE_MAPPING_PATH_INVALID";
/// Two mappings of the executor have the same Scryer path.
pub const DUPLICATE_SCRYER_PREFIX: &str = "TRANSCODE_STORAGE_MAPPING_DUPLICATE_SCRYER_PREFIX";

/// Every reason owned by storage mappings.
pub const ALL: &[&str] = &[
    TOO_MANY,
    PATH_REQUIRED,
    PATH_TOO_LONG,
    PATH_NOT_ABSOLUTE,
    PATH_INVALID,
    DUPLICATE_SCRYER_PREFIX,
];

/// The most mappings one executor may hold.
pub const MAX_MAPPINGS_FACT: &str = "maxMappings";
/// The longest a mapping's path may be, in characters.
pub const MAX_PATH_CHARS_FACT: &str = "maxPathChars";
/// Which mapping, counted from 0 in the order sent.
pub const MAPPING_INDEX_FACT: &str = "mappingIndex";
/// Which side of the mapping: [`SIDE_SCRYER`] or [`SIDE_HOST`].
pub const SIDE_FACT: &str = "side";

/// The [`SIDE_FACT`] value for the path as Scryer sees it.
pub const SIDE_SCRYER: &str = "scryer";
/// The [`SIDE_FACT`] value for the path as the executor sees it.
pub const SIDE_HOST: &str = "host";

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
    /// No mapping of the executor holds the source, or a name below the
    /// mapped prefix cannot be written on the executor's side.
    pub const NO_MAPPING: &str = "TRANSCODE_MAPPED_SOURCE_NO_MAPPING";
    /// Scryer could not open or read the source to take its content proof.
    pub const SOURCE_UNREADABLE: &str = "TRANSCODE_MAPPED_SOURCE_SOURCE_UNREADABLE";
    /// The stored content proof's digest is not 64 hex digits.
    pub const PROOF_MALFORMED: &str = "TRANSCODE_MAPPED_SOURCE_PROOF_MALFORMED";

    /// Every reason a mapped source is unavailable.
    pub const ALL: &[&str] = &[NO_MAPPING, SOURCE_UNREADABLE, PROOF_MALFORMED];
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn unavailable_reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in unavailable::ALL {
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
        for reason in ALL {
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
