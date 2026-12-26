pub use crate::resolve::*;
use graphql_turbo::{IntWidth, Schema, SchemaBuilder, SchemaError};

use crate::{mutation::MutationRoot, query::QueryRoot, subscription::SubscriptionRoot};

pub type ApiSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;
/// Recursion-depth ceiling for executable documents, shared by the schema's
/// global limit and the transport-level authentication classifier so the two
/// can never disagree. First-party clients nest at most 5 levels deep, so 32
/// leaves ample headroom for API consumers.
pub const GRAPHQL_RECURSIVE_DEPTH_LIMIT: usize = 32;
/// `Int` carries every number its Rust type holds, so byte sizes and stored
/// integers past 32 bits reach clients unchanged.
pub const GRAPHQL_INT_WIDTH: IntWidth = IntWidth::Bits64;

/// The schema before its data, for the server and for the export alike.
pub(crate) fn schema_builder() -> SchemaBuilder<QueryRoot, MutationRoot, SubscriptionRoot> {
    Schema::build(
        QueryRoot::default(),
        MutationRoot::default(),
        SubscriptionRoot,
    )
    .limit_recursive_depth(GRAPHQL_RECURSIVE_DEPTH_LIMIT)
    .int_width(GRAPHQL_INT_WIDTH)
}

/// The schema as SDL, or what is wrong with its definition.
pub fn export_schema_sdl() -> Result<String, SchemaError> {
    schema_builder().finish().map(|schema| schema.sdl())
}

#[cfg(test)]
mod tests {
    use graphql_turbo::{EmptyMutation, EmptySubscription, Object, Request, Schema, Variables};
    use scryer_interface_media::types::{IntConfigValuePayload, ProviderConfigValueInput};

    struct Echo;

    #[Object]
    impl Echo {
        async fn echo(&self, value: ProviderConfigValueInput) -> Option<IntConfigValuePayload> {
            value.int_value.map(|value| IntConfigValuePayload { value })
        }
    }

    #[tokio::test]
    async fn an_int_past_32_bits_is_read_and_written() {
        let schema = Schema::build(Echo, EmptyMutation, EmptySubscription)
            .int_width(super::GRAPHQL_INT_WIDTH)
            .finish()
            .expect("the schema is valid");
        assert!(schema.sdl().contains("intValue: Int\n"));
        assert!(schema.sdl().contains("value: Int!\n"));

        for value in [i64::from(i32::MAX) + 1, 9_007_199_254_740_991, i64::MIN] {
            let expected = serde_json::json!({ "echo": { "value": value } });
            let literal = schema
                .execute(format!(
                    r#"{{ echo(value: {{ key: "limit", intValue: {value} }}) {{ value }} }}"#
                ))
                .await;
            let variable = schema
                .execute(
                    Request::new(
                        r#"query($value: Int) { echo(value: { key: "limit", intValue: $value }) { value } }"#,
                    )
                    .variables(Variables::from_json(
                        serde_json::json!({ "value": value }),
                    )),
                )
                .await;
            for response in [literal, variable] {
                assert!(response.errors.is_empty(), "{:?}", response.errors);
                assert_eq!(response.data.into_json().unwrap(), expected);
            }
        }
    }
}
