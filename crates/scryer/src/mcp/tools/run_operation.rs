//! `run_query` and `run_mutation`: one catalog operation, run through
//! GraphQL as the key's account with the caller's variables unchanged. A
//! mutation with lasting effects runs only on a second call that carries the
//! `confirm_token` the first call returned; see [`crate::mcp::confirm`].

use super::describe_operation::{NAME_MAX_CHARS, find_operation, skill_property};
use super::{
    Arguments, ToolContext, ToolEntry, ToolFuture, coded_error_with, error_entry, execute,
    invalid_argument, tool,
};
use crate::error_reasons::{
    HTTP_MCP_CONFIRMATION_MISMATCH, HTTP_MCP_CONFIRMATION_UNKNOWN,
    HTTP_MCP_OPERATION_KIND_MISMATCH, HTTP_MCP_RESULT_TOO_LARGE,
};
use crate::mcp::catalog::{CATALOG, Operation, OperationKind, Resolution};
use crate::mcp::confirm::{self, CONFIRM_TTL, Redemption, TOKEN_CHARS};
use crate::mcp::schema_index::{NamedType, SchemaIndex, base_name, schema_index};
use crate::mcp::server::{graphql_value, json_error, json_result, text_result};
use crate::rate_limit::GraphqlRateLimitClass;
use async_graphql::parser::types::{BaseType, Type};
use rmcp::model::{CallToolResult, ToolAnnotations};
use serde_json::{Map, Value, json};

/// The GraphQL scalar limits, offsets and page sizes are written in.
const INT_SCALAR: &str = "Int";

fn schema(confirmable: bool) -> Value {
    let mut properties = json!({
        "name": {"type": "string"},
        "skill": skill_property(),
        "variables": {"type": "object"},
    });
    if confirmable {
        properties["confirm_token"] = json!({"type": "string"});
    }
    json!({"type": "object", "properties": properties, "required": ["name"]})
}

pub(super) fn query_entry() -> ToolEntry {
    ToolEntry {
        // Some queries ask an indexer, download client or other service.
        tool: tool(
            "run_query",
            "Runs a catalog query with its variables as this account.",
            schema(false),
            ToolAnnotations::new().read_only(true).open_world(true),
        ),
        accepts: &["name", "skill", "variables"],
        run: |context, arguments| run(context, arguments, OperationKind::Query),
        class: |arguments| class(arguments, OperationKind::Query),
    }
}

pub(super) fn mutation_entry() -> ToolEntry {
    ToolEntry {
        tool: tool(
            "run_mutation",
            "Runs a catalog mutation as this account. A lasting one first returns a summary and \
confirm_token: show the person, rerun with the token only after they agree.",
            schema(true),
            ToolAnnotations::new()
                .read_only(false)
                .destructive(true)
                .idempotent(false)
                .open_world(true),
        ),
        accepts: &["name", "skill", "variables", "confirm_token"],
        run: |context, arguments| run(context, arguments, OperationKind::Mutation),
        class: |arguments| class(arguments, OperationKind::Mutation),
    }
}

/// The class `/graphql` charges the named operation to, when the arguments
/// name one operation of this tool's kind; one API request otherwise, as
/// for any refusal.
fn class(arguments: &Arguments, expected: OperationKind) -> GraphqlRateLimitClass {
    let Ok(Some(name)) = arguments.str("name", NAME_MAX_CHARS) else {
        return GraphqlRateLimitClass::Api;
    };
    let Ok(skill) = arguments.str("skill", NAME_MAX_CHARS) else {
        return GraphqlRateLimitClass::Api;
    };
    match CATALOG.resolve(name, skill) {
        Resolution::Found(operation) if operation.kind == expected => operation.class,
        _ => GraphqlRateLimitClass::Api,
    }
}

fn run(context: ToolContext, mut arguments: Arguments, expected: OperationKind) -> ToolFuture {
    Box::pin(async move {
        let name = arguments.required_str("name", NAME_MAX_CHARS)?.to_string();
        let confirm_token = arguments
            .str("confirm_token", TOKEN_CHARS)?
            .map(str::to_owned);
        let variables = match arguments.take("variables") {
            None => None,
            Some(Value::Object(variables)) => Some(Value::Object(variables)),
            Some(_) => return Err(invalid_argument("variables", "must be an object")),
        };
        let operation = match find_operation(&arguments, &name)? {
            Ok(operation) => operation,
            Err(refused) => return Ok(refused),
        };
        if operation.kind != expected {
            let mut facts = Map::new();
            facts.insert("tool".into(), json!(operation.kind.tool()));
            return Ok(coded_error_with(
                "BAD_USER_INPUT",
                HTTP_MCP_OPERATION_KIND_MISMATCH,
                "This operation runs through the other run tool.",
                facts,
            ));
        }
        if confirm::needs_confirmation(operation)
            && let Some(refused) =
                confirm_or_refuse(&context, operation, variables.as_ref(), confirm_token)
        {
            return Ok(refused);
        }
        let mut request =
            async_graphql::Request::new(operation.text).operation_name(operation.name.as_str());
        if let Some(variables) = variables {
            request = request.variables(async_graphql::Variables::from_json(variables));
        }
        let (value, failed) = graphql_value(execute(&context, request).await);
        let text = value.to_string();
        // The paging facts are worked out only for a result that is refused.
        let paging = if text.len() > context.result_max_bytes {
            let index = schema_index(&context.auth).await;
            paging_variables(operation, index.as_deref())
        } else {
            Map::new()
        };
        Ok(capped(
            value,
            text,
            failed,
            context.result_max_bytes,
            expected,
            paging,
        ))
    })
}

/// `None` when `token` confirms exactly this call by this key; otherwise the
/// result to return instead, which runs nothing: a fresh token and summary
/// for a call with no token, a refusal for a token that does not fit.
fn confirm_or_refuse(
    context: &ToolContext,
    operation: &Operation,
    variables: Option<&Value>,
    token: Option<String>,
) -> Option<CallToolResult> {
    let Some(key_id) = context.caller.api_key_id() else {
        // Admission takes API keys only; nothing to bind a token to.
        return Some(coded_error_with(
            "UNAUTHORIZED",
            HTTP_MCP_CONFIRMATION_UNKNOWN,
            "Confirmations need an API key.",
            Map::new(),
        ));
    };
    let user_id = context.caller.user().id.as_str();
    let binding = confirm::binding(operation, variables);
    let Some(token) = token else {
        let token = context.confirmations.issue(key_id, user_id, binding);
        tracing::info!(
            operation = %operation.name,
            api_key_id = %key_id,
            "MCP mutation awaiting confirmation"
        );
        return Some(confirmation_request(operation, variables, token, context));
    };
    match context
        .confirmations
        .redeem(&token, key_id, user_id, binding)
    {
        Redemption::Accepted => {
            tracing::info!(
                operation = %operation.name,
                api_key_id = %key_id,
                "MCP mutation confirmed"
            );
            None
        }
        Redemption::Unknown => Some(coded_error_with(
            "BAD_USER_INPUT",
            HTTP_MCP_CONFIRMATION_UNKNOWN,
            "This confirmation is unknown, expired or used; call again without it for a new one.",
            Map::new(),
        )),
        Redemption::Mismatch => Some(coded_error_with(
            "BAD_USER_INPUT",
            HTTP_MCP_CONFIRMATION_MISMATCH,
            "This confirmation was for a different call and is now spent; confirm the changed call again.",
            Map::new(),
        )),
    }
}

/// What a person approves: the operation, its purpose from the skill and the
/// variables, secrets hidden and long lists shown as their counts, which
/// `list_counts` also names by path. Variables still too large for a result
/// are left out and counted instead. Nothing here ran.
fn confirmation_request(
    operation: &Operation,
    variables: Option<&Value>,
    token: String,
    context: &ToolContext,
) -> CallToolResult {
    let mut summary = Map::new();
    summary.insert("operation".into(), json!(operation.name));
    summary.insert("skills".into(), json!(operation.skills));
    if let Some(purpose) = &operation.purpose {
        summary.insert("purpose".into(), json!(purpose));
    }
    if let Some(variables) = variables {
        let mut counts = Map::new();
        let shown = confirm::summarized(&confirm::redacted(variables), &mut counts);
        if !counts.is_empty() {
            summary.insert("list_counts".into(), Value::Object(counts));
        }
        let bytes = shown.to_string().len();
        if bytes <= context.result_max_bytes / 2 {
            summary.insert("variables".into(), shown);
        } else {
            summary.insert("variables_bytes".into(), json!(bytes));
        }
    }
    json_result(json!({
        "status": "confirmation_required",
        "applied": false,
        "summary": summary,
        "confirm_token": token,
        "expires_in_seconds": CONFIRM_TTL.as_secs(),
    }))
}

/// The operation's `Int` variables, and the `Int` fields of its
/// input-object variables as `variable.field`, each with its type: the
/// limits, offsets and page sizes a caller can lower to get a smaller
/// result. Lists are left out.
fn paging_variables(operation: &Operation, index: Option<&SchemaIndex>) -> Map<String, Value> {
    let single = |ty: &str| Type::new(ty).filter(|ty| matches!(ty.base, BaseType::Named(_)));
    let mut paging = Map::new();
    for variable in &operation.variables {
        let Some(ty) = single(&variable.ty) else {
            continue;
        };
        let base = base_name(&ty);
        if base == INT_SCALAR {
            paging.insert(variable.name.clone(), json!(variable.ty));
            continue;
        }
        if let Some(NamedType::Input { fields, .. }) = index.and_then(|index| index.named(base)) {
            for field in fields {
                if field.base == INT_SCALAR && single(&field.ty).is_some() {
                    paging.insert(format!("{}.{}", variable.name, field.name), json!(field.ty));
                }
            }
        }
    }
    paging
}

/// The result of `value`, serialized as `text`, when it fits `max_bytes`.
/// Otherwise a coded error with both sizes and the operation's `paging`
/// variables, never a cut result: a success becomes that error alone; an
/// error keeps its errors, drops its partial data and gains that error.
/// For a mutation whose data has any non-null root field, failed or not,
/// the error says `applied`: something ran.
fn capped(
    value: Value,
    text: String,
    failed: bool,
    max_bytes: usize,
    kind: OperationKind,
    paging: Map<String, Value>,
) -> CallToolResult {
    if text.len() <= max_bytes {
        return text_result(text, failed);
    }
    let mut facts = Map::new();
    facts.insert("result_bytes".into(), json!(text.len()));
    facts.insert("max_bytes".into(), json!(max_bytes));
    if !paging.is_empty() {
        facts.insert("paging".into(), Value::Object(paging));
    }
    if kind == OperationKind::Mutation && any_root_field_set(&value, failed) {
        facts.insert("applied".into(), json!(true));
    }
    let message = "The result is too large; narrow it with paging or filter variables.";
    let too_large = error_entry(
        "PAYLOAD_TOO_LARGE",
        HTTP_MCP_RESULT_TOO_LARGE,
        message,
        facts,
    );
    let mut errors = match (failed, value) {
        (true, Value::Object(mut content)) => match content.remove("errors") {
            Some(Value::Array(errors)) => errors,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    errors.push(too_large);
    json_error(json!({"errors": errors}))
}

/// Whether the response data has a non-null root field. A success is the
/// data itself; a failure carries it under `data`.
fn any_root_field_set(value: &Value, failed: bool) -> bool {
    let data = if failed {
        value.get("data")
    } else {
        Some(value)
    };
    data.and_then(Value::as_object)
        .is_some_and(|fields| fields.values().any(|field| !field.is_null()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capped_test(value: Value, failed: bool, kind: OperationKind) -> CallToolResult {
        let text = value.to_string();
        capped(value, text, failed, 100, kind, Map::new())
    }

    #[test]
    fn a_refusal_names_the_paging_variables_to_lower() {
        let catalog = crate::mcp::catalog::Catalog::build(
            &[crate::mcp::catalog::SkillOperationFile {
                skill: "skill-a",
                file: "Paged.graphql",
                text: "query Paged($limit: Int, $offset: Int!, $ids: [Int!], $name: String, $input: FixtureInput!) { me { username } }\n",
            }],
            &[],
        );
        let operation = catalog.get("Paged").expect("parsed");
        let index = SchemaIndex::from_sdl(
            "type Query { me: String }\ninput FixtureInput { first: Int\n  sizes: [Int!]\n  name: String }\n",
        )
        .expect("index");
        assert_eq!(
            Value::Object(paging_variables(operation, Some(&index))),
            json!({"limit": "Int", "offset": "Int!", "input.first": "Int"})
        );
        assert_eq!(
            Value::Object(paging_variables(operation, None)),
            json!({"limit": "Int", "offset": "Int!"})
        );
        let mut paging = Map::new();
        paging.insert("limit".into(), json!("Int"));
        let big = json!({"items": "x".repeat(200)});
        let text = big.to_string();
        let refused = capped(big, text, false, 100, OperationKind::Query, paging);
        assert_eq!(
            parsed(&refused)["errors"][0]["paging"],
            json!({"limit": "Int"})
        );
    }

    /// A result's one text block, parsed.
    fn parsed(result: &CallToolResult) -> Value {
        assert!(result.structured_content.is_none());
        assert_eq!(result.content.len(), 1);
        let text = result.content[0].as_text().expect("a text block");
        serde_json::from_str(&text.text).expect("JSON text")
    }

    #[test]
    fn an_oversized_result_is_refused_with_its_sizes_never_cut() {
        let big = json!({"items": "x".repeat(200)});
        let query = capped_test(big.clone(), false, OperationKind::Query);
        assert_eq!(query.is_error, Some(true));
        let content = parsed(&query);
        let error = &content["errors"][0];
        assert_eq!(error["reason"], HTTP_MCP_RESULT_TOO_LARGE);
        assert_eq!(error["max_bytes"], 100);
        assert!(error["result_bytes"].as_u64().unwrap() > 200);
        assert!(error.get("applied").is_none());

        let mutation = capped_test(big.clone(), false, OperationKind::Mutation);
        assert_eq!(parsed(&mutation)["errors"][0]["applied"], true);

        // A mutation that partly failed but set a root field still ran.
        let partial = capped_test(
            json!({
                "errors": [{"code": "FIXTURE", "message": "fixture"}],
                "data": {"first": big, "second": null},
            }),
            true,
            OperationKind::Mutation,
        );
        let content = parsed(&partial);
        assert!(content.get("data").is_none(), "{content}");
        assert_eq!(content["errors"][0]["code"], "FIXTURE");
        assert_eq!(content["errors"][1]["reason"], HTTP_MCP_RESULT_TOO_LARGE);
        assert_eq!(content["errors"][1]["applied"], true);

        // A failure whose root fields are all null applied nothing.
        let none_set = capped_test(
            json!({
                "errors": [{"code": "FIXTURE", "message": "x".repeat(200)}],
                "data": {"first": null},
            }),
            true,
            OperationKind::Mutation,
        );
        assert!(parsed(&none_set)["errors"][1].get("applied").is_none());

        let small = capped_test(json!({"a": 1}), false, OperationKind::Query);
        assert_eq!(small.is_error, Some(false));
        assert_eq!(parsed(&small), json!({"a": 1}));
    }
}
