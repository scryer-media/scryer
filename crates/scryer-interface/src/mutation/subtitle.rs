use async_graphql::{Context, Enum, ID, InputObject, Object, SimpleObject};
use scryer_application::{
    AppError, DownloadSubtitleForMediaFileRequest, SubtitleSearchStatus as AppSubtitleSearchStatus,
};

use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};

#[derive(InputObject)]
/// Identifies an external subtitle deletion and its optional destructive-action confirmation.
pub struct DeleteExternalSubtitleInput {
    /// External subtitle file ID to delete.
    pub external_subtitle_id: ID,
    /// Fingerprint returned by the required deletion preview.
    pub preview_fingerprint: Option<String>,
    /// Required confirmation text when the preview reports a protected deletion.
    pub typed_confirmation: Option<String>,
}

#[derive(InputObject)]
/// Identifies a provider-backed subtitle to delete and add to the subtitle blocklist.
pub struct BlocklistExternalSubtitleInput {
    /// External subtitle file ID to delete and blocklist.
    pub external_subtitle_id: ID,
    /// Optional operator-supplied reason stored with the blocklist entry.
    pub reason: Option<String>,
    /// Fingerprint returned by the required deletion preview.
    pub preview_fingerprint: Option<String>,
    /// Required confirmation text when the preview reports a protected deletion.
    pub typed_confirmation: Option<String>,
}

type GqlResult<T> = async_graphql::Result<T>;

#[derive(Default)]
pub struct SubtitleMutations;

#[derive(InputObject)]
/// Selects episodes for a background automatic subtitle search.
pub struct EpisodeSubtitleSearchInput {
    /// Series or anime title containing every selected episode.
    pub title_id: ID,
    /// Between one and 1000 episode IDs; duplicates are searched once.
    pub episode_ids: Vec<ID>,
}

#[derive(InputObject)]
/// Selects files missing a subtitle for a background automatic subtitle
/// search.
pub struct SubtitleMissingSearchInput {
    /// Up to 1000 files from the missing list. Empty searches the first 1000
    /// files of the list that the facet and library filters keep.
    #[graphql(default)]
    pub media_file_ids: Vec<ID>,
    /// Facets to search when no files are given; empty means every facet.
    #[graphql(default)]
    pub facets: Vec<crate::types::MediaFacetValue>,
    /// Libraries to search when no files are given; empty means every
    /// library the viewer may manage subtitles in.
    #[graphql(default)]
    pub library_ids: Vec<ID>,
    /// The image subtitle OCR state of the files to search when no files
    /// are given; ANY keeps every file.
    #[graphql(default)]
    pub ocr_state: crate::types::SubtitleMissingOcrFilterValue,
}

#[derive(InputObject)]
/// Selects a media file and language for subtitle provider searches.
pub struct SearchSubtitlesInput {
    /// Media file ID whose release metadata is used for matching.
    pub media_file_id: ID,
    /// Requested subtitle language code; null or blank searches the
    /// administrator's preferred subtitle language.
    pub language: Option<String>,
}

#[derive(InputObject)]
/// Identifies a provider result and its matching metadata for subtitle download.
pub struct DownloadSubtitleInput {
    /// Media file ID that will receive the external subtitle.
    pub media_file_id: ID,
    /// Subtitle provider name; null defaults to OpenSubtitles.
    pub provider: Option<String>,
    /// Provider configuration whose search returned the result
    /// (`SubtitleSearchResult.providerConfigId`). The download goes through
    /// that configuration while it is enabled; null or an unusable one falls
    /// back to the first enabled configuration of the provider.
    pub provider_config_id: Option<ID>,
    /// Provider-specific subtitle file ID.
    pub provider_file_id: String,
    /// Subtitle language code.
    pub language: String,
    /// Whether the subtitle is intended only for forced dialogue; null defaults to false.
    pub forced: Option<bool>,
    /// Whether the subtitle includes hearing-impaired cues; null defaults to false.
    pub hearing_impaired: Option<bool>,
    /// Optional provider match score retained with the downloaded subtitle.
    pub score: Option<i32>,
    /// Optional release information retained for later matching and blocklisting.
    pub release_info: Option<String>,
    /// Optional provider uploader name.
    pub uploader: Option<String>,
    /// Whether the subtitle was translated with generative AI; null defaults to false.
    pub ai_translated: Option<bool>,
    /// Whether the subtitle was machine translated; null defaults to false.
    pub machine_translated: Option<bool>,
}

#[derive(SimpleObject)]
/// Confirms the provider subtitle saved for a media file.
pub struct DownloadSubtitlePayload {
    /// Media file ID that received the subtitle.
    pub media_file_id: ID,
    /// Provider-specific subtitle file ID that was downloaded.
    pub provider_file_id: String,
    /// Whether the subtitle download and import completed.
    pub downloaded: bool,
}

#[derive(SimpleObject)]
/// Reports the result of deleting an external subtitle.
pub struct DeleteExternalSubtitlePayload {
    /// External subtitle ID targeted by the deletion.
    pub id: ID,
    /// Whether the subtitle file and tracked record were deleted.
    pub deleted: bool,
}

#[derive(SimpleObject)]
/// Reports the result of deleting and blocklisting an external subtitle.
pub struct BlocklistExternalSubtitlePayload {
    /// External subtitle ID targeted by the operation.
    pub id: ID,
    /// Whether the subtitle was deleted and its provider result blocklisted.
    pub blocklisted: bool,
}

#[derive(SimpleObject)]
/// Describes a subtitle provider result and its match characteristics.
pub struct SubtitleSearchResult {
    /// Provider that returned the subtitle.
    pub provider: String,
    /// Provider-specific subtitle file ID used for download.
    pub provider_file_id: String,
    /// Subtitle language code.
    pub language: String,
    /// Provider release information; null when unavailable.
    pub release_info: Option<String>,
    /// Raw subtitle match score.
    pub score: i32,
    /// Match score normalized to a percentage.
    pub score_percent: i32,
    /// Whether the subtitle includes hearing-impaired cues.
    pub hearing_impaired: bool,
    /// Whether the subtitle is intended only for forced dialogue.
    pub forced: bool,
    /// Whether the subtitle was translated with generative AI.
    pub ai_translated: bool,
    /// Whether the subtitle was machine translated.
    pub machine_translated: bool,
    /// Provider uploader name; null when unavailable.
    pub uploader: Option<String>,
    /// Provider-reported download count; null when unavailable.
    pub download_count: Option<i64>,
    /// Whether the subtitle matched the media file hash.
    pub hash_matched: bool,
    /// Provider configuration whose search returned this result; pass it back
    /// in `DownloadSubtitleInput.providerConfigId`.
    pub provider_config_id: Option<ID>,
}

/// Why a subtitle search returned the results it did.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum SubtitleSearchStatus {
    /// Providers were queried and the results are the matches they returned.
    Ready,
    /// No subtitle provider is configured and enabled, so nothing was queried.
    NoProviders,
    /// A provider is configured but could not be used for this search, most
    /// often because its credentials or plugin are missing.
    ProviderUnavailable,
    /// Subtitle handling is switched off in catalog settings.
    Disabled,
}

impl From<AppSubtitleSearchStatus> for SubtitleSearchStatus {
    fn from(status: AppSubtitleSearchStatus) -> Self {
        match status {
            AppSubtitleSearchStatus::Ready => Self::Ready,
            AppSubtitleSearchStatus::NoProviders => Self::NoProviders,
            AppSubtitleSearchStatus::ProviderUnavailable => Self::ProviderUnavailable,
            AppSubtitleSearchStatus::Disabled => Self::Disabled,
        }
    }
}

#[derive(SimpleObject)]
/// Reports one subtitle search: what was searched, what the caller may search
/// next, and the provider matches found.
pub struct SubtitleSearchPayload {
    /// Why the search returned these results.
    pub status: SubtitleSearchStatus,
    /// Language code that was actually searched; the requested language when
    /// one was given, otherwise the administrator's preferred language.
    pub language: String,
    /// Subtitle languages an administrator configured, in configured order,
    /// for the language picker.
    pub available_languages: Vec<String>,
    /// Provider matches found for the searched language; empty unless the
    /// status is READY.
    pub results: Vec<SubtitleSearchResult>,
}

fn from_subtitle_match(
    result: scryer_application::subtitles::SubtitleMatch,
) -> SubtitleSearchResult {
    SubtitleSearchResult {
        provider: result.provider,
        provider_file_id: result.provider_file_id,
        language: result.language,
        release_info: result.release_info,
        score: result.score,
        score_percent: result.score_percent,
        hearing_impaired: result.hearing_impaired,
        forced: result.forced,
        ai_translated: result.ai_translated,
        machine_translated: result.machine_translated,
        uploader: result.uploader,
        download_count: result.download_count,
        hash_matched: result.hash_matched,
        provider_config_id: result.provider_config_id.map(ID),
    }
}

#[Object]
impl SubtitleMutations {
    /// Queue automatic subtitle search and download for selected episodes.
    async fn start_episode_subtitle_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The series or anime title and the episodes in it to search.")]
        input: EpisodeSubtitleSearchInput,
    ) -> GqlResult<crate::types::JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = app
            .start_episode_subtitle_search(
                &actor,
                input.title_id.as_str(),
                input.episode_ids.into_iter().map(String::from).collect(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_job_run(run))
    }

    /// Make a text subtitle from an image subtitle of a media file, in the
    /// background, with an installed generator plugin. The result is saved
    /// beside the video, never over a file, and recorded as generated. Needs
    /// Manage Subtitles on the file's library.
    async fn start_subtitle_generation(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The media file, the image subtitle and the language.")]
        input: crate::types::StartSubtitleGenerationInput,
    ) -> GqlResult<crate::types::JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = app
            .start_subtitle_generation(
                &actor,
                input.media_file_id.as_str(),
                &input.source_id,
                input.language,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_job_run(run))
    }

    /// Queue automatic subtitle search and download for files missing a
    /// subtitle, the ones selected or the first 1000 of the list.
    async fn start_subtitle_missing_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The files, or the facets and libraries, to search.")]
        input: SubtitleMissingSearchInput,
    ) -> GqlResult<crate::types::JobRunPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let run = app
            .start_subtitle_missing_search(
                &actor,
                input.media_file_ids.into_iter().map(String::from).collect(),
                input
                    .facets
                    .into_iter()
                    .map(|facet| facet.into_domain())
                    .collect(),
                input.library_ids.into_iter().map(String::from).collect(),
                input.ocr_state.into_application(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_job_run(run))
    }

    /// Search configured providers for subtitles matching a media file, and
    /// report why the search returned what it did.
    async fn search_subtitles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media file ID and, optionally, the subtitle language to search for.")]
        input: SearchSubtitlesInput,
    ) -> GqlResult<SubtitleSearchPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let media_file_id = input.media_file_id.to_string();
        let requested_language = input.language.as_deref();
        let outcome = app
            .search_subtitles_for_media_file(&actor, &media_file_id, requested_language)
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleSearchPayload {
            status: outcome.status.into(),
            language: outcome.language,
            available_languages: outcome.available_languages,
            results: outcome
                .results
                .into_iter()
                .map(from_subtitle_match)
                .collect(),
        })
    }

    /// Download a provider subtitle and save it beside the selected media file.
    async fn download_subtitle(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Provider result, media file ID, language, and matching metadata to retain."
        )]
        input: DownloadSubtitleInput,
    ) -> GqlResult<DownloadSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let media_file_id = input.media_file_id;
        let media_file_id_string = media_file_id.to_string();
        let provider_file_id = input.provider_file_id;
        app.download_subtitle_for_media_file(
            &actor,
            DownloadSubtitleForMediaFileRequest {
                media_file_id: media_file_id_string,
                provider_name: input
                    .provider
                    .unwrap_or_else(|| "opensubtitles".to_string()),
                provider_config_id: input.provider_config_id.map(|id| id.to_string()),
                provider_file_id: provider_file_id.clone(),
                language: input.language,
                forced: input.forced.unwrap_or(false),
                hearing_impaired: input.hearing_impaired.unwrap_or(false),
                score: input.score,
                release_info: input.release_info,
                uploader: input.uploader,
                ai_translated: input.ai_translated.unwrap_or(false),
                machine_translated: input.machine_translated.unwrap_or(false),
            },
        )
        .await
        .map_err(to_gql_error)?;
        Ok(DownloadSubtitlePayload {
            media_file_id,
            provider_file_id,
            downloaded: true,
        })
    }

    /// Save an uploaded subtitle beside a media file. It is saved under
    /// Scryer's subtitle name for its language and flags, never replaces a
    /// file, and is never replaced by an upgrade. Accepts SRT, ASS, SSA and
    /// WebVTT up to 8 MiB.
    async fn upload_subtitle(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media file, language and flags of the subtitle.")]
        input: crate::types::UploadSubtitleInput,
        #[graphql(desc = "The subtitle file, through GraphQL multipart upload.")]
        file: async_graphql::Upload,
    ) -> GqlResult<crate::types::UploadSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let upload = file.value(ctx).map_err(|_| {
            to_gql_error(AppError::validation_refused(
                scryer_application::error_reasons::subtitles::UPLOAD_UNREADABLE,
                "the upload could not be read",
            ))
        })?;
        // The request body, this file included, is already held in memory by
        // the GraphQL layer (bounded by the route's body limit). Refuse an
        // oversized file before copying it.
        if upload.content.len() > scryer_application::subtitles::manual::MAX_MANUAL_SUBTITLE_BYTES {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_application::error_reasons::subtitles::UPLOAD_TOO_LARGE,
                "the subtitle is larger than the upload limit",
            )));
        }
        let record = app
            .upload_subtitle(
                &actor,
                scryer_application::subtitles::manual::UploadSubtitleRequest {
                    media_file_id: input.media_file_id.to_string(),
                    language: input.language,
                    forced: input.forced,
                    hearing_impaired: input.hearing_impaired,
                    file_name: upload.filename,
                    content: upload.content.to_vec(),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::types::UploadSubtitlePayload {
            external_subtitle_id: record.id.into(),
            media_file_id: record.media_file_id.into(),
            language: record.language,
            file_path: record.file_path,
        })
    }

    /// Shift every cue of an external subtitle and put the result in place
    /// of the file, under the same name. The shift is worked out again from
    /// the file as it is now, as `subtitleShiftPreview` does, and must give
    /// the content that preview named. The old file
    /// goes to the recycle bin; with the bin off nothing is changed. Needs
    /// Manage Subtitles on the subtitle's library.
    async fn apply_subtitle_shift(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Subtitle and the shift to apply.")]
        input: crate::types::ApplySubtitleShiftInput,
    ) -> GqlResult<crate::types::AppliedSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let record = app
            .apply_subtitle_shift(
                &actor,
                input.external_subtitle_id.as_str(),
                i64::from(input.offset_ms),
                &input.previewed_content_hash,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::types::AppliedSubtitlePayload::from_record(record))
    }

    /// Run an external SRT subtitle through the cleanup rules for its
    /// language and put the result in place of the file, under the same
    /// name. The rules run again on the file as it is now, as
    /// `subtitleCleanupPreview` does, and must give the content that preview
    /// named. The old file goes to the recycle bin; with the bin off nothing
    /// is changed. Needs Manage Subtitles on the subtitle's library.
    async fn apply_subtitle_cleanup(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Subtitle and the cleanup preview applied.")]
        input: crate::types::ApplySubtitleCleanupInput,
    ) -> GqlResult<crate::types::AppliedSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let record = app
            .apply_subtitle_cleanup(
                &actor,
                input.external_subtitle_id.as_str(),
                &input.previewed_content_hash,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::types::AppliedSubtitlePayload::from_record(record))
    }

    /// Re-sync an external subtitle and put the result in place of the file,
    /// under the same name. The sync engine runs again on the file as it is
    /// now, with the inputs `subtitleResyncPreview` takes, and must give the
    /// content that preview named. The old file goes
    /// to the recycle bin; with the bin off nothing is changed. Needs the
    /// subtitle sync plugin and Manage Subtitles on the subtitle's library.
    async fn apply_subtitle_resync(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Subtitle, what to align it against, and the preview applied.")]
        input: crate::types::ApplySubtitleResyncInput,
    ) -> GqlResult<crate::types::AppliedSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let request = input.resync.to_request().map_err(to_gql_error)?;
        let record = app
            .apply_subtitle_resync(&actor, request, &input.previewed_content_hash)
            .await
            .map_err(to_gql_error)?;
        Ok(crate::types::AppliedSubtitlePayload::from_record(record))
    }

    /// Delete an external subtitle file and its tracked record.
    async fn delete_external_subtitle(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "External subtitle ID plus the required preview fingerprint and any confirmation text."
        )]
        input: DeleteExternalSubtitleInput,
    ) -> GqlResult<DeleteExternalSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let external_subtitle_id = input.external_subtitle_id;
        let external_subtitle_id_string = external_subtitle_id.to_string();
        let preview_fingerprint = input.preview_fingerprint.as_deref().ok_or_else(|| {
            to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED,
                "delete preview confirmation is required before deleting subtitle files on disk",
            ))
        })?;

        app.delete_external_subtitle(
            &actor,
            &external_subtitle_id_string,
            preview_fingerprint,
            input.typed_confirmation.as_deref(),
        )
        .await
        .map_err(to_gql_error)?;

        Ok(DeleteExternalSubtitlePayload {
            id: external_subtitle_id,
            deleted: true,
        })
    }

    /// Delete a provider-backed subtitle and add its provider result to the subtitle blocklist.
    async fn blocklist_external_subtitle(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "External subtitle ID, optional reason, required preview fingerprint, and any confirmation text."
        )]
        input: BlocklistExternalSubtitleInput,
    ) -> GqlResult<BlocklistExternalSubtitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let external_subtitle_id = input.external_subtitle_id;
        let external_subtitle_id_string = external_subtitle_id.to_string();
        let preview_fingerprint = input.preview_fingerprint.as_deref().ok_or_else(|| {
            to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED,
                "delete preview confirmation is required before deleting subtitle files on disk",
            ))
        })?;

        app.blocklist_external_subtitle(
            &actor,
            &external_subtitle_id_string,
            input.reason.as_deref(),
            preview_fingerprint,
            input.typed_confirmation.as_deref(),
        )
        .await
        .map_err(to_gql_error)?;

        Ok(BlocklistExternalSubtitlePayload {
            id: external_subtitle_id,
            blocklisted: true,
        })
    }
}
