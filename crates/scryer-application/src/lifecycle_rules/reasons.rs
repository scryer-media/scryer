//! Reasons of the lifecycle area.

crate::reason_codes! {
    /// Why a lifecycle rule, or an action it took, was refused or held.
    pub enum LifecycleReason {
        /// The candidate count changed. Review the current count before arming.
        ArmCountMismatch => "LIFECYCLE_ARM_COUNT_MISMATCH",
        /// Lifecycle exclusion was not found.
        ExclusionNotFound => "LIFECYCLE_EXCLUSION_NOT_FOUND",
        /// The lifecycle rule failed to compile.
        RuleCompileFailed => "LIFECYCLE_RULE_COMPILE_FAILED",
        /// Ambiguous lifecycle file coverage.
        FileCoverageAmbiguous => "LIFECYCLE_FILE_COVERAGE_AMBIGUOUS",
        /// Child deletion requires an episode or season.
        ChildDeletionSubjectRequired => "LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED",
        /// Lifecycle unmonitoring candidate identity does not match its title.
        CandidateTitleMismatch => "LIFECYCLE_CANDIDATE_TITLE_MISMATCH",
        /// Lifecycle file targets changed; another evaluation is required.
        FileTargetsChanged => "LIFECYCLE_FILE_TARGETS_CHANGED",
        /// Lifecycle file ownership changed.
        FileOwnershipChanged => "LIFECYCLE_FILE_OWNERSHIP_CHANGED",
        /// This rule ships with Scryer and cannot be edited. It can be viewed, and its state changed.
        SystemRuleReadOnly => "LIFECYCLE_SYSTEM_RULE_READ_ONLY",
        /// This rule ships with Scryer and cannot be renamed.
        SystemRuleRenameRefused => "LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED",
        /// This rule ships with Scryer and cannot be deleted. Set it to Disabled instead.
        SystemRuleDeleteRefused => "LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED",
        /// This rule has already run actions on your library, and deleting it would erase the record of what it did. Set it to Disabled instead: the rule stops immediately and its history is kept.
        RuleDeleteHasActionHistory => "LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY",
        /// This rule is acting on a title right now. Set it to Disabled, then delete it once that action finishes.
        /// Raised only while one of the rule's candidates is executing; otherwise a rule that never acted is deleted with its candidates.
        RuleDeleteHasActiveCandidates => "LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES",
        /// Rule validation failed.
        RuleValidationFailed => "LIFECYCLE_RULE_VALIDATION_FAILED",
        /// Preview requires between one and fifty subjects.
        PreviewSubjectCountOutOfRange => "LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE",
        /// Rule evaluation failed.
        RuleEvaluationFailed => "LIFECYCLE_RULE_EVALUATION_FAILED",
        /// Preview subject is missing, outside the rule libraries, or does not belong to the selected titles and scope.
        PreviewSubjectOutsideLibraries => "LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES",
        /// This rule reads facts about specific people, so saving it needs permission to manage permissions. Ask an administrator to save it, or rewrite the rule without those facts.
        PersonTargetingPermissionRequired => "LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED",
        /// Lifecycle rule set was not found.
        RuleSetNotFound => "LIFECYCLE_RULE_SET_NOT_FOUND",
        /// Preview accepts at most 50 titles.
        PreviewTitleLimitExceeded => "LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED",
        /// Grace period must be zero or more days.
        GracePeriodInvalid => "LIFECYCLE_GRACE_PERIOD_INVALID",
        /// Grace period must be at most 3650 days (ten years).
        GracePeriodOutOfRange => "LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE",
        /// The rule's current revision stores its action the way builds before
        /// rules declared their own actions did. It is never evaluated or run
        /// until a revision that declares its actions replaces it.
        RuleActionsUnreadable => "LIFECYCLE_RULE_ACTIONS_UNREADABLE",
        /// The rule is armed to run an action that deletes but has no most titles
        /// per run. It still evaluates and previews; its actions do not run until
        /// a maximum is set or the rule is disarmed.
        RuleArmedWithoutMaxTitlesPerRun => "LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN",
        /// Another save gave the rule a new revision first; this save wrote
        /// nothing and can be retried against the current revision.
        RuleRevisionConflict => "LIFECYCLE_RULE_REVISION_CONFLICT",
        /// A previewed subject got neither a decision nor an error from the rule.
        PreviewNoDecision => "LIFECYCLE_PREVIEW_NO_DECISION",
        /// A required field is empty.
        FieldRequired => "LIFECYCLE_FIELD_REQUIRED",
        /// Movie titles do not have an episode inventory.
        MovieHasNoEpisodes => "LIFECYCLE_MOVIE_HAS_NO_EPISODES",
        /// Invalid lifecycle subject kind.
        SubjectKindInvalid => "LIFECYCLE_SUBJECT_KIND_INVALID",
        /// Lifecycle subject ID is required.
        SubjectIdRequired => "LIFECYCLE_SUBJECT_ID_REQUIRED",
        /// Lifecycle subject no longer belongs to this title was not found.
        SubjectNotFound => "LIFECYCLE_SUBJECT_NOT_FOUND",
        /// This rule's action never changes anything, so it can only run as a dry run.
        RuleHasNoEffect => "LIFECYCLE_RULE_HAS_NO_EFFECT",
        /// The rule configuration must be reviewed again before arming deletion; reopen the confirmation.
        ArmConfirmationStale => "LIFECYCLE_ARM_CONFIRMATION_STALE",
        /// The rule changed while confirming; review it again before arming deletion.
        RuleChangedWhileConfirming => "LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING",
        /// Lifecycle sequence step parameters are invalid.
        SequenceStepParametersInvalid => "LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID",
        /// DeleteFiles requires an earlier Unmonitor step.
        DeleteFilesUnmonitorStepMissing => "LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING",
        /// DeleteFiles has an incompatible Unmonitor prerequisite.
        DeleteFilesUnmonitorStepMismatch => "LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH",
        /// The lifecycle rule source is invalid.
        RuleSourceInvalid => "LIFECYCLE_RULE_SOURCE_INVALID",
        /// The rule source defines no action head, so it could never do anything.
        ActionHeadRequired => "LIFECYCLE_ACTION_HEAD_REQUIRED",
        /// A `set_quality_profile` literal names no existing quality profile.
        QualityProfileNotFound => "LIFECYCLE_QUALITY_PROFILE_NOT_FOUND",
        /// A `move_to_library` literal names no library.
        MoveLibraryNotFound => "LIFECYCLE_MOVE_LIBRARY_NOT_FOUND",
        /// A `move_to_library` literal names a library of another media kind
        /// than the rule's libraries.
        MoveLibraryFacetMismatch => "LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH",
        /// A `move_to_root` literal names no configured library root.
        MoveRootNotFound => "LIFECYCLE_MOVE_ROOT_NOT_FOUND",
        /// A transcode head's literal names no transcode profile.
        TranscodeProfileNotFound => "LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND",
        /// A rule that can delete was saved or armed without the most titles it
        /// may act on in one run. The `destructiveActions` extension names the
        /// delete actions that require it.
        RuleMaxTitlesPerRunRequired => "LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED",
        /// The most titles a rule acts on in one run is below one.
        RuleMaxTitlesPerRunInvalid => "LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID",
        /// A request to act now named no rule. Rules act only through their own
        /// fires, so acting now needs the rule to act for.
        ActionRunRuleRequired => "LIFECYCLE_ACTION_RUN_RULE_REQUIRED",
        /// A season's or an episode's files were to be deleted for an added
        /// quality profile. Only the whole title's files of an added profile can
        /// be deleted, which switches that profile off for the title.
        QualityProfilePartialDeleteUnsupported => "LIFECYCLE_QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED",
        /// An evaluation of the whole title reached a file deletion. Files are
        /// deleted only per quality profile.
        WholeTitleFileDeleteRefused => "LIFECYCLE_WHOLE_TITLE_FILE_DELETE_REFUSED",
    }
}
