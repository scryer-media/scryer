//! Stable names for the conditions the Sonarr/Radarr compatibility API
//! refuses a request on. Each travels beside the sentence as the error's
//! reason. A name states the condition, never the wording, and is API once
//! released.

/// The command name is not one this API runs.
pub const COMMAND_UNSUPPORTED: &str = "ARR_COMPAT_COMMAND_UNSUPPORTED";
/// The command names no record to act on.
pub const COMMAND_IDS_REQUIRED: &str = "ARR_COMPAT_COMMAND_IDS_REQUIRED";
/// The command names more records than one command may act on.
pub const COMMAND_TOO_MANY_IDS: &str = "ARR_COMPAT_COMMAND_TOO_MANY_IDS";

/// Every reason above.
pub const ALL: &[&str] = &[
    COMMAND_UNSUPPORTED,
    COMMAND_IDS_REQUIRED,
    COMMAND_TOO_MANY_IDS,
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::ALL;

    #[test]
    fn every_reason_is_a_distinct_arr_compat_name_in_screaming_snake() {
        let distinct = ALL.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL.len(), "a reason is listed twice");
        for reason in ALL {
            assert!(reason.starts_with("ARR_COMPAT_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
        }
    }
}
