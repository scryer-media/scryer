use crate::policy::engine::{PolicyEngine, PolicyEvaluator, RuleHandle};
use crate::policy::{PolicyFamily, PolicyRecord};
use crate::runtime::{self, RuntimeLimits};
use crate::validation;
use regorus::Value;
use serde::Serialize;
use std::collections::HashMap;
use tracing::warn;

#[cfg(test)]
use regorus::Engine;

// ── Errors ──────────────────────────────────────────────────────────────────

/// Why a rule set could not be loaded or evaluated. Each cause is its own
/// variant; the operator text is written from it here and nowhere else.
#[derive(Debug, thiserror::Error)]
pub enum RulesError {
    /// The engine refused one part of a policy. `detail` is the engine's own
    /// words.
    #[error("policy compilation failed: {policy_id}: {detail}")]
    PolicyRefused {
        policy_id: String,
        part: PolicyPart,
        detail: String,
    },
    /// The facts a policy reads could not be read off its source, so it must
    /// not load.
    #[error("policy compilation failed: {policy_id}: {detail}")]
    FactReferencesUnreadable { policy_id: String, detail: String },
    /// A rule source did not parse. `detail` is the parser's own words.
    #[error("policy compilation failed: {detail}")]
    SourceUnparsed { detail: String },
    /// A baseline rule id names no loaded policy.
    #[error("policy compilation failed: unknown baseline rule identity")]
    UnknownBaselineRule,
    /// A baseline rule reads a rule outside the baseline.
    #[error("policy compilation failed: {policy_id}: {detail}")]
    BaselineDependency { policy_id: String, detail: String },
    /// Tag filter metadata names no loaded policy.
    #[error("policy compilation failed: unknown rule identity in tag filter metadata")]
    UnknownTagFilterRule,
    /// A managed rule did not validate, so it must not load.
    #[error("invalid rule output: {}", errors.join("; "))]
    ManagedRuleInvalid { errors: Vec<String> },
    /// A title subject was handed in as the season or episode beside its own
    /// title document.
    #[error("evaluation failed: a title subject is not evaluated beside its own document")]
    TitleSubjectBesideTitle,
    /// The release input has no `builtin_score` field the scoring pass fills.
    #[error("evaluation failed: builtin score has no {field}")]
    BuiltinScoreFieldMissing { field: &'static str },
    /// The release input's `builtin_score.codes` is not a list.
    #[error("evaluation failed: builtin score codes are not a list")]
    BuiltinScoreCodesNotList,
    /// The baseline rules' score deltas overflow.
    #[error("evaluation failed: baseline score overflow")]
    BaselineScoreOverflow,
    /// An evaluation failure raised by a caller outside this crate with its
    /// own text. Nothing in this crate raises it.
    #[error("evaluation failed: {0}")]
    Evaluation(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    /// A JSON document read or written through the shared codec failed.
    #[error("serialization error: {0}")]
    Json(#[from] scryer_codec::json::JsonError),
    #[error("input document too large: {size} bytes exceeds limit of {limit}")]
    InputTooLarge { size: usize, limit: usize },
}

/// The part of a policy the engine refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyPart {
    /// The policy's own source.
    Source,
    /// A host-authored module loaded beside it.
    SupportModule,
    /// The host's wrapper around it.
    Wrapper,
    /// Data lifted out of its source.
    Data,
}

// ── Public types ────────────────────────────────────────────────────────────

/// Distinguishes editable user policies from system-managed scoring policies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PolicyOrigin {
    #[default]
    User,
    System,
}

/// A Rego policy loaded from the database or supplied by the system.
#[derive(Debug, Clone)]
pub struct UserPolicy {
    pub id: String,
    /// Human-readable name shown in the scoring breakdown.
    pub name: String,
    pub rego_source: String,
    pub origin: PolicyOrigin,
    /// Facets this rule applies to (e.g. "movie", "series", "anime").
    /// Empty means the rule applies to all facets.
    pub applied_facets: Vec<String>,
}

/// A completed release total at or below this value is rejected by score.
/// Individual deltas are never rejection signals.
pub const BLOCK_SCORE_THRESHOLD: i32 = -9000;

/// Strong recoverable penalty returned by `scryer.block_score()`.
pub const BLOCK_SCORE: i32 = -10000;

/// Managed policies rank within this band. The bounds match the ceiling the
/// normalized TRaSH scores are compressed into, so a pack can express its full
/// range without emitting the strong penalty by accident.
pub const MANAGED_POLICY_MIN_SCORE: i32 = -1000;
pub const MANAGED_POLICY_MAX_SCORE: i32 = 1000;

/// Legacy managed-policy validation bounds. Packs using the strong penalty
/// retain their existing aggregate exemption; this is not release eligibility.
pub const MANAGED_POLICY_MIN_AGGREGATE_SCORE: i64 = -3000;
pub const MANAGED_POLICY_MAX_AGGREGATE_SCORE: i64 = 3000;

/// Input document set per-release for user rule evaluation.
///
/// `file` is `None` during pre-download search scoring (no file on disk yet).
/// It is populated during post-download evaluation after media analysis runs on the
/// actual imported file. Rules that reference `input.file` fields are no-ops
/// during pre-download because `input.file` serializes as `null` and field
/// access on `null` evaluates to `undefined` in Rego.
#[derive(Debug, Clone, Serialize)]
pub struct UserRuleInput {
    pub release: ReleaseDoc,
    pub profile: ProfileDoc,
    pub context: ContextDoc,
    pub builtin_score: BuiltinScoreDoc,
    /// Actual file properties from media analysis. Null during pre-download scoring.
    pub file: Option<FileDoc>,
}

/// Ground-truth file properties from media analysis after download.
/// Available as `input.file` in Rego during post-download evaluation.
#[derive(Debug, Clone, Serialize)]
pub struct FileDoc {
    /// Video stream codec name (e.g. "hevc", "av1", "h264").
    pub video_codec: Option<String>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub video_bitrate_kbps: Option<i32>,
    pub video_bit_depth: Option<i32>,
    /// e.g. "Dolby Vision", "HDR10", "HLG"
    pub video_hdr_format: Option<String>,
    pub dovi_profile: Option<u8>,
    pub dovi_bl_compat_id: Option<u8>,
    pub video_frame_rate: Option<String>,
    pub video_profile: Option<String>,
    /// Primary audio stream codec name.
    pub audio_codec: Option<String>,
    /// Primary audio stream profile / extension label.
    pub audio_profile: Option<String>,
    pub audio_channels: Option<i32>,
    pub audio_bitrate_kbps: Option<i32>,
    /// BCP-47/ISO 639-2 codes from all audio streams.
    pub audio_languages: Vec<String>,
    pub audio_streams: Vec<AudioStreamDoc>,
    /// Language codes from all subtitle streams.
    pub subtitle_languages: Vec<String>,
    pub subtitle_codecs: Vec<String>,
    pub subtitle_streams: Vec<SubtitleStreamDoc>,
    pub has_multiaudio: bool,
    pub duration_seconds: Option<i32>,
    pub num_chapters: Option<i32>,
    pub container_format: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioStreamDoc {
    pub codec: Option<String>,
    pub profile: Option<String>,
    pub channels: Option<i32>,
    pub language: Option<String>,
    pub name: Option<String>,
    pub bitrate_kbps: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubtitleStreamDoc {
    pub codec: Option<String>,
    pub language: Option<String>,
    pub name: Option<String>,
    pub forced: bool,
    pub default: bool,
}

/// Stable wire labels supplied by the host parser; null attributes are unknown.
#[derive(Debug, Clone, Serialize)]
pub struct StereoscopyDoc {
    pub presentation: String,
    pub layout: Option<String>,
    pub sampling: Option<String>,
    pub encoding: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseDoc {
    /// Download protocol frozen from the listing, or unknown.
    pub protocol: Option<ReleaseProtocol>,
    /// Canonical parser claims and conflict tokens, independent of raw spelling.
    pub stereoscopy_tokens: Vec<String>,
    pub stereoscopy: Option<StereoscopyDoc>,
    pub raw_title: String,
    /// Lexer-normalized release tokens in source order.
    pub normalized_tokens: Vec<String>,
    pub quality: Option<String>,
    pub source: Option<String>,
    pub video_codec: Option<String>,
    pub audio: Option<String>,
    pub audio_codecs: Vec<String>,
    pub audio_channels: Option<String>,
    pub languages_audio: Vec<String>,
    /// Audio languages the indexer listing itself reported, as ISO 639 codes.
    /// Unlike `languages_audio`, never filled from the name or the title.
    pub indexer_languages: Vec<String>,
    pub languages_subtitles: Vec<String>,
    pub is_dual_audio: bool,
    pub is_atmos: bool,
    pub is_dolby_vision: bool,
    pub has_hdr_fallback: bool,
    pub detected_hdr: bool,
    pub is_remux: bool,
    pub is_bd_disk: bool,
    pub is_proper_upload: bool,
    pub is_repack: bool,
    #[serde(default)]
    pub revision: i32,
    pub is_ai_enhanced: bool,
    pub is_hardcoded_subs: bool,
    pub is_password_protected: Option<bool>,
    pub is_hdr10plus: bool,
    pub is_hlg: bool,
    pub is_10bit: bool,
    pub is_uncensored: bool,
    pub is_dubs_only: bool,
    pub has_release_group: bool,
    pub is_obfuscated: bool,
    pub is_retagged: bool,
    pub streaming_service: Option<String>,
    pub edition: Option<String>,
    pub anime_version: Option<u32>,
    pub episode_release_type: Option<String>,
    pub is_season_pack: bool,
    pub is_multi_episode: bool,
    pub release_group: Option<String>,
    pub year: Option<u32>,
    pub parse_confidence: f32,
    pub size_bytes: Option<i64>,
    pub age_days: Option<i64>,
    pub thumbs_up: Option<i32>,
    pub thumbs_down: Option<i32>,
    /// BitTorrent v1 info hash as 40 lowercase hex digits, when the listing or
    /// its magnet link gave one. Null for every other release.
    pub info_hash: Option<String>,
    /// The tracker whose page the listing links to, when it is one that
    /// numbers its torrents. Null whenever `tracker_torrent_id` is null.
    pub tracker: Option<TorrentTracker>,
    /// The torrent's id on `tracker`, in decimal digits without leading zeros.
    /// Null whenever `tracker` is null.
    pub tracker_torrent_id: Option<String>,
    /// Arbitrary plugin-supplied metadata, accessible as `input.release.extra.*` in Rego.
    // Open plugin metadata with no fixed shape, passed to the engine as is.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

/// The download protocol family exposed to scoring rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReleaseProtocol {
    Usenet,
    Torrent,
    Http,
}

impl ReleaseProtocol {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "usenet" => Some(Self::Usenet),
            "torrent" => Some(Self::Torrent),
            "http" => Some(Self::Http),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Usenet => "usenet",
            Self::Torrent => "torrent",
            Self::Http => "http",
        }
    }
}

/// A tracker whose torrent pages carry a number that names one torrent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TorrentTracker {
    /// `animebytes.tv`
    AnimeBytes,
    /// `nyaa.si`
    Nyaa,
}

/// One torrent on one tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct TrackerTorrent {
    pub tracker: TorrentTracker,
    pub id: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ScoringOverridesDoc {
    pub allow_x265_non4k: Option<bool>,
    pub block_dv_without_fallback: Option<bool>,
    pub prefer_compact_encodes: Option<bool>,
    pub prefer_lossless_audio: Option<bool>,
    pub block_upscaled: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileDoc {
    pub id: String,
    pub name: String,
    /// Whether this is the title's main quality profile. `false` when the
    /// release is judged for one of the library's added quality profiles.
    pub main: bool,
    pub quality_tiers: Vec<String>,
    pub archival_quality: Option<String>,
    pub allow_unknown_quality: bool,
    pub source_allowlist: Vec<String>,
    pub source_blocklist: Vec<String>,
    pub video_codec_allowlist: Vec<String>,
    pub video_codec_blocklist: Vec<String>,
    pub audio_codec_allowlist: Vec<String>,
    pub audio_codec_blocklist: Vec<String>,
    pub atmos_preferred: bool,
    pub dolby_vision_allowed: bool,
    pub detected_hdr_allowed: bool,
    pub prefer_remux: bool,
    pub allow_bd_disk: bool,
    pub allow_upgrades: bool,
    pub prefer_dual_audio: bool,
    pub required_audio_languages: Vec<String>,
    /// Resolved for the current media category, in lowercase.
    pub scoring_persona: String,
    /// Explicit optional overrides; `null` preserves an unset preference.
    pub scoring_overrides: ScoringOverridesDoc,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextDoc {
    pub title_id: Option<String>,
    pub library_name: Option<String>,
    pub media_type: String,
    pub category: String,
    pub original_language: Option<String>,
    pub original_country: Option<String>,
    pub inferred_original_audio_language: String,
    pub tags: Vec<String>,
    pub has_existing_file: bool,
    pub existing_score: Option<i32>,
    pub search_mode: String,
    pub runtime_minutes: Option<i32>,
    pub coverage_total_runtime_minutes: Option<i32>,
    pub coverage_member_runtime_minutes: Option<i32>,
    pub coverage_member_count: Option<i32>,
    pub is_anime: bool,
    pub is_filler: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuiltinScoreDoc {
    /// Built-in numeric subtotal, including every penalty, before rules run.
    pub total: i32,
    /// Mandatory built-in failures only; no provisional score threshold.
    pub blocked: bool,
    pub codes: Vec<String>,
}

/// One field of the engine input's `builtin_score` object. The input's
/// containers are shared between clones, so writing through this copies only
/// the input object and its `builtin_score`.
fn builtin_score_field<'a>(
    document: &'a mut Value,
    field: &'static str,
) -> Result<&'a mut Value, RulesError> {
    let missing = || RulesError::BuiltinScoreFieldMissing { field };
    document
        .as_object_mut()
        .ok()
        .and_then(|input| input.get_mut(&Value::from("builtin_score")))
        .and_then(|score| score.as_object_mut().ok())
        .and_then(|score| score.get_mut(&Value::from(field)))
        .ok_or_else(missing)
}

/// An integer as the engine reads it from a serialized input: non-negative
/// values are unsigned and negative ones signed, as JSON numbers decode.
fn engine_integer(value: i64) -> Value {
    match u64::try_from(value) {
        Ok(unsigned) => Value::from(unsigned),
        Err(_) => Value::from(value),
    }
}

/// The release input as the engine reads it, with the facts it could not
/// observe.
fn release_engine_input(
    input: &UserRuleInput,
) -> Result<(Value, std::collections::BTreeMap<String, String>), RulesError> {
    crate::runtime::engine_input(
        input,
        ReleaseFamily::TRACKS_REFERENCED_FACTS.then_some(ReleaseFamily::NESTED_FACT_SECTIONS),
    )
}

/// A single scoring entry produced by a user rule.
#[derive(Debug, Clone)]
pub struct UserRuleEntry {
    pub code: String,
    pub delta: i32,
    pub rule_set_id: String,
    pub rule_set_name: String,
    pub origin: PolicyOrigin,
}

/// A per-rule error encountered during evaluation.
#[derive(Debug, Clone)]
pub struct RuleEvalError {
    pub rule_set_id: String,
    pub rule_set_name: String,
    pub origin: PolicyOrigin,
    pub message: String,
}

/// Result of evaluating all user rules for one release.
#[derive(Debug, Clone)]
pub struct EvalResult {
    pub entries: Vec<UserRuleEntry>,
    pub errors: Vec<RuleEvalError>,
}

// ── Package rewriting ───────────────────────────────────────────────────────

/// Rewrite (or insert) the package declaration in user Rego source to match
/// the system-assigned rule ID, and ensure `import rego.v1` is present.
///
/// The editor strips both the package line and the import before showing
/// source to users; this function restores them on every save so the stored
/// source is always a complete, valid Rego module.
pub fn rewrite_package_declaration(rego_source: &str, rule_id: &str) -> String {
    runtime::rewrite_package_declaration_with_prefix(rego_source, "scryer.rules.user", rule_id)
}

/// Strip boilerplate lines from stored Rego source before displaying in the
/// editor. Removes the package declaration and `import rego.v1`; both are
/// restored automatically by [`rewrite_package_declaration`] on save.
pub fn strip_editor_source(rego_source: &str) -> String {
    let lines: Vec<&str> = rego_source
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.starts_with("package ") && t != "import rego.v1"
        })
        .collect();

    // Drop leading blank lines left behind after stripping
    let trimmed: Vec<&str> = lines
        .iter()
        .copied()
        .skip_while(|l| l.trim().is_empty())
        .collect();

    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{}\n", trimmed.join("\n"))
    }
}

/// Package prefix for user-authored release scoring policies. Stored source
/// carries it and persisted score fingerprints depend on it, so it is frozen.
pub(crate) const USER_PACKAGE_PREFIX: &str = "scryer.rules.user";

const SCORE_ENTRY_WRAPPER_RULE_PREFIX: &str = "__scryer_eval_score_entry";

fn score_entry_wrapper_rule_name(rule_id: &str) -> String {
    format!("{SCORE_ENTRY_WRAPPER_RULE_PREFIX}_{rule_id}")
}

/// Return the source for a complete internal entry point around a user policy's
/// partial-object `score_entry` rule. The wrapper is never persisted, and its
/// ID-derived name prevents collisions between separate rule packages.
pub(crate) fn score_entry_wrapper_source(rule_id: &str) -> String {
    let rule_name = score_entry_wrapper_rule_name(rule_id);
    format!(
        "package scryer.rules.user.{rule_id}\n\
         import rego.v1\n\n\
         {rule_name} := score_entry\n"
    )
}

pub(crate) fn score_entry_wrapper_rule_path(rule_id: &str) -> String {
    format!(
        "data.scryer.rules.user.{rule_id}.{}",
        score_entry_wrapper_rule_name(rule_id)
    )
}

pub(crate) fn score_entry_wrapper_policy_path(rule_id: &str) -> String {
    format!("internal/{rule_id}_score_entry_wrapper.rego")
}

// ── ReleaseFamily (the shared policy core, specialized) ─────────────────────

/// The release-scoring policy family.
///
/// Release has no fact envelopes and no hold: every field of a release document
/// is either present or absent, and absence is an answer. What it does have,
/// and lifecycle does not, is per-rule applicability (facets) and a managed
/// origin whose scores are held to a contract at build and at evaluation.
pub struct ReleaseFamily;

/// Per-rule metadata the release family carries alongside each loaded policy.
#[derive(Debug, Clone)]
pub struct ReleaseRuleExtra {
    /// Facets this rule applies to. Empty means every facet.
    pub applied_facets: Vec<String>,
    pub origin: PolicyOrigin,
    pub baseline: bool,
    pub tag_filter: Vec<String>,
}

impl PolicyRecord for UserPolicy {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn rego_source(&self) -> &str {
        &self.rego_source
    }

    fn engine_source(&self, engine: &mut regorus::Engine) -> Result<String, RulesError> {
        // Optimize only the shipped module, including copies with a different
        // package name. An operator edit takes the ordinary compilation path.
        const GROUP_RULE_BODY_HASH: &str =
            "f97a5f1dab5b4a746748df46545b8aaa4c2706a23757fed6904dff9f35eaf7a2";
        let source = &self.rego_source;
        let Some((package, body)) = source.split_once('\n') else {
            return Ok(source.clone());
        };
        if !body.starts_with("import rego.v1\n\n\n# Generated from compiled TRaSH group rows;")
            || runtime::content_hash(body.trim_end_matches('\n')) != GROUP_RULE_BODY_HASH
            || package != format!("package {USER_PACKAGE_PREFIX}.{}", self.id)
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Ok(source.clone());
        }

        // Apply the engine's parser and source limits to the full authored
        // module before removing the constant from the executable module.
        engine
            .clone()
            .add_policy(ReleaseFamily::user_policy_path(&self.id), source.clone())
            .map_err(|e| RulesError::PolicyRefused {
                policy_id: self.id.clone(),
                part: PolicyPart::Source,
                detail: e.to_string(),
            })?;
        let (header, rest) = source
            .split_once("trash_group_exact := ")
            .expect("verified group rule");
        let (literal, tail) = rest
            .split_once("\ntrash_group_prefix :=")
            .expect("verified group table");
        // The table literal is decoded straight into the engine's value and
        // nested under this rule's data path.
        let table: Value = scryer_codec::json::from_str(literal)?;
        let data = [
            "trash_group_exact",
            self.id.as_str(),
            "user",
            "rules",
            "scryer",
        ]
        .into_iter()
        .fold(table, |inner, key| {
            Value::from(std::collections::BTreeMap::from([(
                Value::from(key),
                inner,
            )]))
        });
        engine
            .add_data(data)
            .map_err(|e| RulesError::PolicyRefused {
                policy_id: self.id.clone(),
                part: PolicyPart::Data,
                detail: e.to_string(),
            })?;
        // Import at the original public path. Other rules can still read the
        // table, and diagnostics below it retain their original line numbers.
        let padding = "\n".repeat(literal.bytes().filter(|&byte| byte == b'\n').count());
        Ok(format!(
            "{header}import data.{USER_PACKAGE_PREFIX}.{}.trash_group_exact{padding}\ntrash_group_prefix :={tail}",
            self.id
        ))
    }
}

impl PolicyFamily for ReleaseFamily {
    const NAME: &'static str = "release";
    const USER_PACKAGE_PREFIX: &'static str = USER_PACKAGE_PREFIX;
    /// The score-entry wrapper is a completing rule inside the user's own
    /// package rather than a separate module, so the two prefixes coincide.
    const WRAPPER_PACKAGE_PREFIX: &'static str = USER_PACKAGE_PREFIX;
    /// Release scoring has always handed Regorus whatever the input document
    /// serialized to, with no size check — it predates this core. Turning the
    /// bound on would make a large-enough document start failing where it used
    /// to score, which is a behaviour change and therefore a deliberate
    /// decision for someone to make on its own merits, not a side effect of a
    /// refactor. Until then the release family stays byte-identical to what it
    /// was: unbounded. Every other family bounds its input.
    const BOUND_INPUT: bool = false;

    type Policy = UserPolicy;
    type Input = UserRuleInput;
    type Decision = Vec<UserRuleEntry>;
    type RuleExtra = ReleaseRuleExtra;
    type EvalContext = str;
    type EvalError = RuleEvalError;

    fn limits() -> RuntimeLimits {
        RuntimeLimits::release_defaults()
    }

    fn user_policy_path(rule_id: &str) -> String {
        format!("user/{rule_id}.rego")
    }

    fn wrapper_policy_path(rule_id: &str) -> String {
        score_entry_wrapper_policy_path(rule_id)
    }

    fn wrapper_source(rule_id: &str) -> String {
        score_entry_wrapper_source(rule_id)
    }

    fn wrapper_rule_path(rule_id: &str) -> String {
        score_entry_wrapper_rule_path(rule_id)
    }

    fn rule_extra(policy: &Self::Policy) -> Self::RuleExtra {
        ReleaseRuleExtra {
            applied_facets: policy.applied_facets.clone(),
            origin: policy.origin,
            baseline: false,
            tag_filter: Vec::new(),
        }
    }

    /// A managed pack is checked before it is ever added to the engine: a pack
    /// that does not validate must not load at all.
    fn prepare_policy(policy: &Self::Policy) -> Result<(), RulesError> {
        if policy.origin == PolicyOrigin::System {
            let validation = validation::validate_managed_rule(&policy.rego_source, &policy.id)?;
            if !validation.valid {
                return Err(RulesError::ManagedRuleInvalid {
                    errors: validation.errors,
                });
            }
        }
        Ok(())
    }

    /// Release never holds: it has no observation envelopes to hold on.
    fn held_decision(_reason_codes: Vec<String>) -> Self::Decision {
        Vec::new()
    }

    /// Rules that are scoped to other facets are skipped entirely.
    fn applies(extra: &Self::RuleExtra, facet: &Self::EvalContext) -> bool {
        extra.applied_facets.is_empty() || extra.applied_facets.iter().any(|f| f == facet)
    }

    fn decode(
        value: &Value,
        rule_id: &str,
        rule_name: &str,
        extra: &Self::RuleExtra,
        _facet: &Self::EvalContext,
    ) -> Result<Self::Decision, String> {
        Ok(UserRulesEvaluator::extract_entries(
            value,
            rule_id,
            rule_name,
            extra.origin,
        ))
    }

    fn post_decode(decision: &Self::Decision, extra: &Self::RuleExtra) -> Result<(), String> {
        if extra.origin == PolicyOrigin::System {
            validate_managed_entries(decision)?;
        }
        Ok(())
    }

    fn eval_error(
        rule: &RuleHandle<Self::RuleExtra>,
        _kind: crate::policy::PolicyErrorKind,
        message: String,
    ) -> Self::EvalError {
        RuleEvalError {
            rule_set_id: rule.id.clone(),
            rule_set_name: rule.name.clone(),
            origin: rule.extra.origin,
            message,
        }
    }
}

// ── UserRulesEngine (thread-safe factory) ───────────────────────────────────

/// Pre-compiled Regorus engine holding all active user rules.
///
/// Stored behind `Arc<RwLock<UserRulesEngine>>` in AppServices. When rules
/// change, a new engine is built and swapped in. Evaluators are cheap clones
/// created per search batch.
///
/// `Engine` is `Send + Sync`, so the `Arc` wrapper is safe for sharing across
/// async tasks.
pub type UserRulesEngine = PolicyEngine<ReleaseFamily>;

/// Whether a policy reads the tag filter a managed or tracked rule may carry.
/// The engine hands the filter to a policy as `configured_tags`; a policy that
/// never reads it applies wherever its facts match, filter or not.
pub fn reads_configured_tags(rego_source: &str) -> bool {
    rego_source.contains("configured_tags")
}

impl UserRulesEngine {
    /// Build one combined policy set, retaining package identities and marking
    /// the rules that establish the subtotal seen by subsequent policies.
    pub fn build_with_baseline_rules(
        policies: &[UserPolicy],
        baseline_ids: &std::collections::HashSet<String>,
    ) -> Result<Self, RulesError> {
        Self::build_with_baseline_rules_and_tag_filters(
            policies,
            baseline_ids,
            &std::collections::HashMap::new(),
        )
    }

    pub fn build_with_baseline_rules_and_tag_filters(
        policies: &[UserPolicy],
        baseline_ids: &std::collections::HashSet<String>,
        tag_filters: &std::collections::HashMap<String, Vec<String>>,
    ) -> Result<Self, RulesError> {
        Self::build_observed(policies, baseline_ids, tag_filters, None)
    }

    /// Build with an optional host timing sink; scoring semantics are unchanged.
    pub fn build_observed(
        policies: &[UserPolicy],
        baseline_ids: &std::collections::HashSet<String>,
        tag_filters: &std::collections::HashMap<String, Vec<String>>,
        observer: Option<std::sync::Arc<dyn crate::policy::telemetry::PolicyObserver>>,
    ) -> Result<Self, RulesError> {
        if baseline_ids
            .iter()
            .any(|id| !policies.iter().any(|policy| &policy.id == id))
        {
            return Err(RulesError::UnknownBaselineRule);
        }
        let additional_ids = policies
            .iter()
            .filter(|policy| !baseline_ids.contains(&policy.id))
            .map(|policy| policy.id.clone())
            .collect::<Vec<_>>();
        for policy in policies
            .iter()
            .filter(|policy| baseline_ids.contains(&policy.id))
        {
            validation::validate_baseline_dependencies(&policy.rego_source, &additional_ids)
                .map_err(|detail| RulesError::BaselineDependency {
                    policy_id: policy.id.clone(),
                    detail,
                })?;
        }
        if tag_filters
            .keys()
            .any(|id| !policies.iter().any(|policy| &policy.id == id))
        {
            return Err(RulesError::UnknownTagFilterRule);
        }
        // Configuration stays in Rego so references between rules see the same
        // scope as direct evaluation. Locale rules declare an empty default.
        let configured = policies
            .iter()
            .map(|policy| {
                let mut policy = policy.clone();
                if let Some(tags) = tag_filters.get(&policy.id).filter(|tags| !tags.is_empty()) {
                    let tags = tags
                        .iter()
                        .map(|tag| tag.to_lowercase())
                        .collect::<Vec<_>>();
                    let tags = scryer_codec::json::to_string(&tags)?;
                    policy
                        .rego_source
                        .push_str(&format!("\nconfigured_tags := {tags}\n"));
                }
                Ok(policy)
            })
            .collect::<Result<Vec<_>, RulesError>>()?;
        let mut engine =
            Self::build_with_limits_and_observer(&configured, ReleaseFamily::limits(), observer)?;
        for rule in &mut engine.rules {
            rule.extra.baseline = baseline_ids.contains(&rule.id);
            rule.extra.tag_filter = tag_filters.get(&rule.id).cloned().unwrap_or_default();
        }
        Ok(engine)
    }

    /// A stable description of which rules are loaded, in policy order.
    ///
    /// Scores produced under one rule set must not be compared against scores
    /// produced under another, so callers fold this into the fingerprint they
    /// store alongside a persisted score. Rule *bodies* are not included —
    /// changing a rule's expression without changing its identity is covered by
    /// the caller's own algorithm version.
    pub fn rule_identity(&self) -> String {
        self.rules()
            .iter()
            .map(|rule| {
                let origin = rule.extra.origin;
                let mut identity = format!(
                    "{}:{origin:?}:{}",
                    rule.id,
                    rule.extra.applied_facets.join("+")
                );
                if !rule.extra.tag_filter.is_empty() {
                    identity.push_str(":tags=");
                    identity.push_str(&rule.extra.tag_filter.join("+"));
                }
                if rule.extra.baseline {
                    format!("{identity}:baseline")
                } else {
                    identity
                }
            })
            .collect::<Vec<_>>()
            .join("|")
    }
}

// ── UserRulesEvaluator (per-batch) ──────────────────────────────────────────

/// Evaluates user rules against release candidates within a single search batch.
///
/// Create one per `search_and_score_releases` call, reuse across all releases
/// in the batch.
pub type UserRulesEvaluator = PolicyEvaluator<ReleaseFamily>;

impl UserRulesEvaluator {
    /// Evaluate all user rules against one release candidate.
    ///
    /// `facet` is the current media facet (e.g. "movie", "series", "anime").
    /// Rules whose `applied_facets` is non-empty and does not contain `facet`
    /// are skipped.
    ///
    /// Per-rule runtime errors are collected in `EvalResult::errors` rather
    /// than aborting the entire evaluation.
    pub fn evaluate(
        &mut self,
        input: &UserRuleInput,
        facet: &str,
    ) -> Result<EvalResult, RulesError> {
        let outcome = if self.rules.iter().any(|rule| rule.extra.baseline) {
            // The input is built once. The baseline phase reads it with a
            // zero subtotal; the additional phase reads the same input with
            // the baseline subtotal and codes patched in. Engine values share
            // their containers, so keeping the untouched input copies nothing.
            let mut shared: Option<(Value, std::collections::BTreeMap<String, String>)> = None;
            let mut baseline = self.evaluate_prepared_where(
                |_| {
                    let (mut first, unobservable) = release_engine_input(input)?;
                    shared = Some((first.clone(), unobservable.clone()));
                    *builtin_score_field(&mut first, "total")? = engine_integer(0);
                    Ok((first, unobservable))
                },
                facet,
                "baseline",
                |rule| rule.extra.baseline,
            )?;
            let subtotal = baseline
                .records
                .iter()
                .flat_map(|record| &record.decision)
                .try_fold(0_i64, |sum, entry| sum.checked_add(i64::from(entry.delta)))
                .ok_or(RulesError::BaselineScoreOverflow)?;
            let total = subtotal.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            let baseline_codes: Vec<Value> = baseline
                .records
                .iter()
                .flat_map(|record| &record.decision)
                .map(|entry| Value::from(entry.code.clone()))
                .collect();
            let additional = self.evaluate_prepared_where(
                |_| {
                    let (mut second, unobservable) = match shared {
                        Some(prepared) => prepared,
                        None => release_engine_input(input)?,
                    };
                    *builtin_score_field(&mut second, "total")? = engine_integer(i64::from(total));
                    builtin_score_field(&mut second, "codes")?
                        .as_array_mut()
                        .map_err(|_| RulesError::BuiltinScoreCodesNotList)?
                        .extend(baseline_codes);
                    Ok((second, unobservable))
                },
                facet,
                "additional",
                |rule| !rule.extra.baseline,
            )?;
            baseline.records.extend(additional.records);
            baseline.errors.extend(additional.errors);
            baseline
        } else {
            self.evaluate_policies_where(input, facet, "additional", |_| true)?
        };
        Ok(EvalResult {
            entries: outcome
                .records
                .into_iter()
                .flat_map(|record| record.decision)
                .collect(),
            errors: outcome.errors,
        })
    }

    /// Extract score_entry map from the Rego evaluation result.
    /// Expected shape: `{"code_name": delta_integer, ...}`
    fn extract_entries(
        value: &Value,
        rule_id: &str,
        rule_name: &str,
        origin: PolicyOrigin,
    ) -> Vec<UserRuleEntry> {
        let mut entries = Vec::new();
        // Value::Undefined means the rule conditions weren't met — no entries.
        if matches!(value, Value::Undefined) {
            return entries;
        }

        let obj = match value.as_object() {
            Ok(obj) => obj,
            Err(_) => return entries,
        };

        for (key, val) in obj.iter() {
            let code = match key.as_string() {
                Ok(s) => s.to_string(),
                Err(_) => continue,
            };
            let delta = if let Ok(n) = val.as_i64() {
                match i32::try_from(n) {
                    Ok(v) => v,
                    Err(_) => {
                        warn!(
                            rule_id,
                            code = code.as_str(),
                            value = n,
                            "score delta out of i32 range, clamping"
                        );
                        if n > 0 { i32::MAX } else { i32::MIN }
                    }
                }
            } else if let Ok(f) = val.as_f64() {
                if f.is_nan() || f.is_infinite() {
                    warn!(
                        rule_id,
                        code = code.as_str(),
                        "score delta is NaN/Inf, skipping"
                    );
                    continue;
                }
                f.clamp(i32::MIN as f64, i32::MAX as f64) as i32
            } else {
                continue;
            };
            entries.push(UserRuleEntry {
                code,
                delta,
                rule_set_id: rule_id.to_string(),
                rule_set_name: rule_name.to_string(),
                origin,
            });
        }
        entries
    }
}

/// Enforce the managed-policy score contract at evaluation time.
///
/// Managed packs may emit a strong recoverable penalty.
/// A managed entry is therefore either a ranking inside
/// `[MANAGED_POLICY_MIN_SCORE, MANAGED_POLICY_MAX_SCORE]` or exactly the veto
/// sentinel. Nothing lives in between: a value below the ranking band but above
/// the sentinel is neither, and is rejected rather than silently treated as one
/// of them.
fn validate_managed_entries(entries: &[UserRuleEntry]) -> Result<(), String> {
    let is_veto = |delta: i32| delta == BLOCK_SCORE;

    if let Some(entry) = entries.iter().find(|entry| {
        !is_veto(entry.delta)
            && !(MANAGED_POLICY_MIN_SCORE..=MANAGED_POLICY_MAX_SCORE).contains(&entry.delta)
    }) {
        return Err(format!(
            "managed rule score {} for {} is neither the veto sentinel {BLOCK_SCORE} nor within \
             [{MANAGED_POLICY_MIN_SCORE}, {MANAGED_POLICY_MAX_SCORE}]",
            entry.delta, entry.code
        ));
    }

    // Preserve the legacy validation exemption for strong-penalty packs.
    // Every accepted entry still contributes to the finalized release score.
    if entries.iter().any(|entry| is_veto(entry.delta)) {
        return Ok(());
    }

    let aggregate: i64 = entries.iter().map(|entry| i64::from(entry.delta)).sum();
    if !(MANAGED_POLICY_MIN_AGGREGATE_SCORE..=MANAGED_POLICY_MAX_AGGREGATE_SCORE)
        .contains(&aggregate)
    {
        return Err(format!(
            "managed rule aggregate {aggregate} is outside \
             [{MANAGED_POLICY_MIN_AGGREGATE_SCORE}, {MANAGED_POLICY_MAX_AGGREGATE_SCORE}]"
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each cause writes the text it was written with before it was typed.
    #[test]
    fn rules_errors_write_their_operator_text() {
        let cases = [
            (
                RulesError::PolicyRefused {
                    policy_id: "synthetic".into(),
                    part: PolicyPart::Wrapper,
                    detail: "engine words".into(),
                },
                "policy compilation failed: synthetic: engine words",
            ),
            (
                RulesError::FactReferencesUnreadable {
                    policy_id: "synthetic".into(),
                    detail: "dynamic path".into(),
                },
                "policy compilation failed: synthetic: dynamic path",
            ),
            (
                RulesError::SourceUnparsed {
                    detail: "parser words".into(),
                },
                "policy compilation failed: parser words",
            ),
            (
                RulesError::UnknownBaselineRule,
                "policy compilation failed: unknown baseline rule identity",
            ),
            (
                RulesError::BaselineDependency {
                    policy_id: "synthetic".into(),
                    detail: "reads other".into(),
                },
                "policy compilation failed: synthetic: reads other",
            ),
            (
                RulesError::UnknownTagFilterRule,
                "policy compilation failed: unknown rule identity in tag filter metadata",
            ),
            (
                RulesError::ManagedRuleInvalid {
                    errors: vec!["first".into(), "second".into()],
                },
                "invalid rule output: first; second",
            ),
            (
                RulesError::TitleSubjectBesideTitle,
                "evaluation failed: a title subject is not evaluated beside its own document",
            ),
            (
                RulesError::BuiltinScoreFieldMissing { field: "total" },
                "evaluation failed: builtin score has no total",
            ),
            (
                RulesError::BuiltinScoreCodesNotList,
                "evaluation failed: builtin score codes are not a list",
            ),
            (
                RulesError::BaselineScoreOverflow,
                "evaluation failed: baseline score overflow",
            ),
        ];
        for (error, text) in cases {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn numeric_revision_is_available_to_custom_rules() {
        let policy = UserPolicy {
            id: "revision".into(),
            name: "Revision".into(),
            rego_source: rewrite_package_declaration(
                "score_entry[\"revision\"] := input.release.revision * 7",
                "revision",
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };
        let engine =
            UserRulesEngine::build_with_baseline_rules(&[policy], &Default::default()).unwrap();
        let mut input = test_input();
        for revision in [0, 1, 2, 3, 7] {
            input.release.revision = revision;
            let result = engine.evaluator().evaluate(&input, "movie").unwrap();
            assert_eq!(
                result.entries.iter().map(|entry| entry.delta).sum::<i32>(),
                revision * 7
            );
        }
    }

    type TimingRecord = (String, String, String, String, String);

    #[derive(Default)]
    struct TimingSink(std::sync::Mutex<Vec<TimingRecord>>);

    impl crate::policy::telemetry::PolicyObserver for TimingSink {
        fn observe(&self, event: crate::policy::telemetry::PolicyObservation<'_>) {
            assert_eq!(event.family, "release");
            self.0.lock().unwrap().push((
                event.stage.into(),
                event.rule_id.into(),
                event.phase.into(),
                event.temperature.into(),
                event.outcome.into(),
            ));
        }
    }

    #[test]
    fn telemetry_tracks_phases_no_matches_skips_and_evaluator_reuse_without_changing_scores() {
        let policy = |id: &str, source: &str, facets: Vec<String>| UserPolicy {
            id: id.into(),
            name: id.into(),
            rego_source: rewrite_package_declaration(source, id),
            origin: PolicyOrigin::User,
            applied_facets: facets,
        };
        let policies = vec![
            policy("base", "score_entry[\"base\"] := 40", vec![]),
            policy(
                "later",
                "score_entry[\"later\"] := input.builtin_score.total",
                vec![],
            ),
            policy("miss", "score_entry[\"miss\"] := 1 if { false }", vec![]),
            policy("anime", "score_entry[\"anime\"] := 2", vec!["anime".into()]),
        ];
        let baseline = std::collections::HashSet::from(["base".into()]);
        let sink = std::sync::Arc::new(TimingSink::default());
        let engine = UserRulesEngine::build_observed(
            &policies,
            &baseline,
            &Default::default(),
            Some(sink.clone()),
        )
        .unwrap();
        let expected = UserRulesEngine::build_with_baseline_rules(&policies, &baseline)
            .unwrap()
            .evaluator()
            .evaluate(&test_input(), "movie")
            .unwrap();
        let mut evaluator = engine.evaluator();
        for _ in 0..2 {
            let result = evaluator.evaluate(&test_input(), "movie").unwrap();
            assert_eq!(
                result
                    .entries
                    .iter()
                    .map(|entry| (&entry.code, entry.delta))
                    .collect::<Vec<_>>(),
                expected
                    .entries
                    .iter()
                    .map(|entry| (&entry.code, entry.delta))
                    .collect::<Vec<_>>()
            );
            assert!(result.errors.is_empty());
        }
        evaluator.evaluate(&test_input(), "anime").unwrap();
        engine.evaluator().evaluate(&test_input(), "movie").unwrap();
        let events = sink.0.lock().unwrap();
        assert_eq!(events.iter().filter(|e| e.0 == "policy_load").count(), 4);
        let evals: Vec<_> = events.iter().filter(|e| e.0 == "rule_evaluate").collect();
        assert_eq!(
            evals.len(),
            16,
            "phase selection must not count a rule twice"
        );
        assert!(
            evals
                .iter()
                .filter(|e| e.1 == "base")
                .all(|e| e.2 == "baseline")
        );
        assert!(
            evals
                .iter()
                .filter(|e| e.1 != "base")
                .all(|e| e.2 == "additional")
        );
        assert_eq!(
            evals
                .iter()
                .filter(|e| e.1 == "miss" && e.4 == "no_match")
                .count(),
            4
        );
        let anime: Vec<_> = evals
            .iter()
            .filter(|e| e.1 == "anime")
            .map(|e| (e.3.as_str(), e.4.as_str()))
            .collect();
        assert_eq!(
            anime,
            [
                ("first", "skipped"),
                ("first", "skipped"),
                ("first", "ok"),
                ("first", "skipped")
            ]
        );
        let base: Vec<_> = evals
            .iter()
            .filter(|e| e.1 == "base")
            .map(|e| e.3.as_str())
            .collect();
        assert_eq!(base, ["first", "warm", "warm", "first"]);
    }

    #[test]
    fn telemetry_records_failed_loads_and_runtime_errors() {
        let sink = std::sync::Arc::new(TimingSink::default());
        let mut policy = UserPolicy {
            id: "bad".into(),
            name: "Bad".into(),
            rego_source: "this is not rego".into(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };
        assert!(
            UserRulesEngine::build_observed(
                std::slice::from_ref(&policy),
                &Default::default(),
                &Default::default(),
                Some(sink.clone())
            )
            .is_err()
        );
        assert!(
            sink.0
                .lock()
                .unwrap()
                .iter()
                .any(|e| e.0 == "policy_load" && e.4 == "error")
        );
        policy.rego_source =
            rewrite_package_declaration("score_entry[\"bad\"] := lower(input.release.year)", "bad");
        let engine = UserRulesEngine::build_observed(
            &[policy],
            &Default::default(),
            &Default::default(),
            Some(sink.clone()),
        )
        .unwrap();
        assert!(
            !engine
                .evaluator()
                .evaluate(&test_input(), "movie")
                .unwrap()
                .errors
                .is_empty()
        );
        assert!(
            sink.0
                .lock()
                .unwrap()
                .iter()
                .any(|e| e.0 == "rule_evaluate" && e.4 == "error")
        );
    }

    #[test]
    fn empty_engine_produces_no_entries() {
        let engine = UserRulesEngine::empty();
        assert!(engine.is_empty());
        assert_eq!(engine.rule_count(), 0);

        let mut evaluator = engine.evaluator();
        let input = test_input();
        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert!(result.entries.is_empty());
        assert!(result.errors.is_empty());
    }

    #[test]
    fn tag_filter_applies_only_to_matching_titles_and_empty_filter_is_open() {
        let policy = UserPolicy {
            id: "locale".into(),
            name: "Locale".into(),
            rego_source: rewrite_package_declaration(
                r#"default configured_tags := []
scope_matches if { count(configured_tags) == 0 }
scope_matches if { some tag in input.context.tags; lower(tag) in configured_tags }
score_entry["locale"] := 20 if { scope_matches }"#,
                "locale",
            ),
            origin: PolicyOrigin::System,
            applied_facets: vec![],
        };
        let tagged = std::collections::HashMap::from([(
            "locale".to_string(),
            vec!["locale:german".to_string()],
        )]);
        let baseline = std::collections::HashSet::new();
        let engine = UserRulesEngine::build_with_baseline_rules_and_tag_filters(
            std::slice::from_ref(&policy),
            &baseline,
            &tagged,
        )
        .unwrap();
        let mut matching = test_input();
        matching.context.tags = vec!["LOCALE:GERMAN".to_string()];
        assert_eq!(
            engine
                .evaluator()
                .evaluate(&matching, "movie")
                .unwrap()
                .entries
                .len(),
            1
        );
        let unmatched = test_input();
        assert!(
            engine
                .evaluator()
                .evaluate(&unmatched, "movie")
                .unwrap()
                .entries
                .is_empty()
        );
        let open =
            UserRulesEngine::build_with_baseline_rules(std::slice::from_ref(&policy), &baseline)
                .unwrap();
        assert_eq!(
            open.evaluator()
                .evaluate(&unmatched, "movie")
                .unwrap()
                .entries
                .len(),
            1
        );
    }

    #[test]
    fn baseline_subtotal_is_complete_recoverable_and_reused_without_stacking() {
        let policy = |id: &str, source: &str| UserPolicy {
            id: id.into(),
            name: id.into(),
            rego_source: rewrite_package_declaration(source, id),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };
        let policies = [
            policy(
                "additional",
                "score_entry[\"subtotal\"] := input.builtin_score.total\nscore_entry[\"reference\"] := data.scryer.rules.user.base.score_entry[\"reward\"]",
            ),
            policy(
                "base",
                "score_entry[\"penalty\"] := -10000\nscore_entry[\"reward\"] := 15000 if { input.release.year == 2024 }",
            ),
        ];
        let baseline = std::collections::HashSet::from(["base".to_string()]);
        let engine = UserRulesEngine::build_with_baseline_rules(&policies, &baseline).unwrap();
        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        for year in [2024, 2023, 2024] {
            input.release.year = Some(year);
            let result = evaluator.evaluate(&input, "movie").unwrap();
            assert!(result.errors.is_empty(), "{:?}", result.errors);
            let entries = result
                .entries
                .iter()
                .map(|entry| (entry.code.as_str(), entry.delta))
                .collect::<std::collections::BTreeMap<_, _>>();
            assert_eq!(entries.len(), result.entries.len(), "duplicate score entry");
            assert_eq!(
                entries["subtotal"],
                if year == 2024 { 5000 } else { -10000 }
            );
            assert_eq!(result.entries[0].rule_set_id, "base");
        }
    }

    #[test]
    fn baseline_cannot_read_later_policies_or_its_own_subtotal() {
        let baseline = std::collections::HashSet::from(["base".to_string()]);
        for source in [
            "score_entry[\"x\"] := input.builtin_score.total",
            "score_entry[\"x\"] := data.scryer.rules.user.later.score_entry[\"x\"]",
        ] {
            let policies = [
                UserPolicy {
                    id: "base".into(),
                    name: "base".into(),
                    rego_source: rewrite_package_declaration(source, "base"),
                    origin: PolicyOrigin::User,
                    applied_facets: vec![],
                },
                UserPolicy {
                    id: "later".into(),
                    name: "later".into(),
                    rego_source: rewrite_package_declaration("score_entry[\"x\"] := 1", "later"),
                    origin: PolicyOrigin::User,
                    applied_facets: vec![],
                },
            ];
            assert!(UserRulesEngine::build_with_baseline_rules(&policies, &baseline).is_err());
        }
    }

    #[test]
    fn single_rule_produces_entries() {
        let policy = UserPolicy {
            id: "test_rule".to_string(),
            name: "Test Rule".to_string(),
            rego_source: r#"
                package scryer.rules.user.test_rule
                import rego.v1

                score_entry["test_bonus"] := 500 if {
                    input.release.is_dual_audio
                }
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        assert!(!engine.is_empty());
        assert_eq!(engine.rule_count(), 1);

        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        input.release.is_dual_audio = true;

        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].code, "test_bonus");
        assert_eq!(result.entries[0].delta, 500);
        assert_eq!(result.entries[0].rule_set_id, "test_rule");
    }

    #[test]
    fn rule_does_not_fire_when_condition_unmet() {
        let policy = UserPolicy {
            id: "test_rule".to_string(),
            name: "Test Rule".to_string(),
            rego_source: r#"
                package scryer.rules.user.test_rule
                import rego.v1

                score_entry["test_bonus"] := 500 if {
                    input.release.is_dual_audio
                }
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        input.release.is_dual_audio = false;

        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert!(result.entries.is_empty());
    }

    #[test]
    fn multiple_rules_both_produce_entries() {
        let policies = vec![
            UserPolicy {
                id: "rule_a".to_string(),
                name: "Rule A".to_string(),
                rego_source: r#"
                    package scryer.rules.user.rule_a
                    import rego.v1
                    score_entry["bonus_a"] := 100
                "#
                .to_string(),
                origin: PolicyOrigin::User,
                applied_facets: vec![],
            },
            UserPolicy {
                id: "rule_b".to_string(),
                name: "Rule B".to_string(),
                rego_source: r#"
                    package scryer.rules.user.rule_b
                    import rego.v1
                    score_entry["bonus_b"] := 200
                "#
                .to_string(),
                origin: PolicyOrigin::User,
                applied_facets: vec![],
            },
        ];

        let engine = UserRulesEngine::build(&policies).unwrap();
        let mut evaluator = engine.evaluator();
        let input = test_input();

        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(result.entries.len(), 2);
        assert!(
            result
                .entries
                .iter()
                .any(|e| e.code == "bonus_a" && e.delta == 100)
        );
        assert!(
            result
                .entries
                .iter()
                .any(|e| e.code == "bonus_b" && e.delta == 200)
        );
    }

    #[test]
    fn rule_can_read_builtin_score() {
        let policy = UserPolicy {
            id: "score_aware".to_string(),
            name: "Score Aware".to_string(),
            rego_source: r#"
                package scryer.rules.user.score_aware
                import rego.v1

                score_entry["high_score_boost"] := 300 if {
                    input.builtin_score.total > 3000
                }
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        input.builtin_score.total = 3500;

        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].code, "high_score_boost");
    }

    #[test]
    fn rule_can_use_block_score_builtin() {
        let policy = UserPolicy {
            id: "blocker".to_string(),
            name: "Blocker".to_string(),
            rego_source: r#"
                package scryer.rules.user.blocker
                import rego.v1

                score_entry["custom_block"] := scryer.block_score() if {
                    input.context.is_anime
                    not input.release.is_dual_audio
                }
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        input.context.is_anime = true;
        input.release.is_dual_audio = false;

        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].delta, -10000);
        assert_eq!(result.entries[0].origin, PolicyOrigin::User);
    }

    #[test]
    fn managed_rule_entries_report_system_origin() {
        let policy = UserPolicy {
            id: "managed_score".to_string(),
            name: "Managed Score".to_string(),
            rego_source: r#"
                package scryer.rules.user.managed_score
                import rego.v1
                score_entry["managed_bonus"] := 120
            "#
            .to_string(),
            origin: PolicyOrigin::System,
            applied_facets: vec![],
        };

        let mut evaluator = UserRulesEngine::build(&[policy]).unwrap().evaluator();
        let result = evaluator.evaluate(&test_input(), "movie").unwrap();
        assert_eq!(result.entries[0].origin, PolicyOrigin::System);
    }

    /// An opt-in managed pack may emit the standard recoverable penalty.
    #[test]
    fn managed_rule_accepts_block_builtin_source() {
        let policy = UserPolicy {
            id: "managed_block".to_string(),
            name: "Managed Block".to_string(),
            rego_source: r#"
                package scryer.rules.user.managed_block
                import rego.v1
                score_entry["blocked"] := scryer.block_score()
            "#
            .to_string(),
            origin: PolicyOrigin::System,
            applied_facets: vec![],
        };

        let mut evaluator = UserRulesEngine::build(&[policy]).unwrap().evaluator();
        let result = evaluator.evaluate(&test_input(), "movie").unwrap();
        assert!(result.errors.is_empty(), "{result:?}");
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].delta, BLOCK_SCORE);
    }

    fn managed_policy(id: &str, body: &str) -> UserPolicy {
        UserPolicy {
            id: id.to_string(),
            name: id.to_string(),
            rego_source: format!("package scryer.rules.user.{id}\nimport rego.v1\n{body}\n"),
            origin: PolicyOrigin::System,
            applied_facets: vec![],
        }
    }

    fn evaluate_managed(id: &str, body: &str) -> EvalResult {
        UserRulesEngine::build(&[managed_policy(id, body)])
            .unwrap()
            .evaluator()
            .evaluate(&test_input(), "movie")
            .unwrap()
    }

    #[test]
    fn managed_rule_accepts_the_veto_sentinel_exactly() {
        let result = evaluate_managed("managed_veto", r#"score_entry["veto"] := -10000"#);
        assert!(result.errors.is_empty(), "{result:?}");
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].delta, BLOCK_SCORE);
    }

    #[test]
    fn managed_rule_rejects_scores_between_the_ranking_band_and_the_sentinel() {
        for (id, body) in [
            ("managed_near_veto", r#"score_entry["near"] := -9500"#),
            ("managed_below_band", r#"score_entry["below"] := -1500"#),
            ("managed_beyond_veto", r#"score_entry["beyond"] := -35000"#),
        ] {
            let result = evaluate_managed(id, body);
            assert!(result.entries.is_empty(), "{id}: {result:?}");
            assert_eq!(result.errors.len(), 1, "{id}: {result:?}");
            assert!(
                result.errors[0]
                    .message
                    .contains("neither the veto sentinel"),
                "{id}: {result:?}"
            );
        }
    }

    #[test]
    fn managed_rule_accepts_rankings_inside_the_band_and_rejects_them_outside() {
        let inside = evaluate_managed("managed_inside", r#"score_entry["ok"] := 900"#);
        assert!(inside.errors.is_empty(), "{inside:?}");
        assert_eq!(inside.entries[0].delta, 900);

        let outside = evaluate_managed("managed_outside", r#"score_entry["too_high"] := 1100"#);
        assert!(outside.entries.is_empty());
        assert_eq!(outside.errors.len(), 1);
        assert_eq!(outside.errors[0].origin, PolicyOrigin::System);
        assert!(
            outside.errors[0].message.contains("[-1000, 1000]"),
            "{outside:?}"
        );
    }

    #[test]
    fn managed_rule_aggregate_admits_a_full_locale_pack() {
        let result = evaluate_managed(
            "managed_aggregate",
            r#"score_entry["tier_1"] := 245
score_entry["scene"] := 227
score_entry["marker"] := 900"#,
        );
        assert!(result.errors.is_empty(), "{result:?}");
        assert_eq!(result.entries.len(), 3);
    }

    #[test]
    fn managed_rule_aggregate_is_bounded_when_no_entry_vetoes() {
        let result = evaluate_managed(
            "managed_aggregate_high",
            r#"score_entry["a"] := 1000
score_entry["b"] := 1000
score_entry["c"] := 1000
score_entry["d"] := 1000"#,
        );
        assert!(result.entries.is_empty());
        assert_eq!(result.errors.len(), 1);
        assert!(
            result.errors[0].message.contains("aggregate 4000"),
            "{result:?}"
        );
    }

    #[test]
    fn managed_rule_veto_short_circuits_the_aggregate_bound() {
        let result = evaluate_managed(
            "managed_veto_aggregate",
            r#"score_entry["veto"] := -10000
score_entry["a"] := 1000
score_entry["b"] := 1000
score_entry["c"] := 1000
score_entry["d"] := 1000"#,
        );
        assert!(result.errors.is_empty(), "{result:?}");
        assert_eq!(result.entries.len(), 5);
    }

    #[test]
    fn compilation_error_is_reported() {
        let policy = UserPolicy {
            id: "bad_rule".to_string(),
            name: "Bad Rule".to_string(),
            rego_source: "this is not valid rego".to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let result = UserRulesEngine::build(&[policy]);
        assert!(result.is_err());
    }

    #[test]
    fn evaluator_reuse_across_multiple_inputs() {
        let policy = UserPolicy {
            id: "reuse_test".to_string(),
            name: "Reuse Test".to_string(),
            rego_source: r#"
                package scryer.rules.user.reuse_test
                import rego.v1
                score_entry["always"] := 42
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();

        for _ in 0..5 {
            let result = evaluator.evaluate(&test_input(), "movie").unwrap();
            assert_eq!(result.entries.len(), 1);
            assert_eq!(result.entries[0].delta, 42);
        }
    }

    #[test]
    fn facet_scoped_rule_skipped_for_other_facets() {
        let policy = UserPolicy {
            id: "anime_only".to_string(),
            name: "Anime Only".to_string(),
            rego_source: r#"
                package scryer.rules.user.anime_only
                import rego.v1
                score_entry["anime_boost"] := 500
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec!["anime".to_string()],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let input = test_input();

        // Should fire for anime
        let result = evaluator.evaluate(&input, "anime").unwrap();
        assert_eq!(result.entries.len(), 1);

        // Should be skipped for movie
        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert!(result.entries.is_empty());
    }

    #[test]
    fn global_rule_applies_to_all_facets() {
        let policy = UserPolicy {
            id: "global_rule".to_string(),
            name: "Global Rule".to_string(),
            rego_source: r#"
                package scryer.rules.user.global_rule
                import rego.v1
                score_entry["always"] := 100
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let input = test_input();

        for facet in &["movie", "series", "anime"] {
            let result = evaluator.evaluate(&input, facet).unwrap();
            assert_eq!(result.entries.len(), 1, "should apply to {facet}");
        }
    }

    #[test]
    fn rewrite_package_replaces_existing() {
        let source = "package scryer.rules.user.my_rule\nimport rego.v1\nscore_entry[\"x\"] := 1\n";
        let rewritten = rewrite_package_declaration(source, "r1234");
        assert!(rewritten.starts_with("package scryer.rules.user.r1234\n"));
        assert!(rewritten.contains("import rego.v1"));
    }

    #[test]
    fn rewrite_package_inserts_when_missing() {
        let source = "import rego.v1\nscore_entry[\"x\"] := 1\n";
        let rewritten = rewrite_package_declaration(source, "r1234");
        assert!(rewritten.starts_with("package scryer.rules.user.r1234\n"));
        assert!(rewritten.contains("import rego.v1"));
    }

    #[test]
    fn rewrite_injects_import_when_absent() {
        // Editor source has no import — rewrite must add it
        let source = "score_entry[\"x\"] := 1\n";
        let rewritten = rewrite_package_declaration(source, "r1234");
        assert!(rewritten.starts_with("package scryer.rules.user.r1234\n"));
        assert!(rewritten.contains("import rego.v1"));
    }

    #[test]
    fn rewrite_does_not_duplicate_import() {
        let source = "package scryer.rules.user.old\nimport rego.v1\nscore_entry[\"x\"] := 1\n";
        let rewritten = rewrite_package_declaration(source, "r1234");
        let import_count = rewritten
            .lines()
            .filter(|l| l.trim() == "import rego.v1")
            .count();
        assert_eq!(import_count, 1);
    }

    #[test]
    fn strip_editor_source_removes_boilerplate() {
        let stored =
            "package scryer.rules.user.rabc\nimport rego.v1\n\nscore_entry[\"bonus\"] := 100\n";
        let stripped = strip_editor_source(stored);
        assert!(!stripped.contains("package "));
        assert!(!stripped.contains("import rego.v1"));
        assert!(stripped.contains("score_entry"));
    }

    #[test]
    fn strip_then_rewrite_roundtrip() {
        let stored =
            "package scryer.rules.user.rabc\nimport rego.v1\n\nscore_entry[\"bonus\"] := 100\n";
        let stripped = strip_editor_source(stored);
        let restored = rewrite_package_declaration(&stripped, "rabc");
        assert!(restored.contains("package scryer.rules.user.rabc"));
        assert!(restored.contains("import rego.v1"));
        assert!(restored.contains("score_entry[\"bonus\"] := 100"));
    }

    #[test]
    fn i32_overflow_clamped() {
        let policy = UserPolicy {
            id: "big_score".to_string(),
            name: "Big Score".to_string(),
            rego_source: r#"
                package scryer.rules.user.big_score
                import rego.v1
                score_entry["huge"] := 99999999999
            "#
            .to_string(),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let result = evaluator.evaluate(&test_input(), "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].delta, i32::MAX);
    }

    #[test]
    fn plugin_scoring_policy_with_rewritten_package() {
        // Simulates the plugin scoring policy flow: the plugin declares its own
        // package name, but the host rewrites it to match the system-assigned ID.
        let rego = r#"package scryer.rules.user.plugin_nzbgeek_vote_penalty
import rego.v1

score_entry["nzbgeek_thumbs_down"] := penalty if {
    td := input.release.extra.thumbs_down
    td > 5
    extra := min([td - 5, 10])
    penalty := -2400 - (extra * 300)
}
"#;
        let id = "plugin_nzbgeek_nzbgeek_vote_penalty";
        let rewritten = rewrite_package_declaration(rego, id);

        let policy = UserPolicy {
            id: id.to_string(),
            name: id.to_string(),
            rego_source: rewritten,
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        // thumbs_down = 8 → penalty = -2400 - ((8-5).min(10) * 300) = -2400 - 900 = -3300
        input
            .release
            .extra
            .insert("thumbs_down".to_string(), serde_json::Value::from(8));
        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].code, "nzbgeek_thumbs_down");
        assert_eq!(result.entries[0].delta, -3300);
    }

    #[test]
    fn plugin_indexer_language_policy_needs_every_required_language_reported() {
        let rego = r#"package scryer.rules.user.original_doesnt_matter
import rego.v1

score_entry["indexer_language_confirmed"] := 80 if {
    count(input.profile.required_audio_languages) > 0
    reported := {lower(lang) | some lang in input.release.indexer_languages}
    every lang in input.profile.required_audio_languages {
        lower(lang) in reported
    }
}
"#;
        let id = "plugin_newznab_indexer_language_confirmed";
        let policy = UserPolicy {
            id: id.to_string(),
            name: id.to_string(),
            rego_source: rewrite_package_declaration(rego, id),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        };
        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();

        let mut input = test_input();
        input.profile.required_audio_languages = vec!["eng".to_string()];
        input.release.languages_audio = vec!["eng".to_string()];
        input.release.indexer_languages = vec![];
        let inferred = evaluator.evaluate(&input, "movie").unwrap();
        assert!(inferred.entries.is_empty(), "{:?}", inferred.entries);

        input.release.indexer_languages = vec!["fra".to_string()];
        let other = evaluator.evaluate(&input, "movie").unwrap();
        assert!(other.entries.is_empty(), "{:?}", other.entries);

        input.release.indexer_languages = vec!["fra".to_string(), "eng".to_string()];
        let reported = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(reported.entries.len(), 1);
        assert_eq!(reported.entries[0].code, "indexer_language_confirmed");
        assert_eq!(reported.entries[0].delta, 80);

        input.profile.required_audio_languages = vec!["jpn".to_string(), "eng".to_string()];
        input.release.indexer_languages = vec!["eng".to_string()];
        let partial = evaluator.evaluate(&input, "movie").unwrap();
        assert!(partial.entries.is_empty(), "{:?}", partial.entries);

        input.release.indexer_languages = vec!["eng".to_string(), "jpn".to_string()];
        let complete = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(complete.entries.len(), 1);

        input.profile.required_audio_languages = vec![];
        let unrequired = evaluator.evaluate(&input, "movie").unwrap();
        assert!(unrequired.entries.is_empty(), "{:?}", unrequired.entries);
    }

    #[test]
    fn post_download_rule_blocks_on_num_chapters() {
        let policy = UserPolicy {
            id: "chapter_gate".to_string(),
            name: "Chapter Gate".to_string(),
            rego_source: rewrite_package_declaration(
                r#"
score_entry["too_few_chapters"] := scryer.block_score() if {
    input.file != null
    input.file.num_chapters < 2
}
"#,
                "chapter_gate",
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec!["movie".to_string()],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let mut input = test_input();
        input.file = Some(test_file_doc());

        let result = evaluator.evaluate(&input, "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].code, "too_few_chapters");
        assert_eq!(result.entries[0].delta, -10000);
    }

    #[test]
    fn post_download_rule_is_noop_pre_download_when_file_is_null() {
        let policy = UserPolicy {
            id: "chapter_gate".to_string(),
            name: "Chapter Gate".to_string(),
            rego_source: rewrite_package_declaration(
                r#"
score_entry["too_few_chapters"] := scryer.block_score() if {
    input.file != null
    input.file.num_chapters < 2
}
"#,
                "chapter_gate",
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec!["movie".to_string()],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let result = evaluator.evaluate(&test_input(), "movie").unwrap();
        assert!(result.entries.is_empty());
    }

    #[test]
    fn rule_can_match_library_name() {
        let policy = UserPolicy {
            id: "library_name_rule".to_string(),
            name: "Library Name Rule".to_string(),
            rego_source: rewrite_package_declaration(
                r#"
score_entry["library_bonus"] := 75 if {
    input.context.library_name == "Movies"
}
"#,
                "library_name_rule",
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec!["movie".to_string()],
        };

        let engine = UserRulesEngine::build(&[policy]).unwrap();
        let mut evaluator = engine.evaluator();
        let result = evaluator.evaluate(&test_input(), "movie").unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].code, "library_bonus");
        assert_eq!(result.entries[0].delta, 75);
    }

    #[test]
    fn generated_wrapper_is_internal_and_does_not_change_rule_metadata() {
        let policy = UserPolicy {
            id: "preserved_rule".to_string(),
            name: "Preserved rule".to_string(),
            rego_source: rewrite_package_declaration(
                r#"score_entry["bonus"] := 100"#,
                "preserved_rule",
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec!["movie".to_string()],
        };
        let stored_source = policy.rego_source.clone();

        let engine = UserRulesEngine::build(std::slice::from_ref(&policy)).unwrap();

        assert_eq!(policy.rego_source, stored_source);
        assert_eq!(engine.rule_count(), 1);
        assert_eq!(engine.rule_identity(), "preserved_rule:User:movie",);
        assert_eq!(
            score_entry_wrapper_source("preserved_rule"),
            "package scryer.rules.user.preserved_rule\n\
             import rego.v1\n\n\
             __scryer_eval_score_entry_preserved_rule := score_entry\n"
        );
        assert_eq!(
            score_entry_wrapper_rule_path("preserved_rule"),
            "data.scryer.rules.user.preserved_rule.__scryer_eval_score_entry_preserved_rule"
        );
    }

    #[test]
    fn eval_rule_wrapper_matches_legacy_query_for_community_rule_shapes() {
        let policy = UserPolicy {
            id: "community_shapes".to_string(),
            name: "Community shapes".to_string(),
            rego_source: rewrite_package_declaration(
                r#"
mini_groups := {"judas", "mini-encode"}

has_japanese_audio if {
    some lang in input.file.audio_languages
    scryer.lang_matches(lang, "ja")
}

score_entry["lower_group"] := 400 if {
    lower(input.release.release_group) == "subsplease"
}

score_entry["set_membership"] := scryer.block_score() if {
    mini_groups[lower(input.release.release_group)]
}

score_entry["batch"] := 200 if {
    contains(lower(input.release.raw_title), "batch")
}

score_entry["missing_japanese"] := scryer.block_score() if {
    input.file != null
    not has_japanese_audio
}

score_entry["freeleech"] := 500 if {
    input.release.extra.freeleech == true
}

score_entry["internal"] := 300 if {
    some tag in input.release.extra.tags
    lower(tag) == "internal"
}
"#,
                "community_shapes",
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec!["anime".to_string()],
        };
        let mut matching_input = test_input();
        matching_input.release.release_group = Some("GroupTag".to_string());
        matching_input.release.raw_title = "Show.Batch.1080p".to_string();
        matching_input.file = Some(test_file_doc());
        matching_input
            .release
            .extra
            .insert("freeleech".to_string(), serde_json::json!(true));
        matching_input
            .release
            .extra
            .insert("tags".to_string(), serde_json::json!(["internal"]));
        assert_eval_rule_matches_legacy_query(policy.clone(), matching_input, "anime");

        let mut non_matching_input = test_input();
        non_matching_input.release.release_group = Some("Other".to_string());
        assert_eval_rule_matches_legacy_query(policy, non_matching_input, "anime");
    }

    #[test]
    fn eval_rule_runtime_failure_stays_isolated_and_attributed_to_the_user_rule() {
        let policies = vec![
            UserPolicy {
                id: "broken_rule".to_string(),
                name: "Broken rule".to_string(),
                rego_source: rewrite_package_declaration(
                    r#"score_entry["broken"] := lower(input.release.year)"#,
                    "broken_rule",
                ),
                origin: PolicyOrigin::User,
                applied_facets: vec![],
            },
            UserPolicy {
                id: "working_rule".to_string(),
                name: "Working rule".to_string(),
                rego_source: rewrite_package_declaration(
                    r#"score_entry["working"] := 100"#,
                    "working_rule",
                ),
                origin: PolicyOrigin::User,
                applied_facets: vec![],
            },
        ];

        let mut evaluator = UserRulesEngine::build(&policies).unwrap().evaluator();
        let result = evaluator.evaluate(&test_input(), "movie").unwrap();

        assert_eq!(result.entries.len(), 1, "{result:?}");
        assert_eq!(result.entries[0].code, "working");
        assert_eq!(result.errors.len(), 1, "{result:?}");
        assert_eq!(result.errors[0].rule_set_id, "broken_rule");
        assert_eq!(result.errors[0].rule_set_name, "Broken rule");
        assert!(
            !result.errors[0]
                .message
                .contains(SCORE_ENTRY_WRAPPER_RULE_PREFIX)
        );
    }

    #[test]
    #[ignore = "manual optimized Regorus scaling benchmark"]
    fn bench_eval_rule_scaling_against_legacy_query_loop() {
        let input = test_input();
        println!("rules | legacy eval_query | eval_rule runtime");
        println!("------|-------------------|------------------");

        for rule_count in [1, 50, 200, 1_000] {
            let policies = benchmark_policies(rule_count);
            let engine = UserRulesEngine::build(&policies).unwrap();
            let mut legacy_engine = (*engine.template).clone();
            let mut evaluator = engine.evaluator();

            evaluator.evaluate(&input, "movie").unwrap();
            evaluate_legacy_query_loop(&mut legacy_engine, &input, &policies);

            let releases_per_sample = match rule_count {
                1..=50 => 10,
                51..=200 => 3,
                _ => 1,
            };
            let legacy_us = median_us_per_release(3, releases_per_sample, || {
                evaluate_legacy_query_loop(&mut legacy_engine, &input, &policies);
            });
            let eval_rule_us = median_us_per_release(3, releases_per_sample, || {
                std::hint::black_box(evaluator.evaluate(&input, "movie").unwrap());
            });
            println!("{rule_count:>5} | {legacy_us:>14.2} us | {eval_rule_us:>13.2} us");
        }
    }

    fn assert_eval_rule_matches_legacy_query(
        policy: UserPolicy,
        input: UserRuleInput,
        facet: &str,
    ) {
        let engine = UserRulesEngine::build(std::slice::from_ref(&policy)).unwrap();
        let mut legacy_engine = (*engine.template).clone();
        legacy_engine.set_input(serde_json::to_value(&input).unwrap().into());
        let legacy_results = legacy_engine
            .eval_query(
                format!("data.scryer.rules.user.{}.score_entry", policy.id),
                false,
            )
            .unwrap();
        let mut expected = legacy_results
            .result
            .first()
            .and_then(|result| result.expressions.first())
            .map_or_default(|expression| {
                UserRulesEvaluator::extract_entries(
                    &expression.value,
                    &policy.id,
                    &policy.name,
                    policy.origin,
                )
            })
            .into_iter()
            .map(|entry| (entry.code, entry.delta))
            .collect::<Vec<_>>();
        expected.sort_unstable();

        let mut evaluator = engine.evaluator();
        let result = evaluator.evaluate(&input, facet).unwrap();
        assert!(result.errors.is_empty(), "{result:?}");
        let mut actual = result
            .entries
            .into_iter()
            .map(|entry| (entry.code, entry.delta))
            .collect::<Vec<_>>();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }

    fn benchmark_policies(rule_count: usize) -> Vec<UserPolicy> {
        Vec::from_fn(rule_count, |index| UserPolicy {
            id: format!("benchmark_{index}"),
            name: format!("Benchmark {index}"),
            rego_source: rewrite_package_declaration(
                &format!(
                    "score_entry[\"benchmark_{index}\"] := 1 if {{\n    input.release.year == 2024\n}}\n"
                ),
                &format!("benchmark_{index}"),
            ),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        })
    }

    fn evaluate_legacy_query_loop(
        engine: &mut Engine,
        input: &UserRuleInput,
        policies: &[UserPolicy],
    ) {
        engine.set_input(serde_json::to_value(input).unwrap().into());
        for policy in policies {
            let results = engine
                .eval_query(
                    format!("data.scryer.rules.user.{}.score_entry", policy.id),
                    false,
                )
                .unwrap();
            if let Some(expression) = results
                .result
                .first()
                .and_then(|result| result.expressions.first())
            {
                std::hint::black_box(UserRulesEvaluator::extract_entries(
                    &expression.value,
                    &policy.id,
                    &policy.name,
                    policy.origin,
                ));
            }
        }
    }

    fn median_us_per_release(
        samples: usize,
        releases_per_sample: usize,
        mut run: impl FnMut(),
    ) -> f64 {
        let mut measurements = Vec::with_capacity(samples);
        for _ in 0..samples {
            let started = std::time::Instant::now();
            for _ in 0..releases_per_sample {
                run();
            }
            measurements
                .push(started.elapsed().as_secs_f64() * 1_000_000.0 / releases_per_sample as f64);
        }
        measurements.sort_by(f64::total_cmp);
        measurements[measurements.len() / 2]
    }

    fn test_input() -> UserRuleInput {
        UserRuleInput {
            release: ReleaseDoc {
                protocol: None,
                stereoscopy: None,
                stereoscopy_tokens: vec![],
                raw_title: "Test.Movie.2024.2160p.WEB-DL.H.265".to_string(),
                normalized_tokens: vec![],
                quality: Some("2160P".to_string()),
                source: Some("WEB-DL".to_string()),
                video_codec: Some("H.265".to_string()),
                audio: Some("DDP".to_string()),
                audio_codecs: vec!["DDP".to_string()],
                audio_channels: Some("5.1".to_string()),
                languages_audio: vec!["eng".to_string()],
                indexer_languages: vec![],
                languages_subtitles: vec![],
                is_dual_audio: false,
                is_atmos: false,
                is_dolby_vision: false,
                has_hdr_fallback: false,
                detected_hdr: false,
                is_remux: false,
                is_bd_disk: false,
                is_proper_upload: false,
                is_repack: false,
                revision: 0,
                is_ai_enhanced: false,
                is_hardcoded_subs: false,
                is_password_protected: None,
                is_hdr10plus: false,
                is_hlg: false,
                is_10bit: false,
                is_uncensored: false,
                is_dubs_only: false,
                has_release_group: false,
                is_obfuscated: false,
                is_retagged: false,
                streaming_service: None,
                edition: None,
                anime_version: None,
                episode_release_type: None,
                is_season_pack: false,
                is_multi_episode: false,
                release_group: None,
                year: Some(2024),
                parse_confidence: 0.9,
                size_bytes: Some(8_000_000_000),
                age_days: Some(5),
                thumbs_up: None,
                thumbs_down: None,
                extra: Default::default(),
                info_hash: None,
                tracker: None,
                tracker_torrent_id: None,
            },
            profile: ProfileDoc {
                id: "4k".to_string(),
                name: "4K".to_string(),
                main: true,
                quality_tiers: vec!["2160P".to_string(), "1080P".to_string(), "720P".to_string()],
                archival_quality: Some("2160P".to_string()),
                allow_unknown_quality: false,
                source_allowlist: vec![],
                source_blocklist: vec![],
                video_codec_allowlist: vec![],
                video_codec_blocklist: vec![],
                audio_codec_allowlist: vec![],
                audio_codec_blocklist: vec![],
                atmos_preferred: false,
                dolby_vision_allowed: true,
                detected_hdr_allowed: true,
                prefer_remux: false,
                allow_bd_disk: false,
                allow_upgrades: true,
                prefer_dual_audio: false,
                required_audio_languages: vec![],
                scoring_persona: "balanced".to_string(),
                scoring_overrides: Default::default(),
            },
            context: ContextDoc {
                title_id: Some("tt1234567".to_string()),
                library_name: Some("Movies".to_string()),
                media_type: "movie".to_string(),
                category: "movie".to_string(),
                original_language: Some("eng".to_string()),
                original_country: Some("US".to_string()),
                inferred_original_audio_language: "eng".to_string(),
                tags: vec![],
                has_existing_file: false,
                existing_score: None,
                search_mode: "auto".to_string(),
                runtime_minutes: None,
                coverage_total_runtime_minutes: None,
                coverage_member_runtime_minutes: None,
                coverage_member_count: None,
                is_anime: false,
                is_filler: false,
            },
            builtin_score: BuiltinScoreDoc {
                total: 0,
                blocked: false,
                codes: vec![],
            },
            file: None,
        }
    }

    fn test_file_doc() -> FileDoc {
        FileDoc {
            video_codec: Some("hevc".to_string()),
            video_width: Some(3840),
            video_height: Some(2160),
            video_bitrate_kbps: Some(40000),
            video_bit_depth: Some(10),
            video_hdr_format: Some("HDR10".to_string()),
            dovi_profile: Some(8),
            dovi_bl_compat_id: Some(1),
            video_frame_rate: Some("23.976".to_string()),
            video_profile: Some("Main 10".to_string()),
            audio_codec: Some("eac3".to_string()),
            audio_profile: Some("Dolby Digital Plus + Dolby Atmos".to_string()),
            audio_channels: Some(6),
            audio_bitrate_kbps: Some(640),
            audio_languages: vec!["eng".to_string()],
            audio_streams: vec![AudioStreamDoc {
                codec: Some("eac3".to_string()),
                profile: Some("Dolby Digital Plus + Dolby Atmos".to_string()),
                channels: Some(6),
                language: Some("eng".to_string()),
                name: None,
                bitrate_kbps: Some(640),
            }],
            subtitle_languages: vec!["eng".to_string()],
            subtitle_codecs: vec!["subrip".to_string()],
            subtitle_streams: vec![SubtitleStreamDoc {
                codec: Some("subrip".to_string()),
                language: Some("eng".to_string()),
                name: Some("English".to_string()),
                forced: false,
                default: true,
            }],
            has_multiaudio: false,
            duration_seconds: Some(7200),
            num_chapters: Some(1),
            container_format: Some("matroska".to_string()),
        }
    }

    fn user_policy(id: &str, body: &str) -> UserPolicy {
        UserPolicy {
            id: id.to_string(),
            name: id.to_string(),
            rego_source: format!("package scryer.rules.user.{id}\n{body}\n"),
            origin: PolicyOrigin::User,
            applied_facets: vec![],
        }
    }

    /// The scoring templates the web ships, read from the file it builds.
    fn shipped_scoring_templates() -> Vec<(String, String)> {
        let source = include_str!("../../../apps/scryer-web/lib/constants/rule-templates.ts");
        let mut templates = Vec::new();
        for (index, chunk) in source.split("regoSource: `").skip(1).enumerate() {
            let body = chunk.split('`').next().expect("template body is closed");
            templates.push((format!("shipped_template_{index}"), body.to_string()));
        }
        templates
    }

    /// The lifecycle family's source scan (action heads, host helpers,
    /// `with` targets, foreign `data`) never reaches a scoring rule: a scoring
    /// source that uses `with`, defines rules named like lifecycle heads or
    /// helpers, or is one of the shipped templates validates and scores as it
    /// always has.
    #[test]
    fn scoring_sources_are_untouched_by_the_lifecycle_source_contract() {
        let cases = [
            (
                "with_override",
                "import rego.v1\n\n\
                 score_entry[\"forced\"] := 100 if {\n\
                 \tfreeleech with input.release.extra.freeleech as true\n\
                 }\n\n\
                 freeleech if input.release.extra.freeleech == true\n",
                vec![("forced", 100)],
            ),
            (
                "lifecycle_names",
                "import rego.v1\n\n\
                 delete_files := true\n\
                 unmonitor := 1\n\
                 days_since(x) := x\n\
                 match if true\n\n\
                 score_entry[\"named\"] := 50 if {\n\
                 \tdelete_files\n\
                 \tunmonitor == days_since(1)\n\
                 \tmatch\n\
                 }\n",
                vec![("named", 50)],
            ),
        ];
        for (id, body, expected) in cases {
            let policy = user_policy(id, body);
            let validation = crate::validation::validate_user_rule(&policy.rego_source, id)
                .expect("validation runs");
            assert!(validation.valid, "{id}: {:?}", validation.diagnostics);
            assert!(
                validation.warnings.is_empty(),
                "{id}: {:?}",
                validation.warnings
            );

            let result = UserRulesEngine::build(&[policy])
                .expect("scoring rule loads")
                .evaluator()
                .evaluate(&test_input(), "movie")
                .expect("scoring runs");
            assert!(result.errors.is_empty(), "{id}: {result:?}");
            let entries: Vec<(&str, i32)> = result
                .entries
                .iter()
                .map(|entry| (entry.code.as_str(), entry.delta))
                .collect();
            assert_eq!(entries, expected, "{id}");
        }

        let templates = shipped_scoring_templates();
        assert_eq!(templates.len(), 12, "every shipped template is read");
        for (id, body) in templates {
            let policy = user_policy(&id, &body);
            let validation = crate::validation::validate_user_rule(&policy.rego_source, &id)
                .expect("validation runs");
            assert!(
                validation.valid,
                "{id}: {:?}\n{body}",
                validation.diagnostics
            );
            let result = UserRulesEngine::build(&[policy])
                .expect("template loads")
                .evaluator()
                .evaluate(&test_input(), "movie")
                .expect("template scores");
            assert!(result.errors.is_empty(), "{id}: {result:?}");
        }
    }
}
