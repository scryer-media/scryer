//! Reasons of writing rules, installing and updating rule packs, and judging
//! releases and files by them.

crate::reason_codes! {
    /// Why a change to a rule or rule pack, or an evaluation of one, was refused.
    pub enum RuleReason {
        /// The rule pack is already up to date.
        PackUpToDate => "RULE_PACK_UP_TO_DATE",
        /// The rule uses a retired input field.
        InputRetired => "RULE_INPUT_RETIRED",
        /// Request rules cannot target a person.
        TargetsPerson => "RULE_TARGETS_PERSON",
        /// Rule validation failed.
        ValidationFailed => "RULE_VALIDATION_FAILED",
        /// At least one rule set field must be provided.
        SetFieldRequired => "RULE_SET_FIELD_REQUIRED",
        /// Rule set was not found.
        SetNotFound => "RULE_SET_NOT_FOUND",
        /// This rule is tracked by a community pack. Change its settings through the tracked pack so membership revisions remain atomic, or copy it to customize its content.
        TrackedCommunityPack => "RULE_TRACKED_COMMUNITY_PACK",
        /// This rule is managed by a convenience setting. Change the setting instead of editing the rule directly.
        ManagedConvenienceSetting => "RULE_MANAGED_CONVENIENCE_SETTING",
        /// Managed TRaSH Guides locale packs use their predefined locale policy and cannot be filtered.
        ManagedLocaleFilterForbidden => "RULE_MANAGED_LOCALE_FILTER_FORBIDDEN",
        /// A tag filter only applies to managed rule sets.
        TagFilterOnlyAppliesManagedRuleSets => "RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS",
        /// Rule validation error.
        ValidationError => "RULE_VALIDATION_ERROR",
        /// Only one enabled rule may use an exclusive group.
        OnlyOneEnabledRuleMayUseExclusiveGroup => "RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP",
        /// Failed to build rules engine.
        FailedBuildRulesEngine => "RULE_FAILED_BUILD_RULES_ENGINE",
        /// Media file  of title was not found.
        MediaFileNotFound => "RULE_MEDIA_FILE_NOT_FOUND",
        /// The media file does not cover this episode.
        MediaFileDoesNotCoverEpisode => "RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE",
        /// Episode was not found.
        EpisodeNotFound => "RULE_EPISODE_NOT_FOUND",
        /// The episode does not belong to this title.
        EpisodeDoesNotBelongTitle => "RULE_EPISODE_DOES_NOT_BELONG_TITLE",
        /// An episode cannot be selected when testing a movie rule.
        EpisodeCannotSelectedWhenTestingMovieRule => "RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE",
        /// An episode is required when testing a series or anime rule.
        EpisodeRequiredWhenTestingSeriesAnimeRule => "RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE",
        /// Testing a saved rule cannot include a draft, edit, or copy context.
        TestingSavedRuleCannotIncludeDraftEditCopyContext => "RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT",
        /// A preview requires either a draft or a saved rule set.
        PreviewRequiresEitherDraftSavedRuleSet => "RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET",
        /// A preview cannot edit and copy a rule at the same time.
        PreviewCannotEditCopyRuleSameTime => "RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME",
        /// Copy_disables_source requires a copy source rule set.
        CopyDisablesSourceRequiresCopySourceRuleSet => "RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET",
        /// Managed or tracked rules must be copied before editing.
        ManagedTrackedRulesInvalid => "RULE_MANAGED_TRACKED_RULES_INVALID",
        /// Rules from this pack cannot be copied.
        RulesPackCannotCopied => "RULE_RULES_PACK_CANNOT_COPIED",
        /// Copying a tracked rule requires disabling its source.
        CopyingTrackedRuleRequiresDisablingSource => "RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE",
        /// Rule source uses retired fields.
        SourceUsesRetiredFields => "RULE_SOURCE_USES_RETIRED_FIELDS",
        /// A title is required.
        TitleRequired => "RULE_TITLE_REQUIRED",
        /// Test either a release name or a stored media file, not both.
        TestEitherReleaseNameStoredMediaFileNotBoth => "RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH",
        /// Title and either a release name or a stored media file are required.
        TitleEitherReleaseNameStoredMediaFileRequired => "RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED",
        /// Release name is too large for a scoring preview.
        ReleaseNameTooLargeScoringPreview => "RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW",
        /// A stored media file is scored from its own size and listing facts; size and listing inputs apply only to a release name.
        StoredMediaFileScoredOwnSizeListingFacts => "RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS",
        /// Size bytes cannot be negative.
        SizeBytesCannotNegative => "RULE_SIZE_BYTES_CANNOT_NEGATIVE",
        /// Published at must be an RFC 2822 or RFC 3339 timestamp.
        PublishedInvalid => "RULE_PUBLISHED_INVALID",
        /// Votes cannot be negative.
        VotesCannotNegative => "RULE_VOTES_CANNOT_NEGATIVE",
        /// Indexer languages are too large for a scoring preview.
        IndexerLanguagesTooLargeScoringPreview => "RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW",
        /// Bundled rule pack installation conflicted with another change.
        BundledRulePackInstallationConflictedAnotherChange => "RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE",
        /// Enabled templates must be unique members of the selected pack.
        EnabledTemplatesInvalid => "RULE_ENABLED_TEMPLATES_INVALID",
        /// This rule pack is already installed.
        PackAlreadyInstalled => "RULE_PACK_ALREADY_INSTALLED",
        /// Rule pack installation conflicted with another change.
        PackInstallationConflictedAnotherChange => "RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE",
        /// Rule pack version or digest did not match the verified catalog release.
        PackVersionDigestDidNotMatchVerifiedCatalogRelease => "RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE",
        /// Tracked rule pack was not found.
        TrackedRulePackNotFound => "RULE_TRACKED_RULE_PACK_NOT_FOUND",
        /// Duplicate rule pack template ID.
        PackTemplateIdDuplicated => "RULE_PACK_TEMPLATE_ID_DUPLICATED",
        /// Duplicate rule pack priority template ID.
        PackPriorityTemplateIdDuplicated => "RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED",
        /// Duplicate rule pack tag filter template ID.
        PackTagFilterTemplateIdDuplicated => "RULE_PACK_TAG_FILTER_TEMPLATE_ID_DUPLICATED",
        /// Rule pack settings reference an unknown or removed template.
        PackSettingsReferenceUnknownRemovedTemplate => "RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE",
        /// A tracked rule is missing.
        TrackedRuleRequired => "RULE_TRACKED_RULE_REQUIRED",
        /// Rule set is not tracked by a rule pack.
        SetNotTrackedRulePack => "RULE_SET_NOT_TRACKED_RULE_PACK",
        /// Tracked rule pack automatic updates are disabled.
        TrackedRulePackAutomaticUpdatesDisabled => "RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED",
        /// Rule pack update must be a newer version.
        PackUpdateInvalid => "RULE_PACK_UPDATE_INVALID",
        /// Automatic rule pack updates require a stable patch on the installed major/minor.
        AutomaticRulePackUpdatesRequireStablePatchInstalledMajorMinor => "RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR",
        /// The version is not a valid semantic version.
        VersionInvalid => "RULE_VERSION_INVALID",
        /// Cannot adopt duplicate legacy locale rules for this template.
        CannotAdoptDuplicateLegacyLocaleRules => "RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES",
        /// The rule pack facet is invalid.
        PackFacetInvalid => "RULE_PACK_FACET_INVALID",
        /// Tracked rule pack changed; reload and retry.
        TrackedRulePackChanged => "RULE_TRACKED_RULE_PACK_CHANGED",
        /// Invalid bundled TRaSH pack.
        BundledTrashPackInvalid => "RULE_BUNDLED_TRASH_PACK_INVALID",
        /// Bundled TRaSH pack has an unsupported identity or schema.
        BundledTrashPackUnsupportedIdentitySchema => "RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA",
        /// Bundled TRaSH pack contains no templates.
        BundledTrashPackContainsNoTemplates => "RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES",
        /// The rule source is invalid.
        SourceInvalid => "RULE_SOURCE_INVALID",
        /// A builder document is not an object naming this rule's family and a
        /// document version.
        BuilderModelInvalid => "RULE_BUILDER_MODEL_INVALID",
        /// A builder document is larger than a rule may store.
        BuilderModelTooLarge => "RULE_BUILDER_MODEL_TOO_LARGE",
        /// The rule builder has no schema for the asked family.
        BuilderFamilyUnknown => "RULE_BUILDER_FAMILY_UNKNOWN",
    }
}
