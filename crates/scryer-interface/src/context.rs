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

/// How much one operation may bring, hold and answer: a full library page with
/// nested lists, or the bytes of an uploaded plugin, stays inside of these.
///
/// A bulk edit is one document with a variable and an aliased field for each
/// selected item, and a select-all covers the whole library. The document
/// items and the selections leave room for 100,000 of them, at up to 20 items
/// and 10 selections each.
const GRAPHQL_MAX_INPUT_VALUES: usize = 10_000_000;
const GRAPHQL_MAX_DOCUMENT_ITEMS: usize = 2_000_000;
const GRAPHQL_MAX_SELECTIONS: usize = 1_000_000;
const GRAPHQL_MAX_EXECUTION_ERRORS: usize = 100_000;
const GRAPHQL_MAX_RESPONSE_BYTES: usize = 256 * 1024 * 1024;

/// Sets the limits every schema of this API has.
///
/// The library counts fields and fragments apart, and lets fragments nest far
/// deeper than fields. The authentication classifier counts both together and
/// leaves a deeper document to the schema, so the schema has to refuse one:
/// otherwise a sign-in inside enough fragments would run unclassified.
pub fn with_api_limits<Q, M, S>(builder: SchemaBuilder<Q, M, S>) -> SchemaBuilder<Q, M, S> {
    builder
        .limit_recursive_depth(GRAPHQL_RECURSIVE_DEPTH_LIMIT)
        .limit_nested_selections(GRAPHQL_RECURSIVE_DEPTH_LIMIT)
        .limit_input_values(GRAPHQL_MAX_INPUT_VALUES)
        .limit_document_items(GRAPHQL_MAX_DOCUMENT_ITEMS)
        .limit_selections(GRAPHQL_MAX_SELECTIONS)
        .limit_execution_errors(GRAPHQL_MAX_EXECUTION_ERRORS)
        .limit_response_bytes(GRAPHQL_MAX_RESPONSE_BYTES)
}

/// The schema before its data, for the server and for the export alike.
pub(crate) fn schema_builder() -> SchemaBuilder<QueryRoot, MutationRoot, SubscriptionRoot> {
    with_api_limits(Schema::build(
        QueryRoot::default(),
        MutationRoot::default(),
        SubscriptionRoot,
    ))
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

    /// `depth` fragments in each other around one field.
    fn fragment_chain(depth: usize) -> String {
        let mut document = String::from("{ ...F0 }");
        for index in 0..depth {
            let selected = if index + 1 == depth {
                "__typename".to_string()
            } else {
                format!("...F{}", index + 1)
            };
            document.push_str(&format!(" fragment F{index} on Echo {{ {selected} }}"));
        }
        document
    }

    #[tokio::test]
    async fn fragments_nest_no_deeper_than_the_authentication_classifier_reads() {
        let schema = super::with_api_limits(Schema::build(Echo, EmptyMutation, EmptySubscription))
            .int_width(super::GRAPHQL_INT_WIDTH)
            .finish()
            .expect("the schema is valid");

        let at_limit = schema
            .execute(fragment_chain(super::GRAPHQL_RECURSIVE_DEPTH_LIMIT))
            .await;
        assert!(at_limit.errors.is_empty(), "{:?}", at_limit.errors);

        let beyond = schema
            .execute(fragment_chain(super::GRAPHQL_RECURSIVE_DEPTH_LIMIT + 1))
            .await;
        assert_eq!(beyond.errors.len(), 1, "{:?}", beyond.errors);
        assert_eq!(
            beyond.errors[0].sent_code(),
            Some("TOO_MANY_NESTED_SELECTIONS")
        );
    }

    /// A bulk edit as the web writes one: a variable and an aliased field
    /// for each item, each asking for three fields back.
    #[tokio::test]
    async fn a_bulk_edit_of_100_000_items_is_inside_the_limits() {
        const ITEMS: usize = 100_000;
        let schema = super::with_api_limits(Schema::build(Echo, EmptyMutation, EmptySubscription))
            .int_width(super::GRAPHQL_INT_WIDTH)
            .finish()
            .expect("the schema is valid");

        let mut document = String::from("query Bulk(");
        for index in 0..ITEMS {
            document.push_str(&format!("$input{index}: ProviderConfigValueInput! "));
        }
        document.push_str(") {");
        for index in 0..ITEMS {
            document.push_str(&format!(
                "item{index}: echo(value: $input{index}) {{ kind: value removed: value commandId: value }}\n"
            ));
        }
        document.push('}');
        let variables: serde_json::Map<String, serde_json::Value> = (0..ITEMS)
            .map(|index| {
                (
                    format!("input{index}"),
                    serde_json::json!({ "key": "limit", "intValue": index }),
                )
            })
            .collect();

        let response = schema
            .execute(
                Request::new(document)
                    .variables(Variables::from_json(serde_json::Value::Object(variables))),
            )
            .await;
        assert!(response.errors.is_empty(), "{:?}", response.errors.first());
        let data = response.data.into_json().expect("the data is JSON");
        assert_eq!(data.as_object().map(serde_json::Map::len), Some(ITEMS));
        let last = ITEMS - 1;
        assert_eq!(
            data[format!("item{last}")],
            serde_json::json!({ "kind": last, "removed": last, "commandId": last })
        );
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
