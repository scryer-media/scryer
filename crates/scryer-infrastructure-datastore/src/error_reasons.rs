//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why the database migrations were refused.
    pub enum MigrationReason {
        /// database migration check failed; pending PostgreSQL migrations: {}
        CheckFailed => "DATASTORE_DATABASE_MIGRATION_CHECK_FAILED",
    }
}

#[cfg(test)]
mod tests {
    /// Every enum's codes beside the codes clients know, in order.
    const PINNED: &[(&[&str], &[&str])] = &[(
        super::MigrationReason::CODES,
        &["DATASTORE_DATABASE_MIGRATION_CHECK_FAILED"],
    )];

    #[test]
    fn every_reason_keeps_its_code() {
        for (codes, pinned) in PINNED {
            assert_eq!(codes, pinned);
        }
    }

    #[test]
    fn every_declared_reason_is_listed() {
        let declared = include_str!("error_reasons.rs")
            .lines()
            .filter(|line| line.contains(" => \""))
            .count();
        let listed: usize = PINNED.iter().map(|(_, pinned)| pinned.len()).sum();
        assert_eq!(declared, listed);
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in PINNED.iter().flat_map(|(codes, _)| codes.iter()) {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(["DATASTORE_"].iter().any(|prefix| code.starts_with(prefix)));
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
            );
        }
    }
}
