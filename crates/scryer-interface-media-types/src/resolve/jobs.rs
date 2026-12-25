use crate::types::jobs::*;
use async_graphql::{Context, Result as GqlResult};
use scryer_interface_core::{
    actor_from_ctx, app_from_ctx, loaders::loaders_from_ctx, to_gql_error,
};

impl From<scryer_application::RefusalFact> for TranscodeJobFactPayload {
    fn from(fact: scryer_application::RefusalFact) -> Self {
        let (value, values) = match fact.value {
            scryer_application::RefusalFactValue::Text(value) => (Some(value), Vec::new()),
            scryer_application::RefusalFactValue::List(values) => (None, values),
        };
        Self {
            key: fact.key.to_string(),
            value,
            values,
        }
    }
}

impl JobSubjectPayload {
    /// Name a job's title and episode, through the request's loaders when
    /// there are any, so the rows of a list share one read of each.
    pub async fn load(
        ctx: &Context<'_>,
        title_id: Option<&str>,
        episode_id: Option<&str>,
    ) -> GqlResult<Option<Self>> {
        let Some(title_id) = title_id else {
            return Ok(None);
        };
        let (title, episode) = if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(title_id.to_owned()).await?;
            let episode = match episode_id {
                Some(id) => loaders.episode.load_one(id.to_owned()).await?,
                None => None,
            };
            (title, episode)
        } else {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = Box::pin(app.get_title(&actor, title_id))
                .await
                .map_err(to_gql_error)?;
            let episode = match episode_id {
                Some(id) => Box::pin(app.get_episode(&actor, id))
                    .await
                    .map_err(to_gql_error)?,
                None => None,
            };
            (title, episode)
        };
        Ok(title.map(|title| Self {
            title_name: title.name,
            season_number: episode
                .as_ref()
                .and_then(|episode| episode.season_number.clone()),
            episode_number: episode.and_then(|episode| episode.episode_number),
        }))
    }
}
