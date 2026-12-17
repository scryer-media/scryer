//! Poster overlay reads: settings, per-library enablement, templates and
//! progress, plus template validation and previews.

use async_graphql::{Context, ID, Lookahead, Object, Result as GqlResult};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use scryer_application::AppError;
use scryer_application::overlays::{
    EpisodeMasterCountParts, OverlayDiskEstimateParts, OverviewTemplates,
    PosterOverlayOverviewParts,
};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::{
    OverlayDiskEstimatePayload, OverlayEpisodeMastersPayload, OverlayLimitsPayload,
    OverlayOverviewPayload, OverlayPassPayload, OverlayShippedTemplatePayload,
    OverlayTemplatePayload, OverlayTemplatePreviewPayload, OverlayTemplateShapeValue,
    OverlayTemplateThumbnailPayload, OverlayTemplateThumbnailsInput,
    OverlayTemplateValidationPayload, PlexCollectionListPayload, PlexCollectionPosterInput,
    PlexCollectionPosterPreviewPayload, PosterPushTargetPayload, PreviewOverlayTemplateInput,
};

/// A refusal shown inside a payload: its sentence and its reason code.
fn refusal(error: &AppError) -> Option<(String, Option<String>)> {
    match error {
        AppError::Validation(message) => Some((message.clone(), None)),
        AppError::ValidationRefused {
            message, reason, ..
        } => Some((message.clone(), Some((*reason).to_string()))),
        _ => None,
    }
}

/// The parts of the episode master counts a selection needs: the episode
/// walk only for `withFile`, `ready` or `pending`.
fn episode_master_parts(selected: &Lookahead<'_>) -> EpisodeMasterCountParts {
    EpisodeMasterCountParts {
        episodes: ["withFile", "ready", "pending"]
            .into_iter()
            .any(|field| selected.field(field).exists()),
        failures: ["failed", "topFailureReason"]
            .into_iter()
            .any(|field| selected.field(field).exists()),
    }
}

#[derive(Default)]
pub(crate) struct OverlayQueries;

#[Object]
impl OverlayQueries {
    /// Overlay settings, libraries, templates and progress. Only the parts
    /// selected are read. Requires catalog or library settings access.
    async fn overlays(&self, ctx: &Context<'_>) -> GqlResult<OverlayOverviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selected = ctx.look_ahead();
        let templates = selected.field("templates");
        let parts = PosterOverlayOverviewParts {
            settings: selected.field("settings").exists(),
            libraries: selected.field("libraries").exists(),
            templates: if templates.field("svg").exists() {
                OverviewTemplates::WithSvg
            } else if templates.exists() {
                OverviewTemplates::Summaries
            } else {
                OverviewTemplates::None
            },
            counts: selected.field("counts").exists(),
        };
        let overview = app
            .poster_overlay_overview(&actor, parts)
            .await
            .map_err(to_gql_error)?;
        Ok(overview.into())
    }

    /// The disk space poster and episode overlays are estimated to take in
    /// one library: a fixed average per item built into Scryer times the
    /// library's titles, or its episodes with a file. Only the parts
    /// selected are counted. Requires catalog or library settings access.
    async fn overlay_disk_estimate(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The library.")] library_id: ID,
    ) -> GqlResult<OverlayDiskEstimatePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selected = ctx.look_ahead();
        let parts = OverlayDiskEstimateParts {
            posters: selected.field("posters").exists(),
            episodes: selected.field("episodes").exists(),
        };
        let estimate = app
            .poster_overlay_disk_estimate(&actor, library_id.as_str(), parts)
            .await
            .map_err(to_gql_error)?;
        Ok(estimate.into())
    }

    /// Episode master progress in every library with episode overlays on.
    /// Selecting `failed` or `topFailureReason` reads the failed masters
    /// only. Selecting `withFile`, `ready` or `pending` counts every episode
    /// of those libraries, so ask for them only on an operator's request.
    /// Requires catalog or library settings access.
    async fn overlay_episode_masters(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<OverlayEpisodeMastersPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let counts = app
            .poster_overlay_episode_masters(&actor, episode_master_parts(&ctx.look_ahead()))
            .await
            .map_err(to_gql_error)?;
        Ok(counts.into_iter().map(Into::into).collect())
    }

    /// One custom template with its SVG, for editing; null when there is no
    /// such template. Requires catalog or library settings access.
    async fn overlay_template(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The template.")] id: ID,
    ) -> GqlResult<Option<OverlayTemplatePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let template = app
            .poster_overlay_template(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(template.map(Into::into))
    }

    /// The default template of `shape` as Scryer ships it, which starting
    /// it again restores; null for `EPISODE` where no episode overlay is
    /// drawn. Reads no database. Requires catalog or library settings
    /// access.
    async fn overlay_shipped_template(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Whose default template to read.")] shape: OverlayTemplateShapeValue,
    ) -> GqlResult<Option<OverlayShippedTemplatePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let shipped = app
            .poster_overlay_shipped_template(&actor, shape.into())
            .await
            .map_err(to_gql_error)?;
        Ok(shipped.map(OverlayShippedTemplatePayload::shipped))
    }

    /// The library-wide overlay pass in progress or queued. Cheap enough to
    /// poll while a rebuild runs. Requires catalog or library settings
    /// access.
    async fn overlay_pass(&self, ctx: &Context<'_>) -> GqlResult<OverlayPassPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pass = app
            .poster_overlay_pass(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(pass.into())
    }

    /// Limits the server enforces on overlay and collection poster input.
    /// Constants; reads nothing. Requires a signed-in user.
    async fn overlay_limits(&self, ctx: &Context<'_>) -> GqlResult<OverlayLimitsPayload> {
        actor_from_ctx(ctx)?;
        Ok(OverlayLimitsPayload::current())
    }

    /// Media-server connections rendered posters can be pushed to, each with
    /// its push switch and counts. Requires catalog or library settings
    /// access.
    async fn poster_push_targets(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<PosterPushTargetPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let targets = app
            .poster_push_targets(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(targets.into_iter().map(Into::into).collect())
    }

    /// Public lists and whether each is mirrored into Plex as a collection.
    /// Requires list management permission.
    async fn plex_collection_lists(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<PlexCollectionListPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let lists = app
            .plex_collection_lists(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(lists.into_iter().map(Into::into).collect())
    }

    /// Draw a collection poster design without saving or pushing it.
    /// Requires list management permission.
    async fn preview_plex_collection_poster(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The design to draw.")] input: PlexCollectionPosterInput,
    ) -> GqlResult<PlexCollectionPosterPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let drawn = match input.logo_choice() {
            Ok(logo) => {
                app.preview_plex_collection_poster(
                    &actor,
                    input.subscription_id.as_str(),
                    input.background.as_deref(),
                    input.text.as_deref(),
                    logo,
                )
                .await
            }
            Err(error) => Err(error),
        };
        match drawn {
            Ok(webp) => Ok(PlexCollectionPosterPreviewPayload {
                image: Some(format!("data:image/webp;base64,{}", BASE64.encode(&webp))),
                error: None,
                error_reason: None,
            }),
            Err(error) => match refusal(&error) {
                Some((message, reason)) => Ok(PlexCollectionPosterPreviewPayload {
                    image: None,
                    error: Some(message),
                    error_reason: reason,
                }),
                None => Err(to_gql_error(error)),
            },
        }
    }

    /// Every saved template drawn small on a neutral background with the
    /// sample values, for the template lists. Nothing is saved. Requires
    /// catalog or library settings access.
    async fn overlay_template_thumbnails(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The sample values to draw with.", default)]
        input: OverlayTemplateThumbnailsInput,
    ) -> GqlResult<Vec<OverlayTemplateThumbnailPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let thumbnails = app
            .poster_overlay_template_thumbnails(&actor, &input.sample())
            .await
            .map_err(to_gql_error)?;
        thumbnails
            .into_iter()
            .map(|thumbnail| {
                let (image, error, error_reason) = match thumbnail.image {
                    Ok(webp) => (
                        Some(format!("data:image/webp;base64,{}", BASE64.encode(&webp))),
                        None,
                        None,
                    ),
                    Err(error) => match refusal(&error) {
                        Some((message, reason)) => (None, Some(message), reason),
                        None => return Err(to_gql_error(error)),
                    },
                };
                Ok(OverlayTemplateThumbnailPayload {
                    template_id: ID(thumbnail.template_id),
                    content_hash: thumbnail.content_hash,
                    image,
                    error,
                    error_reason,
                })
            })
            .collect()
    }

    /// Check a template against the format without saving it.
    async fn validate_overlay_template(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The template SVG to check.")] svg: String,
    ) -> GqlResult<OverlayTemplateValidationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        match app.validate_poster_overlay_template(&actor, &svg).await {
            Ok(()) => Ok(OverlayTemplateValidationPayload {
                valid: true,
                error: None,
                error_reason: None,
            }),
            Err(error) => match refusal(&error) {
                Some((message, reason)) => Ok(OverlayTemplateValidationPayload {
                    valid: false,
                    error: Some(message),
                    error_reason: reason,
                }),
                None => Err(to_gql_error(error)),
            },
        }
    }

    /// Render a draft template with sample values for the editor. Nothing
    /// is saved. Requires catalog settings management.
    async fn preview_overlay_template(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The draft template and the sample values to show.")]
        input: PreviewOverlayTemplateInput,
    ) -> GqlResult<OverlayTemplatePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        match app
            .preview_poster_overlay_template(
                &actor,
                &input.svg,
                &input.sample(),
                &input.poster_choice(),
            )
            .await
        {
            Ok(preview) => {
                let background_url = preview
                    .poster
                    .as_ref()
                    .and_then(|poster| poster.poster_url.clone())
                    .or_else(|| {
                        preview
                            .still
                            .as_ref()
                            .map(|still| format!("data:image/webp;base64,{}", BASE64.encode(still)))
                    });
                Ok(OverlayTemplatePreviewPayload {
                    image: Some(format!(
                        "data:image/webp;base64,{}",
                        BASE64.encode(&preview.image)
                    )),
                    background_url,
                    library_poster: preview.poster.is_some(),
                    poster_title_id: preview
                        .poster
                        .as_ref()
                        .map(|poster| ID(poster.title_id.clone())),
                    poster_title_name: preview.poster.map(|poster| poster.name),
                    error: None,
                    error_reason: None,
                })
            }
            Err(error) => match refusal(&error) {
                Some((message, reason)) => Ok(OverlayTemplatePreviewPayload {
                    image: None,
                    background_url: None,
                    library_poster: false,
                    poster_title_id: None,
                    poster_title_name: None,
                    error: Some(message),
                    error_reason: reason,
                }),
                None => Err(to_gql_error(error)),
            },
        }
    }
}

#[cfg(test)]
mod episode_master_selection_tests {
    use super::episode_master_parts;
    use async_graphql::{Context, EmptyMutation, EmptySubscription, Object, Schema, SimpleObject};

    #[derive(SimpleObject)]
    struct Counts {
        with_file: i64,
        ready: i64,
        failed: i64,
        pending: i64,
        top_failure_reason: Option<String>,
    }

    struct Query;

    #[Object]
    impl Query {
        /// Answers with the parts the selection asks for, through the
        /// resolver's own mapping.
        async fn counts(&self, ctx: &Context<'_>) -> Vec<Counts> {
            let parts = episode_master_parts(&ctx.look_ahead());
            let flag = |on: bool| i64::from(on);
            vec![Counts {
                with_file: flag(parts.episodes),
                ready: flag(parts.episodes),
                failed: flag(parts.failures),
                pending: flag(parts.episodes),
                top_failure_reason: None,
            }]
        }
    }

    async fn parts_for(selection: &str) -> (bool, bool) {
        let schema = Schema::new(Query, EmptyMutation, EmptySubscription);
        let response = schema
            .execute(format!("{{ counts {{ {selection} }} }}"))
            .await;
        assert!(response.errors.is_empty(), "{:?}", response.errors);
        let json = response.data.into_json().unwrap();
        let row = &json["counts"][0];
        let episodes = ["withFile", "ready", "pending"]
            .iter()
            .any(|field| row[*field] == 1);
        let failures = row["failed"] == 1;
        (episodes, failures)
    }

    #[tokio::test]
    async fn only_the_episode_fields_ask_for_the_episode_walk() {
        assert_eq!(parts_for("failed topFailureReason").await, (false, true));
        assert!(!parts_for("topFailureReason").await.0);
        assert_eq!(parts_for("failed").await, (false, true));
        assert_eq!(parts_for("withFile failed").await, (true, true));
        assert!(parts_for("ready").await.0);
        assert!(parts_for("pending").await.0);
    }
}
