//! Stable names for the conditions a transcoding settings save is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason` on a
//! `VALIDATION_ERROR`, so a client can say the same thing in its own language
//! instead of showing or matching the sentence. A name states the condition,
//! never the wording, and is API once released.
//!
//! A refusal about one window names it in the `windowIndex` extension, its
//! zero-based position in the schedule.

crate::reason_codes! {
    /// Why a transcode schedule was refused.
    pub enum ScheduleReason {
        /// The schedule has more windows than a schedule may hold.
        TooManyWindows => "TRANSCODE_SCHEDULE_TOO_MANY_WINDOWS",
        /// A window names no day of the week.
        WindowWithoutDays => "TRANSCODE_SCHEDULE_WINDOW_WITHOUT_DAYS",
        /// A window's start or end is not a time of day in `HH:MM`.
        WindowTimeInvalid => "TRANSCODE_SCHEDULE_WINDOW_TIME_INVALID",
    }
}

/// The zero-based position of the window a refusal is about.
pub const WINDOW_INDEX_FACT: &str = "windowIndex";
/// The most windows a schedule may hold.
pub const MAX_WINDOWS_FACT: &str = "maxWindows";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[WINDOW_INDEX_FACT, MAX_WINDOWS_FACT];

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ScheduleReason::CODES {
            assert!(reason.starts_with("TRANSCODE_SCHEDULE_"), "{reason}");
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
