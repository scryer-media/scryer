//! Every shipped TRaSH template source, evaluated the way the search and
//! post-download paths evaluate it, as a system baseline rule and as the
//! user-origin copies a tracked pack member is stored as, over inputs that
//! reach every branch of the group, source and resolution logic.

use std::collections::{BTreeSet, HashMap, HashSet};

use scryer_domain::RuleEvaluationPhase;
use scryer_rules::{EvalResult, PolicyOrigin, UserPolicy, UserRuleInput, UserRulesEngine};

use super::{SUPERSEDED_TEMPLATE_SOURCES, verified_pack};
use crate::import::post_download_gate::post_download_rule_entries;
use crate::user_rule_input::{ReleaseRuntimeInfo, RuleContextInfo, build_rule_input};

/// How a shipped source reaches the engine.
#[derive(Clone, Copy, Debug)]
enum Install {
    /// A bundled baseline rule with system origin.
    SystemBaseline,
    /// A tracked pack member stored under a generated id, unedited.
    UserCopy,
    /// A tracked pack member the operator edited, so no shipped-source
    /// correction or table preload applies to it.
    EditedUserCopy,
}

const INSTALLS: [Install; 3] = [
    Install::SystemBaseline,
    Install::UserCopy,
    Install::EditedUserCopy,
];

struct Source<'a> {
    name: String,
    rego: &'a str,
    phase: RuleEvaluationPhase,
}

fn policy_id(install: Install, index: usize) -> String {
    match install {
        Install::SystemBaseline => format!("system_pack_rule_{index}"),
        Install::UserCopy | Install::EditedUserCopy => format!("r{index:032x}"),
    }
}

fn engine_for(
    sources: &[Source<'_>],
    install: Install,
    tags: bool,
) -> Result<UserRulesEngine, scryer_rules::RulesError> {
    let mut baseline = HashSet::new();
    let mut tag_filters = HashMap::new();
    let policies = sources
        .iter()
        .enumerate()
        .map(|(index, source)| {
            let id = policy_id(install, index);
            if source.phase == RuleEvaluationPhase::Baseline {
                baseline.insert(id.clone());
            }
            if tags {
                tag_filters.insert(id.clone(), vec!["matrix-tag".to_string()]);
            }
            let mut rego = scryer_rules::rewrite_package_declaration(source.rego, &id);
            if matches!(install, Install::EditedUserCopy) {
                rego.push_str("\n# operator note\n");
            }
            UserPolicy {
                id,
                name: source.name.clone(),
                rego_source: rego,
                origin: match install {
                    Install::SystemBaseline => PolicyOrigin::System,
                    Install::UserCopy | Install::EditedUserCopy => PolicyOrigin::User,
                },
                applied_facets: Vec::new(),
            }
        })
        .collect::<Vec<_>>();
    UserRulesEngine::build_with_baseline_rules_and_tag_filters(&policies, &baseline, &tag_filters)
}

/// Release groups that hit the exact table in each facet and context, plus
/// names that only hit the prefix table and names that hit neither.
fn release_groups() -> Vec<String> {
    let pack = verified_pack().expect("bundled pack");
    let source = &pack
        .templates
        .iter()
        .find(|template| template.id == "trash-guides-groups")
        .expect("group template")
        .rego_source;
    let (_, rest) = source.split_once("trash_group_exact := ").expect("table");
    let (literal, _) = rest
        .split_once("\ntrash_group_prefix :=")
        .expect("table end");
    let table: serde_json::Value = serde_json::from_str(literal).expect("table literal");
    // One group per facet and context, and one per tier, so every exact
    // table slot and every tier is reached.
    let mut groups = BTreeSet::new();
    let mut tiers = BTreeSet::new();
    for contexts in table.as_object().expect("facets").values() {
        for rows in contexts.as_object().expect("contexts").values() {
            let rows = rows.as_object().expect("rows");
            if let Some((group, _)) = rows.iter().next() {
                groups.insert(group.to_lowercase());
            }
            for (group, row) in rows.iter() {
                if tiers.insert(row["t"].as_str().unwrap_or_default().to_string()) {
                    groups.insert(group.to_lowercase());
                }
            }
        }
    }
    groups.extend(["mgextra", "alfahdmatrix", "matrixgroup", ""].map(String::from));
    groups.into_iter().collect()
}

/// An exact-table group, a prefix-table group and an unlisted group.
fn representative_groups() -> Vec<String> {
    let groups = release_groups();
    vec![
        groups.first().cloned().expect("an exact-table group"),
        "mgextra".to_string(),
        "matrixgroup".to_string(),
    ]
}

#[derive(Clone, Copy, Debug)]
enum Path {
    Search,
    PostDownload,
}

struct Case {
    facet: &'static str,
    path: Path,
    input: UserRuleInput,
}

fn file_doc(height: i32) -> scryer_rules::FileDoc {
    scryer_rules::FileDoc {
        video_codec: Some("hevc".to_string()),
        video_width: Some(height * 16 / 9),
        video_height: Some(height),
        video_bitrate_kbps: None,
        video_bit_depth: Some(10),
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: Some("eac3".to_string()),
        audio_profile: None,
        audio_channels: Some(6),
        audio_bitrate_kbps: None,
        audio_languages: vec!["eng".to_string()],
        audio_streams: Vec::new(),
        subtitle_languages: Vec::new(),
        subtitle_codecs: Vec::new(),
        subtitle_streams: Vec::new(),
        has_multiaudio: false,
        duration_seconds: Some(5_400),
        num_chapters: None,
        container_format: Some("Matroska".to_string()),
    }
}

fn cases(groups: &[String]) -> Vec<Case> {
    let profile = crate::QualityProfile::default();
    let mut cases = Vec::new();
    for category in [Some("movie"), Some("series"), Some("anime"), None] {
        let facet = category.unwrap_or("movie");
        for (source, token) in [
            ("WEB-DL", "WEB-DL"),
            ("WEBRIP", "WEBRip"),
            ("BLURAY", "BluRay"),
            ("BRDISK", "COMPLETE.BLURAY"),
            ("HDTV", "HDTV"),
        ] {
            for (quality, height) in [("1080P", 1080), ("2160P", 2160)] {
                for remux in [false, true] {
                    for group in groups {
                        for path in [Path::Search, Path::PostDownload] {
                            let title = format!(
                                "Example.Film.2024.{}.{token}{}.H.265-{}",
                                quality.to_lowercase(),
                                if remux { ".REMUX" } else { "" },
                                if group.is_empty() { "X" } else { group },
                            );
                            let mut parsed = crate::parse_release_metadata(&title);
                            parsed.release_group = (!group.is_empty()).then(|| group.clone());
                            let decision = crate::quality_profile::evaluate_profile_requirements(
                                &profile, &parsed, false, category,
                            );
                            let mut input = build_rule_input(
                                &parsed,
                                &profile,
                                &decision,
                                ReleaseRuntimeInfo {
                                    protocol: None,
                                    size_bytes: Some(8 << 30),
                                    age_days: Some(3),
                                    thumbs_up: None,
                                    thumbs_down: None,
                                    is_password_protected: None,
                                    extra: None,
                                    indexer_languages: None,
                                    info_hash: None,
                                    tracker_torrent: None,
                                },
                                RuleContextInfo {
                                    title_id: Some("matrix-title"),
                                    library_name: None,
                                    category,
                                    original_language: Some("en"),
                                    original_country: Some("US"),
                                    title_tags: &[],
                                    has_existing_file: matches!(path, Path::PostDownload),
                                    existing_score: None,
                                    search_mode: match path {
                                        Path::Search => "canonical",
                                        Path::PostDownload => "post_download",
                                    },
                                    runtime_minutes: Some(90),
                                    coverage_total_runtime_minutes: Some(90),
                                    coverage_member_runtime_minutes: Some(90),
                                    coverage_member_count: Some(1),
                                    is_filler: false,
                                    profile_main: true,
                                },
                                matches!(path, Path::PostDownload).then(|| file_doc(height)),
                            );
                            // The parser decides these from the title; pin them
                            // so every branch is reached whatever it reads.
                            input.release.source = Some(source.to_string());
                            input.release.quality = Some(quality.to_string());
                            input.release.is_remux = remux;
                            input.release.is_bd_disk = source == "BRDISK";
                            cases.push(Case { facet, path, input });
                        }
                    }
                }
            }
        }
    }
    cases
}

/// Evaluate every case through the same calls the search and import paths
/// make, and return each failure as `rule: message`.
fn evaluate_matrix(
    sources: &[Source<'_>],
    groups: &[String],
) -> (Vec<String>, BTreeSet<String>, usize) {
    let cases = cases(groups);
    let mut failures = Vec::new();
    let mut codes = BTreeSet::new();
    let mut evaluations = 0;
    let configurations = INSTALLS
        .iter()
        .map(|install| (*install, false))
        .chain([(Install::UserCopy, true)]);
    for (install, tags) in configurations {
        {
            // A system rule is evaluated once at build to check its output
            // contract, so a rule that cannot evaluate fails the build.
            let engine = match engine_for(sources, install, tags) {
                Ok(engine) => engine,
                Err(error) => {
                    failures.push(format!("{install:?} tags={tags} build: {error}"));
                    continue;
                }
            };
            let mut evaluator = engine.evaluator();
            for case in &cases {
                let result: EvalResult = evaluator
                    .evaluate(&case.input, case.facet)
                    .expect("evaluation runs");
                evaluations += 1;
                if matches!(case.path, Path::PostDownload) {
                    // The gate holds an import when a user rule errors and
                    // skips a managed rule that errors. Check its verdict as
                    // well as the per-rule errors below.
                    if let Err(rejection) = post_download_rule_entries(Ok(result.clone())) {
                        failures.push(format!("{install:?} gate: {}", rejection.message));
                    }
                }
                for error in &result.errors {
                    failures.push(format!(
                        "{install:?} tags={tags} {:?} {}: {} ({}): {}",
                        case.path,
                        case.facet,
                        error.rule_set_name,
                        error.rule_set_id,
                        error.message
                    ));
                }
                codes.extend(result.entries.into_iter().map(|entry| entry.code));
            }
        }
    }
    (failures, codes, evaluations)
}

fn assert_clean(label: &str, sources: &[Source<'_>], groups: &[String]) -> BTreeSet<String> {
    let (failures, codes, evaluations) = evaluate_matrix(sources, groups);
    assert!(evaluations > 0);
    let distinct = failures.iter().collect::<BTreeSet<_>>();
    assert!(
        failures.is_empty(),
        "{label}: {} failures across {evaluations} evaluations; distinct failures:\n{}",
        failures.len(),
        distinct
            .iter()
            .take(20)
            .map(|failure| failure.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    codes
}

#[test]
fn every_bundled_template_evaluates_on_the_search_and_post_download_paths() {
    let pack = verified_pack().expect("bundled pack");
    let sources = pack
        .templates
        .iter()
        .map(|template| Source {
            name: template.id.clone(),
            rego: &template.rego_source,
            phase: template.evaluation_phase,
        })
        .collect::<Vec<_>>();
    // The group template over every group the matrix knows; the whole pack
    // together, as the engine loads it, over one exact-table group, one
    // prefix-table group and one unlisted group.
    let groups = release_groups();
    let group_sources = sources
        .iter()
        .filter(|source| source.name == "trash-guides-groups")
        .map(|source| Source {
            name: source.name.clone(),
            rego: source.rego,
            phase: source.phase,
        })
        .collect::<Vec<_>>();
    assert_eq!(group_sources.len(), 1);
    let codes = assert_clean("bundled group template", &group_sources, &groups);
    assert_clean("bundled pack", &sources, &representative_groups());
    // The matrix reaches the group table's tiers and the unknown branch.
    for code in [
        "group_gold",
        "group_silver",
        "group_banned",
        "group_unknown",
    ] {
        assert!(
            codes.contains(code),
            "matrix never produced {code}: {codes:?}"
        );
    }
}

/// Earlier shipped sources still stored in operator databases: an edited or
/// copied rule keeps its source when the shipped-source correction does not
/// apply to it.
fn superseded_sources(template_id: Option<&str>) -> Vec<Source<'static>> {
    SUPERSEDED_TEMPLATE_SOURCES
        .iter()
        .filter(|(template, _)| template_id.is_none_or(|id| id == *template))
        .map(|(template, rego)| Source {
            name: format!("superseded {template}"),
            rego,
            phase: RuleEvaluationPhase::Baseline,
        })
        .collect()
}

#[test]
fn superseded_size_and_source_templates_evaluate_on_the_search_and_post_download_paths() {
    let sources = superseded_sources(None)
        .into_iter()
        .filter(|source| source.name != "superseded trash-guides-groups")
        .collect::<Vec<_>>();
    assert_eq!(sources.len(), SUPERSEDED_TEMPLATE_SOURCES.len() - 1);
    assert_clean("superseded sources", &sources, &representative_groups());
}

/// The group reputation source shipped from 0.20.0 to 0.23.1 nests 26
/// `replace` calls inside `trash_upper`, under five helper levels. Operators
/// still run copies of it, so it must keep evaluating. regorus 0.15.0 refuses
/// it for every input with a fixed native evaluation depth of 64.
#[test]
fn superseded_group_template_evaluates_on_the_search_and_post_download_paths() {
    let sources = superseded_sources(Some("trash-guides-groups"));
    assert_eq!(sources.len(), 1);
    assert_clean("superseded group source", &sources, &release_groups());
}

/// The SeaDex pack is generated outside this repository, so the check runs
/// against a pack file named by `SCRYER_SEADEX_PACK`.
#[test]
#[ignore = "explicit SeaDex pack validation; requires SCRYER_SEADEX_PACK"]
fn seadex_pack_evaluates_on_the_search_and_post_download_paths() {
    let path = std::env::var_os("SCRYER_SEADEX_PACK").expect("set SCRYER_SEADEX_PACK");
    let pack: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).expect("read SeaDex pack")).expect("parse");
    let rules = pack["rules"].as_array().expect("pack rules");
    let sources = rules
        .iter()
        .map(|rule| Source {
            name: rule["id"].as_str().expect("rule id").to_string(),
            rego: rule
                .get("regoSource")
                .or_else(|| rule.get("rego_source"))
                .and_then(serde_json::Value::as_str)
                .expect("rule source"),
            phase: RuleEvaluationPhase::Additional,
        })
        .collect::<Vec<_>>();
    assert!(!sources.is_empty());
    // Synthetic names in the shapes the pack's strict and tolerant matchers
    // read: bracketed group prefixes, trailing groups, versions, CRCs and
    // paths. None is listed, so every matcher runs to its final lookup.
    let titles = [
        "[Team-A] Northern Sky - 01v2 (1080p) [ABCDEF12].mkv",
        "C:\\folder\\[TEAM-A] NORTHERN SKY - 01V2 (1080P) [ABCDEF12].MKV",
        "Northern.Sky.01v2.1080p-Team-A",
        "Northern_Sky_01v2_1080p [Team-A]",
        "[Team-A] Literal `quoted` Story - 01.mkv",
    ];
    let mut failures = Vec::new();
    let mut evaluations = 0;
    let configurations = INSTALLS
        .iter()
        .map(|install| (*install, false))
        .chain([(Install::UserCopy, true)]);
    let mut cases = cases(&["team-a".to_string(), String::new()]);
    for (index, case) in cases.iter_mut().enumerate() {
        case.input.release.raw_title = titles[index % titles.len()].to_string();
    }
    for (install, tags) in configurations {
        let engine = match engine_for(&sources, install, tags) {
            Ok(engine) => engine,
            Err(error) => {
                failures.push(format!("{install:?} tags={tags} build: {error}"));
                continue;
            }
        };
        let mut evaluator = engine.evaluator();
        for case in &cases {
            // The pack's rule applies to anime; evaluate every case as anime
            // as well as under its own facet.
            for facet in [case.facet, "anime"] {
                let result = evaluator
                    .evaluate(&case.input, facet)
                    .expect("evaluation runs");
                evaluations += 1;
                if matches!(case.path, Path::PostDownload)
                    && let Err(rejection) = post_download_rule_entries(Ok(result.clone()))
                {
                    failures.push(format!("{install:?} gate: {}", rejection.message));
                }
                failures.extend(
                    result
                        .errors
                        .iter()
                        .map(|error| format!("{install:?} tags={tags} {facet}: {}", error.message)),
                );
            }
        }
    }
    assert!(evaluations > 0);
    assert!(
        failures.is_empty(),
        "{} of {evaluations} SeaDex evaluations failed: {:?}",
        failures.len(),
        failures.iter().collect::<BTreeSet<_>>()
    );
}
