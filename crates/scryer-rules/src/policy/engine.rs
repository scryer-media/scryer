//! The family-agnostic engine and evaluator.
//!
//! One build loop, one evaluation loop, one error-isolation policy, one place
//! where a rule is held before it is consulted. A family supplies its input
//! document, its wrapper heads, and its decoder; it does not get to have its
//! own opinion about any of the mechanics here, which is the point — three
//! copies of this loop would be three chances to diverge on the one property
//! that matters, that a rule which could not be evaluated never decides.

use core::marker::PhantomData;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

use regorus::Engine;
use tracing::warn;

use super::PolicyFamily;
use super::PolicyRecord;
use super::observation::held_reason_codes;
use super::telemetry::{PolicyObserver, PolicyTimer};
use crate::runtime::{self, RuntimeLimits};
use crate::{PolicyPart, RulesError, pattern_cache};

/// One loaded policy, with everything the evaluator needs to decide whether to
/// consult it and how to attribute what it says.
#[derive(Debug, Clone)]
pub struct RuleHandle<X> {
    pub id: String,
    pub name: String,
    pub content_hash: String,
    /// Facts this policy reads through `input.facts.*`, resolved statically at
    /// build time. Empty for families that do not track fact references, and
    /// for a policy that reads only always-known sections of the input.
    pub referenced_facts: BTreeSet<String>,
    /// Why the family refuses to evaluate this policy's current source, read
    /// off its parsed module at load. A refused policy is an error for every
    /// run and never yields a decision.
    pub load_refusal: Option<PolicyRefusal>,
    /// Per-family rule metadata (facets, origin, …).
    pub extra: X,
    /// The family's wrapper rule path for this policy, built once at load.
    pub(crate) wrapper_path: String,
}

/// A family's reason not to evaluate a loaded policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRefusal {
    /// One of the codes in [`crate::diagnostic_codes`].
    pub code: &'static str,
    /// Display text; code never reads it.
    pub message: String,
}

/// What went wrong with one policy in one run, as a stable kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyErrorKind {
    /// Regorus failed to evaluate the policy.
    Evaluation,
    /// The policy's value is not the family's decision shape, or the family
    /// rejected the decoded decision.
    MalformedDecision,
    /// The family refused the policy at load, with this code.
    Refused(&'static str),
}

impl PolicyErrorKind {
    /// The diagnostic code for this kind.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Evaluation => crate::diagnostic_codes::RULE_RUNTIME_ERROR,
            Self::MalformedDecision => crate::diagnostic_codes::RULE_OUTPUT_INVALID,
            Self::Refused(code) => code,
        }
    }
}

/// One policy's decision, attributed to the exact policy revision that produced
/// it via `policy_content_hash`.
#[derive(Debug, Clone)]
pub struct EvalRecord<D> {
    pub rule_set_id: String,
    pub rule_set_name: String,
    pub policy_content_hash: String,
    pub decision: D,
}

/// Everything one evaluation pass produced: the decisions that were reached and
/// the per-rule failures that were isolated.
#[derive(Debug, Clone)]
pub struct EvalOutcome<D, E> {
    pub records: Vec<EvalRecord<D>>,
    pub errors: Vec<E>,
}

impl<D, E> Default for EvalOutcome<D, E> {
    fn default() -> Self {
        Self {
            records: Vec::new(),
            errors: Vec::new(),
        }
    }
}

/// Pre-compiled engine holding every active policy of one family.
///
/// Built once per rule-set revision and shared; evaluators are cheap clones
/// created per evaluation run.
pub struct PolicyEngine<F: PolicyFamily> {
    pub(crate) observer: Option<Arc<dyn PolicyObserver>>,
    pub(crate) template: Arc<Engine>,
    pub(crate) rules: Vec<RuleHandle<F::RuleExtra>>,
    pub(crate) limits: RuntimeLimits,
    /// Whether any loaded policy calls `time.now_ns`. See
    /// [`Self::reads_clock`].
    pub(crate) reads_clock: bool,
    pub(crate) family: PhantomData<fn() -> F>,
}

impl<F: PolicyFamily> Clone for PolicyEngine<F> {
    fn clone(&self) -> Self {
        Self {
            observer: self.observer.clone(),
            template: Arc::clone(&self.template),
            rules: self.rules.clone(),
            limits: self.limits,
            reads_clock: self.reads_clock,
            family: PhantomData,
        }
    }
}

impl<F: PolicyFamily> PolicyEngine<F> {
    /// Build an engine under the family's standard limits.
    pub fn build(policies: &[F::Policy]) -> Result<Self, RulesError> {
        Self::build_with_limits(policies, F::limits())
    }

    /// Build an engine under caller-supplied limits. Exists so tests can prove
    /// the execution budget is enforced without waiting out the real one.
    pub fn build_with_limits(
        policies: &[F::Policy],
        limits: RuntimeLimits,
    ) -> Result<Self, RulesError> {
        Self::build_with_limits_and_observer(policies, limits, None)
    }

    pub fn build_with_limits_and_observer(
        policies: &[F::Policy],
        limits: RuntimeLimits,
        observer: Option<Arc<dyn PolicyObserver>>,
    ) -> Result<Self, RulesError> {
        Self::build_engine(policies, limits, observer, true)
    }

    /// [`Self::build_with_limits`] without preparing the template, as every
    /// build did before: each evaluator then prepares its own clone on its
    /// first rule. Exists so a test can compare the two.
    #[cfg(test)]
    pub(crate) fn build_unprepared_for_test(
        policies: &[F::Policy],
        limits: RuntimeLimits,
    ) -> Result<Self, RulesError> {
        Self::build_engine(policies, limits, None, false)
    }

    fn build_engine(
        policies: &[F::Policy],
        limits: RuntimeLimits,
        observer: Option<Arc<dyn PolicyObserver>>,
        prepare: bool,
    ) -> Result<Self, RulesError> {
        let mut engine = runtime::configured_engine(&limits);
        let mut rules = Vec::with_capacity(policies.len());
        let mut reads_clock = false;
        let mut patterns = HashSet::new();

        for policy in policies {
            let timer = PolicyTimer::new(
                &observer,
                F::NAME,
                "policy_load",
                "none",
                policy.id(),
                "none",
            );
            F::prepare_policy(policy)?;

            let policy_path = F::user_policy_path(policy.id());
            let source = policy.engine_source(&mut engine)?;
            let refused = |part| policy_refused(policy.id(), part);
            engine
                .add_policy(policy_path.clone(), source)
                .map_err(refused(PolicyPart::Source))?;
            let policy_module_index = engine.get_modules().len() - 1;
            let policy_module = engine.get_modules()[policy_module_index].clone();
            for (path, source) in F::support_modules(policy, &policy_module) {
                engine
                    .add_policy(path, source)
                    .map_err(refused(PolicyPart::SupportModule))?;
            }
            engine
                .add_policy(
                    F::wrapper_policy_path(policy.id()),
                    F::wrapper_source(policy.id()),
                )
                .map_err(refused(PolicyPart::Wrapper))?;

            // A policy whose fact dependencies cannot be read off its source
            // must not load at all: the host could not then tell whether it is
            // deciding on evidence Scryer actually has.
            let referenced_facts = F::referenced_facts_from_module(
                policy,
                &policy_path,
                &engine.get_modules()[policy_module_index],
            )
            .map_err(|detail| RulesError::FactReferencesUnreadable {
                policy_id: policy.id().to_owned(),
                detail,
            })?;
            let load_refusal = F::load_refusal(policy, &engine.get_modules()[policy_module_index]);
            reads_clock |=
                crate::validation::module_reads_clock(&engine.get_modules()[policy_module_index]);

            pattern_cache::collect_literal_patterns(
                &engine.get_modules()[policy_module_index],
                &mut patterns,
            );

            rules.push(RuleHandle {
                id: policy.id().to_string(),
                name: policy.name().to_string(),
                content_hash: runtime::content_hash(policy.rego_source()),
                referenced_facts,
                load_refusal,
                extra: F::rule_extra(policy),
                wrapper_path: F::wrapper_rule_path(policy.id()),
            });
            timer.finish("ok");
        }

        pattern_cache::make_room_for(patterns.len());
        if prepare {
            prepare_template(&mut engine);
        }
        Ok(Self {
            observer,
            template: Arc::new(engine),
            rules,
            limits,
            reads_clock,
            family: PhantomData,
        })
    }

    /// Build an empty engine (no policies loaded).
    pub fn empty() -> Self {
        let limits = F::limits();
        let mut engine = runtime::configured_engine(&limits);
        prepare_template(&mut engine);
        Self {
            observer: None,
            template: Arc::new(engine),
            rules: Vec::new(),
            limits,
            reads_clock: false,
            family: PhantomData,
        }
    }

    /// True when no policies are loaded. Callers should skip evaluation.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Number of loaded policies.
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// The loaded policies, in policy order.
    pub fn rules(&self) -> &[RuleHandle<F::RuleExtra>] {
        &self.rules
    }

    /// Whether any loaded policy calls `time.now_ns`.
    ///
    /// That is the one enabled builtin whose result is not a function of the
    /// evaluation input (the `time.parse_*` family is pure). An engine that
    /// reads the clock can score the same input differently from one run to
    /// the next, so a caller that memoises results by input must not do so
    /// while such an engine is active.
    pub fn reads_clock(&self) -> bool {
        self.reads_clock
    }

    /// The limits this engine was built under.
    pub fn limits(&self) -> RuntimeLimits {
        self.limits
    }

    /// Create an evaluator for a single evaluation run.
    pub fn evaluator(&self) -> PolicyEvaluator<F> {
        let timer = PolicyTimer::new(
            &self.observer,
            F::NAME,
            "evaluator_create",
            "none",
            "",
            "none",
        );
        let evaluator = PolicyEvaluator {
            observer: self.observer.clone(),
            observed_rules: vec![
                false;
                if self.observer.is_some() {
                    self.rules.len()
                } else {
                    0
                }
            ],
            engine: (*self.template).clone(),
            pristine: Arc::clone(&self.template),
            rules: self.rules.clone(),
            limits: self.limits,
            family: PhantomData,
        };
        timer.finish("ok");
        evaluator
    }
}

/// Run regorus's one-time analysis of the loaded modules on the template, so
/// every evaluator cloned from it starts prepared instead of repeating the
/// analysis on its first rule.
///
/// regorus has no public call that only prepares, so this evaluates the
/// constant query `true`, which reads no input, data or rule. Every rule
/// evaluation resets the interpreter's per-evaluation state before it runs,
/// and nothing an evaluator does afterwards (`set_input`, `eval_rule`) clears
/// the prepared flag; only adding policies or data would, and no evaluator
/// does. A failure leaves the template unprepared, so each evaluation reports
/// it per rule exactly as before.
fn prepare_template(engine: &mut Engine) {
    if let Err(error) = engine.eval_bool_query("true".to_string(), false) {
        tracing::debug!(%error, "policy template could not be prepared at build");
    }
}

/// Evaluates every loaded policy against one input document at a time.
pub struct PolicyEvaluator<F: PolicyFamily> {
    pub(crate) observer: Option<Arc<dyn PolicyObserver>>,
    observed_rules: Vec<bool>,
    pub(crate) engine: Engine,
    /// The prepared template `engine` was cloned from. It never evaluates a
    /// rule, so it is what a fresh working engine is taken from after a rule
    /// fails.
    pristine: Arc<Engine>,
    pub(crate) rules: Vec<RuleHandle<F::RuleExtra>>,
    pub(crate) limits: RuntimeLimits,
    pub(crate) family: PhantomData<fn() -> F>,
}

impl<F: PolicyFamily> PolicyEvaluator<F> {
    /// Evaluate every loaded policy against one input document.
    ///
    /// Per-rule failures — compilation-clean rules that error at runtime,
    /// exceed the execution budget, or return a malformed decision — are
    /// collected and never abort the batch. A failing rule contributes no
    /// record, so it can never decide anything.
    ///
    /// For a family that tracks fact references, a rule reading a fact Scryer
    /// could not observe for this subject is held *before* it is consulted at
    /// all. On the simple surface an unknown fact is simply a missing key,
    /// which a policy would otherwise read as a decisive "no" — so the host,
    /// not the author, is what makes an unobservable fact fail closed. A held
    /// rule is not evaluated, so its reason codes are the observations' own:
    /// the operator sees *which fact* Scryer could not read, which is the
    /// actionable half.
    ///
    /// The serialized document is checked against the family's
    /// `max_input_bytes` unless the family opted out through
    /// [`PolicyFamily::BOUND_INPUT`], in which case it is handed to the engine
    /// whatever its size — see that constant for why the escape hatch exists.
    pub fn evaluate_policies(
        &mut self,
        input: &F::Input,
        ctx: &F::EvalContext,
    ) -> Result<EvalOutcome<F::Decision, F::EvalError>, RulesError> {
        self.evaluate_policies_where(input, ctx, "all", |_| true)
    }

    /// Evaluate a selected phase using the same prepared runtime and error
    /// handling as a complete pass. The input is replaced between phases.
    pub(crate) fn evaluate_policies_where(
        &mut self,
        input: &F::Input,
        ctx: &F::EvalContext,
        phase: &'static str,
        selected: impl Fn(&RuleHandle<F::RuleExtra>) -> bool,
    ) -> Result<EvalOutcome<F::Decision, F::EvalError>, RulesError> {
        let fact_sections = F::TRACKS_REFERENCED_FACTS.then_some(F::NESTED_FACT_SECTIONS);
        self.evaluate_prepared_where(
            |limits| {
                if F::BOUND_INPUT {
                    runtime::bounded_input_document(input, limits, fact_sections)
                } else {
                    runtime::engine_input(input, fact_sections)
                }
            },
            ctx,
            phase,
            selected,
        )
    }

    /// [`Self::evaluate_policies_where`] over an input the caller hands over
    /// in the engine's own value type, with the facts it could not observe
    /// (as [`runtime::engine_input`] reads them off the same document).
    /// A caller that evaluates many inputs sharing one large part builds that
    /// part once and composes each input from it. `prepare` is not called
    /// when no rule is loaded, and the family's input bound is the caller's
    /// to apply.
    pub(crate) fn evaluate_prepared_where(
        &mut self,
        prepare: impl FnOnce(
            &RuntimeLimits,
        ) -> Result<(regorus::Value, BTreeMap<String, String>), RulesError>,
        ctx: &F::EvalContext,
        phase: &'static str,
        selected: impl Fn(&RuleHandle<F::RuleExtra>) -> bool,
    ) -> Result<EvalOutcome<F::Decision, F::EvalError>, RulesError> {
        let mut outcome = EvalOutcome::default();

        if self.rules.is_empty() {
            return Ok(outcome);
        }

        let input_timer =
            PolicyTimer::new(&self.observer, F::NAME, "input_prepare", phase, "", "none");
        let (input, unobservable) = prepare(&self.limits)?;
        self.engine.set_input(input.clone());
        input_timer.finish("ok");

        for (index, rule) in self.rules.iter().enumerate() {
            if !selected(rule) {
                continue;
            }
            let temperature = if self.observed_rules.get(index).copied().unwrap_or(false) {
                "warm"
            } else {
                "first"
            };
            let timer = PolicyTimer::new(
                &self.observer,
                F::NAME,
                "rule_evaluate",
                phase,
                &rule.id,
                temperature,
            );
            if !F::applies(&rule.extra, ctx) {
                timer.finish("skipped");
                continue;
            }
            if let Some(refusal) = &rule.load_refusal {
                outcome.errors.push(F::eval_error(
                    rule,
                    PolicyErrorKind::Refused(refusal.code),
                    refusal.message.clone(),
                ));
                timer.finish("error");
                continue;
            }

            if F::TRACKS_REFERENCED_FACTS {
                let held_by = held_reason_codes(&rule.referenced_facts, &unobservable);
                if !held_by.is_empty() {
                    outcome.records.push(EvalRecord {
                        rule_set_id: rule.id.clone(),
                        rule_set_name: rule.name.clone(),
                        policy_content_hash: rule.content_hash.clone(),
                        decision: F::held_decision(held_by),
                    });
                    timer.finish("held");
                    continue;
                }
            }

            if let Some(seen) = self.observed_rules.get_mut(index) {
                *seen = true;
            }
            let errors_before = outcome.errors.len();
            let result = self.engine.eval_rule(rule.wrapper_path.clone());
            let no_match = result.as_ref().is_ok_and(|value| {
                *value == regorus::Value::Undefined
                    || value.as_object().is_ok_and(|object| object.is_empty())
            });
            match result {
                Ok(value) => match F::decode(&value, &rule.id, &rule.name, &rule.extra, ctx) {
                    Ok(decision) => match F::post_decode(&decision, &rule.extra) {
                        Ok(()) => outcome.records.push(EvalRecord {
                            rule_set_id: rule.id.clone(),
                            rule_set_name: rule.name.clone(),
                            policy_content_hash: rule.content_hash.clone(),
                            decision,
                        }),
                        Err(message) => {
                            warn!(
                                family = F::NAME,
                                rule_id = rule.id.as_str(),
                                %message,
                                "policy rule output rejected"
                            );
                            outcome.errors.push(F::eval_error(
                                rule,
                                PolicyErrorKind::MalformedDecision,
                                message,
                            ));
                        }
                    },
                    Err(message) => {
                        warn!(
                            family = F::NAME,
                            rule_id = rule.id.as_str(),
                            %message,
                            "policy rule produced a malformed decision"
                        );
                        outcome.errors.push(F::eval_error(
                            rule,
                            PolicyErrorKind::MalformedDecision,
                            message,
                        ));
                    }
                },
                Err(e) => {
                    // A rule that fails inside a statement with `with` can
                    // leave the replaced builtins and documents in the
                    // engine, and setting the input does not clear them. No
                    // later rule or input may be answered from that state.
                    self.engine = (*self.pristine).clone();
                    self.engine.set_input(input.clone());
                    warn!(
                        family = F::NAME,
                        rule_id = rule.id.as_str(),
                        error = %e,
                        "policy rule evaluation failed, skipping"
                    );
                    outcome.errors.push(F::eval_error(
                        rule,
                        PolicyErrorKind::Evaluation,
                        e.to_string(),
                    ));
                }
            }
            timer.finish(if outcome.errors.len() != errors_before {
                "error"
            } else if no_match {
                "no_match"
            } else {
                "ok"
            });
        }

        Ok(outcome)
    }
}

/// The engine's refusal of one part of a policy, in its own words.
fn policy_refused<E: core::fmt::Display>(
    policy_id: &str,
    part: PolicyPart,
) -> impl FnOnce(E) -> RulesError + '_ {
    move |error| RulesError::PolicyRefused {
        policy_id: policy_id.to_owned(),
        part,
        detail: error.to_string(),
    }
}
