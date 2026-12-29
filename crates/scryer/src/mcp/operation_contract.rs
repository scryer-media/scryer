//! Every operator-skill operation file must parse and validate against the
//! schema this binary serves. The files are run by agents against live
//! instances, and the MCP catalog embeds them, so a schema change that breaks
//! one fails here instead of in the field.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use graphql_turbo::extensions::{Extension, ExtensionContext, ExtensionFactory, NextExecute};
use graphql_turbo::{BoxFuture, Request, Response, Schema, ServerError};
use scryer_interface::mutation::MutationRoot;
use scryer_interface::query::QueryRoot;
use scryer_interface::subscription::SubscriptionRoot;

/// Stops every request after validation, so no resolver runs and only parse
/// and validation errors can come back.
struct ValidateOnly;

impl ExtensionFactory for ValidateOnly {
    fn create(&self) -> Arc<dyn Extension> {
        Arc::new(ValidateOnlyExtension)
    }
}

struct ValidateOnlyExtension;

impl Extension for ValidateOnlyExtension {
    fn execute<'a>(
        &'a self,
        _ctx: &'a ExtensionContext<'_>,
        _operation_name: Option<&'a str>,
        _next: NextExecute<'a>,
    ) -> BoxFuture<'a, Response> {
        Box::pin(async { Response::default() })
    }
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn operation_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for skill in std::fs::read_dir(root.join("skills")).expect("skills directory") {
        let operations = skill.expect("skill entry").path().join("operations");
        let Ok(entries) = std::fs::read_dir(&operations) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("operation entry").path();
            if path
                .extension()
                .is_some_and(|extension| extension == "graphql")
            {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

#[tokio::test]
async fn every_skill_operation_file_validates_against_the_served_schema() {
    let schema = validating_schema();

    let root = repository_root();
    let files = operation_files(&root);
    assert!(
        files
            .iter()
            .any(|path| path.ends_with("scryer-connect/operations/Me.graphql")),
        "the operation files the MCP catalog embeds must be found"
    );

    let mut failures = Vec::new();
    for path in &files {
        let document = std::fs::read_to_string(path).expect("read operation file");
        let errors = validate(&schema, &document).await;
        if !errors.is_empty() {
            let relative = path.trim_prefix(&root);
            let messages = errors
                .iter()
                .map(|error| error.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            failures.push(format!("{}: {messages}", relative.display()));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} operation files do not validate:\n{}",
        failures.len(),
        files.len(),
        failures.join("\n")
    );
}

/// What validation says of `document`.
///
/// The request also checks the values of the variables of the operation it
/// selects, and the files come without values. So it selects an operation of its
/// own beside those of the document; the rules read them all.
async fn validate(
    schema: &Schema<QueryRoot, MutationRoot, SubscriptionRoot>,
    document: &str,
) -> Vec<ServerError> {
    let request = Request::new(format!(
        "{document}\nquery ContractSelected {{ __typename }}"
    ))
    .operation_name("ContractSelected");
    schema.execute(request).await.errors
}

fn validating_schema() -> Schema<QueryRoot, MutationRoot, SubscriptionRoot> {
    Schema::build(
        QueryRoot::default(),
        MutationRoot::default(),
        SubscriptionRoot,
    )
    .limit_recursive_depth(scryer_interface::GRAPHQL_RECURSIVE_DEPTH_LIMIT)
    .int_width(scryer_interface::GRAPHQL_INT_WIDTH)
    .extension(ValidateOnly)
    .finish()
    .expect("the schema is valid")
}

/// Every catalog document, each variant of a name with differing texts
/// included.
fn catalog_documents() -> Vec<(&'static str, &'static str)> {
    super::catalog::CATALOG
        .operations()
        .iter()
        .map(|operation| (operation.name.as_str(), operation.text))
        .collect()
}

#[tokio::test]
async fn every_catalog_operation_validates_against_the_served_schema() {
    let schema = validating_schema();
    let documents = catalog_documents();
    assert!(!documents.is_empty());
    for name in &super::catalog::CATALOG.varied {
        let variants = documents
            .iter()
            .filter(|(document_name, _)| document_name == name)
            .count();
        assert!(variants > 1, "every variant of {name} is checked");
    }
    let mut failures = Vec::new();
    for (name, document) in &documents {
        let errors = validate(&schema, document).await;
        if !errors.is_empty() {
            let messages = errors
                .iter()
                .map(|error| error.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            failures.push(format!("{name}: {messages}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} catalog operations do not validate:\n{}",
        failures.len(),
        documents.len(),
        failures.join("\n")
    );
}

#[test]
fn no_catalog_operation_is_an_authentication_operation() {
    // Tool calls are charged once, before the tool runs, and their operations
    // run without the authentication limiter; that holds only while no
    // catalog operation authenticates.
    let analyze =
        |document: &str| crate::rate_limit::analyze_authentication_request(&Request::new(document));
    let control = analyze("mutation Fixture { login(input: {}) { token } }");
    assert!(control.class().is_some(), "the check must see a login");
    for (name, document) in catalog_documents() {
        let analysis = analyze(document);
        assert_eq!(
            analysis,
            crate::rate_limit::AuthenticationRequestAnalysis::NotAuthentication,
            "{name} is an authentication operation or could not be read"
        );
    }
}

#[tokio::test]
async fn a_document_the_schema_does_not_serve_fails_validation() {
    // Guards the check itself: such a document must not pass because another
    // operation is selected or because execution is skipped.
    let schema = validating_schema();
    for refused in [
        "query Fixture { me { notAFieldScryerServes } }",
        "query Fixture($limit: Int!) { importHistory(limit: $notDeclared) { __typename } }",
        r#"query Fixture { importHistory(limit: "ten") { __typename } }"#,
        "query Fixture($limit: String!) { importHistory(limit: $limit) { __typename } }",
    ] {
        assert!(!validate(&schema, refused).await.is_empty(), "{refused}");
    }
    let served = "query Fixture($limit: Int!) { importHistory(limit: $limit) { __typename } }";
    let errors = validate(&schema, served).await;
    assert!(errors.is_empty(), "{errors:?}");
}

#[tokio::test]
async fn the_served_schema_reads_an_int_past_32_bits() {
    let document = r#"mutation Fixture {
        submitExternalRelease(input: {
            name: "Title.2020.1080p", downloadUrl: "https://indexer.invalid/1",
            protocol: USENET, source: "Indexer", sizeBytes: 3000000000
        }) { __typename }
    }"#;
    let errors = validate(&validating_schema(), document).await;
    assert!(errors.is_empty(), "{errors:?}");
}
