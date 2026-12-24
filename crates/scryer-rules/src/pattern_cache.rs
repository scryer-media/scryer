//! Room in the engine's compiled-pattern cache for every loaded rule.
//!
//! Regorus keeps the regexes its `regex.*` builtins compile in one
//! process-wide LRU, 256 patterns by default, shared by every engine of every
//! family. Rules read their patterns in the same order for every input, so a
//! rule set with more patterns than the cache holds evicts each one before it
//! comes round again and compiles all of them for every input.
//!
//! Every engine build asks for room for the patterns its policies write as
//! literals. A pattern a rule computes, or reads through a variable or a
//! table, is not visible in the source and is not counted.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use regorus::cache::{self, Config};
use regorus::unstable::{Expr, Module};

use crate::rule_scan::string_literal;
use crate::validation::{static_reference, visit_rule_expr_nodes};

/// The largest capacity set so far in this process.
static CAPACITY: Mutex<usize> = Mutex::new(0);

/// The cache capacity for a rule set with `patterns` distinct patterns.
///
/// The regorus default is kept free on top of the rule set's own patterns. An
/// LRU read in a fixed order and short by even one entry misses on all of
/// them, so patterns that are not counted, or that belong to a smaller engine
/// evaluated in between, must not push the rule set's own out.
fn capacity_for(patterns: usize) -> usize {
    Config::default()
        .regex
        .saturating_add(patterns)
        .min(Config::MAX_CAPACITY)
}

/// Grow the shared cache to hold a rule set with `patterns` distinct patterns
/// and return the capacity in force.
///
/// Capacity only ever grows: other live engines share the cache, and the
/// largest need seen covers each of them. It is a ceiling, not a reservation:
/// raising it allocates nothing, entries are added as patterns are first
/// used, and room no pattern fills costs nothing. What does not shrink is the
/// ceiling itself, so patterns of replaced rules stay cached until newer ones
/// push them out.
pub(crate) fn make_room_for(patterns: usize) -> usize {
    let mut capacity = CAPACITY.lock().unwrap_or_else(PoisonError::into_inner);
    let needed = capacity_for(patterns);
    if needed > *capacity {
        // Under the lock, so a smaller request cannot be applied last.
        cache::configure(Config {
            regex: needed,
            ..Config::default()
        });
        *capacity = needed;
    }
    *capacity
}

/// Add every pattern `module` passes to a `regex.*` builtin as a literal.
pub(crate) fn collect_literal_patterns(module: &Module, patterns: &mut HashSet<String>) {
    for rule in &module.policy {
        visit_rule_expr_nodes(rule, |expr| {
            let Expr::Call { fcn, params, .. } = expr else {
                return;
            };
            let Some(function) = static_reference(fcn).map(|function| function.fields()) else {
                return;
            };
            let [namespace, name] = function.as_slice() else {
                return;
            };
            if namespace != "regex" {
                return;
            }
            let position = match name.as_str() {
                "find_all_string_submatch_n" | "find_n" | "is_valid" | "match" | "split" => 0,
                "replace" => 1,
                // A template's patterns are cut out of it as it is evaluated.
                _ => return,
            };
            if let Some(pattern) = params.get(position).and_then(|param| string_literal(param)) {
                patterns.insert(pattern);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PolicyOrigin, UserPolicy, UserRulesEngine, rewrite_package_declaration};

    fn rule(id: &str, body: &str) -> UserPolicy {
        UserPolicy {
            id: id.into(),
            name: id.into(),
            rego_source: rewrite_package_declaration(body, id),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        }
    }

    #[test]
    fn capacity_holds_the_patterns_and_never_drops_below_the_default() {
        let default = Config::default().regex;
        assert_eq!(capacity_for(0), default);
        assert_eq!(capacity_for(1_500), default + 1_500);
        assert_eq!(capacity_for(Config::MAX_CAPACITY), Config::MAX_CAPACITY);
        assert_eq!(capacity_for(usize::MAX), Config::MAX_CAPACITY);
    }

    #[test]
    fn distinct_literal_patterns_are_counted_wherever_a_rule_uses_them() {
        let engine = UserRulesEngine::build(&[
            rule(
                "one",
                "score_entry[\"a\"] := 1 if regex.match(`^a$`, input.release.raw_title)\n\
                 score_entry[\"b\"] := 1 if {\n\
                   not regex.match(\"^b$\", regex.replace(input.release.raw_title, \"c+\", \"\"))\n\
                 }\n\
                 score_entry[\"d\"] := count([x | x := regex.find_n(\"d\", input.release.raw_title, -1)])\n",
            ),
            rule(
                "two",
                "score_entry[\"a\"] := 1 if regex.match(\"^a$\", input.release.raw_title)\n\
                 score_entry[\"e\"] := 1 if contains(input.release.raw_title, \"not a pattern\")\n",
            ),
        ])
        .expect("rules build");
        let mut patterns = HashSet::new();
        let mut loaded = (*engine.template).clone();
        for module in loaded.get_modules().iter() {
            collect_literal_patterns(module, &mut patterns);
        }
        assert_eq!(
            patterns,
            ["^a$", "^b$", "c+", "d"].map(str::to_owned).into()
        );
    }

    /// The patterns are split over two rules that would each fit the default:
    /// the room is for the rule set, and a smaller one built later keeps it.
    #[test]
    fn a_rule_set_past_the_default_gets_room_for_every_pattern() {
        let body = |range: std::ops::Range<usize>| {
            range
                .map(|n| {
                    format!(
                        "score_entry[\"k{n}\"] := 1 if regex.match(\"p{n}\", input.release.raw_title)\n"
                    )
                })
                .collect::<String>()
        };
        let policies = [rule("low", &body(0..200)), rule("high", &body(200..400))];
        UserRulesEngine::build(&policies).expect("rules build");
        assert!(make_room_for(0) >= capacity_for(400));
        UserRulesEngine::build(&policies[..1]).expect("rules build");
        assert!(make_room_for(0) >= capacity_for(400));
    }
}
