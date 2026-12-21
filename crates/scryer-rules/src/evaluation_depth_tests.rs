//! Rules whose helpers nest deeply must evaluate in every family.
//!
//! The helper below upper-cases a string with 26 nested `replace` calls and is
//! reached through a short chain of wrapper functions, the shape operators'
//! rules and older bundled templates use. The same source with
//! `strings.replace_n` is the shallow control that proves the harness runs.

use crate::lifecycle::{
    LifecycleOutcome, LifecyclePolicy, LifecycleRulesEngine, synthetic_lifecycle_input,
};
use crate::request::{RequestPolicy, RequestRulesEngine, RequestVote, synthetic_request_input};

fn nested_helpers() -> String {
    let mut expr = "value".to_string();
    for letter in 'a'..='z' {
        expr = format!(
            "replace({expr}, \"{letter}\", \"{}\")",
            letter.to_ascii_uppercase()
        );
    }
    helpers_around(&expr)
}

fn flat_helpers() -> String {
    let pairs = ('a'..='z')
        .map(|letter| format!("\"{letter}\": \"{}\"", letter.to_ascii_uppercase()))
        .collect::<Vec<_>>()
        .join(", ");
    helpers_around(&format!("strings.replace_n({{{pairs}}}, value)"))
}

fn helpers_around(expr: &str) -> String {
    format!(
        "upper(value) := result if {{\n  result := {expr}\n}}\n\n\
         upper_once(value) := result if {{\n  result := upper(value)\n}}\n\n\
         upper_twice(value) := result if {{\n  result := upper_once(value)\n}}\n"
    )
}

fn assert_lifecycle_matches(helpers: &str) {
    let source = format!("{helpers}\nunmonitor if {{\n  upper_twice(\"abc\") == \"ABC\"\n}}\n");
    let policy = LifecyclePolicy {
        id: "depth_lifecycle".to_string(),
        name: "depth lifecycle".to_string(),
        rego_source: crate::lifecycle::rewrite_package_declaration(&source, "depth_lifecycle"),
    };
    let engine = LifecycleRulesEngine::build(&[policy]).expect("policy should compile");
    let result = engine
        .evaluator()
        .evaluate(&synthetic_lifecycle_input())
        .expect("evaluation should succeed");
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.records.len(), 1);
    assert_eq!(result.records[0].decision.outcome, LifecycleOutcome::Match);
}

fn assert_request_approves(helpers: &str) {
    let source = format!("{helpers}\napprove if {{\n  upper_twice(\"abc\") == \"ABC\"\n}}\n");
    let policy = RequestPolicy {
        id: "depth_request".to_string(),
        name: "depth request".to_string(),
        rego_source: crate::request::rewrite_package_declaration(&source, "depth_request"),
    };
    let engine = RequestRulesEngine::build(&[policy]).expect("policy should compile");
    let result = engine
        .evaluator()
        .evaluate(&synthetic_request_input())
        .expect("evaluation should succeed");
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.records.len(), 1);
    assert_eq!(result.records[0].decision.vote, RequestVote::Approve);
}

#[test]
fn flat_helpers_evaluate_in_the_lifecycle_family() {
    assert_lifecycle_matches(&flat_helpers());
}

#[test]
fn flat_helpers_evaluate_in_the_request_family() {
    assert_request_approves(&flat_helpers());
}

#[test]
fn nested_helpers_evaluate_in_the_lifecycle_family() {
    assert_lifecycle_matches(&nested_helpers());
}

#[test]
fn nested_helpers_evaluate_in_the_request_family() {
    assert_request_approves(&nested_helpers());
}
