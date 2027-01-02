#![recursion_limit = "256"]

//! GraphQL API module boundaries.
//!
//! The monolithic `lib.rs` implementation was split into focused modules to align
//! with the architecture guidance while preserving the same public schema and
//! resolver behavior.
// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
#![cfg_attr(not(feature = "resolvers"), allow(unused))]

#[cfg(feature = "resolvers")]
mod resolve;
/// Stands in for the resolvers in the export.
#[cfg(not(feature = "resolvers"))]
mod resolve {}
pub mod context;
#[cfg(feature = "resolvers")]
pub mod metrics_extension;
pub mod mutation;
#[cfg(feature = "resolvers")]
pub mod utils;

pub use resolve::*;
#[cfg(feature = "resolvers")]
pub use scryer_interface_core::refusal::GraphqlErrorCode;
pub use scryer_interface_media::types;
pub use scryer_interface_query as query;
pub use scryer_interface_subscription as subscription;

pub use context::{
    ApiSchema, GRAPHQL_INT_WIDTH, GRAPHQL_RECURSIVE_DEPTH_LIMIT, export_schema_sdl, with_api_limits,
};
