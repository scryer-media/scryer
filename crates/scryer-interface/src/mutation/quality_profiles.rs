use async_graphql::{Context, ID, Object, Result as GqlResult};

use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};
use crate::mappers::from_title_media_file;
use crate::types::*;

#[derive(Default)]
pub(crate) struct QualityProfileMutations;

async fn library_added_quality_profiles(
    ctx: &Context<'_>,
    library_id: &str,
) -> GqlResult<Vec<LibraryQualityProfilePayload>> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .list_library_profile_slot_views(&actor, library_id)
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .map(Into::into)
        .collect())
}

async fn title_quality_profiles(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Vec<TitleQualityProfilePayload>> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .title_quality_profiles(&actor, &[title_id.to_string()])
        .await
        .map_err(to_gql_error)?
        .remove(title_id)
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect())
}

#[Object]
impl QualityProfileMutations {
    /// Add a quality profile to every title of a library, or change an added
    /// one, and return the library's added quality profiles.
    async fn set_library_added_quality_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Library, optional key of the profile to change, and the quality profile."
        )]
        input: SetLibraryAddedQualityProfileInput,
    ) -> GqlResult<Vec<LibraryQualityProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_library_profile_slot(
            &actor,
            input.library_id.as_str(),
            scryer_application::LibraryProfileSlotInput {
                profile_slot: input.key,
                quality_profile_id: input.quality_profile_id.to_string(),
                position: input.position,
                placement: input
                    .placement
                    .unwrap_or(QualityProfilePlacementValue::SameFolder)
                    .into(),
            },
        )
        .await
        .map_err(to_gql_error)?;
        library_added_quality_profiles(ctx, input.library_id.as_str()).await
    }

    /// Remove an added quality profile from a library and return the
    /// library's remaining added quality profiles. Its files stay on disk and
    /// in the catalog; titles stop searching and importing for it.
    async fn remove_library_added_quality_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library the quality profile was added to.")] library_id: ID,
        #[graphql(desc = "Key of the added quality profile.")] key: String,
    ) -> GqlResult<Vec<LibraryQualityProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_library_profile_slot(&actor, library_id.as_str(), &key)
            .await
            .map_err(to_gql_error)?;
        library_added_quality_profiles(ctx, library_id.as_str()).await
    }

    /// Set a title's own choice for one of its added quality profiles: switch
    /// it off or on, or fill it with another quality profile. Returns the
    /// title's quality profiles.
    async fn set_title_quality_profile_choice(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title, key of the added quality profile, and the choice.")]
        input: SetTitleQualityProfileChoiceInput,
    ) -> GqlResult<Vec<TitleQualityProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_title_profile_slot_override(
            &actor,
            input.title_id.as_str(),
            scryer_application::TitleProfileSlotOverrideInput {
                profile_slot: input.key,
                enabled: input.enabled,
                quality_profile_id: input.quality_profile_id.map(|id| id.to_string()),
            },
        )
        .await
        .map_err(to_gql_error)?;
        title_quality_profiles(ctx, input.title_id.as_str()).await
    }

    /// Switch an added quality profile on or off for many titles in one
    /// request. Titles whose library does not add the quality profile, or
    /// that a single title's change would refuse, are left alone and counted
    /// by reason. Switching off keeps the files; titles stop searching and
    /// importing for that profile.
    async fn set_titles_added_quality_profile_enabled(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Titles, the added quality profile, and whether it is on.")]
        input: SetTitlesAddedQualityProfileEnabledInput,
    ) -> GqlResult<BulkQualityProfileSwitchPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_ids = input
            .title_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        Ok(app
            .set_titles_added_quality_profile_enabled(
                &actor,
                &title_ids,
                input.quality_profile_id.as_str(),
                input.enabled,
            )
            .await
            .map_err(to_gql_error)?
            .into())
    }

    /// Drop a title's own choice for an added quality profile, so the
    /// library's stands again. Returns the title's quality profiles.
    async fn clear_title_quality_profile_choice(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title the choice applies to.")] title_id: ID,
        #[graphql(desc = "Key of the added quality profile.")] key: String,
    ) -> GqlResult<Vec<TitleQualityProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_title_profile_slot_override(&actor, title_id.as_str(), &key)
            .await
            .map_err(to_gql_error)?;
        title_quality_profiles(ctx, title_id.as_str()).await
    }

    /// Move a file to another of its title's quality profiles. The file is
    /// renamed for that profile when the naming template asks for it; nothing
    /// is deleted.
    async fn move_media_file_to_quality_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "File and the key of the quality profile to move it to.")]
        input: MoveMediaFileToQualityProfileInput,
    ) -> GqlResult<MoveMediaFileToQualityProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profile_slot =
            scryer_application::parse_quality_profile_key(&input.quality_profile_key)
                .map_err(to_gql_error)?;
        let result = app
            .move_media_file_to_quality_profile(&actor, input.media_file_id.as_str(), profile_slot)
            .await
            .map_err(to_gql_error)?;
        Ok(MoveMediaFileToQualityProfilePayload {
            file: from_title_media_file(result.file),
            previous_path: result.previous_path,
            previous_quality_profile_key: result.previous_profile_slot.as_str().to_string(),
            arrived_as_primary: result.arrived_as_primary,
            left_primary: result.left_primary,
        })
    }
}
