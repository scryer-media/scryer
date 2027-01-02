//! Stable names for the conditions a request about subtitles is refused on:
//! searching, downloading, uploading, extracting, generating and timing them.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason a subtitle refusal can name. Clients key translations
    /// on the codes, so adding, renaming, or removing one must be deliberate.
    pub enum SubtitleReason {
        /// Select between one and 1000 episodes from the same series.
        BatchSelectionInvalid => "SUBTITLES_BATCH_SELECTION_INVALID",
        /// Subtitle handling is disabled.
        BatchDisabled => "SUBTITLES_BATCH_DISABLED",
        /// No wanted subtitle languages are configured.
        BatchLanguagesRequired => "SUBTITLES_BATCH_LANGUAGES_REQUIRED",
        /// An episode subtitle batch is already running.
        BatchAlreadyRunning => "SUBTITLES_BATCH_ALREADY_RUNNING",
        /// Invalid subtitle language code.
        SubtitleLanguageCodeInvalid => "SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID",
        /// Unsupported subtitle format.
        SubtitleFormatUnsupported => "SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED",
        /// Subtitle provider config name must not be empty.
        SubtitleProviderConfigNameRequired => "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED",
        /// Subtitle provider type must not be empty.
        SubtitleProviderTypeRequired => "SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED",
        /// At least one subtitle provider config field must be provided.
        SubtitleProviderConfigFieldRequired => "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED",
        /// Subtitle provider config was not found.
        SubtitleProviderConfigNotFound => "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND",
        /// No subtitle plugin for provider type was not found.
        SubtitlePluginProviderTypeNotFound => "SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND",
        /// Subtitle provider config_json must be a JSON object.
        SubtitleProviderConfigJsonInvalid => "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID",
        /// File too small for subtitle file hash.
        FileTooSmallSubtitleFileHash => "SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH",
        /// Unsupported subtitle artifact format.
        SubtitleArtifactFormatUnsupported => "SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED",
        /// Subtitle sidecar must not be a symlink.
        SidecarSymlinkForbidden => "SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN",
        /// Subtitle sidecar must be a regular file.
        SubtitleSidecarInvalid => "SUBTITLES_SUBTITLE_SIDECAR_INVALID",
        /// Subtitle sidecar exceeds content probe size limit.
        SubtitleSidecarExceedsContentProbeSizeLimit => "SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT",
        /// Subtitle sidecar changed during content probe.
        SubtitleSidecarChangedDuringContentProbe => "SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE",
        /// No enabled subtitle providers are configured.
        NoEnabledSubtitleProvidersNotConfigured => "SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED",
        /// Subtitle provider  is not configured was not found.
        SubtitleProviderNotNotFound => "SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND",
        /// Media file was not found.
        MediaFileNotFound => "SUBTITLES_MEDIA_FILE_NOT_FOUND",
        /// Title was not found.
        TitleNotFound => "SUBTITLES_TITLE_NOT_FOUND",
        /// Subtitle archive did not contain a supported subtitle file.
        ArchiveSubtitleNotFound => "SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND",
        /// Subtitle artifact exceeds nesting or input limits.
        SubtitleArtifactExceedsNestingInputLimits => "SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS",
        /// Subtitle artifacts contain too many files.
        SubtitleArtifactsContainTooManyFiles => "SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES",
        /// Archive plugin does not support this subtitle archive format.
        ArchivePluginDoesNotSupportSubtitleArchiveFormat => "SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT",
        /// Subtitle archive has multiple equally ranked subtitle files.
        SubtitleArchiveMultipleEquallyRankedSubtitleFiles => "SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES",
        /// Subtitle archive contains too many files.
        SubtitleArchiveContainsTooManyFiles => "SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES",
        /// Archive plugin output escaped output root.
        ArchivePluginOutputEscapedOutputRoot => "SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT",
        /// The subtitle artifact expands beyond the 128 MiB limit.
        SubtitleArtifactExpandsBeyondByteLimit => "SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT",
        /// A subtitle Scryer did not download already sits where the download
        /// would be saved, and Scryer does not overwrite it.
        ExistingSubtitleNotDownloaded => "SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED",
        /// No subtitle language profile has this id.
        ProfileNotFound => "SUBTITLES_PROFILE_NOT_FOUND",
        /// A library or title uses the subtitle language profile, so it is not
        /// deleted.
        ProfileInUse => "SUBTITLES_PROFILE_IN_USE",
        /// The default subtitle language profile cannot be deleted.
        ProfileDefaultNotDeletable => "SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE",
        /// A subtitle language profile needs a name.
        ProfileNameRequired => "SUBTITLES_PROFILE_NAME_REQUIRED",
        /// Another subtitle language profile already has this name.
        ProfileNameTaken => "SUBTITLES_PROFILE_NAME_TAKEN",
        /// The profile's cutoff names a language the profile does not list.
        ProfileCutoffNotInProfile => "SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE",
        /// The cursor of a page of files missing a subtitle is not one the
        /// server handed out.
        MissingCursorInvalid => "SUBTITLES_MISSING_CURSOR_INVALID",
        /// No subtitle is recorded with this id.
        SubtitleNotFound => "SUBTITLES_SUBTITLE_NOT_FOUND",
        /// An uploaded subtitle has no content.
        UploadEmpty => "SUBTITLES_UPLOAD_EMPTY",
        /// The uploaded file could not be read from the request.
        UploadUnreadable => "SUBTITLES_UPLOAD_UNREADABLE",
        /// An uploaded subtitle could not be recorded; the file it wrote was
        /// taken back out when nothing else had changed it.
        UploadNotRecorded => "SUBTITLES_UPLOAD_NOT_RECORDED",
        /// Another subtitle operation is working on this media file; applying a
        /// shift or re-sync waits for nothing and is refused.
        ApplyBusy => "SUBTITLES_APPLY_BUSY",
        /// Applying a shift or re-sync needs the recycle bin for the old file,
        /// and it is off or cannot take files. Nothing was touched.
        ApplyRecycleBinUnavailable => "SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE",
        /// The subtitle file changed or went away while a shift or re-sync was
        /// applied. Nothing was replaced.
        ApplyFileChanged => "SUBTITLES_APPLY_FILE_CHANGED",
        /// The shift or re-sync would leave the subtitle exactly as it is.
        ApplyUnchanged => "SUBTITLES_APPLY_UNCHANGED",
        /// The sync engine did not find a new timing, so there is nothing to
        /// apply.
        ApplyResyncNotAligned => "SUBTITLES_APPLY_RESYNC_NOT_ALIGNED",
        /// The result worked out for an apply differs from the one previewed.
        ApplyPreviewChanged => "SUBTITLES_APPLY_PREVIEW_CHANGED",
        /// An uploaded subtitle is larger than an upload may be.
        UploadTooLarge => "SUBTITLES_UPLOAD_TOO_LARGE",
        /// An uploaded file is not a text subtitle Scryer reads (SRT, ASS, SSA
        /// or WebVTT).
        UploadFormatUnsupported => "SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED",
        /// A file already sits where the uploaded subtitle would be saved, and
        /// an upload never replaces one.
        UploadDestinationTaken => "SUBTITLES_UPLOAD_DESTINATION_TAKEN",
        /// The subtitle is not in a timing format Scryer can shift or re-sync.
        TimingFormatUnsupported => "SUBTITLES_TIMING_FORMAT_UNSUPPORTED",
        /// A timing shift is larger than a shift may be.
        ShiftOutOfRange => "SUBTITLES_SHIFT_OUT_OF_RANGE",
        /// A re-sync reference subtitle is the subtitle being re-synced, or
        /// belongs to another media file.
        ResyncReferenceInvalid => "SUBTITLES_RESYNC_REFERENCE_INVALID",
        /// The chosen audio track does not exist on the media file, or has no
        /// language tag to pick it out by.
        ResyncAudioTrackInvalid => "SUBTITLES_RESYNC_AUDIO_TRACK_INVALID",
        /// The chosen embedded subtitle track could not be read within the
        /// part of the video a re-sync reads for a reference.
        ResyncEmbeddedReadLimit => "SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT",
        /// The subtitle sync plugin is not installed, or too old, so nothing
        /// can be re-synced.
        SyncPluginUnavailable => "SUBTITLES_SYNC_PLUGIN_UNAVAILABLE",
        /// The chosen source is not an image subtitle (a PGS or VobSub track, a
        /// `.sup` file, or an `.idx` and `.sub` pair) of the media file.
        GenerateSourceInvalid => "SUBTITLES_GENERATE_SOURCE_INVALID",
        /// The image track is stored in a way that is not read: an encoding
        /// other than zlib or header stripping, or VobSub without its header.
        GenerateTrackUnsupported => "SUBTITLES_GENERATE_TRACK_UNSUPPORTED",
        /// The image subtitle could not be read: the file is damaged or not
        /// what its name says.
        GenerateInputUnreadable => "SUBTITLES_GENERATE_INPUT_UNREADABLE",
        /// The image subtitle holds no pictures.
        GenerateInputEmpty => "SUBTITLES_GENERATE_INPUT_EMPTY",
        /// The image subtitle is larger than a generator reads.
        GenerateInputTooLarge => "SUBTITLES_GENERATE_INPUT_TOO_LARGE",
        /// Reading the track would read more of the video than generation reads.
        GenerateReadLimit => "SUBTITLES_GENERATE_READ_LIMIT",
        /// No installed subtitle generator reads this codec in this language.
        GenerateGeneratorUnavailable => "SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE",
        /// A subtitle is already being generated for this media file.
        GenerateAlreadyRunning => "SUBTITLES_GENERATE_ALREADY_RUNNING",
        /// A file already exists where the generated subtitle would be saved.
        GenerateDestinationTaken => "SUBTITLES_GENERATE_DESTINATION_TAKEN",
        /// The generated subtitle was written but could not be recorded, so it
        /// was taken back out.
        GenerateNotRecorded => "SUBTITLES_GENERATE_NOT_RECORDED",
        /// The track names no language and none was chosen.
        GenerateLanguageRequired => "SUBTITLES_GENERATE_LANGUAGE_REQUIRED",
        /// A file the generator needs, such as a recognition model, could not
        /// be fetched or did not match its declared size and hash.
        GenerateResourceUnavailable => "SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE",
        /// Image subtitle OCR is turned off in the subtitle settings.
        GenerateDisabled => "SUBTITLES_GENERATE_DISABLED",
        /// Recognition found no text in the image subtitle.
        GenerateNoText => "SUBTITLES_GENERATE_NO_TEXT",
        /// The generated subtitle is larger than a subtitle Scryer writes.
        GenerateOutputTooLarge => "SUBTITLES_GENERATE_OUTPUT_TOO_LARGE",
        /// The generator did not finish within its time budget.
        GenerateTimedOut => "SUBTITLES_GENERATE_TIMED_OUT",
        /// The generator failed for a reason it did not name more closely.
        GenerateFailed => "SUBTITLES_GENERATE_FAILED",
        /// No installed plugin has text correction rules for the subtitle's
        /// language.
        CleanupLanguageUnsupported => "SUBTITLES_CLEANUP_LANGUAGE_UNSUPPORTED",
        /// Text correction reads only SRT subtitles.
        CleanupFormatUnsupported => "SUBTITLES_CLEANUP_FORMAT_UNSUPPORTED",
        /// The text correction plugin failed.
        CleanupFailed => "SUBTITLES_CLEANUP_FAILED",
        /// The nightly OCR run stopped at the end of its run length with files
        /// still waiting.
        OcrBacklogWindowEnded => "SUBTITLES_OCR_BACKLOG_WINDOW_ENDED",
        /// The nightly OCR run could not make a subtitle for some files.
        OcrBacklogFilesFailed => "SUBTITLES_OCR_BACKLOG_FILES_FAILED",
    }
}
