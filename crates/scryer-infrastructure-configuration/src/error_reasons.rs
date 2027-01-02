//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why a stored lifecycle rule, candidate, step or receipt was refused.
    pub enum LifecycleStoreReason {
        /// accepted lifecycle job receipts require a real job run id
        JobRunIdRequired => "CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED",
        /// a candidate transition must name the states it expects
        CandidateExpectedStatesRequired => "CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED",
        /// failed lifecycle sequence marker does not preserve its step prefix
        StepPrefixMismatch => "CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH",
        /// failed lifecycle sequence marker lacks its failed step id
        FailedStepIdRequired => "CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED",
        /// a generic lifecycle job dispatch must begin in dispatching state
        DispatchStateInvalid => "CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID",
        /// a lifecycle action step claim has an invalid target identity
        StepTargetInvalid => "CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID",
        /// a lifecycle action step claim must start a non-negative running attempt
        StepAttemptInvalid => "CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID",
        /// a lifecycle action step finish must carry an attempt result
        AttemptResultRequired => "CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED",
        /// lifecycle action step does not match its persisted sequence identity
        SequenceIdentityMismatch => "CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH",
        /// a lifecycle job receipt transition must name expected states
        ReceiptExpectedStatesRequired => "CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED",
        /// lifecycle rule {rule_set_id} already has an active candidate for title {title_id}
        CandidateAlreadyActive => "CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE",
        /// This lifecycle rule has action history; disable it instead.
        RuleHasHistory => "CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY",
        /// lifecycle sequence membership is terminal until a confirmed no-match
        MembershipTerminal => "CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL",
        /// lifecycle sequence progress accepts at most 100 candidates per page
        CandidatePageTooLarge => "CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE",
        /// lifecycle sequence receipt projection accepts at most 700 steps
        ReceiptPageTooLarge => "CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE",
        /// lifecycle sequence terminal marker and candidate terminal state disagree
        TerminalStateMismatch => "CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH",
        /// lifecycle sequence terminal marker has invalid expected step ids
        TerminalStepIdsInvalid => "CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID",
        /// lifecycle terminal marker does not match persisted step evidence
        TerminalEvidenceMismatch => "CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH",
        /// a retried lifecycle action step must advance its attempt
        RetryAttemptNotAdvanced => "CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED",
        /// successful lifecycle sequence marker lacks complete step evidence
        SuccessEvidenceIncomplete => "CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE",
    }
}

scryer_application::reason_codes! {
    /// Why a stored setting could not be read or written.
    pub enum SettingReason {
        /// ambiguous setting key {}.{} found in categories: {}
        KeyAmbiguous => "CONFIGURATION_SETTING_KEY_AMBIGUOUS",
        /// scope and key_name are required to delete a setting override
        DeleteIdentityRequired => "CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED",
        /// scope and key_name are required to read a setting
        ReadIdentityRequired => "CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED",
        /// scope and key_name are required to update a setting
        UpdateIdentityRequired => "CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED",
        /// setting value cannot be empty
        ValueEmpty => "CONFIGURATION_SETTING_VALUE_EMPTY",
        /// unknown setting key: {}.{}
        UnknownSettingKey => "CONFIGURATION_UNKNOWN_SETTING_KEY",
    }
}

scryer_application::reason_codes! {
    /// Why the stored quality profiles could not be listed or replaced.
    pub enum QualityProfileStoreReason {
        /// scope is required to list quality profiles
        ScopeRequired => "CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED",
        /// scope is required to replace quality profiles
        ReplacementScopeRequired => "CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED",
    }
}

scryer_application::reason_codes! {
    /// Why a stored rule set was refused.
    pub enum RuleSetReason {
        /// copied rule sets must be ordinary user rules
        CopySourceNotUserRule => "CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE",
        /// rule set is not owned by the requested pack
        PackOwnershipMismatch => "CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH",
    }
}

scryer_application::reason_codes! {
    /// Why the settings of a plugin were refused.
    pub enum PluginSettingsReason {
        /// plugin is no longer installed
        NotInstalled => "CONFIGURATION_PLUGIN_NOT_INSTALLED",
        /// plugin settings require an installed plugin
        SettingsPluginRequired => "CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED",
    }
}

scryer_application::reason_codes! {
    /// Why a stored subtitle provider was refused.
    pub enum SubtitleProviderReason {
        /// at least one subtitle provider config field must be provided
        UpdateEmpty => "CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY",
        /// subtitle provider config {id}
        ConfigNotFound => "CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            LifecycleStoreReason::CODES,
            [
                "CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED",
                "CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED",
                "CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH",
                "CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED",
                "CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID",
                "CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID",
                "CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID",
                "CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED",
                "CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH",
                "CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED",
                "CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE",
                "CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY",
                "CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL",
                "CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE",
                "CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE",
                "CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH",
                "CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID",
                "CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH",
                "CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED",
                "CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE",
            ]
        );
        assert_eq!(
            SettingReason::CODES,
            [
                "CONFIGURATION_SETTING_KEY_AMBIGUOUS",
                "CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED",
                "CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED",
                "CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED",
                "CONFIGURATION_SETTING_VALUE_EMPTY",
                "CONFIGURATION_UNKNOWN_SETTING_KEY",
            ]
        );
        assert_eq!(
            QualityProfileStoreReason::CODES,
            [
                "CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED",
                "CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED",
            ]
        );
        assert_eq!(
            RuleSetReason::CODES,
            [
                "CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE",
                "CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH",
            ]
        );
        assert_eq!(
            PluginSettingsReason::CODES,
            [
                "CONFIGURATION_PLUGIN_NOT_INSTALLED",
                "CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED",
            ]
        );
        assert_eq!(
            SubtitleProviderReason::CODES,
            [
                "CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY",
                "CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND",
            ]
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in [
            LifecycleStoreReason::CODES,
            SettingReason::CODES,
            QualityProfileStoreReason::CODES,
            RuleSetReason::CODES,
            PluginSettingsReason::CODES,
            SubtitleProviderReason::CODES,
        ]
        .into_iter()
        .flatten()
        {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(code.starts_with("CONFIGURATION_"), "{code}");
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'),
                "{code}"
            );
        }
    }
}
