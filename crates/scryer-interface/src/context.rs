pub use crate::resolve::*;
use async_graphql::{Schema, SchemaBuilder, SchemaError};

use crate::{mutation::MutationRoot, query::QueryRoot, subscription::SubscriptionRoot};

pub type ApiSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;
/// Recursion-depth ceiling for executable documents, shared by the schema's
/// global limit and the transport-level authentication classifier so the two
/// can never disagree. First-party clients nest at most 5 levels deep, so 32
/// leaves ample headroom for API consumers.
pub const GRAPHQL_RECURSIVE_DEPTH_LIMIT: usize = 32;

/// The schema before its data, for the server and for the export alike.
pub(crate) fn schema_builder() -> SchemaBuilder<QueryRoot, MutationRoot, SubscriptionRoot> {
    Schema::build(
        QueryRoot::default(),
        MutationRoot::default(),
        SubscriptionRoot,
    )
    .limit_recursive_depth(GRAPHQL_RECURSIVE_DEPTH_LIMIT)
}

/// The schema as SDL, or what is wrong with its definition.
pub fn export_schema_sdl() -> Result<String, SchemaError> {
    schema_builder().finish().map(|schema| schema.sdl())
}
