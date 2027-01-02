//! Reasons of checking, saving and evaluating request rules.

crate::reason_codes! {
    /// Why a request rule, or a request judged by one, was refused.
    pub enum RequestRuleReason {
        /// Rule validation failed.
        RuleValidationFailed => "REQUEST_RULE_RULE_VALIDATION_FAILED",
        /// Sample requester was not found.
        SampleRequesterNotFound => "REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND",
        /// Sample library was not found.
        SampleLibraryNotFound => "REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND",
        /// Rule failed to compile.
        CompileFailed => "REQUEST_RULE_COMPILE_FAILED",
        /// Rule evaluation failed.
        RuleEvaluationFailed => "REQUEST_RULE_RULE_EVALUATION_FAILED",
        /// This rule reads facts about specific people, so saving it needs permission to manage permissions. Ask an administrator to save it, or rewrite the rule without those facts.
        PersonTargetingPermissionRequired => "REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED",
        /// Request rule set was not found.
        SetNotFound => "REQUEST_RULE_SET_NOT_FOUND",
        /// A required field is empty.
        FieldRequired => "REQUEST_RULE_FIELD_REQUIRED",
        /// A request may carry at most 16 tags.
        TagLimitExceeded => "REQUEST_RULE_TAG_LIMIT_EXCEEDED",
        /// Tag must not be empty.
        TagRequired => "REQUEST_RULE_TAG_REQUIRED",
        /// A tag may be at most 64 characters long.
        TagTooLong => "REQUEST_RULE_TAG_TOO_LONG",
        /// A tag may not start with the reserved prefix 'scryer:'.
        TagUsesReservedPrefix => "REQUEST_RULE_TAG_USES_RESERVED_PREFIX",
        /// A tag contains an unsupported character; use letters, digits, '.', '_', '-', or spaces.
        TagContainsUnsupportedCharacter => "REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER",
        /// A lease must be from 1 to 3650 days (ten years), or forever.
        LeaseOutOfRange => "REQUEST_RULE_LEASE_OUT_OF_RANGE",
        /// Library was not found.
        LibraryNotFound => "REQUEST_RULE_LIBRARY_NOT_FOUND",
        /// Library facet does not match requested media facet.
        LibraryFacetMismatch => "REQUEST_RULE_LIBRARY_FACET_MISMATCH",
        /// Media requests must include SMG external identifiers.
        MediaRequestsInvalid => "REQUEST_RULE_MEDIA_REQUESTS_INVALID",
        /// Media request id is required.
        MediaRequestIdRequired => "REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED",
        /// Media request was not found.
        MediaRequestNotFound => "REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND",
        /// You may not read this request's decision.
        DecisionReadForbidden => "REQUEST_RULE_DECISION_READ_FORBIDDEN",
        /// Failed to build the request rules engine.
        EngineBuildFailed => "REQUEST_RULE_ENGINE_BUILD_FAILED",
    }
}
