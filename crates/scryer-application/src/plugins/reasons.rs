//! Stable names for the conditions plugins, the plugin catalog and rule
//! packs refuse on.
//!
//! Each one travels beside the English sentence as `extensions.reason`. A
//! name states the condition, never the wording, and is API once released:
//! reword a sentence freely, but do not rename or reuse its code.
//!
//! What a plugin itself answers is `plugin_failure::PluginFailureReason`.

crate::reason_codes! {
    /// Every reason the plugins area can name. Clients key translations on
    /// the codes, so adding, renaming, or removing one must be deliberate.
    pub enum PluginReason {
        /// This plugin is already installed.
        AlreadyInstalled => "PLUGIN_ALREADY_INSTALLED",
        /// Plugin  not installed was not found.
        ResourceNotFound => "PLUGIN_RESOURCE_NOT_FOUND",
        /// Unknown plugin setting.
        SettingUnknown => "PLUGIN_SETTING_UNKNOWN",
        /// Installed plugin settings descriptor is unavailable.
        InstalledPluginSettingsDescriptorUnavailable => "PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE",
        /// Required plugin setting is missing.
        RequiredPluginSettingRequired => "PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED",
        /// Invalid plugin setting value.
        SettingValueInvalid => "PLUGIN_SETTING_VALUE_INVALID",
        /// Component replacement changed plugin identity.
        ComponentReplacementChangedPluginIdentity => "PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY",
        /// Component descriptor differs from its persisted metadata.
        ComponentDescriptorDiffersPersistedMetadata => "PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA",
        /// This plugin is blocked on this version of Scryer, so it cannot be tested.
        BlockedVersionScryerSoCannotTested => "PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED",
        /// A manual plugin repository must publish exactly one plugin entry.
        ManualPluginRepoMustPublishExactlyOnePluginEntry => "PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY",
        /// The manual plugin repository published a plugin from a different source repository.
        ManualPluginRepoPublishedPluginSourceRepo => "PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO",
        /// Manual plugin upload must be a .wasm or .wasm.zst file.
        ManualPluginUploadInvalid => "PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID",
        /// The manual plugin repository has no SDK-compatible release.
        ManualPluginRepoNoSdkCompatibleRelease => "PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE",
        /// Manual plugin catalog is not UTF-8.
        ManualPluginCatalogNotUtf8 => "PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8",
        /// Manual plugin upload requires explicit risk acknowledgement.
        ManualPluginUploadRequiresExplicitRiskAcknowledgement => "PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT",
        /// Manual plugin upload file name is required.
        ManualPluginUploadFileNameRequired => "PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED",
        /// Manual plugin upload payload is not valid base64.
        ManualPluginUploadPayloadInvalid => "PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID",
        /// This provider type is reserved for first-party code.
        ProviderTypeReservedFirstPartyCode => "PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE",
        /// This is a bundled plugin; uninstall any downloaded override before uploading a local build.
        BundledPlugin => "PLUGIN_BUNDLED_PLUGIN",
        /// Another installation, a built-in or a native client holds this plugin's provider name.
        ProviderNameTaken => "PLUGIN_PROVIDER_NAME_TAKEN",
        /// The uploaded file has the id of a plugin installed from the catalog or a repository.
        UploadReplacesOtherSource => "PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE",
        /// Rule pack catalog changed during download.
        RulePackCatalogChangedDuringDownload => "PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD",
        /// This plugin type is not supported for built-in preparation.
        TypeBuiltPreparationUnsupported => "PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED",
        /// This plugin type is not supported for built-in restore.
        TypeBuiltRestoreUnsupported => "PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED",
        /// The plugin artifact does not include a blake3 digest.
        DoesNotIncludeBlake3Digest => "PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST",
        /// The plugin is missing its stored WASM digest algorithm.
        MissingPersistedWasmDigestAlgorithm => "PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM",
        /// The plugin is missing its stored WASM digest value.
        MissingPersistedWasmDigestValue => "PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE",
        /// The plugin is missing its stored descriptor.
        MissingPersistedDescriptorJson => "PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON",
        /// The plugin's stored descriptor is invalid.
        InvalidPersistedDescriptorJson => "PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON",
        /// The plugin requests the host-process capability, which is reserved for official plugins.
        RequestsHostProcessCapabilityWhichReservedOfficialPlugins => "PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS",
        /// The downloaded plugin's descriptor id does not match the registry id.
        DescriptorIdMismatch => "PLUGIN_DESCRIPTOR_ID_MISMATCH",
        /// The downloaded plugin's plugin type does not match what the registry expects.
        DownloadedPluginPluginTypeButRegistryExpects => "PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS",
        /// The downloaded plugin's provider type does not match what the registry expects.
        DownloadedPluginProviderTypeButRegistryExpects => "PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS",
        /// The downloaded plugin's version does not match the selected release.
        DownloadedPluginVersionButSelectedRelease => "PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE",
        /// The downloaded plugin's SDK version does not match the selected release.
        DownloadedPluginSdkVersionButSelectedRelease => "PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE",
        /// The plugin no longer has a release compatible with this Scryer version.
        NoLongerHostCompatibleReleaseScryerVersion => "PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION",
        /// The plugin is missing its stored WASM payload.
        MissingPersistedWasmPayload => "PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD",
        /// This plugin type is not supported for runtime removal.
        TypeRuntimeRemovalUnsupported => "PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED",
        /// Plugin  is not available from the plugin catalog was not found.
        NotAvailablePluginCatalogNotFound => "PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND",
        /// The plugin's WASM artifact is larger than the 128 MiB limit.
        WasmArtifactTooLarge => "PLUGIN_WASM_ARTIFACT_TOO_LARGE",
        /// The plugin's selected artifact has an unsupported encoding.
        SelectedArtifactUnsupportedEncoding => "PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING",
        /// The plugin's selected artifact is too large to validate.
        SelectedArtifactTooLargeValidateBytes => "PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES",
        /// The plugin's selected artifact is not the size the catalog lists.
        SelectedArtifactBytesMismatch => "PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH",
        /// The catalog version is invalid.
        CatalogVersionInvalid => "PLUGIN_CATALOG_VERSION_INVALID",
        /// The installed version is invalid.
        InstalledVersionInvalid => "PLUGIN_INSTALLED_VERSION_INVALID",
        /// The plugin is already at the selected release's version.
        AlreadyVersionSelectedRelease => "PLUGIN_ALREADY_VERSION_SELECTED_RELEASE",
        /// Official nzbgeek plugin is not available for builtin migration.
        OfficialNzbgeekPluginNotAvailableBuiltinMigrationNotFound => "PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND",
        /// The manual plugin is missing its source repository.
        ManualPluginMissingSourceRepo => "PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO",
        /// This plugin type is not supported for runtime install or update.
        TypeRuntimeUpsertUnsupported => "PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED",
        /// Plugin is no longer installed was not found.
        NoLongerInstalledNotFound => "PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND",
        /// Plugin changed while its runtime was being prepared.
        ChangedWhileRuntimeBeingPrepared => "PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED",
        /// Cannot uninstall built-in plugins; disable them instead.
        CannotUninstallBuiltPlugins => "PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS",
        /// Cannot revert this built-in plugin because no bundled definition is available.
        CannotRevertBuiltPluginNoBundledDefinitionUnavailable => "PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE",
        /// Proxy configuration was not found.
        ProxyConfigurationNotFound => "PLUGIN_PROXY_CONFIGURATION_NOT_FOUND",
        /// Proxy is disabled for this download client.
        ProxyDisabledDownloadClient => "PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT",
        /// Test connection is not supported for this client type.
        TestConnectionUnsupported => "PLUGIN_TEST_CONNECTION_UNSUPPORTED",
        /// Invalid client config_json.
        ClientConfigJsonInvalid => "PLUGIN_CLIENT_CONFIG_JSON_INVALID",
        /// Invalid GitHub repository URL.
        GithubRepositoryUrlInvalid => "PLUGIN_GITHUB_REPOSITORY_URL_INVALID",
        /// Manual plugin repositories must be hosted on github.com.
        ManualPluginRepositoriesInvalid => "PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID",
        /// GitHub owner is missing.
        GithubOwnerRequired => "PLUGIN_GITHUB_OWNER_REQUIRED",
        /// GitHub repo name is missing.
        GithubRepoNameRequired => "PLUGIN_GITHUB_REPO_NAME_REQUIRED",
        /// GitHub repository must include owner and repo.
        GithubRepositoryInvalid => "PLUGIN_GITHUB_REPOSITORY_INVALID",
        /// Invalid plugin catalog v3 JSON.
        CatalogV3JsonInvalid => "PLUGIN_CATALOG_V3_JSON_INVALID",
        /// Invalid plugin catalog redirect JSON.
        CatalogRedirectJsonInvalid => "PLUGIN_CATALOG_REDIRECT_JSON_INVALID",
        /// Plugin signature verification is not compiled into this target.
        SignatureVerificationNotCompiledIntoTarget => "PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET",
        /// The decompressed size limit exceeds this platform's maximum buffer size.
        DecompressedSizeLimitExceedsPlatformSMaximumBufferSize => "PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE",
        /// The decompressed payload exceeds its maximum size.
        DecompressedPayloadExceedsMaximumSizeBytes => "PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES",
        /// The payload is too large to validate its decompressed size.
        PayloadTooLargeValidateDecompressedSize => "PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE",
        /// The payload exceeds its maximum size.
        PayloadExceedsMaximumSizeBytes => "PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES",
        /// Plugin zstd decompression is not compiled into this target.
        ZstdDecompressionNotCompiledIntoTarget => "PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET",
        /// Plugin brotli decompression is not compiled into this target.
        BrotliDecompressionNotCompiledIntoTarget => "PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET",
        /// Plugin zstd compression is not compiled into this target.
        ZstdCompressionNotCompiledIntoTarget => "PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET",
        /// The digest string is invalid.
        DigestStringInvalid => "PLUGIN_DIGEST_STRING_INVALID",
        /// Digest algorithm is missing.
        DigestAlgorithmRequired => "PLUGIN_DIGEST_ALGORITHM_REQUIRED",
        /// The plugin artifact's blake3 digest does not match.
        DigestMismatch => "PLUGIN_DIGEST_MISMATCH",
        /// The digest uses an unsupported algorithm.
        UsesUnsupportedDigestAlgorithm => "PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM",
        /// The plugin artifact is missing a usable blake3 digest.
        MissingUsableBlake3Digest => "PLUGIN_MISSING_USABLE_BLAKE3_DIGEST",
        /// The plugin artifact must include at least one digest.
        ArtifactDigestRequired => "PLUGIN_ARTIFACT_DIGEST_REQUIRED",
        /// The plugin catalog redirect uses an unsupported schema.
        CatalogRedirectSchemaUnsupported => "PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED",
        /// Plugin catalog redirect catalog_version must be greater than zero.
        CatalogRedirectCatalogVersionOutOfRange => "PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE",
        /// Plugin catalog redirect must include at least one artifact.
        CatalogRedirectOutOfRange => "PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE",
        /// The plugin catalog uses an unsupported schema.
        CatalogSchemaUnsupported => "PLUGIN_CATALOG_SCHEMA_UNSUPPORTED",
        /// Plugin catalog version must be greater than zero.
        CatalogVersionOutOfRange => "PLUGIN_CATALOG_VERSION_OUT_OF_RANGE",
        /// The plugin catalog lists the same plugin id more than once.
        IdPluginCatalogDuplicated => "PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED",
        /// The plugin's signer repository does not match its source repository.
        SignerRepoDoesNotMatchSourceRepo => "PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO",
        /// A community source's support tier must be verified_community.
        CommunitySourceSupportTierInvalid => "PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID",
        /// The plugin catalog lists the same community source id more than once.
        CommunitySourceIdPluginCatalogDuplicated => "PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED",
        /// The plugin catalog lists the same rule pack id more than once.
        RulePackIdPluginCatalogDuplicated => "PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED",
        /// A rule pack lists the same release version more than once.
        RulePackReleaseVersionDuplicated => "PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED",
        /// A rule pack has an invalid min_scryer_version.
        RulePackInvalidMinScryerVersion => "PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION",
        /// A rule pack release must include rule_pack_digests.
        RulePackReleaseInvalid => "PLUGIN_RULE_PACK_RELEASE_INVALID",
        /// A plugin has an invalid sdk_constraint.
        SdkConstraintPluginInvalid => "PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID",
        /// A plugin release has an invalid min_scryer_version.
        ReleaseInvalidMinScryerVersion => "PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION",
        /// A plugin release has an invalid max_scryer_version.
        ReleaseInvalidMaxScryerVersion => "PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION",
        /// A plugin release has a min_scryer_version greater than its max_scryer_version.
        ReleaseMinScryerVersionGreaterMaxScryerVersion => "PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION",
        /// A plugin lists the same release version more than once.
        ReleaseVersionPluginDuplicated => "PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED",
        /// A release must include at least one artifact.
        ReleaseOutOfRange => "PLUGIN_RELEASE_OUT_OF_RANGE",
        /// A plugin release has duplicate artifact variant and encoding rows.
        ReleaseDuplicateArtifactVariantEncodingRows => "PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS",
        /// A plugin release artifact must include wasm_digests.
        ReleaseArtifactInvalid => "PLUGIN_RELEASE_ARTIFACT_INVALID",
        /// A plugin release artifact's size must be greater than zero.
        ReleaseArtifactBytesOutOfRange => "PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE",
        /// The URL is invalid; it must use http or https.
        UrlInvalid => "PLUGIN_URL_INVALID",
        /// A required field is empty.
        FieldRequired => "PLUGIN_FIELD_REQUIRED",
        /// The plugin release version is invalid.
        ReleaseVersionInvalid => "PLUGIN_RELEASE_VERSION_INVALID",
        /// A digest must use a supported <algorithm>:<hex> format.
        MustUseSupportedAlgorithmHexDigest => "PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST",
        /// Digest value is missing.
        DigestValueRequired => "PLUGIN_DIGEST_VALUE_REQUIRED",
        /// The digest value must be hexadecimal.
        DigestValueInvalid => "PLUGIN_DIGEST_VALUE_INVALID",
        /// The rule pack's selected artifact has an unsupported encoding.
        RulePackSelectedArtifactUnsupportedEncoding => "PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING",
        /// A community catalog source's approved tier must be verified_community.
        CommunityCatalogSourceApprovedTierInvalid => "PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID",
        /// A community catalog source must publish exactly one plugin.
        CommunityCatalogSourceMustPublishExactlyOnePlugin => "PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN",
        /// A community catalog source must not publish rule packs.
        CommunityRulePackPublishForbidden => "PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN",
        /// A community catalog source must not publish nested community sources.
        CommunitySourceNestingForbidden => "PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN",
        /// The community catalog source published a plugin other than the one it was approved for.
        CommunityCatalogSourcePublishedPlugin => "PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN",
        /// The community catalog source's support tier does not match its approved tier.
        CommunityCatalogSourceSupportTierDoesNotMatchApprovedTier => "PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER",
        /// The community catalog source's signer repository does not match its approved repository.
        CommunityCatalogSourceSignerRepoDoesNotMatchApprovedRepo => "PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO",
        /// The community catalog source's source repository does not match its approved repository.
        CommunityCatalogSourceSourceRepoDoesNotMatchApprovedRepo => "PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO",
        /// The manual plugin catalog source is missing its GitHub repository.
        ManualPluginCatalogSourceMissingGithubRepo => "PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO",
        /// Plugin catalog redirect did not contain any artifacts.
        CatalogArtifactsMissing => "PLUGIN_CATALOG_ARTIFACTS_MISSING",
        /// Plugin catalog redirect did not yield a usable catalog.
        CatalogRedirectDidNotYieldUsableCatalog => "PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG",
        /// Invalid installed pack version.
        InstalledPackVersionInvalid => "PLUGIN_INSTALLED_PACK_VERSION_INVALID",
        /// Rule pack was not found.
        RulePackNotFound => "PLUGIN_RULE_PACK_NOT_FOUND",
        /// The rule pack has no compatible artifact.
        RulePackNoCompatibleArtifact => "PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT",
        /// The rule pack uses an unsupported schema version.
        RulePackUsesUnsupportedSchemaVersion => "PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION",
        /// The rule pack does not match the catalog id and version.
        RulePackDoesNotMatchCatalogIdVersion => "PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION",
        /// The rule pack has an empty required field.
        RulePackEmpty => "PLUGIN_RULE_PACK_EMPTY",
        /// The rule pack contains no rules.
        RulePackContainsNoRules => "PLUGIN_RULE_PACK_CONTAINS_NO_RULES",
        /// The rule pack contains a rule with required fields missing.
        RulePackContainsRuleRequiredFieldsMissing => "PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING",
        /// The rule pack contains a duplicate rule id.
        RulePackContainsDuplicateRuleId => "PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID",
        /// Redirects are not allowed for this plugin artifact.
        ArtifactRedirectsNotAllowed => "PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED",
        /// The plugin artifact download was redirected too many times.
        ArtifactRedirectLimitExceeded => "PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED",
        /// A plugin artifact redirect did not include a Location header.
        ArtifactRedirectDidNotIncludeLocationHeader => "PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER",
        /// A plugin artifact redirect included an invalid Location header.
        ArtifactRedirectIncludedInvalidLocationHeader => "PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER",
        /// A plugin artifact redirect included an invalid Location URL.
        ArtifactRedirectIncludedInvalidLocationUrl => "PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL",
        /// The plugin artifact could not be trusted.
        ArtifactUntrusted => "PLUGIN_ARTIFACT_UNTRUSTED",
        /// The plugin upgrade is blocked by installed components.
        ComponentUpgradeBlocked => "PLUGIN_COMPONENT_UPGRADE_BLOCKED",
        /// The artifact URL resolves to a destination that policy forbids.
        ArtifactDestinationForbidden => "PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN",
        /// The artifact host could not be resolved.
        ArtifactHostUnavailable => "PLUGIN_ARTIFACT_HOST_UNAVAILABLE",
        /// The plugin descriptor is incompatible with this SDK.
        DescriptorSdkIncompatible => "PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE",
        /// The plugin descriptor requests invalid host permissions.
        DescriptorHostPermissionsInvalid => "PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID",
        /// A subtitle generator declares a resource that is not acceptable: a
        /// bad id, a URL that is not https, a bad hash or size, or a repeated id.
        DescriptorResourcesInvalid => "PLUGIN_DESCRIPTOR_RESOURCES_INVALID",
    }
}
