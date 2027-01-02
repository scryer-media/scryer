//! The provider glue of the built-in Newznab and Torznab indexers: which
//! attribute extractor a provider uses, and what each does around the shared
//! search and action paths. The plugins and the host's native backend both
//! run these, so the two cannot drift apart.

pub mod torznab;

use crate::{
    MetadataExtractor, NabContext, NabError as Error, NewznabConfig, PluginActionRequest,
    PluginActionResponse, SearchRequest, SearchResponse, execute_paged_search,
    execute_provider_action, extract_profile_metadata, newznab_connection_test, requested_facet,
    retain_movie_matches_of,
};

/// The provider action that probes a Newznab connection.
const NEWZNAB_CONNECTION_TEST_ACTION: &str = "newznabConnectionTest";

/// A built-in Nab indexer provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NabProvider {
    /// Generic Newznab usenet indexers, with the bundled provider profiles.
    Newznab,
    /// Torznab torrent indexers.
    Torznab,
}

/// The engine's version. The built-in indexer descriptors carry it as their
/// plugin version, so a built-in's version moves only with the engine. It is
/// not the crate's version, which follows the application's.
pub const ENGINE_VERSION: &str = "3.2.3";

impl NabProvider {
    /// Every built-in provider, in the order the host registers them.
    pub const ALL: [Self; 2] = [Self::Newznab, Self::Torznab];

    /// The plugin descriptor the host registers for this built-in, as JSON.
    ///
    /// Tracked beside the engine and changed with it: its `version` is
    /// [`ENGINE_VERSION`], and the host's tests fail when a field disagrees
    /// with what the engine reads.
    pub fn builtin_descriptor_json(self) -> &'static str {
        match self {
            Self::Newznab => include_str!("../../descriptors/newznab.descriptor.json"),
            Self::Torznab => include_str!("../../descriptors/torznab.descriptor.json"),
        }
    }

    /// The one-line description shown for this built-in.
    pub fn builtin_description(self) -> &'static str {
        match self {
            Self::Newznab => include_str!("../../descriptors/newznab.description.txt"),
            Self::Torznab => include_str!("../../descriptors/torznab.description.txt"),
        }
        .trim()
    }

    /// The attribute extractor this provider's results go through.
    pub fn extractor(self) -> MetadataExtractor {
        match self {
            Self::Newznab => extract_profile_metadata,
            Self::Torznab => torznab::torznab_metadata_extractor,
        }
    }

    /// One paged search operation, exactly as the provider's plugin runs it.
    pub async fn search<C: NabContext>(
        self,
        ctx: &C,
        req: &SearchRequest,
    ) -> Result<SearchResponse, Error> {
        let config = NewznabConfig::from_context(ctx)?;
        let mut response = execute_paged_search(ctx, &config, req, self.extractor()).await?;
        match self {
            Self::Newznab => {
                retain_movie_matches_of(&mut response, req, requested_facet(ctx, req));
            }
            Self::Torznab => torznab::apply_magnet_fallback(&mut response),
        }
        Ok(response)
    }

    /// One provider action, exactly as the provider's plugin runs it.
    pub async fn action<C: NabContext>(
        self,
        ctx: &C,
        request: PluginActionRequest,
    ) -> Result<PluginActionResponse, Error> {
        match self {
            Self::Newznab if request.action.trim() == NEWZNAB_CONNECTION_TEST_ACTION => {
                let config = NewznabConfig::from_context(ctx)?;
                Ok(PluginActionResponse {
                    payload: newznab_connection_test(ctx, &config).await?,
                })
            }
            Self::Newznab | Self::Torznab => execute_provider_action(ctx, request).await,
        }
    }
}

#[cfg(test)]
mod tests;
