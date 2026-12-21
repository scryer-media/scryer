#![allow(unused)]
use std::collections::HashMap;

use newznab_common::{
    Capabilities, IndexerCategoryModel, IndexerCategoryValueKind, IndexerDescriptor,
    IndexerFeedMode, IndexerLimitCapabilities, IndexerProtocol, IndexerSearchInput,
    IndexerSourceKind, NewznabConfig, PluginActionRequest, PluginActionResponse, PluginDescriptor,
    ProviderDescriptor, SDK_VERSION, SearchRequest, SearchResponse, current_sdk_constraint,
    execute_paged_search, extract_profile_metadata, standard_config_fields,
};
use scryer_plugin_pdk::*;



pub async fn search(req: SearchRequest) -> Result<SearchResponse, Error> {
    let config = NewznabConfig::from_host()?;
    let mut response = execute_paged_search(&config, &req, extract_profile_metadata).await?;
    newznab_common::retain_movie_identity_matches(&mut response, &req);
    Ok(response)
}

async fn action(request: PluginActionRequest) -> Result<PluginActionResponse, Error> {
    if request.action.trim() == "newznabConnectionTest" {
        let config = NewznabConfig::from_host()?;
        return Ok(PluginActionResponse {
            payload: newznab_common::newznab_connection_test(&config).await?,
        });
    }
    newznab_common::execute_provider_action(request).await
}

