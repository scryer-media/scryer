//! Deterministic multi-hypothesis release parser with required target context.
//!
//! The crate exposes a lossless tokenization layer, a lightweight CST, token
//! annotations with capped structural ambiguity, and a lattice decoder that
//! requires target context from the caller.
// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

mod context;
mod convention;
mod enrichment;
mod known_groups;
mod lattice_attrs;
mod lex;
mod model;
mod parse;
mod sanitize;
mod stereoscopy;
mod trash_guides;

pub use context::{
    ContextAlias, ContextEpisode, ContextFacetHint, ContextTitle, ReleaseParseContext,
};
pub use enrichment::is_alternate_cut_edition;
pub use known_groups::{KnownReleaseGroupEntry, KnownReleaseGroupPlace, set_known_release_groups};
pub use lex::{BracketKind, CstNode, ReleaseCst, SeparatorKind, TextSpan, Token};
pub use model::{
    AudioCodec, CandidateZones, ContextTitleMatch, ContextTitleMatchKind, ExternalIdSource,
    MetadataAst, MetadataEnrichment, ParseDisposition, ParseFamily, ParseReason,
    ParsedEpisodeMetadata, ParsedEpisodeReleaseType, ParsedExternalId, ParsedReleaseMetadata,
    ParsedSpecialKind, ReleaseIdentity, ReleaseParseAnalysis, ReleaseParseCandidate, ReleaseSource,
    StreamingService, TargetScoredAnalysis, TargetedReleaseParseAnalysis, TitleSegment,
    TitleSegmentKind, TokenAnnotations, TokenRange, TokenRole, VideoCodec,
};
pub use parse::SCORING_MODEL_VERSION;
pub use sanitize::html_named_entity;
pub use stereoscopy::{
    ParsedStereoscopy, StereoEncoding, StereoEvidence, StereoLayout, StereoPresentation,
    StereoSampling,
};
pub use trash_guides::TRASH_GUIDES_SOURCE_REVISION;

use parse::{AnalysisInputs, analyze_inputs};
use sanitize::sanitize_input;

const PARSER_VERSION: &str = "2026.10.26-unified-revisions";

/// Analyze a raw release name against one required target context.
#[must_use]
pub fn analyze_release_for_target(raw: &str, target: &ReleaseParseContext) -> ReleaseParseAnalysis {
    analyze_release_internal(raw, target)
}

/// Analyze a raw release name against multiple candidate targets.
#[must_use]
pub fn analyze_release_against_targets(
    raw: &str,
    targets: &[ReleaseParseContext],
) -> TargetedReleaseParseAnalysis {
    let targets = targets
        .iter()
        .enumerate()
        .map(|(target_index, target)| {
            let analysis = analyze_release_for_target(raw, target);
            let best_score = analysis
                .best_candidate()
                .map(|candidate| candidate.raw_score)
                .unwrap_or(i32::MIN / 2);
            TargetScoredAnalysis {
                target_index,
                analysis,
                best_score,
            }
        })
        .collect::<Vec<_>>();

    let best_target_index = targets
        .iter()
        .filter(|item| !item.analysis.is_unparseable())
        .max_by_key(|item| item.best_score)
        .map(|item| item.target_index);

    TargetedReleaseParseAnalysis {
        targets,
        best_target_index,
    }
}

/// Return the highest-scoring parsed metadata projection for one required target.
#[must_use]
pub fn best_parse_for_target(raw: &str, target: &ReleaseParseContext) -> ParsedReleaseMetadata {
    analyze_release_for_target(raw, target)
        .best_candidate()
        .map(|candidate| candidate.projected.clone())
        .unwrap_or_else(|| ParsedReleaseMetadata::empty(raw, PARSER_VERSION))
}

/// The naming convention is decided once from the raw name (script and marker
/// evidence only); the decode then runs with that branch's rule set. A mixed
/// name is decoded under its top two conventions and the better reading is kept.
fn analyze_release_internal(raw: &str, target: &ReleaseParseContext) -> ReleaseParseAnalysis {
    let detection = convention::detect::detect(raw);
    let primary = detection.primary.branch();
    let decode = |branch: convention::Branch| {
        let sanitized = sanitize_input(raw);
        let input = convention::prelex(&sanitized.value, branch);
        convention::with_active(branch, &input, || {
            analyze_inputs(AnalysisInputs {
                raw_input: raw,
                sanitized_input: &input,
                sanitize_hints: &sanitized.hints,
                parser_version: PARSER_VERSION,
                target,
            })
        })
    };
    let first = decode(primary);
    let secondary = detection
        .secondary
        .map(|(c, _)| c.branch())
        .filter(|b| *b != primary);
    if let Some(branch) = secondary {
        let second = decode(branch);
        let score = |a: &ReleaseParseAnalysis| a.best_candidate().map_or(i32::MIN, |c| c.raw_score);
        // `Title (сезон 1, частина 2) / Other Title (2021)`: a reading that
        // numbers nothing is no better than one that reads a written season.
        let seasoned = |a: &ReleaseParseAnalysis| {
            a.best_candidate().is_some_and(|c| match &c.identity {
                ReleaseIdentity::SeasonPackIdentity { seasons, .. } => !seasons.is_empty(),
                ReleaseIdentity::StandardEpisodeIdentity { season, .. }
                | ReleaseIdentity::RangePackIdentity { season, .. } => season.is_some(),
                _ => false,
            })
        };
        let numbered = |a: &ReleaseParseAnalysis| {
            a.best_candidate().is_some_and(|c| {
                !matches!(
                    c.identity,
                    ReleaseIdentity::MovieIdentity | ReleaseIdentity::Unknown
                )
            })
        };
        let keeps_first = seasoned(&first) && !numbered(&second);
        let takes_second = seasoned(&second) && !numbered(&first);
        if takes_second || (score(&second) > score(&first) && !keeps_first) {
            return second;
        }
    }
    first
}

#[cfg(test)]
mod tests;
