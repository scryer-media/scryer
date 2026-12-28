//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why the plugin host refused an operation.
    pub enum PluginHostReason {
        /// archive plugin path '{}' is not a safe relative path
        ArchivePathUnsafe => "PLUGIN_ARCHIVE_PATH_UNSAFE",
        /// archive plugin path '{}' is outside allowed root '{}'
        ArchivePathOutsideRoot => "PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT",
        /// indexer_host_not_allowed: Host {host} is missing permission for this indexer instance
        IndexerHostForbidden => "PLUGIN_INDEXER_HOST_FORBIDDEN",
        /// Initialized component descriptor differs from embedded metadata
        ComponentDescriptorMismatch => "PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH",
        /// list provider {} reads only a member's own lists and needs that member's linked account
        ListLinkedAccountRequired => "PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED",
        /// Multiple enabled archive extraction plugins support this format. Disable one in Settings → Plugins.
        ArchiveExtractorConflict => "PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT",
        /// network_endpoint_resolution_failed: Cannot resolve this indexer's configured endpoints. Check the selected definition and its endpoint settings; authorities must be HTTP(S) origins available from configuration.
        NetworkEndpointResolutionFailed => "PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED",
        /// subtitle generator input exceeds duration limit ({} > {})
        SubtitleInputTooLong => "PLUGIN_SUBTITLE_INPUT_TOO_LONG",
        /// subtitle generator input exceeds size limit ({} > {})
        SubtitleInputTooLarge => "PLUGIN_SUBTITLE_INPUT_TOO_LARGE",
        /// subtitle generator input path '{}' has no file name
        SubtitleInputFilenameRequired => "PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED",
        /// subtitle generators read only image subtitle streams Scryer has staged
        SubtitleInputNotStaged => "PLUGIN_SUBTITLE_INPUT_NOT_STAGED",
        /// subtitle provider config_json must be a JSON object: {error}
        SubtitleConfigNotObject => "PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT",
        /// subtitle provider '{}' is missing required host bindings: {binding_names}
        SubtitleHostBindingRequired => "PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED",
        /// subtitle sync path '{}' has no file name
        SubtitleSyncFilenameRequired => "PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED",
        /// subtitle sync plugin output escapes the output directory: {}
        SubtitleSyncOutputOutsideDirectory => "PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY",
        /// subtitle sync plugin output exceeds {MAX_REWRITTEN_SUBTITLE_BYTES} bytes
        SubtitleSyncOutputTooLarge => "PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE",
        /// subtitle sync plugin output is not a regular file: {}
        SubtitleSyncOutputNotFile => "PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE",
        /// subtitle sync plugin returned unexpected rewritten subtitle path '{}'
        SubtitleSyncOutputPathMismatch => "PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH",
        /// The selected Newznab provider profile is invalid.
        NewznabProfileInvalid => "PLUGIN_NEWZNAB_PROFILE_INVALID",
        /// The plugin file is not a WebAssembly component.
        ArtifactNotComponent => "PLUGIN_ARTIFACT_NOT_COMPONENT",
        /// the plugin needs {interface}, a WASI version this version of Scryer does not support
        WasiVersionUnsupported => "PLUGIN_WASI_VERSION_UNSUPPORTED",
        /// the archive plugin was built for a WASI version whose files an archive plugin cannot read or write in this version of Scryer
        ArchiveWasiFilesUnsupported => "PLUGIN_ARCHIVE_WASI_FILES_UNSUPPORTED",
    }
}

#[cfg(test)]
mod tests {
    use super::PluginHostReason;

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            PluginHostReason::CODES,
            [
                "PLUGIN_ARCHIVE_PATH_UNSAFE",
                "PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT",
                "PLUGIN_INDEXER_HOST_FORBIDDEN",
                "PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH",
                "PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED",
                "PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT",
                "PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED",
                "PLUGIN_SUBTITLE_INPUT_TOO_LONG",
                "PLUGIN_SUBTITLE_INPUT_TOO_LARGE",
                "PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED",
                "PLUGIN_SUBTITLE_INPUT_NOT_STAGED",
                "PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT",
                "PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED",
                "PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED",
                "PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY",
                "PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE",
                "PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE",
                "PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH",
                "PLUGIN_NEWZNAB_PROFILE_INVALID",
                "PLUGIN_ARTIFACT_NOT_COMPONENT",
                "PLUGIN_WASI_VERSION_UNSUPPORTED",
                "PLUGIN_ARCHIVE_WASI_FILES_UNSUPPORTED",
            ]
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in PluginHostReason::CODES {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(["PLUGIN_"].iter().any(|prefix| code.starts_with(prefix)));
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
            );
        }
    }
}
