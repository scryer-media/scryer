pub use crate::resolve::*;
use graphql_turbo::{Schema, SchemaBuilder, SchemaError};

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

#[cfg(test)]
mod tests {
    /// Byte sizes and stored integers pass the 32 bits of `Int`.
    #[test]
    fn values_past_32_bits_are_long() {
        let sdl = super::export_schema_sdl().expect("the schema is valid");
        for (ty, field) in [
            (
                "type LinkedFilmOtherTitlePreviewPayload",
                "sizeBytes: Long\n",
            ),
            ("type LifecyclePreviewTitle", "totalSizeBytes: Long!\n"),
            ("type LifecycleCandidate", "totalSizeBytes: Long\n"),
            ("type IntConfigValuePayload", "value: Long!\n"),
            ("input ProviderConfigValueInput", "intValue: Long\n"),
            ("input SubmitExternalReleaseInput", "sizeBytes: Long\n"),
            (
                "type TranscodeManagedFfmpegProgress",
                "downloadedBytes: Long!\n",
            ),
            ("type TranscodeManagedFfmpegProgress", "totalBytes: Long!\n"),
        ] {
            let body = sdl
                .split_once(&format!("\n{ty} {{"))
                .and_then(|(_, rest)| rest.split_once("\n}"))
                .map(|(body, _)| format!("{body}\n"))
                .unwrap_or_else(|| panic!("no {ty} in the schema"));
            assert!(body.contains(&format!("\t{field}")), "{ty} {field}{body}");
        }
    }
}
