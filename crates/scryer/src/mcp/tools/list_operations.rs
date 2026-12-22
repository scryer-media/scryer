//! `list_operations`: the catalog as compact rows, grouped by skill, or the
//! operations a word search ranks best.

use super::{
    Arguments, ToolContext, ToolEntry, ToolFuture, api_class, coded_error, coded_error_with,
    invalid_argument, local_read, tool,
};
use crate::error_reasons::{HTTP_MCP_SCHEMA_UNREADABLE, HTTP_MCP_SKILL_UNKNOWN};
use crate::mcp::catalog::{CATALOG, DENIED, Operation, SEARCH, one_line};
use crate::mcp::schema_index::{SchemaIndex, schema_index};
use crate::mcp::search::{QUERY_MAX_CHARS, Query, RESULT_LIMIT};
use crate::mcp::server::json_result;
use serde_json::{Map, Value, json};

pub(super) fn entry() -> ToolEntry {
    ToolEntry {
        tool: tool(
            "list_operations",
            "Operations run_query and run_mutation accept, by skill, as [name, kind q|m, purpose] rows; query (words) ranks the best 10, adding skill; uncatalogued: true adds matching /graphql-only root fields.",
            json!({"type": "object", "properties": {
                "skill": {"type": "string"},
                "query": {"type": "string"},
                "uncatalogued": {"type": "boolean"},
            }}),
            local_read(),
        ),
        accepts: &["skill", "query", "uncatalogued"],
        run,
        class: api_class,
    }
}

fn run(context: ToolContext, arguments: Arguments) -> ToolFuture {
    Box::pin(async move {
        let skill = arguments.str("skill", 100)?;
        let query = arguments
            .str("query", QUERY_MAX_CHARS)?
            .map(|text| {
                Query::parse(text)
                    .ok_or_else(|| super::invalid_argument("query", "has no words to search for"))
            })
            .transpose()?;
        let uncatalogued = arguments.bool("uncatalogued")?.unwrap_or(false);
        if uncatalogued && query.is_none() {
            return Err(invalid_argument("uncatalogued", "needs a query"));
        }
        let skills = CATALOG.skills();
        if let Some(skill) = skill
            && !skills.contains(&skill)
        {
            let mut facts = Map::new();
            facts.insert("skills".into(), json!(skills));
            return Ok(coded_error_with(
                "BAD_USER_INPUT",
                HTTP_MCP_SKILL_UNKNOWN,
                "No served operation is in this skill.",
                facts,
            ));
        }
        let wanted =
            |operation: &Operation| skill.is_none_or(|skill| operation.skills.contains(&skill));
        let picked = query.as_ref().map(|query| {
            SEARCH
                .search(query)
                .into_iter()
                .filter_map(|document| CATALOG.operations().get(usize::try_from(document).ok()?))
                .filter(|operation| wanted(operation))
                .take(RESULT_LIMIT)
                .collect::<Vec<_>>()
        });
        // The schema is read only for an operation with no comment of its own.
        let needs_schema = match &picked {
            Some(picked) => picked.iter().any(|operation| operation.purpose.is_none()),
            None => CATALOG
                .operations()
                .iter()
                .any(|operation| wanted(operation) && operation.purpose.is_none()),
        };
        let index = if needs_schema || uncatalogued {
            schema_index(&context.auth).await
        } else {
            None
        };
        if let Some(picked) = picked {
            let rows = picked
                .into_iter()
                .map(|operation| {
                    let shown = skill.or_else(|| operation.skills.first().copied());
                    json!([
                        operation.name,
                        operation.kind.token(),
                        purpose(operation, index.as_deref()),
                        shown,
                    ])
                })
                .collect::<Vec<_>>();
            let mut result = Map::new();
            result.insert("operations".into(), Value::Array(rows));
            if uncatalogued && let Some(query) = &query {
                let Some(index) = index.as_deref() else {
                    return Ok(coded_error(
                        "INTERNAL_SERVER_ERROR",
                        HTTP_MCP_SCHEMA_UNREADABLE,
                        "The schema could not be read.",
                    ));
                };
                result.insert("uncatalogued".into(), uncatalogued_fields(index, query));
            }
            return Ok(json_result(Value::Object(result)));
        }
        let mut groups = Map::new();
        for name in skills
            .iter()
            .filter(|name| skill.is_none_or(|skill| skill == **name))
        {
            let rows = CATALOG
                .operations()
                .iter()
                .filter(|operation| operation.skills.contains(name))
                .map(|operation| row(operation, index.as_deref()))
                .collect::<Vec<_>>();
            groups.insert((*name).to_string(), Value::Array(rows));
        }
        Ok(json_result(Value::Object(groups)))
    })
}

/// The operation's purpose, from its comment or else from the schema's
/// descriptions of the root fields it selects.
fn purpose(operation: &Operation, index: Option<&SchemaIndex>) -> Option<String> {
    operation.purpose.clone().or_else(|| {
        let index = index?;
        let mutation = operation.kind == crate::mcp::catalog::OperationKind::Mutation;
        let described = operation
            .root_fields
            .iter()
            .filter_map(|field| index.root_field(mutation, field))
            .collect::<Vec<_>>()
            .join(" ");
        one_line(&described)
    })
}

fn row(operation: &Operation, index: Option<&SchemaIndex>) -> Value {
    match purpose(operation, index) {
        Some(purpose) => json!([operation.name, operation.kind.token(), purpose]),
        None => json!([operation.name, operation.kind.token()]),
    }
}

/// The root fields matching `query` that no catalog operation selects, as
/// [name, kind, description] rows under the path that runs them. They are
/// schema facts only: the run tools refuse them.
fn uncatalogued_fields(index: &SchemaIndex, query: &Query) -> Value {
    let rows = index
        .search_roots(query)
        .filter(|root| {
            !root.deprecated
                && !DENIED.contains(&root.name.as_str())
                && !CATALOG.selects(root.kind, &root.name)
        })
        .take(RESULT_LIMIT)
        .map(|root| {
            json!([
                root.name,
                root.kind.token(),
                root.description.as_deref().and_then(one_line),
            ])
        })
        .collect::<Vec<_>>();
    json!({"run_at": "/graphql", "fields": rows})
}
