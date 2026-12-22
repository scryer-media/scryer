//! What `describe_operation` and `list_operations` read from the served
//! schema: root fields with their arguments, input objects, enums, described
//! scalars and the fields of output objects, and a word index of the root
//! fields. It is built once per process from the schema's SDL, off the async
//! runtime, and never per call. Its size follows the schema, which is fixed
//! for the life of the binary.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use async_graphql::parser::Positioned;
use async_graphql::parser::parse_schema;
use async_graphql::parser::types::{
    BaseType, InputValueDefinition, Type, TypeKind, TypeSystemDefinition,
};

use super::catalog::OperationKind;
use super::search::{Place, Query, TermIndex};
use crate::middleware::AuthState;

pub(crate) struct InputField {
    pub name: String,
    pub ty: String,
    /// The named type under any list and non-null wrappers.
    pub base: String,
    pub description: Option<String>,
    pub default: Option<String>,
}

/// A field of the query or mutation root.
pub(crate) struct RootField {
    pub name: String,
    pub kind: OperationKind,
    pub description: Option<String>,
    pub arguments: Vec<InputField>,
    /// The result type, as written.
    pub returns: String,
    /// The named type under any list and non-null wrappers.
    pub returns_base: String,
    pub deprecated: bool,
}

pub(crate) enum NamedType {
    Input {
        description: Option<String>,
        fields: Vec<InputField>,
    },
    Enum {
        description: Option<String>,
        values: Vec<(String, Option<String>)>,
    },
    Scalar {
        description: String,
    },
}

#[derive(Default)]
pub(crate) struct SchemaIndex {
    /// Query root fields, then mutation root fields, in schema order.
    roots: Vec<RootField>,
    query_roots: HashMap<String, usize>,
    mutation_roots: HashMap<String, usize>,
    types: HashMap<String, NamedType>,
    /// Each output object or interface's fields as (name, type).
    outputs: HashMap<String, Vec<(String, String)>>,
    /// The words of each root field, by position in `roots`.
    root_search: TermIndex,
}

static INDEX: OnceLock<Arc<SchemaIndex>> = OnceLock::new();

/// The index of the schema `auth` serves, built on first use.
pub(crate) async fn schema_index(auth: &AuthState) -> Option<Arc<SchemaIndex>> {
    if let Some(index) = INDEX.get() {
        return Some(index.clone());
    }
    let schema = auth.schema.clone();
    let built = tokio::task::spawn_blocking(move || SchemaIndex::from_sdl(&schema.sdl()))
        .await
        .ok()??;
    Some(INDEX.get_or_init(|| Arc::new(built)).clone())
}

/// The index once a call has built it.
#[cfg(test)]
pub(crate) fn built_index() -> Option<Arc<SchemaIndex>> {
    INDEX.get().cloned()
}

/// The named type under any list and non-null wrappers.
pub(crate) fn base_name(ty: &Type) -> &str {
    match &ty.base {
        BaseType::Named(name) => name.as_str(),
        BaseType::List(inner) => base_name(inner),
    }
}

fn described(description: Option<&Positioned<String>>) -> Option<String> {
    description
        .map(|text| text.node.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|text| !text.is_empty())
}

fn input_field(field: Positioned<InputValueDefinition>) -> InputField {
    let field = field.node;
    InputField {
        name: field.name.node.to_string(),
        ty: field.ty.node.to_string(),
        base: base_name(&field.ty.node).to_string(),
        description: described(field.description.as_ref()),
        default: field.default_value.map(|value| value.node.to_string()),
    }
}

impl SchemaIndex {
    pub(crate) fn from_sdl(sdl: &str) -> Option<Self> {
        let document = parse_schema(sdl).ok()?;
        let mut query_root = "Query".to_string();
        let mut mutation_root = "Mutation".to_string();
        for definition in &document.definitions {
            if let TypeSystemDefinition::Schema(schema) = definition {
                if let Some(name) = &schema.node.query {
                    query_root = name.node.to_string();
                }
                if let Some(name) = &schema.node.mutation {
                    mutation_root = name.node.to_string();
                }
            }
        }
        let mut index = Self::default();
        let mut query_fields = Vec::new();
        let mut mutation_fields = Vec::new();
        for definition in document.definitions {
            let TypeSystemDefinition::Type(definition) = definition else {
                continue;
            };
            let definition = definition.node;
            let name = definition.name.node.to_string();
            let description = described(definition.description.as_ref());
            match definition.kind {
                TypeKind::Object(object) if name == query_root || name == mutation_root => {
                    let kind = if name == query_root {
                        OperationKind::Query
                    } else {
                        OperationKind::Mutation
                    };
                    let fields = object.fields.into_iter().map(|field| {
                        let field = field.node;
                        RootField {
                            name: field.name.node.to_string(),
                            kind,
                            description: described(field.description.as_ref()),
                            arguments: field.arguments.into_iter().map(input_field).collect(),
                            returns: field.ty.node.to_string(),
                            returns_base: base_name(&field.ty.node).to_string(),
                            deprecated: field
                                .directives
                                .iter()
                                .any(|directive| directive.node.name.node == "deprecated"),
                        }
                    });
                    match kind {
                        OperationKind::Query => query_fields.extend(fields),
                        OperationKind::Mutation => mutation_fields.extend(fields),
                    }
                }
                TypeKind::Object(object) => {
                    index.outputs.insert(
                        name,
                        object
                            .fields
                            .into_iter()
                            .map(|field| {
                                (
                                    field.node.name.node.to_string(),
                                    field.node.ty.node.to_string(),
                                )
                            })
                            .collect(),
                    );
                }
                TypeKind::Interface(interface) => {
                    index.outputs.insert(
                        name,
                        interface
                            .fields
                            .into_iter()
                            .map(|field| {
                                (
                                    field.node.name.node.to_string(),
                                    field.node.ty.node.to_string(),
                                )
                            })
                            .collect(),
                    );
                }
                TypeKind::InputObject(input) => {
                    let fields = input.fields.into_iter().map(input_field).collect();
                    index.types.insert(
                        name,
                        NamedType::Input {
                            description,
                            fields,
                        },
                    );
                }
                TypeKind::Enum(enumeration) => {
                    let values = enumeration
                        .values
                        .into_iter()
                        .map(|value| {
                            (
                                value.node.value.node.to_string(),
                                described(value.node.description.as_ref()),
                            )
                        })
                        .collect();
                    index.types.insert(
                        name,
                        NamedType::Enum {
                            description,
                            values,
                        },
                    );
                }
                TypeKind::Scalar => {
                    if let Some(description) = description {
                        index.types.insert(name, NamedType::Scalar { description });
                    }
                }
                TypeKind::Union(_) => {}
            }
        }
        index.roots = query_fields;
        index.roots.extend(mutation_fields);
        for (position, root) in index.roots.iter().enumerate() {
            let roots = match root.kind {
                OperationKind::Query => &mut index.query_roots,
                OperationKind::Mutation => &mut index.mutation_roots,
            };
            roots.insert(root.name.clone(), position);
            let Ok(document) = u32::try_from(position) else {
                break;
            };
            index.root_search.add(document, &root.name, Place::Name);
            for argument in &root.arguments {
                index
                    .root_search
                    .add(document, &argument.name, Place::Variable);
            }
            if let Some(description) = &root.description {
                index.root_search.add(document, description, Place::Purpose);
            }
        }
        Some(index)
    }

    /// The schema's description of a root field of `mutation` or query.
    pub(crate) fn root_field(&self, mutation: bool, name: &str) -> Option<&str> {
        let roots = if mutation {
            &self.mutation_roots
        } else {
            &self.query_roots
        };
        self.roots.get(*roots.get(name)?)?.description.as_deref()
    }

    /// The root field `name`, a query field before a mutation field.
    pub(crate) fn root(&self, name: &str) -> Option<&RootField> {
        let position = self
            .query_roots
            .get(name)
            .or_else(|| self.mutation_roots.get(name))?;
        self.roots.get(*position)
    }

    /// Root fields whose words match `query`, best first.
    pub(crate) fn search_roots(&self, query: &Query) -> impl Iterator<Item = &RootField> {
        self.root_search
            .search(query)
            .into_iter()
            .filter_map(|document| self.roots.get(usize::try_from(document).ok()?))
    }

    /// Every root field, query fields first.
    #[cfg(test)]
    pub(crate) fn roots(&self) -> &[RootField] {
        &self.roots
    }

    pub(crate) fn named(&self, name: &str) -> Option<&NamedType> {
        self.types.get(name)
    }

    /// An output object or interface's fields as (name, type).
    pub(crate) fn output_fields(&self, name: &str) -> Option<&[(String, String)]> {
        self.outputs.get(name).map(Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_reads_roots_inputs_enums_and_described_scalars() {
        let index = SchemaIndex::from_sdl(
            "\"Fixture root.\" type Query {\n  \"Reads a fixture.\" fixture(id: ID!): String\n  bare: Int\n}\n\
type Mutation { \"Writes a fixture.\" saveFixture(input: FixtureInput!): Boolean }\n\
input FixtureInput { \"The kind.\" kind: FixtureKind! = ALPHA\n  tags: [String!] }\n\
enum FixtureKind { \"First.\" ALPHA\n  BETA }\n\
\"A moment.\" scalar FixtureTime\nscalar Undescribed\n",
        )
        .expect("index");
        assert_eq!(index.root_field(false, "fixture"), Some("Reads a fixture."));
        assert_eq!(index.root_field(false, "bare"), None);
        assert_eq!(
            index.root_field(true, "saveFixture"),
            Some("Writes a fixture.")
        );
        let Some(NamedType::Input { fields, .. }) = index.named("FixtureInput") else {
            panic!("input");
        };
        assert_eq!(fields[0].ty, "FixtureKind!");
        assert_eq!(fields[0].base, "FixtureKind");
        assert_eq!(fields[0].default.as_deref(), Some("ALPHA"));
        assert_eq!(fields[1].base, "String");
        assert!(
            matches!(index.named("FixtureKind"), Some(NamedType::Enum { values, .. }) if values.len() == 2)
        );
        assert!(matches!(
            index.named("FixtureTime"),
            Some(NamedType::Scalar { .. })
        ));
        assert!(index.named("Undescribed").is_none());
    }
}
