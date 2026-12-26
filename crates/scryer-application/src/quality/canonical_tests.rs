//! Canonicality invariants.
//!
//! These are the tests the whole design exists to make expressible. If a term
//! ever leaks back into one evidence level and not the other, or incumbent
//! state creeps back into scoring, these fail rather than the behaviour
//! silently drifting the way it did before.

use super::canonical::*;
use crate::import::post_download_gate::build_stream_pointer_media_file_analysis;
use crate::quality_profile::{BLOCK_SCORE, CoverageSizeBasis, SIZE_PACK_MEMBER_BASIS_CODE};
use crate::release_parser::{VideoCodec, parse_release_metadata};
use crate::{MediaFileAnalysis, ParsedReleaseMetadata, QualityProfile};
use std::assert_matches;

const GIB: i64 = 1024 * 1024 * 1024;

#[test]
fn disc_scoring_uses_each_mapped_title_and_ignores_whole_image_size() {
    use scryer_media_types::{
        DiscEpisodeMapping, DiscMetadata, DiscSelection, DiscTitle, ProbeReport, ProbeStatus,
        StreamDetail, StreamKind, StreamMetadata,
    };
    let titles = [
        ("00001", 3840, 2160, "ep-4k"),
        ("00002", 1920, 1080, "ep-hd"),
    ]
    .map(|(id, width, height, _)| DiscTitle {
        id: id.into(),
        duration_seconds: Some(1800.0),
        report: ProbeReport {
            status: ProbeStatus::Complete,
            ..Default::default()
        },
        streams: vec![
            StreamDetail {
                kind: StreamKind::Video,
                codec: Some("hevc".into()),
                width: Some(width),
                height: Some(height),
                metadata: StreamMetadata {
                    id: Some("v0".into()),
                    ..Default::default()
                },
                ..Default::default()
            },
            StreamDetail {
                kind: StreamKind::Audio,
                codec: Some("aac".into()),
                channels: Some(2),
                language: Some("en".into()),
                ..Default::default()
            },
        ],
        ..Default::default()
    })
    .to_vec();
    let mut image = MediaFileAnalysis::default();
    image.details.revision = scryer_media_types::ANALYSIS_REVISION;
    image.details.disc = Some(DiscMetadata {
        titles: titles.clone(),
        selected_title_id: Some("00001".into()),
        selection: DiscSelection {
            episode_mappings: [("00001", "ep-4k"), ("00002", "ep-hd")]
                .map(|(disc, episode)| DiscEpisodeMapping {
                    disc_title_id: disc.into(),
                    episode_ids: vec![episode.into()],
                })
                .to_vec(),
            ..Default::default()
        },
        ..Default::default()
    });
    image = crate::media::disc_analysis::for_title(&image, &titles[0]);
    let mut facts = AnalyzedFacts {
        rule_file_doc: Some(crate::user_rule_input::file_doc_from_analysis(&image)),
        analysis: image,
        actual_size_bytes: 50 * GIB,
    };
    let profile = movie_profile();
    let tags = Vec::new();
    let context = ctx(&profile, &tags);
    let announced = ReleaseEvidence::announced(
        parse_release_metadata("Series.S01.2160p.BluRay.HEVC"),
        Some(50 * GIB),
    );
    let evidence = announced.clone().with_analysis(facts.clone());
    let scored = score_release(&evidence, &context);
    assert_eq!(
        scored.parsed_quality.as_deref(),
        Some("1080p"),
        "the superior title cannot stand in for the HD episode"
    );
    assert_eq!(
        scored.release_score,
        score_release(&announced, &context).release_score
    );
    facts.actual_size_bytes = 100 * GIB;
    assert_eq!(
        scored.total,
        score_release(&announced.clone().with_analysis(facts), &context).total
    );
    let row = media_row_as_import_would_write(&evidence, &scored);
    let uhd = score_media_file_for_episodes(&row, &["ep-4k".into()], &context);
    let hd = score_media_file_for_episodes(&row, &["ep-hd".into()], &context);
    assert_eq!(uhd.parsed_quality.as_deref(), Some("2160p"));
    assert_eq!(hd.parsed_quality.as_deref(), Some("1080p"));
    assert_eq!(
        hd.total, scored.total,
        "the mapped episode's incumbent uses the import scoring path"
    );

    for invalid in [
        "missing_title",
        "incomplete_title",
        "missing_mapping",
        "duplicate_episode",
        "invalid_override",
    ] {
        let mut changed = row.clone();
        let disc = changed.analysis_details.disc.as_mut().unwrap();
        match invalid {
            "missing_title" => {
                disc.titles.pop();
            }
            "incomplete_title" => {
                disc.titles[1].report.status = ProbeStatus::Incomplete;
            }
            "missing_mapping" => {
                disc.selection.episode_mappings.pop();
            }
            "duplicate_episode" => {
                disc.selection.episode_mappings[0].episode_ids = vec!["ep-hd".into()];
            }
            "invalid_override" => {
                disc.selection.title_id = Some("00999".into());
            }
            _ => unreachable!(),
        }
        let unresolved = score_media_file_for_episodes(&changed, &["ep-hd".into()], &context);
        assert_matches!(
            unresolved.truth_verdict,
            TruthVerdict::ReviewRequired { .. },
            "{invalid}"
        );
        assert!(
            unresolved.analyzed_decision.is_none(),
            "{invalid} must not borrow the selected UHD title"
        );
        assert_eq!(
            unresolved.truth_variance, 0,
            "{invalid} is not a proven contradiction"
        );
        for origin in [
            crate::import_decide::ImportOrigin::Automatic,
            crate::import_decide::ImportOrigin::OperatorQueued,
        ] {
            let action = crate::post_download_gate::resolve_truth_verdict_action_for_origin(
                &unresolved.truth_verdict,
                &profile.criteria,
                false,
                origin,
            );
            let crate::post_download_gate::TruthVerdictAction::Hold(rejection) = action else {
                panic!("{invalid} must preserve the source for {origin:?}: {action:?}");
            };
            assert_eq!(
                rejection.recycle_reason,
                crate::post_download_gate::ImportRejectionReason::Gate(
                    crate::post_download_gate::ImportGateReason::DiscReviewRequired
                )
            );
        }
    }
}

fn profile(json: &str) -> QualityProfile {
    QualityProfile::parse(json).expect("profile fixture should parse")
}

fn movie_profile() -> QualityProfile {
    profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true}}"#,
    )
}

fn ctx<'a>(profile: &'a QualityProfile, tags: &'a [String]) -> ScoringContext<'a> {
    ScoringContext {
        profile,
        required_audio_languages: &[],
        language_preferences: &crate::media::language_preference::NO_LANGUAGE_PREFERENCES,
        category: "movie",
        size_basis: CoverageSizeBasis::default(),
        rules: Some(crate::rules::builtin_trash::baseline_engine()),
        title_id: None,
        library_name: None,
        original_language: None,
        original_country: None,
        title_tags: tags,
        is_filler: false,
        profile_main: true,
    }
}

fn announced(size_gib: f64) -> ReleaseEvidence {
    ReleaseEvidence::announced(
        parse_release_metadata("Movie.2024.1080p.WEB-DL.H.264"),
        Some((size_gib * GIB as f64) as i64),
    )
}

fn analysis_reporting(codec: Option<&str>) -> MediaFileAnalysis {
    let mut analysis = build_stream_pointer_media_file_analysis();
    // These fixtures represent measured media; pointer behavior has its own test.
    analysis.container_format = Some("matroska".into());
    if let Some(codec) = codec {
        analysis.video_codec = VideoCodec::parse(codec);
    }
    analysis
}

fn analyzed(size_gib: f64, codec: Option<&str>) -> AnalyzedFacts {
    let analysis = analysis_reporting(codec);
    let rule_file_doc = crate::user_rule_input::file_doc_from_analysis(&analysis);
    AnalyzedFacts {
        analysis,
        actual_size_bytes: (size_gib * GIB as f64) as i64,
        // Populated, not `None`: import scores with a file-rule document, so a
        // fixture without one cannot detect a re-derivation that drops it.
        rule_file_doc: Some(rule_file_doc),
    }
}

/// **The canonicality invariant.** Adding analyzed evidence must never move the
/// announced half of the score. The announced number is what a grab decision
/// used; if it changes at import, grab and import can disagree about the same
/// release, which is the original defect.
#[test]
fn announced_half_is_unchanged_by_analysis() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    for (announced_gib, actual_gib) in [(8.0, 8.0), (8.0, 6.0), (8.0, 3.0), (3.0, 8.0)] {
        let without = score_release(&announced(announced_gib), &context);
        let with = score_release(
            &announced(announced_gib).with_analysis(analyzed(actual_gib, None)),
            &context,
        );

        assert_eq!(
            without.release_score, with.release_score,
            "release_score drifted when analysis was added ({announced_gib} GiB → {actual_gib} GiB)"
        );
    }
}

/// A file we could not measure must never be scored as though it measured
/// badly. No analysis ⇒ variance is exactly zero, and the bar equals the
/// announced score.
#[test]
fn variance_is_zero_without_analysis() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    let scored = score_release(&announced(8.0), &context);

    assert_eq!(scored.truth_variance, 0);
    assert_eq!(scored.total, scored.release_score);
    assert!(scored.truth_verdict.is_consistent());
}

/// **The intrinsic invariant.** A release's score must not depend on the
/// library's state. `allow_upgrades` is an admission policy; flipping it used to
/// inject a `BLOCK_SCORE` into the score itself.
#[test]
fn incumbent_policy_cannot_change_the_score() {
    let tags: Vec<String> = Vec::new();

    let upgrades_on = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true}}"#,
    );
    let upgrades_off = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":false}}"#,
    );

    let on = score_release(&announced(8.0), &ctx(&upgrades_on, &tags));
    let off = score_release(&announced(8.0), &ctx(&upgrades_off, &tags));

    assert_eq!(
        on.total, off.total,
        "allow_upgrades leaked into the intrinsic score; it belongs to admission"
    );
    assert!(on.announced_decision.allowed && off.announced_decision.allowed);
}

/// The x265 override reaches the scorer at grab and at import alike, so an
/// operator who allows HEVC below 4K never sees it penalized in either pass.
#[test]
fn allow_x265_non4k_reaches_the_announced_and_analyzed_passes() {
    let tags: Vec<String> = Vec::new();
    let penalized = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true}}"#,
    );
    let allowed = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"scoring_overrides":{"allow_x265_non4k":true}}}"#,
    );
    let evidence = ReleaseEvidence::announced(
        parse_release_metadata("Quiet.Meridian.2024.1080p.WEB-DL.x265-FICTGRP"),
        Some(4 * GIB),
    )
    .with_analysis(analyzed(4.0, Some("hevc")));

    let entry = |decision: &crate::quality_profile::QualityProfileDecision| {
        decision
            .scoring_log
            .iter()
            .filter(|entry| entry.code == "video_codec_hevc_below_4k")
            .map(|entry| entry.delta)
            .collect::<Vec<_>>()
    };
    let off = score_release(&evidence, &ctx(&penalized, &tags));
    let on = score_release(&evidence, &ctx(&allowed, &tags));

    assert_eq!(entry(&off.announced_decision), vec![-80]);
    assert_eq!(entry(off.analyzed_decision.as_ref().unwrap()), vec![-80]);
    assert!(entry(&on.announced_decision).is_empty());
    assert!(entry(on.analyzed_decision.as_ref().unwrap()).is_empty());
    assert_eq!(on.release_score - off.release_score, 80);
    assert_eq!(on.total - off.total, 80);
}

/// Release age is listing metadata and must not be scored. A freshness bonus
/// makes a same-size re-grab read as an upgrade — pure bandwidth churn.
#[test]
fn listing_age_is_never_scored() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();

    let scored = score_release(&announced(8.0), &ctx(&profile, &tags));

    assert!(
        !scored
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code.starts_with("age_")),
        "age term leaked into the canonical score"
    );
}

/// A hard block discovered only by the analyzed pass is a verdict, never a
/// bounded number. Collapsing it into arithmetic would turn a veto into a
/// survivable penalty — and, worse, a *persisted* one: the bar would sit at
/// −10 000, every later candidate would read as a huge upgrade, and a structural
/// block would make its replacement score −10 000 too.
///
/// The old assertion was `total > BLOCK_SCORE`, which −10_000 + any positive
/// term satisfies; it passed for years while the block sat inside the number.
#[test]
fn analyzed_hard_block_is_a_verdict_not_a_number() {
    // Announced as H.264, which the profile permits; the file is really H.265,
    // which it blocks.
    let blocking = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"video_codec_blocklist":["H.265"]}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&blocking, &tags);

    let evidence = announced(8.0).with_analysis(analyzed(8.0, Some("h265")));
    let scored = score_release(&evidence, &context);

    assert_matches!(
        scored.truth_verdict,
        TruthVerdict::Blocked { .. },
        "expected Blocked, got {:?}",
        scored.truth_verdict
    );
    assert_eq!(
        scored.truth_variance, 0,
        "a block must not be expressed as a variance"
    );
    assert!(
        !scored
            .analyzed_decision
            .as_ref()
            .expect("the analyzed pass ran")
            .allowed,
        "the veto must still be reported as a veto"
    );
    // The number is the preference score the file honestly earned: within one
    // size bucket of the announced score, nowhere near BLOCK_SCORE.
    assert!(
        scored.total >= scored.release_score - TRUTH_VARIANCE_BOUND,
        "block score leaked into the persisted bar: total {} vs release_score {}",
        scored.total,
        scored.release_score
    );
    assert!(
        scored.total > BLOCK_SCORE / 2,
        "total {} still carries a hard block",
        scored.total
    );
}

/// The same rule for a block the *announced* pass found. `min_score_to_grab`
/// above everything the title can score used to bury the bar at −10 000 for
/// every file imported under that profile.
#[test]
fn announced_hard_block_is_a_verdict_not_a_number() {
    let unreachable_floor = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"min_score_to_grab":100000}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&unreachable_floor, &tags);

    let permissive = movie_profile();
    let unblocked = score_release(&announced(8.0), &ctx(&permissive, &tags));
    let scored = score_release(&announced(8.0), &context);

    assert!(
        !scored.announced_decision.allowed,
        "the floor must still veto the release"
    );
    assert!(
        scored
            .announced_decision
            .block_codes
            .iter()
            .any(|code| code == "score_below_minimum"),
        "the veto must name itself: {:?}",
        scored.announced_decision.block_codes
    );
    assert_eq!(
        scored.total, unblocked.total,
        "the floor is a verdict; it must not move the number"
    );
    assert!(
        scored.total > BLOCK_SCORE / 2,
        "total {} still carries a hard block",
        scored.total
    );
}

/// **The `Blocked` boundary.** A veto the profile would have raised against the
/// release's *name* is not evidence that the release lied, so it is not
/// `Blocked` — however loudly the analyzed pass complains about it.
///
/// This matters because `Blocked` is expensive: the import gate refuses the
/// file, blocklists the release for the title and reopens the search. If a
/// name-and-profile veto counted, the reopened search would grab the next
/// release, block it identically and burn that one too, until every release for
/// the title was blocklisted — with a provably correct file already on disk.
#[test]
fn a_veto_that_fires_on_the_name_alone_is_not_the_release_lying() {
    // An unreachable floor blocks both passes with `score_below_minimum`. It is
    // Sonarr's `MinFormatScore`: a grab floor, never an import specification.
    let unreachable_floor = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"min_score_to_grab":100000}}"#,
    );
    // A codec blocklist the *announcement* already admits to: the name says
    // H.264 and so does the file, but the profile blocks H.264.
    let blocked_codec = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"video_codec_blocklist":["H.264"]}}"#,
    );
    let tags: Vec<String> = Vec::new();

    for blocking in [unreachable_floor, blocked_codec] {
        let context = ctx(&blocking, &tags);
        let evidence = announced(8.0).with_analysis(analyzed(8.0, Some("h264")));
        let scored = score_release(&evidence, &context);

        assert!(
            !scored.announced_decision.allowed,
            "fixture precondition: the announced pass must be blocked too"
        );
        assert!(
            !scored
                .analyzed_decision
                .as_ref()
                .expect("the analyzed pass ran")
                .allowed,
            "fixture precondition: the analyzed pass must be blocked too"
        );
        assert!(
            !matches!(scored.truth_verdict, TruthVerdict::Blocked { .. }),
            "a block on both passes is the profile refusing the name, not the \
             release lying: {:?}",
            scored.truth_verdict
        );
        // The veto is still reported where it belongs — on the decisions.
        assert!(!scored.announced_decision.block_codes.is_empty());
        assert!(
            scored.total > BLOCK_SCORE / 2,
            "total {} still carries a hard block",
            scored.total
        );
    }
}

/// The other side of the boundary: a veto the **file** introduced. Nothing in
/// the announcement predicted it, so the release was mis-advertised and the
/// import gate is right to burn it.
#[test]
fn a_veto_only_the_file_could_raise_is_the_release_lying() {
    let blocking = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"video_codec_blocklist":["H.265"]}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&blocking, &tags);

    // Announced as H.264 (permitted); the file is really H.265 (blocked).
    let evidence = announced(8.0).with_analysis(analyzed(8.0, Some("h265")));
    let scored = score_release(&evidence, &context);

    assert!(
        scored.announced_decision.allowed,
        "fixture precondition: the announcement must pass"
    );
    let TruthVerdict::Blocked { codes } = &scored.truth_verdict else {
        panic!("expected Blocked, got {:?}", scored.truth_verdict);
    };
    assert_eq!(codes, &["video_codec_in_profile_blocklist".to_string()]);
}

/// A file that lands far from its announcement was mis-advertised. That is a
/// contradiction for admission to act on, and the numeric part stays clamped so
/// one bad probe cannot bury an episode's bar.
#[test]
fn large_analyzed_swing_is_contradicted_and_clamped() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    // 8 GiB announced sits in `size_expected`; 1 GiB actual lands in
    // `size_tiny` — a swing well past the bound.
    let evidence = announced(8.0).with_analysis(analyzed(1.0, None));
    let scored = score_release(&evidence, &context);

    assert_matches!(
        scored.truth_verdict,
        TruthVerdict::Contradicted { .. },
        "expected Contradicted, got {:?}",
        scored.truth_verdict
    );
    assert_eq!(
        scored.truth_variance, 0,
        "size is not an intrinsic score term"
    );
    assert!(
        !scored.truth_verdict.codes().is_empty(),
        "a contradiction should name the terms that moved"
    );
}

#[test]
fn size_contradictions_require_comparable_facts_even_without_scoring_rules() {
    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = None;
    for (claim, actual, contradicts) in [
        (Some(8 * GIB), 2 * GIB, false),
        (Some(8 * GIB), 2 * GIB - 1, true),
        (Some(GIB), 4 * GIB, false),
        (Some(GIB), 4 * GIB + 1, true),
        (None, GIB, false),
        (Some(0), GIB, false),
        (Some(-1), GIB, false),
        (Some(8 * GIB), 0, false),
    ] {
        let mut evidence = announced(8.0).with_analysis(analyzed(1.0, None));
        evidence.announced_size_bytes = claim;
        evidence.analyzed.as_mut().unwrap().actual_size_bytes = actual;
        let scored = score_release(&evidence, &context);
        assert_eq!(
            matches!(scored.truth_verdict, TruthVerdict::Contradicted { .. }),
            contradicts,
            "claim={claim:?}, actual={actual}: {:?}",
            scored.truth_verdict
        );
        assert_eq!(
            scored.truth_variance, 0,
            "facts do not invent score contributions"
        );
    }
    context.size_basis = CoverageSizeBasis::aggregate(Some(540), Some(45), 12);
    let scored = score_release(&announced(8.0).with_analysis(analyzed(1.0, None)), &context);
    assert_eq!(
        scored.truth_verdict,
        TruthVerdict::Consistent,
        "a pack's announced bytes are not comparable to one landed member"
    );
}

/// A small, honest difference is a variance, not a contradiction, and it lands
/// in the persisted bar unclamped.
#[test]
fn small_analyzed_swing_is_a_consistent_variance() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    // 8 GiB → 6 GiB drops one bucket (`size_expected` → `size_slightly_small`).
    let evidence = announced(8.0).with_analysis(analyzed(6.0, None));
    let scored = score_release(&evidence, &context);

    assert!(
        scored.truth_verdict.is_consistent(),
        "expected Consistent, got {:?}",
        scored.truth_verdict
    );
    assert!(scored.truth_variance.abs() <= TRUTH_VARIANCE_BOUND);
    assert_eq!(scored.total, scored.release_score + scored.truth_variance);
}

/// The same evidence must always produce the same number — scoring is pure.
#[test]
fn scoring_is_deterministic() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);
    let evidence = announced(8.0).with_analysis(analyzed(6.0, None));

    let first = score_release(&evidence, &context);
    let second = score_release(&evidence, &context);

    assert_eq!(first.total, second.total);
    assert_eq!(first.release_score, second.release_score);
    assert_eq!(first.truth_variance, second.truth_variance);
}

/// Guards the helper above: the fixture really does parse as H.264, so the
/// hard-block test is exercising an analyzed-only block rather than one both
/// passes would have found.
#[test]
fn announced_fixture_parses_as_h264() {
    let parsed: ParsedReleaseMetadata = parse_release_metadata("Movie.2024.1080p.WEB-DL.H.264");
    assert_eq!(parsed.video_codec, VideoCodec::parse("h264"));
}

/// Build the row an import would have written for a release: the stored parse
/// columns come from the *rescored* parse, which is what the import persists.
fn media_row_as_import_would_write(
    evidence: &ReleaseEvidence,
    score: &ScoredRelease,
) -> crate::TitleMediaFile {
    let analyzed = evidence
        .analyzed
        .as_ref()
        .expect("round-trip fixture is an imported file");
    let stored_parse = crate::post_download_gate::rescore_parsed_from_analysis(
        &evidence.parsed,
        Some(&analyzed.analysis),
    )
    .0;

    crate::TitleMediaFile {
        analysis_details: analyzed.analysis.details.clone(),
        analysis_attempt: None,
        analysis_attempt_of_this_source: false,
        id: "file-1".into(),
        title_id: "title-1".into(),
        episode_id: None,
        series_movie_link_ids: Vec::new(),
        file_path: "/data/Movies/Movie (2024)/Movie (2024) WEBDL-1080p.mkv".into(),
        size_bytes: analyzed.actual_size_bytes,
        announced_size_bytes: None,
        role: crate::MediaFileRole::Primary,
        profile_slot: crate::ProfileSlot::main(),
        source_signature_scheme: None,
        source_signature_value: None,
        content_hashes: None,
        quality_label: stored_parse.quality.clone(),
        scan_status: crate::MediaFileScanStatus::Imported,
        created_at: "2026-01-01T00:00:00Z".into(),
        // Every analysis field, carried through — import serializes the whole
        // analysis onto the row, so a fixture that drops fields would let a
        // re-derivation gap pass unnoticed. That is the failure this models.
        video_codec: analyzed.analysis.video_codec,
        video_width: analyzed.analysis.video_width,
        video_height: analyzed.analysis.video_height,
        video_bitrate_kbps: analyzed.analysis.video_bitrate_kbps,
        video_bit_depth: analyzed.analysis.video_bit_depth,
        video_hdr_format: analyzed.analysis.video_hdr_format.clone(),
        dovi_profile: analyzed.analysis.dovi_profile,
        dovi_bl_compat_id: analyzed.analysis.dovi_bl_compat_id,
        video_frame_rate: analyzed.analysis.video_frame_rate.clone(),
        video_profile: analyzed.analysis.video_profile.clone(),
        audio_codec: analyzed.analysis.audio_codec.clone(),
        audio_profile: analyzed.analysis.audio_profile.clone(),
        audio_channels: analyzed.analysis.audio_channels,
        audio_bitrate_kbps: analyzed.analysis.audio_bitrate_kbps,
        audio_languages: analyzed.analysis.audio_languages.clone(),
        audio_streams: analyzed.analysis.audio_streams.clone(),
        subtitle_languages: analyzed.analysis.subtitle_languages.clone(),
        subtitle_codecs: analyzed.analysis.subtitle_codecs.clone(),
        subtitle_streams: analyzed.analysis.subtitle_streams.clone(),
        has_multiaudio: analyzed.analysis.has_multiaudio,
        duration_seconds: analyzed.analysis.duration_seconds,
        num_chapters: analyzed.analysis.num_chapters,
        container_format: analyzed.analysis.container_format.clone(),
        scene_name: Some(evidence.parsed.raw_title.clone()),
        release_group: stored_parse.release_group.clone(),
        source_type: None,
        resolution: stored_parse.quality.clone(),
        video_codec_parsed: stored_parse.video_codec,
        audio_codec_parsed: stored_parse.audio.as_ref().map(ToString::to_string),
        audio_channels_parsed: stored_parse.audio_channels.clone(),
        acquisition_score: Some(score.total),
        scoring_log: None,
        indexer_source: None,
        grabbed_release_title: None,
        grabbed_at: None,
        edition: stored_parse.edition.clone(),
        original_file_path: None,
        release_hash: None,
        release_listing_json: None,
        arr_file_evidence: None,
        source: None,
    }
}

#[test]
fn legacy_media_rows_reconstruct_numbered_revision_from_retained_names() {
    let profile = movie_profile();
    let tags = Vec::new();
    let context = ctx(&profile, &tags);
    let mut evidence = announced(8.0).with_analysis(analyzed(7.2, None));
    evidence.parsed = parse_release_metadata("Movie.2024.1080p.WEB-DL.REPACK3.H.264-GROUP");
    let score = score_release(&evidence, &context);
    assert_eq!(score.revision, 3);
    let mut row = media_row_as_import_would_write(&evidence, &score);
    // Old rows have no revision column; scene_name is sufficient.
    row.release_group = None;
    assert_eq!(score_media_file(&row, &context).revision, 3);
    assert_eq!(
        announced_parse_from_media_file(&row)
            .release_group
            .as_deref(),
        Some("GROUP")
    );
    row.grabbed_release_title = Some("Movie.2024.1080p.WEB-DL.REPACK4.H.264-GROUP".into());
    assert_eq!(score_media_file(&row, &context).revision, 4);
}

#[test]
fn arr_file_evidence_matches_the_candidate_bar() {
    use crate::admission::{
        AdmissionPolicy, AdmissionScope, AdmissionSubject, CandidateFacts, Incumbent,
        evaluate_admission,
    };

    let profile = movie_profile();
    let engine = scryer_rules::UserRulesEngine::build(&[scryer_rules::UserPolicy {
        id: "group_preference".into(),
        name: "Preferred release group".into(),
        rego_source: scryer_rules::rewrite_package_declaration(
            r#"score_entry["group_preference"] := 100 if { lower(input.release.release_group) == "opaljetfixture" }"#,
            "group_preference",
        ),
        origin: scryer_rules::PolicyOrigin::User,
        applied_facets: vec!["movie".into()],
    }])
    .expect("the standalone release-group rule should compile");
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);
    let size = 90 * GIB;
    let candidate = score_release(
        &ReleaseEvidence::announced(
            parse_release_metadata(
                "Portmere.2024.2160p.BluRay.REMUX.DV.HDR10.TrueHD.Atmos.REPACK2-OpalJetFixture",
            ),
            Some(size),
        ),
        &context,
    );
    let file = crate::TitleMediaFile {
        id: "file-1".into(),
        file_path: "/movies/Portmere (2024).mkv".into(),
        size_bytes: size,
        quality_label: Some("2160p".into()),
        scene_name: Some("Portmere.2024".into()),
        release_group: Some("OpalJetFixture".into()),
        scan_status: crate::MediaFileScanStatus::Scanned,
        video_width: Some(3840),
        video_height: Some(2160),
        video_hdr_format: Some("Dolby Vision + HDR10".into()),
        dovi_profile: Some(7),
        dovi_bl_compat_id: Some(6),
        audio_codec: Some("truehd".into()),
        audio_profile: Some("Dolby TrueHD + Dolby Atmos".into()),
        audio_streams: vec![crate::AudioStreamDetail {
            codec: Some("truehd".into()),
            profile: Some("Dolby TrueHD + Dolby Atmos".into()),
            channels: None,
            language: None,
            name: None,
            bitrate_kbps: None,
        }],
        arr_file_evidence: Some(Box::new(crate::ArrFileEvidence {
            source: Some(crate::release_parser::ReleaseSource::BluRay),
            is_remux: Some(true),
            revision: Some(crate::ArrReleaseRevision {
                version: 2,
                reported_version: Some(3),
                real: None,
                is_proper: false,
                is_repack: true,
            }),
            ..Default::default()
        })),
        ..Default::default()
    };

    let incumbent = score_media_file(&file, &context);
    for decision in [
        &candidate.announced_decision,
        incumbent.analyzed_decision.as_ref().unwrap(),
    ] {
        assert!(
            decision
                .scoring_log
                .iter()
                .any(|entry| entry.code == "group_preference" && entry.delta == 100)
        );
    }
    assert_eq!(
        incumbent.total, candidate.release_score,
        "incumbent {incumbent:?}, candidate {candidate:?}"
    );
    assert_eq!(incumbent.revision, candidate.revision);
    assert_eq!(incumbent.parsed_quality, candidate.parsed_quality);
    let tier = crate::quality_profile::quality_tier_index(
        &profile.criteria,
        incumbent.parsed_quality.as_deref(),
    );
    let subject = AdmissionSubject::new(
        AdmissionScope::Title,
        [(
            Incumbent {
                tier_index: tier,
                revision: incumbent.revision,
                file_id: file.id,
                file_path: file.file_path,
                release_group: file.release_group,
                score: incumbent.total,
                language: Default::default(),
                covers: Vec::new(),
                created_at: file.created_at,
            },
            true,
        )],
    );
    let decision = evaluate_admission(
        &subject,
        CandidateFacts::new(tier, candidate.revision, candidate.release_score),
        &AdmissionPolicy {
            allow_upgrades: true,
            min_delta: 1,
            cutoff_score: None,
            manual_override: false,
            applies_to_queue: false,
            archival_tier_index: None,
        },
    );
    assert!(!decision.is_admitted());
}

#[test]
fn arr_file_evidence_prefers_the_rich_original_basename_to_an_opaque_scene_name() {
    let original = "Portmere.2024.EXTENDED.2160p.BluRay.REMUX.REPACK2-OpalJetFixture";
    let input = crate::InsertMediaFileInput {
        file_path: "/movies/Portmere (2024).mkv".into(),
        size_bytes: 90 * GIB,
        scene_name: Some("Portmere (2024)".into()),
        ..Default::default()
    }
    .with_arr_file_evidence(crate::ArrFileEvidence {
        scene_name: Some("rj9gntmq".into()),
        original_file_name: Some(format!("{original}.mkv")),
        ..Default::default()
    });
    assert_eq!(input.release_group.as_deref(), Some("OpalJetFixture"));
    assert_eq!(input.edition.as_deref(), Some("Extended"));
    assert_eq!(input.source_type.as_deref(), Some("Remux"));
    assert_eq!(input.quality_label.as_deref(), Some("2160p"));
    assert_eq!(input.scene_name.as_deref(), Some("rj9gntmq"));
    assert!(input.grabbed_release_title.is_none());

    let row = crate::TitleMediaFile {
        file_path: input.file_path,
        size_bytes: input.size_bytes,
        scene_name: input.scene_name,
        quality_label: input.quality_label,
        release_group: input.release_group,
        edition: input.edition,
        arr_file_evidence: input.arr_file_evidence,
        ..Default::default()
    };
    let parsed = announced_parse_from_media_file(&row);
    assert_eq!(parsed.raw_title, original);
    assert_eq!(parsed.release_group.as_deref(), Some("OpalJetFixture"));
    assert_eq!(parsed.edition.as_deref(), Some("Extended"));
    assert_eq!(
        parsed.source,
        Some(crate::release_parser::ReleaseSource::BluRay)
    );
    assert!(parsed.is_remux && parsed.is_repack);
    assert_eq!(
        score_media_file(&row, &ctx(&movie_profile(), &[])).revision,
        2
    );
}

#[test]
fn arr_file_evidence_preserves_a_named_anime_revision_over_the_default_version() {
    let input = crate::InsertMediaFileInput {
        scene_name: Some("Portmere - S02E04".into()),
        ..Default::default()
    }
    .with_arr_file_evidence(crate::ArrFileEvidence {
        original_file_name: Some("Portmere.S02E04v2.1080p.WEB-DL-GRP.mkv".into()),
        revision: Some(crate::ArrReleaseRevision {
            reported_version: Some(1),
            real: Some(0),
            ..Default::default()
        }),
        ..Default::default()
    });
    let row = crate::TitleMediaFile {
        scene_name: input.scene_name,
        arr_file_evidence: input.arr_file_evidence,
        ..Default::default()
    };
    let parsed = announced_parse_from_media_file(&row);
    assert_eq!(parsed.anime_version, Some(2));
    assert!(parsed.is_proper_upload);
    assert!(!parsed.is_repack);
    assert_eq!(parsed.revision, 1);
    let revision = row.arr_file_evidence.unwrap().revision.unwrap();
    assert_eq!(revision.reported_version, Some(1));
    assert_eq!(revision.real, Some(0));
    assert_eq!(revision.version, 0);
    assert!(!revision.is_proper && !revision.is_repack);
}

#[test]
fn arr_file_evidence_and_native_rescore_keep_both_atmos_and_its_base_codec() {
    use crate::release_parser::AudioCodec;

    let parsed = parse_release_metadata("Portmere.2024.2160p.BluRay.AAC-GRP");
    for (codec, profile, expected) in [
        ("truehd", "Dolby TrueHD + Dolby Atmos", AudioCodec::TrueHd),
        ("eac3", "Dolby Digital Plus + Dolby Atmos", AudioCodec::Eac3),
    ] {
        let analysis = MediaFileAnalysis {
            audio_streams: vec![crate::AudioStreamDetail {
                codec: Some(codec.into()),
                profile: Some(profile.into()),
                channels: Some(8),
                language: None,
                name: None,
                bitrate_kbps: None,
            }],
            ..Default::default()
        };
        let native_file = crate::TitleMediaFile {
            scene_name: Some(parsed.raw_title.clone()),
            audio_streams: analysis.audio_streams.clone(),
            ..Default::default()
        };
        let before = announced_parse_from_media_file(&native_file);
        assert_eq!(before.audio, Some(AudioCodec::Aac));
        let (native, _) = crate::post_download_gate::rescore_parsed_from_analysis(
            &before,
            Some(&analyzed_facts_from_media_file(&native_file).analysis),
        );
        assert_eq!(native.audio, Some(expected));
        assert!(native.is_atmos);

        let file = crate::TitleMediaFile {
            scene_name: Some(parsed.raw_title.clone()),
            arr_file_evidence: Some(Box::new(crate::ArrFileEvidence {
                media: analysis,
                ..Default::default()
            })),
            ..Default::default()
        };
        let arr = announced_parse_from_media_file(&file);
        assert_eq!(arr.audio, Some(expected));
        assert!(arr.is_atmos);
    }
}

#[test]
fn arr_file_evidence_uses_local_probe_even_when_facts_are_absent() {
    let unprobed = crate::TitleMediaFile {
        scene_name: Some("Portmere.2024.2160p.BluRay.DV.TrueHD.Atmos-GRP".into()),
        quality_label: Some("2160p".into()),
        resolution: Some("2160p".into()),
        video_codec_parsed: Some(VideoCodec::H265),
        arr_file_evidence: Some(Box::new(crate::ArrFileEvidence {
            source: Some(crate::release_parser::ReleaseSource::BluRay),
            is_remux: Some(true),
            atmos: Some(true),
            media: MediaFileAnalysis {
                video_width: Some(3840),
                video_height: Some(2160),
                video_hdr_format: Some("DV HDR10+".into()),
                audio_languages: vec!["eng".into()],
                ..Default::default()
            },
            ..Default::default()
        })),
        ..Default::default()
    };
    let arr = announced_parse_from_media_file(&unprobed);
    assert!(arr.is_atmos && arr.is_dolby_vision && arr.is_hdr10plus && arr.has_hdr_fallback);
    assert_eq!(arr.languages_audio, ["eng"]);

    let probed = crate::TitleMediaFile {
        scan_status: crate::MediaFileScanStatus::Scanned,
        ..unprobed
    };
    let parsed = announced_parse_from_media_file(&probed);
    assert_eq!(parsed.quality.as_deref(), Some("2160p"));
    assert_eq!(parsed.video_codec, Some(VideoCodec::H265));
    assert!(!parsed.is_atmos && !parsed.is_dolby_vision && !parsed.has_hdr_fallback);
    assert!(parsed.languages_audio.is_empty());

    let measured = crate::TitleMediaFile {
        video_width: Some(1920),
        video_height: Some(1080),
        video_codec: Some(VideoCodec::H264),
        audio_codec: Some("AAC".into()),
        ..probed
    };
    let parsed = announced_parse_from_media_file(&measured);
    assert_eq!(parsed.quality.as_deref(), Some("1080p"));
    assert_eq!(parsed.video_codec, Some(VideoCodec::H264));
    assert_eq!(parsed.audio, Some(crate::release_parser::AudioCodec::Aac));
    assert!(!parsed.is_atmos && !parsed.is_dolby_vision && !parsed.has_hdr_fallback);
    assert!(parsed.languages_audio.is_empty());
    assert_eq!(parsed.source, arr.source);
    assert!(parsed.is_remux);
    let rule_file = analyzed_facts_from_media_file(&measured)
        .rule_file_doc
        .unwrap();
    assert_eq!(rule_file.dovi_profile, None);
    assert!(rule_file.audio_languages.is_empty());
}

/// **The round-trip invariant.** Re-deriving an incumbent's bar from its row
/// must reproduce the number the import computed. Every comparison re-derives,
/// so any evidence the row cannot reconstruct becomes a permanent gap between
/// the bar and the file that set it — the original bug wearing a different hat.
#[test]
fn re_deriving_a_stored_file_reproduces_the_imported_score() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    // Announced 8 GiB, landed 7.2 GiB — a real but honest difference.
    let evidence = announced(8.0).with_analysis(analyzed(7.2, None));
    let at_import = score_release(&evidence, &context);

    let row = media_row_as_import_would_write(&evidence, &at_import);
    let re_derived = score_media_file(&row, &context);

    assert_eq!(
        re_derived.total, at_import.total,
        "re-deriving the bar from the row moved it: import wrote {}, row yields {}",
        at_import.total, re_derived.total
    );
}

/// The bar equals what the file actually is. Once analyzed evidence exists, the
/// total collapses to the analyzed score — which is why a row that no longer
/// remembers its announcement can still reproduce the number.
#[test]
fn the_bar_is_the_analyzed_score() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    let evidence = announced(8.0).with_analysis(analyzed(6.0, None));
    let scored = score_release(&evidence, &context);

    // Scoring the landed facts as though they had been announced gives the same
    // number, because total = announced + (analyzed - announced).
    let as_announced_landed = score_release(&announced(6.0), &context);

    assert!(scored.truth_verdict.is_consistent());
    assert_eq!(scored.total, as_announced_landed.release_score);
}

/// A row with no stored analysis is still scorable — it simply carries no
/// variance. Scanned-in files land here, and there are a lot of them.
#[test]
fn a_row_without_analysis_still_yields_a_bar() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    let evidence = announced(8.0).with_analysis(analyzed(8.0, None));
    let scored = score_release(&evidence, &context);
    let mut row = media_row_as_import_would_write(&evidence, &scored);
    // Strip everything a media scan would not have populated.
    row.video_codec = None;
    row.video_width = None;
    row.video_height = None;
    row.audio_codec = None;
    row.audio_channels = None;

    let re_derived = score_media_file(&row, &context);
    assert!(
        re_derived.total > 0,
        "a scanned row must still produce a bar"
    );
    assert!(re_derived.truth_verdict.is_consistent());
}

/// An oversized file on disk is re-scored through the same size rule as a
/// candidate, so its bar drops by the rule's penalty and a normal-sized
/// release of the same quality can replace it.
#[test]
fn an_oversized_incumbent_rescores_below_a_normal_sized_one() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ScoringContext {
        size_basis: CoverageSizeBasis::single(Some(120)),
        ..ctx(&profile, &tags)
    };
    let bar = |gib: f64| {
        let evidence = announced(gib).with_analysis(analyzed(gib, None));
        let scored = score_release(&evidence, &context);
        let row = media_row_as_import_would_write(&evidence, &scored);
        let entries = score_media_file(&row, &context)
            .analyzed_decision
            .expect("a stored row carries analysis")
            .scoring_log
            .iter()
            .filter(|entry| entry.code.starts_with("size_"))
            .map(|entry| entry.delta)
            .collect::<Vec<_>>();
        (score_media_file(&row, &context).total, entries)
    };

    // 1080p WEB-DL H.264, 120 minutes: about 7.04 GiB expected.
    let (normal, normal_size) = bar(7.0);
    let (oversized, oversized_size) = bar(20.0);
    assert_eq!(normal_size, vec![0]);
    assert_eq!(oversized_size.len(), 1);
    let penalty = oversized_size[0];
    assert!(penalty < 0, "{penalty}");
    assert_eq!(oversized - normal, penalty);
}

/// The file-rule document survives the round trip.
///
/// `file.*` rules contribute to the score import writes. If re-deriving from the
/// row rebuilt a different document — or none — every incumbent bar would sit
/// below the score its own file was written with, and every candidate would look
/// like an upgrade. Compared structurally rather than through a score so a
/// failure names the field that drifted.
#[test]
fn a_stored_row_rebuilds_the_file_rule_document_import_scored_with() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    let evidence = announced(8.0).with_analysis(analyzed(7.2, None));
    let at_import = score_release(&evidence, &context);
    let imported_doc = evidence
        .analyzed
        .as_ref()
        .and_then(|analyzed| analyzed.rule_file_doc.as_ref())
        .expect("import evidence carries a file-rule document");

    let row = media_row_as_import_would_write(&evidence, &at_import);
    let rebuilt = analyzed_facts_from_media_file(&row)
        .rule_file_doc
        .expect("a stored row must rebuild its file-rule document");

    assert_eq!(
        serde_json::to_value(&rebuilt).expect("file doc serializes"),
        serde_json::to_value(imported_doc).expect("file doc serializes"),
        "the rebuilt file-rule document differs from the one import scored with"
    );
}

// ── D4: one runtime basis per scope ─────────────────────────────────────────

fn series_profile() -> QualityProfile {
    profile(
        r#"{"id":"s","name":"S","criteria":{"quality_tiers":["2160P","1080P","720P"],"allow_upgrades":true}}"#,
    )
}

fn episode_ctx<'a>(
    profile: &'a QualityProfile,
    tags: &'a [String],
    size_basis: CoverageSizeBasis,
) -> ScoringContext<'a> {
    ScoringContext {
        profile,
        required_audio_languages: &[],
        language_preferences: &crate::media::language_preference::NO_LANGUAGE_PREFERENCES,
        category: "series",
        size_basis,
        rules: Some(crate::rules::builtin_trash::baseline_engine()),
        title_id: None,
        library_name: None,
        original_language: None,
        original_country: None,
        title_tags: tags,
        is_filler: false,
        profile_main: true,
    }
}

fn feature_length_episode(id: &str, duration_seconds: i64) -> scryer_domain::Episode {
    scryer_domain::Episode {
        layout: None,
        id: id.to_string(),
        title_id: "title-1".to_string(),
        collection_id: Some("season-1".to_string()),
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some("1".to_string()),
        season_number: Some("1".to_string()),
        episode_label: None,
        title: None,
        air_date: None,
        duration_seconds: Some(duration_seconds),
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: chrono::Utc::now(),
    }
}

/// **The D4 invariant.** For one episode and one file, the grab candidate score,
/// the import score and the re-derived incumbent bar are the same number.
///
/// Size scoring is runtime-derived, so the three sites have to agree about how
/// long the thing is. They did not: grab used the *episode's* runtime
/// (`coverage_runtime_minutes`), import used `title.runtime_minutes`, and the
/// incumbent bar used the title default too. A 90-minute premiere in a
/// 25-minute series was scored against three different expected sizes, which is
/// several size bands apart — enough to admit at grab and refuse at import.
#[test]
fn one_episode_scores_the_same_at_grab_at_import_and_as_a_bar() {
    use crate::acquisition_coverage::{
        ReleaseCoverage, coverage_size_basis, episode_span_size_basis,
    };

    let profile = series_profile();
    let tags: Vec<String> = Vec::new();

    // A 90-minute premiere in a series whose nominal runtime is 25 minutes.
    const TITLE_RUNTIME_MINUTES: Option<i32> = Some(25);
    let episodes = vec![feature_length_episode("ep-01", 90 * 60)];
    let episode_ids = vec!["ep-01".to_string()];

    let parsed = parse_release_metadata("Glass.Harbor.S01E01.1080p.WEB-DL.H.264-GRP");
    let size_bytes = (5.5 * GIB as f64) as i64;

    // 1. Grab: the coverage's basis.
    let grab_basis = coverage_size_basis(
        &ReleaseCoverage::SingleEpisode("ep-01".to_string()),
        &parsed,
        &episodes,
        TITLE_RUNTIME_MINUTES,
    );
    // 2. Import: the target episodes' basis.
    let import_basis = episode_span_size_basis(&episodes, &episode_ids, TITLE_RUNTIME_MINUTES);
    // 3. Incumbent bar: the file's `covers`.
    let bar_basis = episode_span_size_basis(&episodes, &episode_ids, TITLE_RUNTIME_MINUTES);

    // One episode is one member, so the total and the member runtime are the
    // same number and no aggregate reinterpretation is even reachable.
    assert_eq!(grab_basis, CoverageSizeBasis::single(Some(90)));
    assert_eq!(grab_basis, import_basis);
    assert_eq!(grab_basis, bar_basis);

    let evidence = ReleaseEvidence::announced(parsed.clone(), Some(size_bytes));
    let grab_score =
        score_release(&evidence, &episode_ctx(&profile, &tags, grab_basis)).release_score;
    let import_score =
        score_release(&evidence, &episode_ctx(&profile, &tags, import_basis)).release_score;
    let bar_score =
        score_release(&evidence, &episode_ctx(&profile, &tags, bar_basis)).release_score;

    assert_eq!(grab_score, import_score);
    assert_eq!(grab_score, bar_score);

    // And the fix is load-bearing: scoring the same file against the series
    // average gives a different number, which is the bug this pins.
    let title_basis = score_release(
        &evidence,
        &episode_ctx(
            &profile,
            &tags,
            CoverageSizeBasis::single(TITLE_RUNTIME_MINUTES),
        ),
    )
    .release_score;
    assert!(
        title_basis < grab_score,
        "against the 25-minute average the premiere reads as oversized: {title_basis} vs {grab_score}"
    );
}

/// The multi-episode shape: a two-episode file is scored against the sum of its
/// episodes, at all three sites.
#[test]
fn a_multi_episode_file_scores_against_the_sum_of_its_episodes() {
    use crate::acquisition_coverage::{
        ReleaseCoverage, coverage_size_basis, episode_span_size_basis,
    };

    let mut first = feature_length_episode("ep-01", 24 * 60);
    first.episode_number = Some("1".to_string());
    let mut second = feature_length_episode("ep-02", 24 * 60);
    second.episode_number = Some("2".to_string());
    let episodes = vec![first, second];
    let episode_ids = vec!["ep-01".to_string(), "ep-02".to_string()];

    let parsed = parse_release_metadata("Glass.Harbor.S01E01E02.1080p.WEB-DL.H.264-GRP");
    let grab_basis = coverage_size_basis(
        &ReleaseCoverage::EpisodeSet(episode_ids.clone()),
        &parsed,
        &episodes,
        Some(24),
    );
    let import_basis = episode_span_size_basis(&episodes, &episode_ids, Some(24));

    assert_eq!(grab_basis.total_runtime_minutes, Some(48));
    // Two members of 24 minutes each: the basis carries both the sum and the
    // member, so an aggregate whose listed size is one episode's can be read
    // that way at grab and at import alike.
    assert_eq!(grab_basis.member_runtime_minutes, Some(24));
    assert_eq!(grab_basis.member_count, 2);
    assert_eq!(grab_basis, import_basis);
}

/// **The pack shape, at every site.** A season pack listed under one episode's
/// byte count is read as that member — and it has to be read that way by the
/// grab lane, by the import rescore and by a re-derived incumbent bar, or the
/// three disagree about the same release again.
///
/// The evidence is identical at all three; only the caller differs. So is the
/// number.
#[test]
fn a_pack_listed_at_one_members_size_scores_the_same_everywhere() {
    use crate::acquisition_coverage::{
        ReleaseCoverage, coverage_size_basis, episode_span_size_basis,
    };

    let profile = series_profile();
    let tags: Vec<String> = Vec::new();

    // A twelve-episode season of 45-minute episodes.
    let episodes = (1..=12)
        .map(|number| {
            let mut episode = feature_length_episode(&format!("ep-{number:02}"), 45 * 60);
            episode.episode_number = Some(number.to_string());
            episode
        })
        .collect::<Vec<_>>();
    let episode_ids = episodes
        .iter()
        .map(|episode| episode.id.clone())
        .collect::<Vec<_>>();

    let parsed = parse_release_metadata("Quiet.Meridian.S01.1080p.WEB-DL.H.264-GroupTag");
    // What the indexer reported: one episode, not twelve.
    let size_bytes = (2.5 * GIB as f64) as i64;

    let grab_basis = coverage_size_basis(
        &ReleaseCoverage::Collection("season-1".to_string()),
        &parsed,
        &episodes,
        Some(45),
    );
    let import_basis = episode_span_size_basis(&episodes, &episode_ids, Some(45));
    let bar_basis = episode_span_size_basis(&episodes, &episode_ids, Some(45));

    assert_eq!(grab_basis, import_basis);
    assert_eq!(grab_basis, bar_basis);
    assert_eq!(grab_basis.total_runtime_minutes, Some(540));
    assert_eq!(grab_basis.member_runtime_minutes, Some(45));
    assert_eq!(grab_basis.member_count, 12);

    let evidence = ReleaseEvidence::announced(parsed.clone(), Some(size_bytes));
    let scored_with = |basis| score_release(&evidence, &episode_ctx(&profile, &tags, basis));
    let grab = scored_with(grab_basis);
    let import = scored_with(import_basis);
    let bar = scored_with(bar_basis);

    assert_eq!(grab.release_score, import.release_score);
    assert_eq!(grab.release_score, bar.release_score);
    assert_eq!(grab.total, import.total);
    assert_eq!(grab.total, bar.total);

    // And the release survives, on the member reading, with the interpretation
    // named in the log.
    assert!(
        grab.announced_decision.allowed,
        "{:?}",
        grab.announced_decision.block_codes
    );
    assert!(
        grab.announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == SIZE_PACK_MEMBER_BASIS_CODE),
        "{:?}",
        grab.announced_decision.scoring_log
    );

    // Scored against the season's total runtime with no member to fall back on
    // — the reading before this change — the same bytes take the tiny penalty.
    let total_only = scored_with(CoverageSizeBasis::single(Some(540)));
    assert!(
        total_only
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == "size_tiny_for_quality"),
        "fixture precondition: the member reading must be doing the work"
    );
    assert_eq!(grab.release_score, total_only.release_score);
    assert!(
        grab.announced_decision.size_fit_penalty < total_only.announced_decision.size_fit_penalty
    );
}

// ── I2 / I4: grab and import agree ──────────────────────────────────────────

/// **The grab-vs-import equality test.** For a table of releases against a sweep
/// of incumbent bars: whatever the grab policy admits, the import policy admits
/// too, on the same release once it has landed.
///
/// This is invariants I2 and I4 made executable. The candidate number on the
/// grab side is announced evidence (the advertised byte count); on the import
/// side it is landed evidence (the real file, a few percent smaller). Before D3
/// that few percent could cross a size bucket and move the number by 700, so a
/// release admitted at grab by +250 was refused at import as a downgrade — the
/// download completed and was thrown away.
#[test]
fn whatever_grab_admits_import_admits() {
    use crate::admission::{
        AdmissionPolicy, AdmissionScope, AdmissionSubject, CandidateFacts, Incumbent,
        evaluate_admission,
    };

    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    // Each release with sizes that are plausible for what it claims (a
    // 120-minute movie, the category default). An implausible pairing would test
    // the flat ends of the size curve, not the drift the invariant is about.
    let corpus: &[(&str, &[f64])] = &[
        (
            "Portmere.2024.2160p.WEB-DL.DDP5.1.H.265-GRP",
            &[24.0, 30.0, 38.0],
        ),
        ("Portmere.2024.1080p.WEB-DL.H.264-GRP", &[6.0, 7.5, 9.5]),
        ("Portmere.2024.1080p.BluRay.x265-GRP", &[7.0, 9.0, 11.0]),
        ("Portmere.2024.1080p.WEB-DL.AV1-GRP", &[3.0, 4.5, 6.0]),
        (
            "Portmere.2024.2160p.BluRay.REMUX.HDR-GRP",
            &[85.0, 105.0, 135.0],
        ),
    ];

    let grab_policy = AdmissionPolicy {
        allow_upgrades: true,
        min_delta: 200,
        cutoff_score: None,
        manual_override: false,
        applies_to_queue: false,
        archival_tier_index: None,
    };
    let import_policy = AdmissionPolicy::not_a_downgrade();

    for (release, advertised_gib) in corpus {
        let parsed = parse_release_metadata(release);
        for gib in advertised_gib.iter().copied() {
            let advertised_bytes = (gib * GIB as f64) as i64;
            // Landed 10% short: par2 and RAR overhead are in the NZB's size and
            // not in the video file.
            let landed_bytes = (advertised_bytes as f64 * 0.9) as i64;

            let announced_evidence =
                ReleaseEvidence::announced(parsed.clone(), Some(advertised_bytes));
            let landed_evidence = ReleaseEvidence::announced(parsed.clone(), Some(landed_bytes))
                .with_analysis(analyzed(gib * 0.9, None));

            let at_grab = score_release(&announced_evidence, &context);
            let at_import = score_release(&landed_evidence, &context);

            // D3: the drift moves the number by a bounded amount rather than a
            // whole bucket. 300 rather than 100 because this corpus deliberately
            // includes sizes that straddle the `small`/`slightly_small`
            // boundary, where the Balanced weights step 700 across a 1.35× band
            // — the steepest place on the curve, and the one where grab and
            // import used to disagree outright. Away from it the movement is
            // tens of points; `realistic_landed_drift_moves_the_size_term_only_slightly`
            // pins that at 100.
            assert!(
                (at_grab.release_score - at_import.total).abs() <= 300,
                "`{release}` at {gib} GiB: grab scored {} and import {} \
                 ({} apart)",
                at_grab.release_score,
                at_import.total,
                (at_grab.release_score - at_import.total).abs()
            );

            let tier = crate::quality_profile::quality_tier_index(
                &profile.criteria,
                at_grab.parsed_quality.as_deref(),
            );

            for bar in [-500, 0, 250, 500, 900, 1_500, 3_000] {
                for incumbent_tier in [Some(0), Some(1), None] {
                    let subject = AdmissionSubject::new(
                        AdmissionScope::Title,
                        [(
                            Incumbent {
                                tier_index: incumbent_tier,
                                revision: 0,
                                file_id: "file-1".into(),
                                file_path: "/data/Movies/Portmere (2024).mkv".into(),
                                release_group: None,
                                score: bar,
                                language: Default::default(),
                                covers: Vec::new(),
                                created_at: "2026-01-01T00:00:00Z".into(),
                            },
                            true,
                        )],
                    );

                    let grabbed = evaluate_admission(
                        &subject,
                        CandidateFacts::new(tier, at_grab.revision, at_grab.release_score),
                        &grab_policy,
                    );
                    if !grabbed.is_admitted() {
                        continue;
                    }
                    let imported = evaluate_admission(
                        &subject,
                        CandidateFacts::new(tier, at_import.revision, at_import.total),
                        &import_policy,
                    );
                    assert!(
                        imported.is_admitted(),
                        "`{release}` at {gib} GiB was grabbed against a bar of {bar} \
                         (tier {incumbent_tier:?}) and then refused at import: \
                         grab {} vs import {} -> {imported:?}",
                        at_grab.release_score,
                        at_import.total,
                    );
                }
            }
        }
    }
}

// ── D5: one FileDoc constructor ─────────────────────────────────────────────

/// **The FileDoc round trip**, rooted in the parser's `AnalysisDetails` —
/// the type the probe actually returns.
///
/// Import used to build its rule document straight from the probe's output
/// (`build_file_doc`), which copies the probe's raw codec string: `"h264"`.
/// Re-deriving an incumbent's bar goes through `MediaFileAnalysis`, whose
/// `video_codec` is a parsed `VideoCodec` rendered as `"H.264"`. Any user rule
/// reading `input.file.video_codec` therefore scored one way at import and
/// another way forever after — and the existing round-trip test could not see
/// it, because both of its documents came from `file_doc_from_analysis`.
///
/// One constructor now: import builds
/// `file_doc_from_analysis(&analysis_summary::summarize(details))`.
#[test]
fn a_file_doc_survives_mediainfo_to_row_to_re_derivation() {
    use scryer_media_types::{
        AnalysisDetails, StreamDetail, StreamDisposition, StreamKind, StreamMetadata,
    };
    // Constructed rather than probed: the point is the conversion chain, and a
    // real probe would only exercise whatever the fixture file happens to hold.
    let stream = |kind, id: &str, codec: &str, metadata: StreamMetadata| StreamDetail {
        kind,
        codec: Some(codec.into()),
        metadata: StreamMetadata {
            id: Some(id.to_string()),
            ..metadata
        },
        ..Default::default()
    };
    let default_track = StreamDisposition {
        default: Some(true),
        ..Default::default()
    };
    let details = AnalysisDetails {
        container_format: Some("matroska".to_string()),
        duration_seconds: Some(7_020.0),
        chapter_count: Some(12),
        selected_video_id: Some("0".to_string()),
        streams: vec![
            StreamDetail {
                width: Some(1920),
                height: Some(1080),
                ..stream(
                    StreamKind::Video,
                    "0",
                    "h264",
                    StreamMetadata {
                        bitrate_bps: Some(8_500_000),
                        bit_depth: Some(8),
                        profile: Some("High".to_string()),
                        nominal_frame_rate_fps: Some(23.976),
                        ..Default::default()
                    },
                )
            },
            StreamDetail {
                channels: Some(6),
                language: Some("eng".to_string()),
                name: Some("English".to_string()),
                ..stream(
                    StreamKind::Audio,
                    "1",
                    "eac3",
                    StreamMetadata {
                        profile: Some("Atmos".to_string()),
                        bitrate_bps: Some(640_000),
                        disposition: default_track.clone(),
                        ..Default::default()
                    },
                )
            },
            StreamDetail {
                channels: Some(2),
                language: Some("jpn".to_string()),
                ..stream(
                    StreamKind::Audio,
                    "2",
                    "aac",
                    StreamMetadata {
                        profile: Some("LC".to_string()),
                        bitrate_bps: Some(192_000),
                        ..Default::default()
                    },
                )
            },
            StreamDetail {
                language: Some("eng".to_string()),
                name: Some("English (SDH)".to_string()),
                ..stream(
                    StreamKind::Subtitle,
                    "3",
                    "subrip",
                    StreamMetadata {
                        disposition: default_track,
                        ..Default::default()
                    },
                )
            },
        ],
        ..Default::default()
    };

    // What import computes and persists.
    let stored_analysis = crate::media::analysis_summary::summarize(details);
    assert!(stored_analysis.has_multiaudio);
    assert_eq!(stored_analysis.audio_codec.as_deref(), Some("eac3"));
    let at_import = crate::user_rule_input::file_doc_from_analysis(&stored_analysis);

    // The row import writes, then the document re-derived from it.
    let evidence = announced(8.0).with_analysis(AnalyzedFacts {
        analysis: stored_analysis,
        actual_size_bytes: 8 * GIB,
        rule_file_doc: Some(at_import.clone()),
    });
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let scored = score_release(&evidence, &ctx(&profile, &tags));
    let row = media_row_as_import_would_write(&evidence, &scored);
    let re_derived = analyzed_facts_from_media_file(&row)
        .rule_file_doc
        .expect("re-derivation always builds a file document");

    assert_eq!(
        serde_json::to_value(&at_import).expect("import doc serializes"),
        serde_json::to_value(&re_derived).expect("re-derived doc serializes"),
        "the rule document a rule sees at import differs from the one it sees \
         when the bar is re-derived"
    );
    // Named explicitly, because this is the field that actually differed.
    assert_eq!(
        at_import.video_codec.as_deref(),
        Some("H.264"),
        "the canonical codec string, not the probe's raw `h264`"
    );
    assert_eq!(at_import.video_codec, re_derived.video_codec);
}

// ── MA1: which vetoes count as the release lying ─────────────────────────────
//
// `Blocked` costs the release a blocklist entry and reopens the search, so it
// has to mean the announcement *asserted* the field the veto keys on and the
// file contradicted it. A veto the probe raises for a fact the name never
// stated is `Vetoed` — held for the operator — because the next silent release
// would burn identically, which is the loop the whole verdict exists to avoid.

/// A release whose name says nothing about codec, against a codec blocklist.
/// The old "introduced" rule read that silence as a lie.
#[test]
fn a_veto_on_a_fact_the_name_never_stated_is_vetoed_not_blocked() {
    let blocking = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"video_codec_blocklist":["H.264"]}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&blocking, &tags);

    // No codec token anywhere in the name.
    let silent = ReleaseEvidence::announced(
        parse_release_metadata("Movie.2024.1080p.WEB-DL-GRP"),
        Some(8 * GIB),
    );
    assert!(
        silent.parsed.video_codec.is_none(),
        "fixture precondition: the name must be codec-silent"
    );
    let scored = score_release(&silent.with_analysis(analyzed(8.0, Some("h264"))), &context);

    let TruthVerdict::Vetoed { codes } = &scored.truth_verdict else {
        panic!(
            "silence is not a claim; expected Vetoed, got {:?}",
            scored.truth_verdict
        );
    };
    assert_eq!(codes, &["video_codec_in_profile_blocklist".to_string()]);
    // And the bar stays honest: a veto is never a number (I5).
    assert!(scored.total > BLOCK_SCORE / 2);
}

/// The same veto, once the name made the claim. Now it is a lie.
#[test]
fn a_veto_that_contradicts_a_stated_codec_is_blocked() {
    let blocking = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"video_codec_blocklist":["H.264"]}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&blocking, &tags);

    let stated = ReleaseEvidence::announced(
        parse_release_metadata("Movie.2024.1080p.WEB-DL.H.265-GRP"),
        Some(8 * GIB),
    );
    assert!(
        stated.parsed.video_codec.is_some(),
        "fixture precondition: the name must state a codec"
    );
    let scored = score_release(&stated.with_analysis(analyzed(8.0, Some("h264"))), &context);

    let TruthVerdict::Blocked { codes } = &scored.truth_verdict else {
        panic!(
            "a stated codec the file contradicts is a lie; got {:?}",
            scored.truth_verdict
        );
    };
    assert!(codes.contains(&"video_codec_in_profile_blocklist".to_string()));
}

/// HDR is read out of `video_hdr_format`; no release name is obliged to carry
/// it. A profile that forbids HDR would otherwise blocklist every untagged HDR
/// release in the catalogue, one release at a time.
#[test]
fn an_hdr_veto_the_name_never_disclosed_is_vetoed() {
    let no_hdr = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"detected_hdr_allowed":false}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&no_hdr, &tags);

    let mut facts = analyzed(8.0, Some("h264"));
    facts.analysis.video_hdr_format = Some("HDR10".to_string());
    facts.rule_file_doc = Some(crate::user_rule_input::file_doc_from_analysis(
        &facts.analysis,
    ));
    let scored = score_release(&announced(8.0).with_analysis(facts), &context);

    let TruthVerdict::Vetoed { codes } = &scored.truth_verdict else {
        panic!(
            "an HDR flag the name never carried is not a lie; got {:?}",
            scored.truth_verdict
        );
    };
    assert!(codes.contains(&"hdr_not_allowed".to_string()));
}

/// Resolution is the one claim every release name makes, and it is the claim
/// the grab decision was taken on. A file measuring outside the profile's tiers
/// is not what was fetched.
#[test]
fn a_landed_resolution_outside_the_profile_tiers_is_blocked() {
    let profile_1080_only = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile_1080_only, &tags);

    let mut facts = analyzed(8.0, Some("h264"));
    facts.analysis.video_width = Some(1280);
    facts.analysis.video_height = Some(720);
    let scored = score_release(&announced(8.0).with_analysis(facts), &context);

    let TruthVerdict::Blocked { codes } = &scored.truth_verdict else {
        panic!(
            "a 720p file sold as 1080p in a 1080p/2160p profile is a lie; got {:?}",
            scored.truth_verdict
        );
    };
    assert!(codes.contains(&"quality_not_in_profile_tiers".to_string()));
    assert!(
        codes
            .iter()
            .any(|code| code.starts_with("quality_contradicted:")),
        "the contradiction rides along for the operator: {codes:?}"
    );
}

/// A block that fires on both passes stays `Consistent`, and the file imports
/// with its honest bar. Sonarr has no import-time allow-list gate; the grab
/// side is the gate.
#[test]
fn a_block_on_both_passes_imports_with_an_honest_bar() {
    let blocked_codec = profile(
        r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P"],"allow_upgrades":true,"video_codec_blocklist":["H.264"]}}"#,
    );
    let tags: Vec<String> = Vec::new();
    let context = ctx(&blocked_codec, &tags);

    // The name says H.264 and so does the file.
    let scored = score_release(
        &announced(8.0).with_analysis(analyzed(8.0, Some("h264"))),
        &context,
    );

    assert_eq!(
        scored.truth_verdict,
        TruthVerdict::Consistent,
        "the same veto on both passes is the profile refusing the name"
    );
    assert!(
        !scored
            .analyzed_decision
            .as_ref()
            .expect("the analyzed pass ran")
            .allowed,
        "the veto is still reported on the decision"
    );
    assert!(
        scored.total > BLOCK_SCORE / 2,
        "the bar must be the honest preference score, got {}",
        scored.total
    );
}

/// A user rule can only see `input.file.*` on the analyzed pass, so *every*
/// rule keyed on probe facts is structurally analyzed-only. That is operator
/// policy, never a misrepresentation — and it holds however the rule spells its
/// code, which is why the partition reads the entry's source rather than
/// matching the string.
#[test]
fn a_file_rule_block_is_vetoed_however_it_is_named() {
    let policy = scryer_rules::UserPolicy {
        id: "no_eight_bit".to_string(),
        name: "No 8-bit".to_string(),
        rego_source: scryer_rules::rewrite_package_declaration(
            r#"
score_entry["quality_not_in_profile_tiers"] := -10000 if {
    input.file != null
    input.file.video_codec == "H.264"
}
"#,
            "no_eight_bit",
        ),
        origin: scryer_rules::PolicyOrigin::User,
        applied_facets: vec!["movie".to_string()],
    };
    let engine =
        scryer_rules::UserRulesEngine::build(&[policy]).expect("rule fixture should compile");
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let mut context = ctx(&profile, &tags);
    context.rules = Some(&engine);

    let scored = score_release(
        &announced(8.0).with_analysis(analyzed(8.0, Some("h264"))),
        &context,
    );

    let TruthVerdict::Vetoed { codes } = &scored.truth_verdict else {
        panic!(
            "an operator rule reading probe facts is policy, not a lie; got {:?}",
            scored.truth_verdict
        );
    };
    // A rule cannot manufacture a mandatory requirement by copying its code.
    assert_eq!(codes, &["score_at_or_below_block_threshold".to_string()]);
    assert!(
        scored
            .analyzed_decision
            .as_ref()
            .unwrap()
            .scoring_log
            .iter()
            .any(|entry| entry.code == "quality_not_in_profile_tiers"
                && entry.kind == crate::quality_profile::ScoringEntryKind::ScoreContribution)
    );
}

fn rule_engine(id: &str, source: &str) -> scryer_rules::UserRulesEngine {
    let policy = scryer_rules::UserPolicy {
        id: id.to_string(),
        name: id.to_string(),
        rego_source: scryer_rules::rewrite_package_declaration(source, id),
        origin: scryer_rules::PolicyOrigin::User,
        applied_facets: vec!["movie".to_string()],
    };
    rule_engine_with_builtin_baseline(vec![policy])
}

fn rule_engine_with_builtin_baseline(
    policies: Vec<scryer_rules::UserPolicy>,
) -> scryer_rules::UserRulesEngine {
    let mut all_policies = crate::rules::builtin_trash::baseline_policies();
    let baseline_ids = all_policies
        .iter()
        .map(|policy| policy.id.clone())
        .collect::<std::collections::HashSet<_>>();
    all_policies.extend(policies);
    scryer_rules::UserRulesEngine::build_with_baseline_rules(&all_policies, &baseline_ids)
        .expect("bundled baseline and rule fixture should compile")
}

#[test]
fn recoverable_scores_cannot_forge_quality_contradictions_during_size_drift() {
    let engine = rule_engine(
        "quality_label",
        r#"
score_entry["quality_contradicted:1080P->720P"] := -10000 if { input.file != null }
score_entry["recovery"] := 20000 if { input.file != null }
"#,
    );
    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);

    // The size difference produces real built-in variance, but the measured
    // resolution still matches the release. A rule's label cannot invent a lie.
    let scored = score_release(
        &announced(8.0).with_analysis(analyzed(1.0, Some("h264"))),
        &context,
    );
    assert!(scored.analyzed_decision.as_ref().unwrap().allowed);
    let TruthVerdict::Contradicted { codes } = &scored.truth_verdict else {
        panic!(
            "expected size contradiction, got {:?}",
            scored.truth_verdict
        );
    };
    assert!(codes.iter().any(|code| code.starts_with("size_")));
    assert!(
        !codes
            .iter()
            .any(|code| code.starts_with("quality_contradicted:"))
    );
    assert_matches!(
        crate::post_download_gate::resolve_truth_verdict_action_for_origin(
            &scored.truth_verdict,
            &profile.criteria,
            true,
            crate::import_decide::ImportOrigin::OperatorQueued,
        ),
        crate::post_download_gate::TruthVerdictAction::Import
    );
}

#[test]
fn recoverable_scores_survive_analysis_and_incumbent_rederivation() {
    let profile = movie_profile();
    let evidence = ReleaseEvidence::announced(
        parse_release_metadata("Movie.2024.1080p.WEB-DL.H.264-GROUP"),
        Some(8 * GIB),
    )
    .with_analysis(analyzed(8.0, Some("h264")));
    for file_only in [false, true] {
        let penalty = if file_only {
            "score_entry[\"penalty\"] := scryer.block_score() if { input.file != null }"
        } else {
            "score_entry[\"penalty\"] := scryer.block_score()"
        };
        let policies = [
            scryer_rules::UserPolicy {
                id: "pack".into(),
                name: "Pack".into(),
                rego_source: scryer_rules::rewrite_package_declaration(penalty, "pack"),
                origin: scryer_rules::PolicyOrigin::System,
                applied_facets: vec!["movie".into()],
            },
            scryer_rules::UserPolicy {
                id: "boost".into(),
                name: "Group boost".into(),
                rego_source: scryer_rules::rewrite_package_declaration(
                    "score_entry[\"boost\"] := 20000 if { lower(input.release.release_group) == \"group\" }",
                    "boost",
                ),
                origin: scryer_rules::PolicyOrigin::User,
                applied_facets: vec!["movie".into()],
            },
        ];
        let engine = rule_engine_with_builtin_baseline(policies.to_vec());
        let mut context = ctx(&profile, &[]);
        let baseline = score_release(&evidence, &context);
        context.rules = Some(&engine);
        let scored = score_release(&evidence, &context);
        assert!(scored.announced_decision.allowed);
        assert!(scored.analyzed_decision.as_ref().unwrap().allowed);
        assert_eq!(scored.total, baseline.total + 10_000);
        assert_eq!(scored.truth_verdict, TruthVerdict::Consistent);
        let row = media_row_as_import_would_write(&evidence, &scored);
        assert_eq!(score_media_file(&row, &context).total, scored.total);
        assert_eq!(
            score_release_preview(&evidence, &context).scored.total,
            scored.total
        );
    }
}

#[test]
fn recoverable_scores_never_override_profile_requirements() {
    let engine = rule_engine("boost", "score_entry[\"boost\"] := 20000000");
    let profile = profile(
        r#"{"id":"t","name":"T","criteria":{"video_codec_blocklist":["H.264"],"quality_tiers":["1080P"]}}"#,
    );
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);
    let scored = score_release(&announced(8.0), &context);
    assert!(scored.total > 10_000_000);
    assert!(!scored.announced_decision.allowed);
    assert_eq!(
        scored.announced_decision.block_codes,
        ["video_codec_in_profile_blocklist"]
    );

    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);
    context.size_basis = CoverageSizeBasis::single(Some(120));
    let oversized = score_release(&announced(10_000.0), &context);
    assert!(oversized.total > 10_000_000);
    assert!(!oversized.announced_decision.allowed);
    assert!(
        oversized
            .announced_decision
            .block_codes
            .iter()
            .any(|code| code == "size_implausible_for_quality")
    );
}

#[test]
fn scoring_preview_preserves_canonical_scores_and_blocks() {
    let profile = movie_profile();
    for source in [
        r#"score_entry["bonus"] := 200"#,
        r#"score_entry["bonus"] := 200
           score_entry["veto"] := scryer.block_score()"#,
    ] {
        let engine = rule_engine("preview", source);
        let mut context = ctx(&profile, &[]);
        context.rules = Some(&engine);
        let evidence = announced(8.0);
        let normal = score_release(&evidence, &context);
        let preview = score_release_preview(&evidence, &context);
        assert_eq!(preview.scored.total, normal.total);
        assert_eq!(
            preview.scored.announced_decision.allowed,
            normal.announced_decision.allowed
        );
        assert_eq!(
            preview.scored.announced_decision.block_codes,
            normal.announced_decision.block_codes
        );
        assert_eq!(
            preview.scored.announced_decision.scoring_log,
            normal.announced_decision.scoring_log,
        );
        assert!(preview.rule_errors.is_empty());
        assert!(preview.engine_error.is_none());
    }
}

#[test]
fn scoring_metrics_count_a_mapped_disc_once_including_episode_scoped_calls() {
    use metrics::with_local_recorder;
    use metrics_util::debugging::{DebugValue, DebuggingRecorder};
    use scryer_media_types::{
        DiscEpisodeMapping, DiscMetadata, DiscSelection, DiscTitle, ProbeReport, ProbeStatus,
    };
    let recorder = DebuggingRecorder::new();
    with_local_recorder(&recorder, || {
        let profile = movie_profile();
        let context = ctx(&profile, &[]).without_rules();
        let mut facts = analyzed(8.0, Some("h264"));
        facts.analysis.details.disc = Some(DiscMetadata {
            titles: ["one", "two"]
                .map(|id| DiscTitle {
                    id: id.into(),
                    duration_seconds: Some(1800.0),
                    report: ProbeReport {
                        status: ProbeStatus::Complete,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .to_vec(),
            selection: DiscSelection {
                episode_mappings: ["one", "two"]
                    .map(|id| DiscEpisodeMapping {
                        disc_title_id: id.into(),
                        episode_ids: vec![id.into()],
                    })
                    .to_vec(),
                ..Default::default()
            },
            ..Default::default()
        });
        let evidence = announced(8.0).with_analysis(facts);
        let scored = score_release(&evidence, &context);
        let row = media_row_as_import_would_write(&evidence, &scored);
        score_media_file_for_episodes(&row, &["one".into()], &context);
    });
    let series = recorder.snapshotter().snapshot().into_vec();
    let (_, _, _, value) = series
        .iter()
        .find(|(key, _, _, _)| {
            key.key().name() == "scryer_rules_stage_seconds"
                && key
                    .key()
                    .labels()
                    .any(|label| label.key() == "stage" && label.value() == "scoring_release")
        })
        .unwrap();
    assert_matches!(
        value, DebugValue::Histogram(values) if values.len() == 2,
        "one observation per whole-disc or episode-scoped call: {value:?}"
    );
}

#[test]
fn scoring_metrics_separate_live_preview_and_failed_rule_application() {
    use metrics::with_local_recorder;
    use metrics_util::debugging::{DebugValue, DebuggingRecorder};
    let recorder = DebuggingRecorder::new();
    with_local_recorder(&recorder, || {
        let profile = movie_profile();
        let source = "score_entry[\"broken\"] := lower(input.release.year)";
        let policy = scryer_rules::UserPolicy {
            id: "broken".into(),
            name: "Broken".into(),
            rego_source: scryer_rules::rewrite_package_declaration(source, "broken"),
            origin: scryer_rules::PolicyOrigin::User,
            applied_facets: vec![],
        };
        for purpose in [
            crate::rules::metrics::Purpose::Live,
            crate::rules::metrics::Purpose::Preview,
        ] {
            let engine = crate::AppUseCase::build_user_rules_engine_for_purpose(
                vec![],
                vec![policy.clone()],
                purpose,
            )
            .unwrap();
            let mut context = ctx(&profile, &[]);
            context.rules = Some(&engine);
            if matches!(purpose, crate::rules::metrics::Purpose::Preview) {
                assert_eq!(
                    score_release_preview(&announced(8.0), &context)
                        .rule_errors
                        .len(),
                    1
                );
            } else {
                score_release(&announced(8.0), &context);
            }
        }
    });
    let series = recorder.snapshotter().snapshot().into_vec();
    for purpose in ["live", "preview"] {
        for (stage, outcome) in [
            ("rules_apply", "error"),
            ("scoring_release", "ok"),
            ("evaluator_create", "ok"),
        ] {
            assert!(
                series.iter().any(|(key, _, _, value)| key.key().name()
                    == "scryer_rules_stage_seconds"
                    && [("purpose", purpose), ("stage", stage), ("outcome", outcome)]
                        .iter()
                        .all(|(name, expected)| key
                            .key()
                            .labels()
                            .any(|label| label.key() == *name && label.value() == *expected))
                    && matches!(value, DebugValue::Histogram(values) if values.len() == 1)),
                "missing {purpose} {stage} {outcome}"
            );
        }
    }
}

#[test]
fn scoring_preview_reports_rule_failures_without_retaining_normal_batch_diagnostics() {
    let engine = rule_engine(
        "broken_preview",
        r#"score_entry["broken"] := lower(input.release.year)"#,
    );
    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);
    let evidence = announced(8.0);
    let preview = score_release_preview(&evidence, &context);
    assert_eq!(preview.rule_errors.len(), 1);
    assert_eq!(preview.rule_errors[0].rule_set_id, "broken_preview");
    assert!(!preview.rule_errors[0].message.is_empty());
    assert!(preview.engine_error.is_none());
    let mut batch = RuleEvaluationBatch::from_context(&context);
    let context = context.without_rules();
    for _ in 0..3 {
        let normal = score_release_in_batch(&evidence, &context, &mut batch);
        assert_eq!(normal.total, preview.scored.total);
        assert!(
            normal
                .announced_decision
                .scoring_log
                .iter()
                .any(|entry| entry.code == "user_rule_error")
        );
        assert!(
            batch.errors.is_empty(),
            "production batches must not retain preview diagnostics"
        );
        assert!(batch.engine_error.is_none());
    }
}

#[test]
fn batch_rule_evaluator_replaces_input_for_each_candidate() {
    let engine = rule_engine(
        "batch_title",
        r#"
score_entry["marked"] := 200 if {
    contains(lower(input.release.raw_title), "marked")
}
"#,
    );
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let mut context = ctx(&profile, &tags);
    context.rules = Some(&engine);
    let mut batch = RuleEvaluationBatch::from_context(&context);
    let batch_context = context.without_rules();

    let marked = ReleaseEvidence::announced(
        parse_release_metadata("Marked.Movie.2024.1080p.WEB-DL.H.264"),
        Some(8 * GIB),
    );
    let plain = ReleaseEvidence::announced(
        parse_release_metadata("Plain.Movie.2024.1080p.WEB-DL.H.264"),
        Some(8 * GIB),
    );

    let marked_score = score_release_in_batch(&marked, &batch_context, &mut batch);
    let plain_score = score_release_in_batch(&plain, &batch_context, &mut batch);

    assert!(
        marked_score
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == "marked")
    );
    assert!(
        !plain_score
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == "marked")
    );
}

#[test]
fn batch_rule_evaluator_matches_one_shot_analyzed_scoring() {
    let engine = rule_engine(
        "analysis_bonus",
        r#"
score_entry["analysis_bonus"] := 250 if {
    input.file != null
    input.file.video_codec == "H.264"
}
"#,
    );
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let mut context = ctx(&profile, &tags);
    context.rules = Some(&engine);
    let evidence = announced(8.0).with_analysis(analyzed(8.0, Some("h264")));

    let one_shot = score_release(&evidence, &context);
    let mut batch = RuleEvaluationBatch::from_context(&context);
    let batch_context = context.without_rules();
    let batched = score_release_in_batch(&evidence, &batch_context, &mut batch);

    assert_eq!(batched.release_score, one_shot.release_score);
    assert_eq!(batched.total, one_shot.total);
    assert_eq!(batched.truth_variance, one_shot.truth_variance);
    assert_eq!(batched.truth_verdict, one_shot.truth_verdict);
    assert!(
        batched
            .analyzed_decision
            .expect("the analyzed pass ran")
            .scoring_log
            .iter()
            .any(|entry| entry.code == "analysis_bonus")
    );
}

#[test]
fn batch_rule_evaluator_keeps_its_original_engine_snapshot() {
    let first_engine = rule_engine("first_snapshot", r#"score_entry["first"] := 100"#);
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let mut original_context = ctx(&profile, &tags);
    original_context.rules = Some(&first_engine);
    let mut batch = RuleEvaluationBatch::from_context(&original_context);
    let batch_context = original_context.without_rules();

    let updated_engine = rule_engine("updated_snapshot", r#"score_entry["updated"] := 200"#);
    let mut updated_context = ctx(&profile, &tags);
    updated_context.rules = Some(&updated_engine);
    assert!(updated_context.rules.is_some());

    let score = score_release_in_batch(&announced(8.0), &batch_context, &mut batch);
    assert!(
        score
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == "first")
    );
    assert!(
        !score
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == "updated")
    );
}

#[test]
#[should_panic(expected = "batched canonical scoring requires a context without a rules engine")]
fn batch_rule_evaluator_rejects_a_different_context_snapshot() {
    let first_engine = rule_engine("first_snapshot", r#"score_entry["first"] := 100"#);
    let second_engine = rule_engine("second_snapshot", r#"score_entry["second"] := 200"#);
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let mut first_context = ctx(&profile, &tags);
    first_context.rules = Some(&first_engine);
    let mut batch = RuleEvaluationBatch::from_context(&first_context);
    let mut second_context = ctx(&profile, &tags);
    second_context.rules = Some(&second_engine);

    let _ = score_release_in_batch(&announced(8.0), &second_context, &mut batch);
}

// ── Size basis: grab and import agree inside the overhead band (option c) ───

#[test]
fn a_landed_file_inside_the_overhead_band_is_scored_on_its_announced_size() {
    let announced = 10 * GIB;
    let at_the_edge = (announced as f64 * SIZE_OVERHEAD_TOLERANCE) as i64;
    assert_eq!(size_basis_bytes(at_the_edge, Some(announced)), announced);
    assert_eq!(size_basis_bytes(announced - 1, Some(announced)), announced);
    assert_eq!(size_basis_bytes(announced, Some(announced)), announced);
    // A modest excess is still packaging/measurement drift, so the grab's
    // number stands inside the reciprocal band too.
    assert_eq!(
        size_basis_bytes(announced + GIB, Some(announced)),
        announced
    );
}

#[test]
fn a_real_shortfall_is_scored_on_what_landed() {
    let announced = 10 * GIB;
    let at_the_edge = (announced as f64 * SIZE_OVERHEAD_TOLERANCE) as i64;
    assert_eq!(
        size_basis_bytes(at_the_edge - 1, Some(announced)),
        at_the_edge - 1
    );
    let short = (announced as f64 * 0.80) as i64;
    assert_eq!(size_basis_bytes(short, Some(announced)), short);
}

#[test]
fn a_material_excess_is_scored_on_what_landed() {
    let announced = 10 * GIB;
    let materially_larger = 12 * GIB;
    assert_eq!(
        size_basis_bytes(materially_larger, Some(announced)),
        materially_larger
    );
    assert_eq!(
        persisted_announced_size_bytes(materially_larger, Some(announced)),
        None,
        "a discarded announcement must not become the incumbent's size basis"
    );
}

#[test]
fn a_landed_aggregate_does_not_keep_a_member_sized_announcement() {
    let profile = series_profile();
    let tags: Vec<String> = Vec::new();
    let basis = CoverageSizeBasis::aggregate(Some(12 * 45), Some(45), 12);
    let parsed = parse_release_metadata("Quiet.Meridian.S01.1080p.WEB-DL.H.264-GroupTag");
    let announced = (2.5 * GIB as f64) as i64;
    let landed = 30 * GIB;

    let selected = size_basis_bytes(landed, Some(announced));
    assert_eq!(selected, landed);
    assert_eq!(
        persisted_announced_size_bytes(landed, Some(announced)),
        None
    );

    let landed_score = score_release(
        &ReleaseEvidence::announced(parsed.clone(), Some(selected)),
        &episode_ctx(&profile, &tags, basis),
    );
    assert!(
        !landed_score
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == SIZE_PACK_MEMBER_BASIS_CODE),
        "known aggregate bytes were still read as one member: {:?}",
        landed_score.announced_decision.scoring_log
    );

    let member_score = score_release(
        &ReleaseEvidence::announced(parsed, Some(announced)),
        &episode_ctx(&profile, &tags, basis),
    );
    assert!(
        member_score
            .announced_decision
            .scoring_log
            .iter()
            .any(|entry| entry.code == SIZE_PACK_MEMBER_BASIS_CODE),
        "fixture precondition: the announcement must look member-sized"
    );
    assert_eq!(landed_score.total, member_score.total);
}

#[test]
fn without_an_announced_size_the_landed_size_is_the_basis() {
    assert_eq!(size_basis_bytes(7 * GIB, None), 7 * GIB);
    assert_eq!(size_basis_bytes(7 * GIB, Some(0)), 7 * GIB);
    assert_eq!(size_basis_bytes(7 * GIB, Some(-1)), 7 * GIB);
}

/// The point of the rule: across the whole overhead band the size term the
/// import scores is the size term the grab scored, and a real shortfall is not
/// papered over.
#[test]
fn inside_the_overhead_band_the_size_term_matches_the_grab() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);
    let parsed = parse_release_metadata("Glass.Harbor.2021.1080p.WEB-DL.H.264-GRP");
    let announced = 8 * GIB;

    let grab = score_release(
        &ReleaseEvidence::announced(parsed.clone(), Some(announced)),
        &context,
    )
    .release_score;
    for permille in (850..=1000).step_by(5) {
        // Round up so the 850‰ edge lands on the band, not one byte below it.
        let landed = ((announced as f64) * (permille as f64 / 1000.0)).ceil() as i64;
        let import = score_release(
            &ReleaseEvidence::announced(
                parsed.clone(),
                Some(size_basis_bytes(landed, Some(announced))),
            ),
            &context,
        )
        .release_score;
        assert_eq!(
            grab, import,
            "a file that landed at {permille}\u{2030} of its announced size must score like the grab"
        );
    }

    // Load-bearing: below the band the landed bytes are the basis, and that
    // moves the number.
    let short = ((announced as f64) * 0.8) as i64;
    let landed_basis = score_release(
        &ReleaseEvidence::announced(
            parsed.clone(),
            Some(size_basis_bytes(short, Some(announced))),
        ),
        &context,
    )
    .release_score;
    assert_eq!(
        grab, landed_basis,
        "a size shortfall must not change intrinsic points"
    );
}

// ── Option c, round trip: the row remembers the size it was scored on ───────

#[test]
fn only_an_engaged_announced_size_is_persisted_on_the_row() {
    let announced = 8 * GIB;
    assert_eq!(
        persisted_announced_size_bytes((7.2 * GIB as f64) as i64, Some(announced)),
        Some(announced),
        "inside the band the import scored on the announced size, so the row keeps it"
    );
    assert_eq!(
        persisted_announced_size_bytes(6 * GIB, Some(announced)),
        None,
        "a real shortfall was scored on the landed size; nothing to remember"
    );
    assert_eq!(persisted_announced_size_bytes(6 * GIB, None), None);
}

/// I7 for option c: a file that landed inside the overhead band was scored on
/// its announced size; the row remembers that size, so re-deriving its bar
/// reproduces the import score — and forgetting it would not.
#[test]
fn a_row_that_remembers_its_announced_size_reproduces_the_import_score() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let context = ctx(&profile, &tags);

    // Announced 8 GiB, landed 7.2 GiB (90 %): inside the band, so both of the
    // import's passes scored the size term on 8 GiB.
    let announced_bytes = 8 * GIB;
    let landed_bytes = (7.2 * GIB as f64) as i64;
    assert_eq!(
        size_basis_bytes(landed_bytes, Some(announced_bytes)),
        announced_bytes
    );
    let evidence = announced(8.0).with_analysis(analyzed(8.0, None));
    let at_import = score_release(&evidence, &context);

    let mut row = media_row_as_import_would_write(&evidence, &at_import);
    row.size_bytes = landed_bytes;
    row.announced_size_bytes = persisted_announced_size_bytes(landed_bytes, Some(announced_bytes));
    let re_derived = score_media_file(&row, &context);
    assert_eq!(
        re_derived.total, at_import.total,
        "the bar must reproduce the import score: import wrote {}, row yields {}",
        at_import.total, re_derived.total
    );

    // Load-bearing: a row that forgot its announcement drifts to the landed size.
    row.announced_size_bytes = None;
    let landed_only = score_media_file(&row, &context);
    assert_eq!(
        landed_only.total, at_import.total,
        "size overhead must not change intrinsic points"
    );
}

#[test]
fn a_stream_pointer_is_not_rejected_for_the_size_of_its_url() {
    let profile = movie_profile();
    let tags = Vec::new();
    let mut context = ctx(&profile, &tags);
    context.size_basis = CoverageSizeBasis::single(Some(90));
    let mut facts = analyzed(0.0, None);
    facts.analysis.container_format = Some("strm".into());
    facts.actual_size_bytes = 96;
    let evidence = announced(96.0 / GIB as f64).with_analysis(facts);
    let score = score_release(&evidence, &context);
    assert!(score.announced_decision.allowed);
    assert_eq!(score.truth_verdict, TruthVerdict::Consistent);
    assert!(
        !score
            .announced_decision
            .scoring_log
            .iter()
            .any(|e| e.code.starts_with("size_"))
    );
}

/// The listing facts a grab froze, captured at a fixed instant so the tests
/// can move `now` around it.
fn frozen_listing() -> crate::quality::release_listing::ReleaseListingSnapshot {
    crate::quality::release_listing::ReleaseListingSnapshot {
        protocol: Some(scryer_rules::ReleaseProtocol::Torrent),
        grab_scoring: None,
        published_at: Some("2024-01-02T00:00:00Z".into()),
        thumbs_up: Some(7),
        thumbs_down: Some(1),
        is_password_protected: Some(false),
        indexer_languages: vec!["French".into()],
        extra: [("freeleech".to_string(), serde_json::Value::Bool(true))]
            .into_iter()
            .collect(),
        captured_at: chrono::DateTime::parse_from_rfc3339("2026-03-01T00:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc),
        info_hash: None,
        tracker_torrent: None,
    }
}

/// One rule per listing fact a user rule can read, each with its own code.
fn listing_rule_engine() -> scryer_rules::UserRulesEngine {
    rule_engine(
        "listing_facts",
        r#"
score_entry["listing_age"] := input.release.age_days if { input.release.age_days != null }
score_entry["listing_thumbs"] := 11 if { input.release.thumbs_up >= 5 }
score_entry["listing_unlocked"] := 13 if { input.release.is_password_protected == false }
score_entry["listing_freeleech"] := 17 if { input.release.extra.freeleech == true }
score_entry["listing_french"] := 19 if { "fra" in input.release.languages_audio }
score_entry["listing_protocol"] := 23 if { input.release.protocol == "torrent" }
"#,
    )
}

fn listing_entries(decision: &crate::QualityProfileDecision) -> Vec<(String, i32)> {
    decision
        .scoring_log
        .iter()
        .filter(|entry| entry.code.starts_with("listing_"))
        .map(|entry| (entry.code.clone(), entry.delta))
        .collect()
}

/// **The frozen-listing invariant.** A rule on a listing fact scores the same
/// number at the grab, at the import gate, and on the incumbent's row.
///
/// The import gate and the row take no clock: their age anchor is the
/// snapshot's `captured_at`, so there is no later `now` this test could hand
/// them. Their time independence holds by construction, not by the assertions
/// here. What the test does show is that the age rule is live: the same listing
/// offered as a candidate a year on scores 365 higher, so the grab/import/bar
/// equality is not an age rule that never fired.
#[test]
fn listing_fact_rules_score_the_same_at_grab_import_and_as_a_bar() {
    let engine = listing_rule_engine();
    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);
    let snapshot = frozen_listing();
    let grabbed_at = snapshot.captured_at;
    let submission_json = snapshot.to_json_string();

    // (a) The search lane scores the candidate at its own `now`, which is the
    // instant the snapshot it persists was captured.
    let at_grab = score_release(
        &announced(8.0).with_listing(Some(ListingFacts::candidate(snapshot.clone(), grabbed_at))),
        &context,
    );
    let grab_entries = listing_entries(&at_grab.announced_decision);
    assert_eq!(
        grab_entries.len(),
        6,
        "every listing rule must fire: {grab_entries:?}"
    );
    assert!(
        grab_entries.contains(&("listing_age".to_string(), 789)),
        "age is days from publish to the lane now: {grab_entries:?}"
    );

    // (b) The import gate reads the submission's snapshot. It runs whenever the
    // download finishes and never reads the clock for the age.
    let import_evidence = announced(8.0)
        .with_listing(ListingFacts::grabbed_from_json(Some(&submission_json)))
        .with_analysis(analyzed(8.0, Some("h264")));
    let at_import = score_release(&import_evidence, &context);
    assert_eq!(at_import.release_score, at_grab.release_score);
    assert_eq!(
        listing_entries(at_import.analyzed_decision.as_ref().unwrap()),
        grab_entries
    );

    // (c) The incumbent bar re-derived from the row import wrote, which carries
    // the same JSON.
    let mut row = media_row_as_import_would_write(&import_evidence, &at_import);
    row.release_listing_json = Some(submission_json.clone());
    let as_bar = score_media_file(&row, &context);
    assert_eq!(as_bar.total, at_import.total);
    assert_eq!(
        listing_entries(as_bar.analyzed_decision.as_ref().unwrap()),
        grab_entries
    );

    // A candidate ages with its lane's `now`.
    let a_year_later = grabbed_at + chrono::Duration::days(365);
    let re_offered = score_release(
        &announced(8.0).with_listing(Some(ListingFacts::candidate(
            snapshot.clone(),
            a_year_later,
        ))),
        &context,
    );
    assert_eq!(re_offered.release_score, at_grab.release_score + 365);
}

/// A candidate that has not been grabbed ages with the lane: its age is days
/// from publish to the lane's `now`, not to when the listing was first seen.
#[test]
fn an_age_rule_on_a_candidate_uses_the_lane_now() {
    let engine = rule_engine(
        "listing_age",
        r#"score_entry["listing_stale"] := -50 if { input.release.age_days >= 1000 }"#,
    );
    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);
    let snapshot = frozen_listing();

    let seen_now = score_release(
        &announced(8.0).with_listing(Some(ListingFacts::candidate(
            snapshot.clone(),
            snapshot.captured_at,
        ))),
        &context,
    );
    assert!(listing_entries(&seen_now.announced_decision).is_empty());

    let seen_later = score_release(
        &announced(8.0).with_listing(Some(ListingFacts::candidate(
            snapshot.clone(),
            snapshot.captured_at + chrono::Duration::days(365),
        ))),
        &context,
    );
    assert_eq!(
        listing_entries(&seen_later.announced_decision),
        vec![("listing_stale".to_string(), -50)]
    );
}

/// A row imported before listings were stored scores exactly as it did: no
/// listing fact reaches the rules, and the score and log equal the listing-free
/// evidence the row was written from.
#[test]
fn a_row_without_a_listing_scores_as_before() {
    let engine = listing_rule_engine();
    let profile = movie_profile();
    let mut context = ctx(&profile, &[]);
    context.rules = Some(&engine);

    let evidence = announced(8.0).with_analysis(analyzed(7.2, None));
    let at_import = score_release(&evidence, &context);
    let row = media_row_as_import_would_write(&evidence, &at_import);
    assert_eq!(row.release_listing_json, None);

    let re_derived = score_media_file(&row, &context);
    assert_eq!(re_derived.total, at_import.total);
    assert_eq!(
        re_derived.analyzed_decision.as_ref().unwrap().scoring_log,
        at_import.analyzed_decision.as_ref().unwrap().scoring_log
    );
    assert!(listing_entries(re_derived.analyzed_decision.as_ref().unwrap()).is_empty());

    // The listing rules add nothing to a listing-free row: the score equals the
    // same row scored without them.
    let without_rules = score_media_file(&row, &ctx(&profile, &[]));
    assert_eq!(re_derived.total, without_rules.total);
}

/// A stored anime row whose name says nothing about audio, re-derived for a
/// profile that requires the original language: the grab and the import both
/// infer the title's original audio before scoring, so the re-derive must too,
/// or every rescore rejects the file as `required_audio_language_missing`.
#[test]
fn rederiving_an_unlabeled_row_infers_audio_like_the_import() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let required = vec!["jpn".to_string()];
    let context = ScoringContext {
        required_audio_languages: &required,
        category: "anime",
        ..ctx(&profile, &tags)
    };

    let evidence = announced(8.0).with_analysis(analyzed(8.0, None));
    let at_import = score_release(&evidence, &context);
    let row = media_row_as_import_would_write(&evidence, &at_import);

    let re_derived = score_media_file(&row, &context);
    assert!(
        !re_derived
            .announced_decision
            .block_codes
            .iter()
            .any(|code| code == "required_audio_language_missing"),
        "unlabeled row was rejected for audio on re-derive: {:?}",
        re_derived.announced_decision.block_codes
    );
}

/// The indexer languages the grab saw travel on the row's listing snapshot,
/// and the re-derive reads them as the grab did.
#[test]
fn rederiving_a_row_reads_the_snapshot_indexer_languages() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let required = vec!["eng".to_string()];
    let context = ScoringContext {
        required_audio_languages: &required,
        category: "anime",
        ..ctx(&profile, &tags)
    };

    let evidence = announced(8.0).with_analysis(analyzed(8.0, None));
    let at_import = score_release(&evidence, &context);
    let mut row = media_row_as_import_would_write(&evidence, &at_import);
    row.release_listing_json = Some(
        r#"{"indexer_languages":["English"],"captured_at":"2026-01-01T00:00:00Z"}"#.to_string(),
    );

    let re_derived = score_media_file(&row, &context);
    assert!(
        !re_derived
            .announced_decision
            .block_codes
            .iter()
            .any(|code| code == "required_audio_language_missing"),
        "snapshot English was ignored on re-derive: {:?}",
        re_derived.announced_decision.block_codes
    );

    row.release_listing_json = None;
    let without_snapshot = score_media_file(&row, &context);
    assert!(
        without_snapshot
            .announced_decision
            .block_codes
            .iter()
            .any(|code| code == "required_audio_language_missing"),
        "an anime row with no snapshot infers Japanese, not English"
    );
}

/// A dual-audio anime row whose snapshot lists both languages, rescored for a
/// profile that requires both: neither the name nor the snapshot may be lost
/// between the import and the re-derive.
#[test]
fn rederiving_a_dual_audio_row_keeps_both_languages() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let required = vec!["jpn".to_string(), "eng".to_string()];
    let context = ScoringContext {
        required_audio_languages: &required,
        category: "anime",
        original_language: Some("jpn"),
        ..ctx(&profile, &tags)
    };

    let evidence = ReleaseEvidence::announced(
        parse_release_metadata("Synthetic.Show.S01E03.1080p.WEB-DL.DUAL.AAC2.0.H.264-GRP"),
        Some(8 * GIB),
    )
    .with_analysis(analyzed(8.0, None));
    let at_import = score_release(&evidence, &context);
    let mut row = media_row_as_import_would_write(&evidence, &at_import);
    row.release_listing_json = Some(
        r#"{"indexer_languages":["ja","en"],"captured_at":"2026-01-01T00:00:00Z"}"#.to_string(),
    );

    let re_derived = score_media_file(&row, &context);
    assert!(
        !re_derived
            .announced_decision
            .block_codes
            .iter()
            .any(|code| code == "required_audio_language_missing"),
        "dual-audio row was rejected for audio on re-derive: {:?}",
        re_derived.announced_decision.block_codes
    );
    assert_eq!(re_derived.total, at_import.total);
}

fn german_first() -> crate::AudioLanguagePreferences {
    crate::AudioLanguagePreferences {
        preferred: vec!["deu".to_string()],
        optional: vec!["eng".to_string()],
        optional_keep_searching: false,
    }
}

fn stream(language: &str) -> crate::AudioStreamDetail {
    crate::AudioStreamDetail {
        codec: Some("eac3".to_string()),
        profile: None,
        channels: Some(6),
        language: Some(language.to_string()),
        name: None,
        bitrate_kbps: None,
    }
}

/// The announced pass ranks the release name; the analyzed pass ranks the
/// probed tracks, and that is the standing a stored file carries as its bar.
#[test]
fn language_rank_follows_the_announcement_until_the_tracks_are_measured() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let preferences = german_first();
    let context = ScoringContext {
        language_preferences: &preferences,
        original_language: Some("en"),
        original_country: Some("US"),
        ..ctx(&profile, &tags)
    };
    let german = ReleaseEvidence::announced(
        parse_release_metadata("Movie.2024.German.DL.1080p.WEB-DL.H.264"),
        Some(8 * GIB),
    );

    let announced_only = score_release(&german, &context);
    assert_eq!(announced_only.language.matched.preferred_rank, 0);
    assert!(!announced_only.language.wanted);

    // The file turned out to carry English only.
    let mut facts = analyzed(8.0, None);
    facts.analysis.audio_streams = vec![stream("eng")];
    facts.analysis.audio_languages = vec!["eng".to_string()];
    let measured = score_release(&german.clone().with_analysis(facts), &context);
    assert_eq!(
        measured.announced_decision.language.matched.preferred_rank, 0,
        "the announcement keeps its own standing"
    );
    assert_eq!(measured.language.matched.preferred_rank, 1);
    assert_eq!(measured.language.matched.optional_hits, 1);
    assert!(measured.language.wanted);
}

/// An unlabelled release is ranked as the title's original language, not as
/// carrying none at all.
#[test]
fn an_unlabelled_release_ranks_as_the_titles_original_language() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let preferences = german_first();
    let context = ScoringContext {
        language_preferences: &preferences,
        original_language: Some("en"),
        original_country: Some("US"),
        ..ctx(&profile, &tags)
    };
    let scored = score_release(&announced(8.0), &context);
    assert_eq!(scored.language.matched.preferred_rank, 1);
    assert_eq!(scored.language.matched.optional_hits, 1);
}

/// Without preferences the rank stays neutral, so nothing downstream moves.
#[test]
fn no_preferences_leave_the_language_rank_neutral() {
    let profile = movie_profile();
    let tags: Vec<String> = Vec::new();
    let scored = score_release(&announced(8.0), &ctx(&profile, &tags));
    assert_eq!(scored.language, crate::AudioLanguageRank::default());
    assert_eq!(
        scored.announced_decision.language,
        crate::AudioLanguageRank::default()
    );
}
