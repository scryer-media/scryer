// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

pub mod delay_profile_store;
pub mod downloads;
pub mod indexers;
pub mod proxy_config_store;
pub mod upstream_scheduler;

/// HELP text for the indexer metric families owned by this crate. Called from
/// the binary's recorder setup, after the recorder is installed.
pub use indexers::search_client::describe_indexer_metrics;

pub use downloads::clients::describe_download_client_router_metrics;

/// The WebSocket client this crate uses, for tests that speak to a socket of
/// Scryer's own.
#[cfg(feature = "test-support")]
pub use tokio_tungstenite;

pub mod config_store {
    pub use scryer_infrastructure_crypto::config::*;
}

pub mod encryption {
    pub use scryer_infrastructure_crypto::*;
}

pub mod graphql {
    pub use crate::downloads::clients::weaver_graphql as weaver;
}

pub mod queries {
    pub use crate::indexers::db as indexer;
    pub use scryer_infrastructure_sql::runtime as sql_runtime;
}

mod error_reasons;
#[cfg(test)]
mod test_alloc;
