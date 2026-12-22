use chrono::NaiveDate;

use crate::enrichment::{enrich_candidate, project_final_metadata};
use crate::{
    AudioCodec, ContextAlias, ContextEpisode, ContextFacetHint, ContextTitle,
    ContextTitleMatchKind, ExternalIdSource, ParseDisposition, ParseFamily,
    ParsedEpisodeReleaseType, ReleaseParseContext, ReleaseSource, StreamingService, TokenRole,
    VideoCodec, analyze_release_against_targets, analyze_release_for_target,
};
use std::assert_matches;

#[test]
fn separated_explicit_episode_marker_keeps_the_preceding_season() {
    for facet in [
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
        ContextFacetHint::Unknown,
    ] {
        let target = context(facet, "Zarvik");
        for (marker, season, episodes) in [
            ("S01.E16", 1, vec![16]),
            ("S02.E03", 2, vec![3]),
            ("S02.E03E04", 2, vec![3, 4]),
        ] {
            let raw = format!("Zarvik.{marker}.2026.WEB-DL.1080p.GRP.mkv");
            let parsed = crate::best_parse_for_target(&raw, &target);
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(season), "{raw}: {episode:?}");
            assert_eq!(episode.episode_numbers, episodes, "{raw}: {episode:?}");
            assert!(!episode.full_season, "{raw}: {episode:?}");
        }
    }
}

#[test]
fn numeric_episode_titles_do_not_extend_standard_ranges() {
    for facet in [
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
        ContextFacetHint::Unknown,
    ] {
        let target = context(facet, "Show A");
        for (marker, season, expected) in [
            ("S13E01 - 13", 13, 1),
            ("S13E02 - 113 AM", 13, 2),
            ("S01E05 - 12 Angry Men", 1, 5),
            ("S01E05 - 24 Hours", 1, 5),
            ("S01E10 - 11", 1, 10),
            ("S01E05 - 6", 1, 5),
            ("S01E05 - 3", 1, 5),
            ("S01E05 - 5 Years Later", 1, 5),
            ("S01E01 - 03", 1, 1),
            ("S01E08 - 09", 1, 8),
            ("S01E01 \u{2013} 13", 1, 1),
            ("S01E01- 13", 1, 1),
            ("S01E01\u{2013} 13", 1, 1),
            ("S01E01-- 13", 1, 1),
            ("S02E01 - 083", 2, 1),
            ("S03E05 - 049 - Title", 3, 5),
        ] {
            for suffix in ["", " [WEBDL-1080p][EAC3 5.1][h264]-Grp.mkv"] {
                let raw = format!("Show A (2011) - {marker}{suffix}");
                let parsed = crate::best_parse_for_target(&raw, &target);
                let episode = parsed.episode.expect(&raw);
                assert_eq!(episode.season, Some(season), "{raw}");
                assert_eq!(episode.episode_numbers, vec![expected], "{raw}");
                assert!(!episode.full_season, "{raw}");
            }
        }
    }
}

#[test]
fn explicit_standard_ranges_preserve_members_before_episode_titles() {
    for facet in [
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
        ContextFacetHint::Unknown,
    ] {
        let target = context(facet, "Show A");
        for marker in [
            "S01E01-03",
            "S01E01\u{2013}03",
            "S01E01\u{2014}03",
            "S01E01\u{2212}03",
            "S01E01~03",
            "S01E01\u{ff5e}03",
            "S01E01-E03",
            "S01E01-S01E03",
            "S01E01 - E03",
            "S01E01-02-03",
            "S01E01E02E03",
        ] {
            for suffix in ["", " - Title", " - 13", " - 083 - Title"] {
                let raw = format!("Show A (2011) - {marker}{suffix} [WEBDL-1080p]-Grp.mkv");
                let parsed = crate::best_parse_for_target(&raw, &target);
                let episode = parsed.episode.expect(&raw);
                assert_eq!(episode.season, Some(1), "{raw}");
                assert_eq!(episode.episode_numbers, vec![1, 2, 3], "{raw}");
            }
        }
    }
}

#[test]
fn multi_season_scope_keeps_a_spaced_episode_range() {
    for facet in [
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
        ContextFacetHint::Unknown,
    ] {
        let raw = "Show A S01-S03 E01 - 10 1080p";
        let parsed = crate::best_parse_for_target(raw, &context(facet, "Show A"));
        let episode = parsed.episode.expect(raw);
        assert!(episode.is_multi_season, "{raw}");
        assert_eq!(episode.season_numbers, vec![1, 2, 3], "{raw}");
        assert_eq!(episode.season, None, "{raw}");
        assert_eq!(
            episode.absolute_episode_numbers,
            (1..=10).collect::<Vec<_>>(),
            "{raw}"
        );
        assert!(!episode.full_season, "{raw}");
        assert_eq!(parsed.release_group, None, "{raw}");
    }
}

#[test]
fn fused_and_explicit_ranges_survive_following_segments() {
    for (raw, expected) in [
        (
            "Show A - S01E01-14 - 1080p WEB H.264 -GRP (SVC)",
            (1..=14).collect::<Vec<_>>(),
        ),
        (
            "[Grp] Show A (2024) - S01E01-12 - 001-012 - Season 1 - [Batch]",
            (1..=12).collect(),
        ),
        ("Show-A-[E01-E02-E03]-[1280x720p]", vec![1, 2, 3]),
        ("[Grp] Show A E01-02 - Some Title [1080p]", vec![1, 2]),
    ] {
        let parsed =
            crate::best_parse_for_target(raw, &context(ContextFacetHint::Series, "Show A"));
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, Some(1), "{raw}");
        assert_eq!(episode.episode_numbers, expected, "{raw}");
        assert!(!episode.full_season, "{raw}");
        assert!(!episode.is_multi_season, "{raw}");
    }
}

#[test]
fn spaced_bare_range_end_keeps_the_first_episode_but_is_ambiguous() {
    for (raw, season) in [
        ("Show A S01E01 - 12 [Batch] [1080p]", 1),
        ("[Grp] Show A (S01E01 - 12) [1080p]", 1),
        ("Show A S01E01 - 03 [1080p]", 1),
        ("Show A S01E01 - 03.mkv", 1),
        ("Show A S01E01 - 03 1080p WEB-DL x264-GRP", 1),
        (
            "Show A (2011) - S13E01 - 13 [WEBDL-1080p][EAC3 5.1][h264]-Grp.mkv",
            13,
        ),
        ("Show A (2011) - S13E01 - 13 [WEBDL-1080p].mkv", 13),
        ("Show A 1x01 - 03 1080p", 1),
    ] {
        let target = context(ContextFacetHint::Series, "Show A");
        let analysis = analyze_release_for_target(raw, &target);
        assert_eq!(analysis.disposition, ParseDisposition::Ambiguous, "{raw}");
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, Some(season), "{raw}");
        assert_eq!(episode.episode_numbers, vec![1], "{raw}");
    }
}

#[test]
fn episode_titles_and_absolute_slots_after_an_episode_stay_confident() {
    for suffix in ["", " [WEBDL-1080p]-Grp.mkv"] {
        for (marker, season, expected) in [
            ("S01E05 - 12 Angry Men", 1, 5),
            ("S01E05 - 5 Years Later", 1, 5),
            ("S02E01 - 083 - Title", 2, 1),
            ("S01E05 - 3", 1, 5),
            ("S01E01 - Title", 1, 1),
        ] {
            let raw = format!("Show A (2011) - {marker}{suffix}");
            let target = context(ContextFacetHint::Series, "Show A");
            let analysis = analyze_release_for_target(&raw, &target);
            assert_eq!(analysis.disposition, ParseDisposition::Parsed, "{raw}");
            let parsed = crate::best_parse_for_target(&raw, &target);
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(season), "{raw}");
            assert_eq!(episode.episode_numbers, vec![expected], "{raw}");
        }
    }
    let raw = "Show A S01-S03 E01 - 10 1080p";
    let analysis = analyze_release_for_target(raw, &context(ContextFacetHint::Series, "Show A"));
    assert_eq!(analysis.disposition, ParseDisposition::Parsed, "{raw}");
}

#[test]
fn parenthetical_qualifiers_do_not_create_independent_title_identities() {
    for (name, full_title) in [
        ("The Office (US)", "THE OFFICE US"),
        ("The Office (UK)", "THE OFFICE UK"),
        ("The Office (us)", "THE OFFICE US"),
        (
            "Love (ft. Marriage and Divorce)",
            "LOVE FT MARRIAGE AND DIVORCE",
        ),
        (
            "Love (Featuring Marriage and Divorce)",
            "LOVE FEATURING MARRIAGE AND DIVORCE",
        ),
    ] {
        for marker in ["S01E12", "(Season 01)"] {
            let raw = format!("{name} {marker} [1080p]");
            let parsed =
                crate::best_parse_for_target(&raw, &context(ContextFacetHint::Unknown, ""));
            assert_eq!(parsed.normalized_title_variants, vec![full_title], "{raw}");
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(1), "{raw}");
            assert_eq!(episode.full_season, marker == "(Season 01)", "{raw}");
        }
    }
}

#[test]
fn compact_episode_ranges_before_hyphenated_metadata_are_not_absolute_slots() {
    for facet in [
        ContextFacetHint::Unknown,
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
    ] {
        let target = context(facet, "Example Show");
        for raw in [
            "Example Show - S1E1-13 - 2026 WEBDL 2160p",
            "Example Show.S01E01-13-2026.1080p.WEB-DL",
            "Example Show S01E01-13 - Complete [1080p]",
            "Example Show S01E01-02-03-04-05-06-07-08-09-10-11-12-13 [1080p]",
        ] {
            let parsed = crate::best_parse_for_target(raw, &target);
            let episode = parsed.episode.expect(raw);
            assert_eq!(episode.season, Some(1), "{raw}");
            assert_eq!(
                episode.episode_numbers,
                (1..=13).collect::<Vec<_>>(),
                "{raw}"
            );
        }
        for (raw, season, last) in [
            ("Example Show (2018) - S02E01-34 - 1080p WEB H.264", 2, 34),
            (
                "[Grp] Example Show (2024) - S01E01-12 - 001-012 - Season 1 - [Batch][1080p]",
                1,
                12,
            ),
        ] {
            let parsed = crate::best_parse_for_target(raw, &target);
            let episode = parsed.episode.expect(raw);
            assert_eq!(episode.season, Some(season), "{raw}");
            assert_eq!(
                episode.episode_numbers,
                (1..=last).collect::<Vec<_>>(),
                "{raw}"
            );
        }
        for raw in [
            "Example Show (1997) - S02E01 - 083 - Episode Title [1080p]",
            "Example Show S01E01 - 2026 - Episode Title [1080p]",
        ] {
            let parsed = crate::best_parse_for_target(raw, &target);
            assert_eq!(parsed.episode.expect(raw).episode_numbers, vec![1], "{raw}");
        }
    }
}

#[test]
fn four_digit_episode_ranges_preserve_coverage_without_consuming_trailing_years() {
    for facet in [
        ContextFacetHint::Unknown,
        ContextFacetHint::Anime,
        ContextFacetHint::Series,
    ] {
        let target = context(facet, "Voyage");
        for (marker, expected) in [
            ("S01E998-999", vec![998, 999]),
            ("S01E999-1001", vec![999, 1000, 1001]),
            ("S01E1000-1002", vec![1000, 1001, 1002]),
            ("S01E1000-E1002", vec![1000, 1001, 1002]),
            ("S01E1000-S01E1002", vec![1000, 1001, 1002]),
            ("S01E1999-2001", vec![1999, 2000, 2001]),
            ("S01E01-2026", vec![1]),
            ("S01E01-1999", vec![1]),
        ] {
            let raw = format!("Voyage.{marker}.1080p.WEB-DL");
            let parsed = crate::best_parse_for_target(&raw, &target);
            assert_eq!(parsed.normalized_title, "VOYAGE", "{raw}");
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(1), "{raw}");
            assert_eq!(episode.episode_numbers, expected, "{raw}");
            assert!(!episode.full_season, "{raw}");
        }
    }
}

#[test]
fn parenthetical_dual_names_produce_context_free_title_variants() {
    for (name, primary, expected) in [
        (
            "Lantern Verge (Touka no Sora)",
            "LANTERN VERGE",
            "TOUKA NO SORA",
        ),
        (
            "Lantern Verge (Lantern Verge)",
            "LANTERN VERGE",
            "LANTERN VERGE",
        ),
        (
            "Erased (Boku dake ga Inai Machi)",
            "ERASED",
            "BOKU DAKE GA INAI MACHI",
        ),
        ("Beautiful World (Sekai)", "BEAUTIFUL WORLD", "SEKAI"),
    ] {
        for marker in ["- S01E12", "(Season 01)"] {
            let raw = format!(
                "[Judas] {name} {marker} [1080p][HEVC x265 10bit][Dual-Audio][Multi-Subs] (Batch)"
            );
            let parsed =
                crate::best_parse_for_target(&raw, &context(ContextFacetHint::Unknown, ""));
            for title in [primary, expected] {
                assert!(
                    parsed
                        .normalized_title_variants
                        .iter()
                        .any(|variant| variant == title),
                    "missing {title}: {raw}: {:?}",
                    parsed.normalized_title_variants
                );
            }
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(1), "{raw}");
            assert_eq!(episode.full_season, marker == "(Season 01)", "{raw}");
        }
    }
}

#[test]
fn parenthetical_title_variants_exclude_years_metadata_and_partial_names() {
    for (raw, excluded) in [
        ("Lantern Verge (2016) S01E12 1080p", "2016"),
        (
            "Lantern Verge S01E12 [1080p] (Touka no Sora)",
            "TOUKA NO SORA",
        ),
        (
            "Lantern Verge (Touka no Sora) Beyond Tomorrow S01E12 [1080p]",
            "TOUKA NO SORA",
        ),
        ("Lantern Verge (1080p WEB-DL) S01E12", "WEB DL"),
    ] {
        let parsed = crate::best_parse_for_target(raw, &context(ContextFacetHint::Unknown, ""));
        assert!(
            !parsed
                .normalized_title_variants
                .iter()
                .any(|variant| variant == excluded),
            "{raw}: {:?}",
            parsed.normalized_title_variants
        );
    }
}

#[test]
fn slash_separated_anime_titles_keep_standard_episode_title_evidence() {
    let mut target = context(ContextFacetHint::Anime, "Battle Through the Heavens");
    target.aliases = vec![
        ContextAlias {
            season: None,
            name: "斗破苍穹".into(),
        },
        ContextAlias {
            season: None,
            name: "Doupo Cangqiong".into(),
        },
    ];
    let raw =
        "[Shridhuu][1080p HBR] Battle Through the Heavens / 斗破苍穹 / Doupo Cangqiong - S05E215";
    let analysis = analyze_release_for_target(raw, &target);
    let candidate = analysis.best_candidate().expect("candidate");
    assert_eq!(
        candidate.projected.normalized_title, "BATTLE THROUGH THE HEAVENS",
        "{candidate:?}"
    );
    assert!(!candidate.zones.title_zones.is_empty(), "{candidate:?}");
    assert_eq!(candidate.context_title_matches.len(), 3, "{candidate:?}");
}

#[test]
fn standard_episode_revision_suffix_preserves_episode_coordinates() {
    for facet in [ContextFacetHint::Anime, ContextFacetHint::Series] {
        let target = context(facet, "Hero Academy");
        for (marker, version) in [
            ("S07E12v1", 1),
            ("S07E12v2", 2),
            ("S07E12v3", 3),
            ("S07E12V10", 10),
            ("7x12v2", 2),
        ] {
            let raw = format!(
                "Hero Academy (2016) - {marker} - Episode Name [Bluray-1080p][Opus 2.0][Dual Audio][AV1]-Group"
            );
            let parsed = crate::best_parse_for_target(&raw, &target);
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(7), "{raw}");
            assert_eq!(episode.episode_numbers, vec![12], "{raw}");
            assert_eq!(parsed.anime_version, Some(version), "{raw}");
            assert_eq!(parsed.is_proper_upload, version > 1, "{raw}");
            assert_eq!(
                parsed.revision,
                i32::try_from(version).unwrap() - 1,
                "{raw}"
            );
        }
    }
}

#[test]
fn episode_revision_ranges_preserve_all_members() {
    for facet in [ContextFacetHint::Anime, ContextFacetHint::Series] {
        let target = context(facet, "Hero Academy");
        for (marker, season, members) in [
            ("S07E12-E14v3", 7, vec![12, 13, 14]),
            ("S07E12E13v3", 7, vec![12, 13]),
            ("S07E12-S07E14v3", 7, vec![12, 13, 14]),
            ("7x12-14v3", 7, vec![12, 13, 14]),
            ("E12v3", 1, vec![12]),
        ] {
            let raw = format!("Hero Academy {marker} 1080p WEB-DL-GRP");
            let parsed = crate::best_parse_for_target(&raw, &target);
            let episode = parsed.episode.expect(&raw);
            assert_eq!(episode.season, Some(season), "{raw}");
            assert_eq!(episode.episode_numbers, members, "{raw}");
            assert!(!episode.full_season, "{raw}");
            assert_eq!(parsed.anime_version, Some(3), "{raw}");
        }
    }
}

#[test]
fn episode_revision_rejects_malformed_suffixes_and_dimensions() {
    let target = context(ContextFacetHint::Series, "Hero Academy");
    for marker in [
        "S07E12v",
        "S07E12vTwo",
        "S07E12v2extra",
        "S07E12v2v3",
        "S07E12v0",
        "S07E12v4294967296",
        "1920x1080v2",
        "3840x2160v3",
    ] {
        let raw = format!("Hero Academy {marker} WEB-DL-GRP");
        let parsed = crate::best_parse_for_target(&raw, &target);
        assert!(parsed.episode.is_none(), "{raw}: {:?}", parsed.episode);
    }
}

#[test]
fn episode_revision_does_not_consume_title_or_group_tokens() {
    for facet in [
        ContextFacetHint::Anime,
        ContextFacetHint::Series,
        ContextFacetHint::Movie,
    ] {
        let target = context(facet, "Project E12v3");
        let parsed = crate::best_parse_for_target("Project E12v3 2024 1080p WEB-DL-GRP", &target);
        assert!(parsed.episode.is_none(), "{facet:?}: {:?}", parsed.episode);
        assert_eq!(parsed.anime_version, None);
    }
    let target = context(ContextFacetHint::Series, "Hero Academy");
    let parsed = crate::best_parse_for_target("Hero.Academy.S07E12.1080p.WEB-DL-Groupv3", &target);
    assert_eq!(parsed.episode.unwrap().episode_numbers, vec![12]);
    assert_eq!(parsed.anime_version, None);
    assert_eq!(parsed.release_group.as_deref(), Some("Groupv3"));
}

#[test]
fn episode_revision_preserves_real_episode_after_known_title_and_bounds_ranges() {
    let target = context(ContextFacetHint::Series, "Project E12v3");
    let parsed = crate::best_parse_for_target("Project E12v3 S02E04v2 1080p WEB-DL-GRP", &target);
    let episode = parsed.episode.unwrap();
    assert_eq!(episode.season, Some(2));
    assert_eq!(episode.episode_numbers, vec![4]);
    assert_eq!(parsed.anime_version, Some(2));
    let target = context(ContextFacetHint::Series, "Hero Academy");
    // Bound the expansion to 1,000 members, not to episode numbers below 1,000.
    for marker in ["S07E12-E1012v2", "S07E12-1012v3", "S07E12-S07E1012v2"] {
        let parsed = crate::best_parse_for_target(
            &format!("Hero Academy {marker} 1080p WEB-DL-GRP"),
            &target,
        );
        assert!(
            parsed
                .episode
                .is_none_or(|episode| episode.episode_numbers.len() <= 1),
            "{marker}"
        );
    }
}

#[test]
fn multilingual_spelling_preserves_native_letters_and_raw_offsets() {
    for (name, language) in [
        ("Майский вечер", "RUSSIAN"),
        ("ガラスの城", "JAPANESE"),
        ("한글 이야기", "KOREAN"),
    ] {
        let raw = format!("{name}.2019.{language}.1080p.WEB.H265-GRP");
        let target = context(ContextFacetHint::Movie, name);
        let analysis = analyze_release_for_target(&raw, &target);
        let candidate = analysis.best_candidate().expect("candidate");
        assert!(
            candidate
                .context_title_matches
                .iter()
                .any(|hit| hit.raw == name),
            "{name}"
        );
        for token in &analysis.tokens {
            assert_eq!(
                &analysis.sanitized_input[token.span.start..token.span.end],
                token.raw
            );
        }
    }
    assert_ne!(
        crate::lex::normalize_token("かく"),
        crate::lex::normalize_token("がく")
    );
    assert_ne!(
        crate::lex::normalize_token("маи"),
        crate::lex::normalize_token("май")
    );
    assert_eq!(
        crate::lex::normalize_token("ｶﾞﾗｽ"),
        crate::lex::normalize_token("ガラス")
    );
    assert_eq!(
        crate::lex::normalize_token("한글"),
        crate::lex::normalize_token("한글")
    );
}

fn source_label(source: Option<&ReleaseSource>) -> Option<&str> {
    source.map(ReleaseSource::as_str)
}

fn audio_label(codec: Option<&AudioCodec>) -> Option<&str> {
    codec.map(AudioCodec::as_str)
}

fn audio_codec_labels(codecs: &[AudioCodec]) -> Vec<&str> {
    codecs.iter().map(AudioCodec::as_str).collect()
}

fn streaming_service_label(service: Option<&StreamingService>) -> Option<&str> {
    service.map(StreamingService::as_str)
}

fn context(facet_hint: ContextFacetHint, title: &str) -> ReleaseParseContext {
    ReleaseParseContext {
        facet_hint,
        title: ContextTitle {
            name: title.to_string(),
        },
        aliases: Vec::new(),
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes: Vec::new(),
    }
}

fn context_with_episode_title(title: &str, episode_title: &str) -> ReleaseParseContext {
    let mut target = context(ContextFacetHint::Series, title);
    target.episodes.push(ContextEpisode {
        season: Some(2),
        episode: Some(4),
        title: Some(episode_title.to_string()),
        ..Default::default()
    });
    target
}

fn context_with_episode_alias(title: &str, episode_alias: &str) -> ReleaseParseContext {
    let mut target = context(ContextFacetHint::Series, title);
    target.episodes.push(ContextEpisode {
        season: Some(2),
        episode: Some(4),
        title_aliases: vec![episode_alias.to_string()],
        ..Default::default()
    });
    target
}

#[test]
fn lex_and_parse_standard_episode_release() {
    let analysis = analyze_release_for_target(
        "Show.Name.S01E02.1080p.WEB-DL.H264-Group",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(candidate.projected.normalized_title, "SHOW NAME");
    assert_eq!(candidate.projected.quality.as_deref(), Some("1080p"));
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEB-DL")
    );
    assert_eq!(
        candidate
            .projected
            .episode
            .as_ref()
            .map(|episode| episode.release_type),
        Some(ParsedEpisodeReleaseType::SingleEpisode)
    );
}

#[test]
fn parses_8k_av1_movie_release() {
    let analysis = analyze_release_for_target(
        "Movie.Title.2026.4320p.WEB-DL.AV1.AAC-GRP",
        &context(ContextFacetHint::Movie, "Movie Title"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.quality.as_deref(), Some("4320p"));
    assert_eq!(candidate.projected.video_codec, Some(VideoCodec::Av1));
}

#[test]
fn parses_sonarr_style_x_episode_release() {
    let analysis = analyze_release_for_target(
        "Show Name - 01x02 - The Episode WEBDL-1080p",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![2]);
}

#[test]
fn parses_numeric_series_title_with_time_window_episode_name() {
    let mut target = context(ContextFacetHint::Series, "13");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target(
        "13 (2024) - S02E01 - Day 2 800 A.M. 900 A.M. [WEBDL-1080p] [EAC3 5.1] [h265]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(candidate.projected.normalized_title, "13");
    assert_eq!(episode.season, Some(2));
    assert_eq!(episode.episode_numbers, vec![1]);
}

#[test]
fn parses_daily_release_with_part_marker() {
    let mut target = context(ContextFacetHint::Series, "Series Title");
    target.known_years.push(2026);

    let analysis = analyze_release_for_target(
        "Series.Title.2026.04.22.Part.2.720p.HULU.WEBRip.AAC2.0.H264-Group",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::DailyEpisode);
    assert_eq!(
        episode.air_date,
        Some(NaiveDate::from_ymd_opt(2026, 4, 22).unwrap())
    );
    assert_eq!(episode.daily_part, Some(2));
}

#[test]
fn parser_accepts_unicode_separator_release() {
    let analysis = analyze_release_for_target(
        "Show–Name.S01E02.1080p.WEB-DL.H264-Group",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(candidate.projected.normalized_title, "SHOW NAME");
}

#[test]
fn context_episode_title_tokens_are_not_source_metadata() {
    let target = context_with_episode_title("Fixture Series", "Camera Token");
    let analysis = analyze_release_for_target(
        "Fixture.Series.S02E04.Camera.Token.1080p.WEB-DL.H264-Group",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEB-DL")
    );
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|evidence| evidence == "context:episode_title_hit")
    );
}

#[test]
fn real_cam_source_still_parses_as_cam() {
    let target = context_with_episode_title("Fixture Series", "Neutral Token");
    let analysis = analyze_release_for_target(
        "Fixture.Series.S02E04.Neutral.Token.1080p.CAM.H264-Group",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("CAM")
    );
}

#[test]
fn metadata_like_episode_alias_tokens_are_protected() {
    let target = context_with_episode_alias("Fixture Series", "CAM Token");
    let analysis = analyze_release_for_target(
        "Fixture.Series.S02E04.CAM.Token.1080p.WEB-DL.H264-Group",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEB-DL")
    );
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|evidence| evidence == "context:episode_title_hit")
    );
}

#[test]
fn metadata_like_episode_codec_alias_is_protected() {
    let target = context_with_episode_alias("Fixture Series", "x265 Token");
    let analysis = analyze_release_for_target(
        "Fixture.Series.S02E04.x265.Token.1080p.WEB-DL.H264-Group",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.video_codec, Some(VideoCodec::H264));
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|evidence| evidence == "context:episode_title_hit")
    );
}

#[test]
fn single_token_source_like_alias_is_not_globally_protected() {
    let target = context_with_episode_alias("Fixture Series", "CAM");
    let analysis =
        analyze_release_for_target("Fixture.Series.S02E04.1080p.CAM.H264-Group", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("CAM")
    );
}

#[test]
fn parser_preserves_sanitize_hints_for_entities_and_controls() {
    let analysis = analyze_release_for_target(
        "AT&amp;T\u{200B}.Show.S01E02.1080p.WEB-DL.H264-Group",
        &context(ContextFacetHint::Series, "AT and T Show"),
    );

    assert!(
        analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "html_entity_decoded")
    );
    assert!(
        analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "zero_width_stripped")
    );
}

#[test]
fn bounds_token_role_hypotheses_and_marks_pruning() {
    let analysis = analyze_release_for_target(
        "S01E01.2024.1080p.MULTI.AVC",
        &context(ContextFacetHint::Series, "Placeholder"),
    );
    assert!(
        analysis
            .annotations
            .iter()
            .all(|annotation| annotation.alternate_roles.len() <= 2)
    );
    assert!(
        analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "annotation:role_pruned")
            || analysis
                .annotations
                .iter()
                .all(|annotation| !annotation.role_pruned)
    );
}

#[test]
fn context_keeps_stacked_anime_aliases_as_title_variants() {
    let mut target = context(
        ContextFacetHint::Anime,
        "Silver Horizon Beyond Harbor's End",
    );
    target.aliases = vec![
        ContextAlias {
            season: None,
            name: "Sora no Vale".to_string(),
        },
        ContextAlias {
            season: None,
            name: "Silver Horizon Beyond the Vale".to_string(),
        },
    ];
    target.known_years.push(2023);

    let analysis = analyze_release_for_target(
        "[SubsPlease] Sora no Vale Silver Horizon Beyond the Vale - 01 [1080p] [HEVC]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::AnimeAbsolute);
    assert!(
        candidate
            .projected
            .normalized_title_variants
            .iter()
            .any(|title: &String| title.contains("SORA NO VALE"))
    );
    assert!(
        candidate
            .projected
            .normalized_title_variants
            .iter()
            .any(|title: &String| title.contains("SILVER HORIZON BEYOND THE VALE"))
    );
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|code| code == "context:title_alias_hit")
    );
}

#[test]
fn context_does_not_invent_absent_titles() {
    let mut target = context(ContextFacetHint::Series, "Completely Different Show");
    target.aliases = vec![ContextAlias {
        season: None,
        name: "Different Alias".to_string(),
    }];

    let analysis = analyze_release_for_target("Farwander.S08E05.1080p.WEB-DL", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "FARWANDER");
    assert!(
        !candidate
            .projected
            .normalized_title_variants
            .iter()
            .any(|title| title == "COMPLETELY DIFFERENT SHOW")
    );
}

#[test]
fn context_match_retains_pre_projection_span_for_identity_proof() {
    let mut target = context(
        ContextFacetHint::Series,
        "The Quiet Meadow Blooms with Splendor",
    );
    target.aliases = vec![ContextAlias {
        season: None,
        name: "BLOOM".to_string(),
    }];

    let analysis = analyze_release_for_target("Electric.Bloom.S01E09.1080p.DSNP.WEB-DL", &target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let alias_match = candidate
        .context_title_matches
        .iter()
        .find(|context_match| context_match.kind == ContextTitleMatchKind::TitleAlias)
        .expect("BLOOM context match");

    assert_eq!(alias_match.normalized, "BLOOM");
    assert_eq!(alias_match.token_range.start_token, 1);
    assert_eq!(alias_match.token_range.end_token, 2);
    assert_eq!(candidate.zones.title_zones[0].start_token, 0);
    assert_eq!(candidate.zones.title_zones[0].end_token, 2);
}

#[test]
fn resource_limits_emit_hints() {
    let huge = "A".repeat(5000);
    let analysis = analyze_release_for_target(&huge, &context(ContextFacetHint::Movie, "Huge"));
    assert!(
        analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "input_truncated")
    );
}

#[test]
fn targeted_single_context_parse_is_not_title_ambiguous() {
    let mut target = context(ContextFacetHint::Movie, "Neon Cipher");
    target.known_years.push(2010);

    let analysis =
        analyze_release_against_targets("Neon.Cipher.2010.1080p.BluRay.x264-GRP", &[target]);

    assert_eq!(analysis.best_target_index, Some(0));
    assert_eq!(analysis.ambiguity_margin(), i32::MAX);
    assert!(!analysis.is_ambiguous());
}

#[test]
fn targeted_empty_context_bank_has_no_best_target() {
    let analysis = analyze_release_against_targets("Neon.Cipher.2010.1080p.BluRay.x264-GRP", &[]);

    assert_eq!(analysis.best_target_index, None);
    assert!(analysis.is_ambiguous());
}

#[test]
fn episode_context_supplies_soft_absolute_signal() {
    let mut target = context(ContextFacetHint::Anime, "Emberfall");
    target.episodes = vec![ContextEpisode {
        absolute_number: Some(330),
        title: Some("Emberfall".to_string()),
        ..Default::default()
    }];

    let analysis = analyze_release_for_target("[SubsPlease] Emberfall - 330 [1080p]", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::AnimeAbsolute);
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|code| code == "context:absolute_mapping_hit")
    );
}

#[test]
fn movie_parser_extracts_year_and_source_from_compound_tokens() {
    let mut target = context(ContextFacetHint::Movie, "protector");
    target.known_years.push(2025);

    let analysis =
        analyze_release_for_target("protector.2025.108010bit.webri6ch.x265.hevc-psa", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::Movie);
    assert_eq!(candidate.projected.normalized_title, "PROTECTOR");
    assert_eq!(candidate.projected.year, Some(2025));
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEBRip")
    );
}

#[test]
fn daily_parser_projects_air_date_year_and_normalizes_web_source() {
    let mut target = context(ContextFacetHint::Series, "The 9th Bell With Marlow Reed");
    target.known_years.push(2026);

    let analysis = analyze_release_for_target(
        "The.9th.Bell.With.Marlow.Reed.2026.04.21.720p.WEB.x264-NGP",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::DailyEpisode);
    assert_eq!(candidate.projected.year, Some(2026));
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEB-DL")
    );
}

#[test]
fn range_pack_parser_handles_anime_batch_release() {
    let analysis = analyze_release_for_target(
        "Emberfall 1-366",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    assert_eq!(candidate.projected.normalized_title, "EMBERFALL");
    assert_eq!(candidate.projected.audio, None);
    assert_eq!(
        candidate
            .projected
            .episode
            .as_ref()
            .map(|episode| episode.release_type),
        Some(ParsedEpisodeReleaseType::RangePack)
    );
}

#[test]
fn anime_ordinal_season_and_trailing_year_keep_single_episode_scope() {
    let target = context(ContextFacetHint::Anime, "Title");
    for (raw, expected_season, expected_episode) in [
        ("Title 3rd Season - 02", 3, 2),
        ("Title 2nd Season - 05", 2, 5),
        ("Title 3rd Season - 12", 3, 12),
        ("Title (2024) 3rd Season S3E01-2026", 3, 1),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);

        assert_eq!(episode.season, Some(expected_season), "{raw}");
        assert_eq!(episode.episode_numbers, vec![expected_episode], "{raw}");
        assert!(!episode.full_season, "{raw}");
    }
}

#[test]
fn anime_ordinal_season_revision_keeps_single_episode_scope_and_version() {
    let target = context(ContextFacetHint::Anime, "Title");
    for (raw, expected_season, expected_episode, expected_version) in [
        ("Title 3rd Season - 02v2", 3, 2, 2),
        ("Title 2nd Season - 05v3", 2, 5, 3),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.as_ref().expect(raw);

        assert_eq!(episode.season, Some(expected_season), "{raw}");
        assert_eq!(episode.episode_numbers, vec![expected_episode], "{raw}");
        assert!(!episode.full_season, "{raw}");
        assert_eq!(parsed.anime_version, Some(expected_version), "{raw}");
    }
}

#[test]
fn anime_absolute_revision_parity() {
    let target = context(ContextFacetHint::Anime, "Sample Title");
    for (token, expected_episode, expected_version) in [
        ("02v2", 2, Some(2)),
        ("02V2", 2, Some(2)),
        ("17v12", 17, Some(12)),
    ] {
        let raw = format!("[Grp] Sample Title - {token} [1080p]");
        let parsed = crate::best_parse_for_target(&raw, &target);
        let episode = parsed.episode.as_ref().expect(&raw);

        assert_eq!(
            episode.absolute_episode_numbers,
            vec![expected_episode],
            "{raw}"
        );
        assert_eq!(parsed.anime_version, expected_version, "{raw}");
    }
    for token in ["02v", "02v0", "02vTwo", "02v2v3", "02v4294967296"] {
        let raw = format!("[Grp] Sample Title - {token} [1080p]");
        let parsed = crate::best_parse_for_target(&raw, &target);
        assert_eq!(parsed.anime_version, None, "{raw}");
        assert!(
            parsed
                .episode
                .as_ref()
                .is_none_or(|episode| episode.absolute_episode_numbers.is_empty()),
            "{raw}: {:?}",
            parsed.episode
        );
    }
}

#[test]
fn standalone_version_marker_parity() {
    let has_version_marker = |raw: &str, normalized: &str| {
        let analysis =
            analyze_release_for_target(raw, &context(ContextFacetHint::Anime, "Sample Title"));
        analysis
            .tokens
            .iter()
            .zip(&analysis.annotations)
            .any(|(token, annotation)| {
                token.normalized == normalized
                    && (annotation.primary_role == TokenRole::VersionMarker
                        || annotation
                            .alternate_roles
                            .contains(&TokenRole::VersionMarker))
            })
    };
    assert!(has_version_marker(
        "[Grp] Sample Title - 02 V2 [1080p]",
        "V2"
    ));
    assert!(has_version_marker(
        "[Grp] Sample Title - 02 V10 [1080p]",
        "V10"
    ));
    assert!(!has_version_marker(
        "[Grp] Sample Title - 02 VX [1080p]",
        "VX"
    ));
}

#[test]
fn anime_context_keeps_trailing_parenthetical_episode_range() {
    let analysis = analyze_release_for_target(
        "Emberfall Season 12 - (213 - 229) [Typis]",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    let episode = candidate.projected.episode.as_ref().expect("episode");
    assert_eq!(episode.season, Some(12));
    assert_eq!(episode.episode_numbers, (213..=229).collect::<Vec<_>>());
    assert!(!episode.full_season);
}

#[test]
fn movie_context_avoids_daily_misparse_for_numeric_movie_title() {
    let mut target = context(
        ContextFacetHint::Movie,
        "Orbit 7 1 2 A Quiet Age Childhood Orbit 7 1 2 Sessiz Cagda Cocuk Olmak",
    );
    target.known_years.push(2022);

    let analysis = analyze_release_for_target(
        "Orbit.7.1.2.A.Quiet.Age.Childhood-Orbit.7.1.2.Sessiz.Cagda.Cocuk.Olmak.2022.Animasyon.1080p.NF.WEB-DL",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::Movie);
    assert_eq!(candidate.projected.year, Some(2022));
}

#[test]
fn series_context_supports_split_day_month_year_daily_release() {
    let mut target = context(ContextFacetHint::Series, "Yalimkan");
    target.known_years.push(2026);

    let analysis = analyze_release_for_target(
        "Yalimkan.29.Blm.21.04.2026.1080p.DSNP.WEB-DL.TR.AAC2.0.H.264-TURG",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::DailyEpisode);
    assert_eq!(candidate.projected.year, Some(2026));
}

#[test]
fn series_context_supports_hyphenated_day_month_year_daily_release() {
    let mut target = context(ContextFacetHint::Series, "Yalimkan");
    target.known_years.push(2026);

    let analysis = analyze_release_for_target(
        "Yalimkan.29.Blm.21-04-2026.1080p.DSNP.WEB-DL.TR.AAC2.0.H.264-TURG",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::DailyEpisode);
    assert_eq!(candidate.projected.year, Some(2026));
}

#[test]
fn split_season_episode_tokens_parse_as_standard_episode() {
    let analysis = analyze_release_for_target(
        "[Erai-raws] Irasshai Tsukikage Nagisa Shuurei no Koushitsu e S4-07 [1080p]",
        &context(
            ContextFacetHint::Anime,
            "Irasshai Tsukikage Nagisa Shuurei no Koushitsu e",
        ),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(4));
    assert_eq!(episode.episode_numbers, vec![7]);
}

#[test]
fn split_season_episode_revision_suffix_requires_digits() {
    for episode_token in [
        "17v",
        "17vTwo",
        "17v2extra",
        "17x2",
        "17v2v3",
        "17v4294967296",
    ] {
        let raw = format!("Show S4 - {episode_token} [1080p]");
        let analysis = analyze_release_for_target(&raw, &context(ContextFacetHint::Anime, "Show"));
        let candidate = analysis.best_candidate().expect("best candidate");
        assert_ne!(candidate.family, ParseFamily::StandardEpisode, "{raw}");
    }
}

#[test]
fn split_season_episode_revision_suffix_preserves_packs_and_ranges() {
    for (raw, expected_episodes, full_season) in [
        ("Show S4 [1080p]", vec![], true),
        ("Show S4.1080p", vec![], true),
        ("Show S4 - 17-19 [1080p]", vec![17, 18, 19], false),
    ] {
        let analysis = analyze_release_for_target(raw, &context(ContextFacetHint::Anime, "Show"));
        let episode = analysis
            .best_candidate()
            .expect("best candidate")
            .projected
            .episode
            .as_ref()
            .expect("episode");
        assert_eq!(episode.season, Some(4), "{raw}");
        assert_eq!(episode.episode_numbers, expected_episodes, "{raw}");
        assert_eq!(episode.full_season, full_season, "{raw}");
    }
}

#[test]
fn split_season_episode_revision_suffix_is_not_a_pack() {
    let mut target = context(ContextFacetHint::Anime, "Ascendance of a Bookworm");
    target.aliases.push(ContextAlias {
        season: None,
        name: "Honzuki no Gekokujou".to_string(),
    });
    for quality in ["1080p", "720p"] {
        for episode_token in ["17v1", "17v2", "17v3", "17V3", "17v12", "17", "20"] {
            let raw = format!(
                "Honzuki no Gekokujou S4 - {episode_token} [{quality} CR WEB-DL AVC AAC][MultiSub][BC7A5FC1] [Erai-raws]"
            );
            let analysis = analyze_release_for_target(&raw, &target);
            let candidate = analysis.best_candidate().expect("best candidate");
            let episode = candidate.projected.episode.as_ref().expect("episode");

            assert_eq!(candidate.family, ParseFamily::StandardEpisode, "{raw}");
            assert_eq!(episode.season, Some(4), "{raw}");
            assert_eq!(
                episode.episode_numbers,
                vec![if episode_token == "20" { 20 } else { 17 }],
                "{raw}"
            );
            assert_eq!(
                episode.release_type,
                ParsedEpisodeReleaseType::SingleEpisode,
                "{raw}"
            );
            assert!(!episode.full_season, "{raw}");
            assert!(episode.absolute_episode_numbers.is_empty(), "{raw}");
        }
    }
}

#[test]
fn standard_episode_range_token_projects_multi_episode() {
    let analysis = analyze_release_for_target(
        "Umbra.Vector.S01E01-11.BDRemux.1080p",
        &context(ContextFacetHint::Anime, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, (1..=11).collect::<Vec<_>>());
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::MultiEpisode);
}

#[test]
fn complete_standard_episode_range_with_total_projects_season_pack() {
    let target = context(ContextFacetHint::Series, "Пример шоу");
    for (raw, season) in [
        ("Пример шоу / S1E1-16 of 16 (2026) WEBRip 1080p RUS", 1),
        (
            "Пример шоу / Example Show / S2E1-8 of 8 [2026, WEB-DL 1080p] RUS",
            2,
        ),
        (
            "Пример шоу / S1E1-16 of 16 [2026, Боевик, WEBRip 1080p] RUS",
            1,
        ),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);

        assert_eq!(episode.season, Some(season), "{raw}");
        assert_eq!(
            episode.release_type,
            ParsedEpisodeReleaseType::SeasonPack,
            "{raw}"
        );
        assert!(episode.full_season, "{raw}");
        assert!(!episode.is_partial_season, "{raw}");
        assert!(!episode.is_series_pack, "{raw}");
        assert_eq!(parsed.year, Some(2026), "{raw}");
        assert_eq!(parsed.quality.as_deref(), Some("1080p"), "{raw}");
        assert!(!parsed.is_ambiguous, "{raw}: {:?}", parsed.parse_hints);
    }
}

#[test]
fn incomplete_standard_episode_ranges_are_not_promoted_to_season_packs() {
    let target = context(ContextFacetHint::Series, "Пример шоу");
    for coordinates in [
        "S1E1-8 of 16",
        "S1E2-16 of 16",
        "S1E1-16 of 20",
        "S1E1-16",
        "S1E1E3 of 3",
        "S1E1 of 1",
        "S1E1-16 of 0",
        "S1E1-16 of unknown",
    ] {
        let raw = format!("Пример шоу / {coordinates} (2026) WEBRip 1080p RUS");
        let parsed = crate::best_parse_for_target(&raw, &target);
        let episode = parsed.episode.expect(&raw);

        assert_ne!(
            episode.release_type,
            ParsedEpisodeReleaseType::SeasonPack,
            "{raw}"
        );
        assert!(!episode.full_season, "{raw}");
    }
}

/// A total outside the ` / ` multi-title form is a cour or part count, so the
/// range keeps its explicit episodes instead of claiming the catalog season.
#[test]
fn episode_range_totals_outside_the_multi_title_form_stay_multi_episode() {
    let target = context(ContextFacetHint::Series, "Example Show");
    for raw in [
        "Example Show S01E01-16 of 16 (2026) WEBRip 1080p",
        "Example Show (S01E01-16 of 16) WEBRip 1080p",
        "Example Show / S01E01-E16 of 16 (2026) WEBRip 1080p",
        "Example Show / S01E01-S01E16 of 16 (2026) WEBRip 1080p",
        "Example Show / S1E1-16 из 16 (2026) WEBRip 1080p",
        "Example Show / S1E1-16 of 16 WEBRip 1080p",
        "Example Show / [S1E1-16 of 16] (2026) WEBRip 1080p",
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_ne!(
            episode.release_type,
            ParsedEpisodeReleaseType::SeasonPack,
            "{raw}"
        );
        assert!(!episode.full_season, "{raw}");
        assert_eq!(episode.season, Some(1), "{raw}");
        assert_eq!(
            episode.episode_numbers,
            (1..=16).collect::<Vec<_>>(),
            "{raw}"
        );
    }
}

#[test]
fn standard_episode_range_total_does_not_cross_metadata_groups() {
    let target = context(ContextFacetHint::Series, "Пример шоу");
    for coordinates in ["[S1E1-16] [of 16]", "[S1E1-16 of] [16]"] {
        let raw = format!("Пример шоу / {coordinates} WEBRip 1080p");
        let parsed = crate::best_parse_for_target(&raw, &target);
        let episode = parsed.episode.expect(&raw);
        assert_ne!(
            episode.release_type,
            ParsedEpisodeReleaseType::SeasonPack,
            "{raw}"
        );
    }
}

#[test]
fn e_prefixed_episode_token_maps_to_season_one_episode() {
    let analysis = analyze_release_for_target(
        "Tide.Chart.E1158.1080p.WEB.H264",
        &context(ContextFacetHint::Series, "Tidebreaker"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![1158]);
}

#[test]
fn season_pack_projection_preserves_single_season_number() {
    let analysis = analyze_release_for_target(
        "Clashing.Lanterns.S02.1080p.WEB-DL",
        &context(ContextFacetHint::Series, "Clashing Lanterns"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::SeasonPack);
    assert_eq!(episode.season, Some(2));
}

#[test]
fn movie_title_keeps_numeric_tokens_that_are_part_of_the_name() {
    let mut target = context(ContextFacetHint::Movie, "Volt 30");
    target.known_years.push(2023);

    let analysis = analyze_release_for_target("Volt.30.[2023].720p.WEBRip-LAMA", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "VOLT 30");
}

#[test]
fn movie_title_keeps_hyphenated_words_before_metadata_boundary() {
    let mut target = context(ContextFacetHint::Movie, "Wellensang Veil Of Dusk");
    target.known_years.push(2024);

    let analysis =
        analyze_release_for_target("Wellensang-Veil.Of.Dusk.[2024].720p.WEBRip-LAMA", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.normalized_title,
        "WELLENSANG VEIL OF DUSK"
    );
}

#[test]
fn bracketed_prefix_group_can_be_captured_as_release_group() {
    let analysis = analyze_release_for_target(
        "[SubsPlease] Emberfall - 330 [1080p]",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("SubsPlease")
    );
}

#[test]
fn title_word_web_does_not_force_metadata_source_in_title_zone() {
    let mut target = context(ContextFacetHint::Movie, "The Web of Lies");
    target.known_years.push(2021);

    let analysis = analyze_release_for_target("The.Web.of.Lies.2021.1080p.WEB-DL", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "THE WEB OF LIES");
}

#[test]
fn html_entity_and_ampersand_normalize_into_title_words() {
    let mut target = context(ContextFacetHint::Movie, "Echoes Heard and Seen");
    target.known_years.push(2021);

    let analysis = analyze_release_for_target(
        "Echoes.Heard.&amp;.Seen.2021.2160p.NF.WEB-DL.DD+5.1.Atmos.H.265-playWEB",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.normalized_title,
        "ECHOES HEARD AND SEEN"
    );
}

#[test]
fn connector_title_variants_split_aka_and_slash_titles() {
    let mut target = context(ContextFacetHint::Movie, "Mon Phare My Lighthouse");
    target.known_years.push(2020);

    let analysis = analyze_release_for_target(
        "Mon Phare / My Lighthouse 2020 1080p BluRay x264-GRP",
        &target,
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert!(
        projected
            .normalized_title_variants
            .iter()
            .any(|title| title == "MON PHARE"),
        "{:?}",
        projected.normalized_title_variants
    );
    assert!(
        projected
            .normalized_title_variants
            .iter()
            .any(|title| title == "MY LIGHTHOUSE"),
        "{:?}",
        projected.normalized_title_variants
    );

    let mut aka_target = context(ContextFacetHint::Movie, "Portmere A K A Hard Nine");
    aka_target.known_years.push(1996);
    let aka_analysis = analyze_release_for_target(
        "Portmere.A.K.A.Hard.Nine.1996.1080p.WEB-DL.H.264",
        &aka_target,
    );
    let aka_projected = &aka_analysis
        .best_candidate()
        .expect("best candidate")
        .projected;

    assert_eq!(aka_projected.normalized_title, "PORTMERE AKA HARD NINE");
    assert!(
        aka_projected
            .normalized_title_variants
            .iter()
            .any(|title| title == "PORTMERE")
    );
    assert!(
        aka_projected
            .normalized_title_variants
            .iter()
            .any(|title| title == "HARD NINE")
    );
}

#[test]
fn double_encoded_html_entity_normalizes_into_title_words() {
    let mut target = context(ContextFacetHint::Movie, "Echoes Heard and Seen");
    target.known_years.push(2021);

    let analysis = analyze_release_for_target(
        "Echoes.Heard.&amp;amp;.Seen.2021.2160p.NF.WEB-DL.DD+5.1.Atmos.H.265-playWEB",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.normalized_title,
        "ECHOES HEARD AND SEEN"
    );
}

#[test]
fn numeric_html_entity_normalizes_into_title_words() {
    let mut target = context(ContextFacetHint::Movie, "Echoes Heard and Seen");
    target.known_years.push(2021);

    let analysis = analyze_release_for_target(
        "Echoes.Heard.&#x26;.Seen.2021.2160p.NF.WEB-DL.DD+5.1.Atmos.H.265-playWEB",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.normalized_title,
        "ECHOES HEARD AND SEEN"
    );
}

#[test]
fn colon_separated_prefix_preserves_spaced_title_form() {
    let analysis = analyze_release_for_target(
        "[Judas] Ka:Nova kara Meguru Isekai Kikou - S04E03 [1080p]",
        &context(ContextFacetHint::Anime, "Ka Nova kara Meguru Isekai Kikou"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert!(
        candidate
            .projected
            .normalized_title
            .contains("KA NOVA KARA MEGURU ISEKAI KIKOU")
    );
}

#[test]
fn service_tagged_webrip_stays_webrip() {
    let analysis = analyze_release_for_target(
        "AWL.NXG.2026.04.21.NF.iNT.720p.WEBRip.H.264-HEEL",
        &context(ContextFacetHint::Series, "AWL NXG"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEBRip")
    );
}

/// A season-only token under an episode-scoped search is a season pack.
///
/// This test used to pin the opposite: the context hint projected the searched
/// episode (`S04E03`) onto a name that only says `S04`. That inferred numbering
/// outranking explicit evidence is the defect of issue #170 — coverage
/// resolution maps a pack onto the searched episode downstream, so the parse
/// must report what the name says. The inferred reading survives as a
/// penalized, recorded fallback for names where nothing explicit parses.
#[test]
fn season_only_token_is_a_season_pack_even_under_an_episode_scoped_search() {
    let mut target = context(ContextFacetHint::Series, "Ironbound");
    target.known_years.push(2021);
    target.episodes = vec![ContextEpisode {
        season: Some(4),
        episode: Some(3),
        ..Default::default()
    }];

    let analysis = analyze_release_for_target(
        "Ironbound.2021.S04.1080p.AMZN.Webrip.AV1.10bit.EAC3.5.1-Goki.TAoE",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::SeasonPack);
    assert_eq!(episode.season_numbers, vec![4]);
    assert!(episode.full_season);
    assert!(
        episode.episode_numbers.is_empty(),
        "the searched episode number appears nowhere in the name"
    );
    assert!(
        analysis.candidates.iter().any(|candidate| candidate
            .reasons
            .iter()
            .any(|reason| reason.code == "identity:inferred_from_context")),
        "the inferred reading is still recorded"
    );
}

#[test]
fn parenthesized_cjk_alt_title_and_prefix_group_do_not_pollute_primary_title() {
    let analysis = analyze_release_for_target(
        "[H3LL] Silver Horizon (銀界の地平線 第2期) - Beyond the Vale - S02E01 [1080p][x264 10bits][AAC][Multiple Subtitles].mkv",
        &context(ContextFacetHint::Anime, "Silver Horizon Beyond the Vale"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.normalized_title,
        "SILVER HORIZON BEYOND THE VALE"
    );
    assert!(
        candidate
            .projected
            .normalized_title_variants
            .iter()
            .any(|title| title.contains("SILVER HORIZON"))
    );
}

#[test]
fn empty_movie_title_falls_back_to_required_context_match_before_metadata_boundary() {
    let mut target = context(ContextFacetHint::Movie, "Denizhan");
    target.known_years.push(2019);

    let analysis =
        analyze_release_for_target("Denizhan.2019.Yerli.1080p.WEB-DL.x264.AAC-TSRG", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "DENIZHAN");
}

#[test]
fn fused_standard_episode_quality_suffix_is_split_correctly() {
    let analysis = analyze_release_for_target(
        "Barley.Works.S01E101080p.NF.WEB-DL.DDP5.1.H.264-SPWEB",
        &context(ContextFacetHint::Series, "Barley Works"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![10]);
}

#[test]
fn merged_alias_pattern_can_project_canonical_split_title() {
    let mut target = context(
        ContextFacetHint::Anime,
        "Ka Nova Drifting Through A Distant World",
    );
    target.aliases = vec![
        ContextAlias {
            season: None,
            name: "Ka Nova".to_string(),
        },
        ContextAlias {
            season: None,
            name: "KaNOVA".to_string(),
        },
    ];

    let analysis = analyze_release_for_target(
        "KaNOVA.Drifting.Through.A.Distant.World.S04E03.1080p.AMZN.WEB-DL",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.normalized_title,
        "KA NOVA DRIFTING THROUGH A DISTANT WORLD"
    );
}

#[test]
fn enrichment_extracts_legacy_audio_and_hdr_fields_without_inventing_languages() {
    let mut target = context(ContextFacetHint::Movie, "Echoes Heard and Seen");
    target.known_years.push(2021);

    let analysis = analyze_release_for_target(
        "Echoes.Heard.And.Seen.2021.2160p.NF.WEB-DL.DDP5.1.Atmos.DV.HDR10+.DUAL-AUDIO.MULTISUB.10bit.x265",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(audio_label(projected.audio.as_ref()), Some("DDP"));
    assert_eq!(audio_codec_labels(&projected.audio_codecs), vec!["DDP"]);
    assert_eq!(projected.audio_channels.as_deref(), Some("5.1"),);
    assert!(projected.is_atmos);
    assert!(projected.is_dolby_vision);
    assert!(projected.detected_hdr);
    assert!(projected.has_hdr_fallback);
    assert!(projected.is_hdr10plus);
    assert!(projected.is_10bit);
    assert!(projected.is_dual_audio);
    assert!(projected.languages_audio.is_empty());
}

#[test]
fn enrichment_does_not_treat_plain_hdr_or_hlg_as_hdr_fallback() {
    let mut target = context(ContextFacetHint::Movie, "Movie");
    target.known_years.push(2024);

    let hdr = analyze_release_for_target("Movie.2024.1080p.WEB-DL.HDR.x264", &target);
    let hdr_candidate = hdr.best_candidate().expect("best candidate");
    let hdr_enrichment = enrich_candidate(&hdr.tokens, hdr_candidate, &hdr.raw_input);
    let hdr_projected = project_final_metadata(hdr_candidate.projected.clone(), &hdr_enrichment);

    assert!(hdr_projected.detected_hdr);
    assert!(!hdr_projected.has_hdr_fallback);

    let hlg = analyze_release_for_target("Movie.2024.1080p.WEB-DL.HLG.x264", &target);
    let hlg_candidate = hlg.best_candidate().expect("best candidate");
    let hlg_enrichment = enrich_candidate(&hlg.tokens, hlg_candidate, &hlg.raw_input);
    let hlg_projected = project_final_metadata(hlg_candidate.projected.clone(), &hlg_enrichment);

    assert!(hlg_projected.is_hlg);
    assert!(!hlg_projected.has_hdr_fallback);
}

#[test]
fn enrichment_does_not_treat_atmosphere_title_word_as_atmos() {
    let mut target = context(ContextFacetHint::Movie, "Atmosphere");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target("Atmosphere.2024.1080p.WEB-DL.HDR.x264", &target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.normalized_title, "ATMOSPHERE");
    assert!(!projected.is_atmos);
}

#[test]
fn enrichment_extracts_split_dts_x_audio() {
    let mut target = context(ContextFacetHint::Movie, "Movie");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target("Movie.2024.2160p.BluRay.DTS-X.7.1.H.265", &target);
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(audio_label(projected.audio.as_ref()), Some("DTSX"));
    assert_eq!(projected.audio_channels.as_deref(), Some("7.1"));
}

#[test]
fn enrichment_extracts_split_eac3_without_matching_title_substrings() {
    let analysis = analyze_release_for_target(
        "[YukiSubs] Sora no Vale - 29 (S02E01) (WEB 1080p HEVC EAC-3).mkv",
        &context(ContextFacetHint::Anime, "Silver Horizon Beyond the Vale"),
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(audio_label(projected.audio.as_ref()), Some("EAC3"));

    let emberfall = analyze_release_for_target(
        "Emberfall 1-366",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let emberfall_projected = &emberfall
        .best_candidate()
        .expect("best candidate")
        .projected;

    assert_eq!(emberfall_projected.normalized_title, "EMBERFALL");
    assert_eq!(emberfall_projected.audio, None);
}

#[test]
fn enrichment_canonicalizes_french_language_codes_to_fra() {
    let mut target = context(ContextFacetHint::Movie, "Colette Marin");
    target.known_years.push(2000);

    let analysis = analyze_release_for_target(
        "Colette.Marin.2000.REMASTERED.VOSTFR.1080p.FRA.BluRay.REMUX.AVC.DTS-HD.MA.5.1-MAD",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.languages_audio, vec!["fra".to_string()]);
    assert_eq!(projected.languages_subtitles, vec!["fra".to_string()]);
}

#[test]
fn enrichment_scopes_language_before_subtitle_marker_to_subtitles() {
    let mut target = context(ContextFacetHint::Anime, "Clockwork Cat");
    target.episodes = vec![ContextEpisode {
        absolute_number: Some(911),
        ..Default::default()
    }];

    let analysis = analyze_release_for_target(
        "[Ommex] Clockwork Cat - 911 [ENG-Sub][1080p x265 AAC]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.languages_subtitles, vec!["eng".to_string()]);
    assert!(
        projected.languages_audio.is_empty(),
        "an English-subbed release must not claim English audio, got {:?}",
        projected.languages_audio
    );
}

#[test]
fn enrichment_extracts_affixed_language_before_video_anchor() {
    let analysis = analyze_release_for_target(
        "Rooftop.Neon.Shell.Squad.S05E07.HebDub.XviD",
        &context(ContextFacetHint::Series, "Rooftop Neon Shell Squad"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.languages_audio, vec!["heb".to_string()]);
    assert_eq!(projected.video_codec.as_ref(), Some(&VideoCodec::Xvid));
}

#[test]
fn enrichment_extracts_short_language_code_inside_metadata_zone() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target(
        "Movie.Title.2024.1080p.DSNP.WEB-DL.TR.AAC2.0.H.264-GRP",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.languages_audio, vec!["tur".to_string()]);
    assert_eq!(
        streaming_service_label(projected.streaming_service.as_ref()),
        Some("Disney+")
    );
    assert_eq!(audio_label(projected.audio.as_ref()), Some("AAC"));
    assert_eq!(projected.audio_channels.as_deref(), Some("2.0"));
}

#[test]
fn enrichment_extracts_named_language_before_release_group_suffix() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target(
        "Movie.Title.2024.1080p.BluRay.x265.DDP.5.1.English-GRP",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.languages_audio, vec!["eng".to_string()]);
    assert_eq!(projected.release_group.as_deref(), Some("GRP"));
}

fn projected_languages(raw: &str, target: &ReleaseParseContext) -> (Vec<String>, Vec<String>) {
    let analysis = analyze_release_for_target(raw, target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);
    (projected.languages_audio, projected.languages_subtitles)
}

/// Shapes copied from Ukrainian-dubbed anime and film releases: a trailing
/// `Ukr DVO SUB` voice-over tag, a parenthesised `Ukrainian MVO + SUB`, a fused
/// `UkrDub` in either position, and `Ukrainian_Sub` for a subbed-only copy.
#[test]
fn enrichment_reads_ukrainian_release_language_tags() {
    let ukr = vec!["ukr".to_string()];
    for (raw, title, facet) in [
        (
            "Vyhadana Rika / Invented River (2023) [WEB-DL 1080p H.265] Ukr DVO SUB",
            "Invented River",
            ContextFacetHint::Movie,
        ),
        (
            "Vyhadana Rika / Invented River (2023) [BDRip 720p] UKR MVO SUB",
            "Invented River",
            ContextFacetHint::Movie,
        ),
        (
            "[Groupa] Lantern Orchard - 01 [1080p] (Ukrainian MVO + SUB)",
            "Lantern Orchard",
            ContextFacetHint::Anime,
        ),
        (
            "Lantern.Orchard.S01E02.1080p.WEB-DL.UkrDub.x264-GRP",
            "Lantern Orchard",
            ContextFacetHint::Series,
        ),
        (
            "Lantern.Orchard.S01E02.1080p.WEB-DL.DubUkr.x264-GRP",
            "Lantern Orchard",
            ContextFacetHint::Series,
        ),
        (
            "Lantern Orchard - 12 (WEBDL x265 1080p AAC) Ukrainian voiceover",
            "Lantern Orchard",
            ContextFacetHint::Anime,
        ),
    ] {
        let (audio, _) = projected_languages(raw, &context(facet, title));
        assert_eq!(audio, ukr, "{raw}");
    }

    let (audio, subtitles) = projected_languages(
        "[Groupa] Lantern Orchard Ep. 04 (1280x720_x264_AAC) Ukrainian_Sub [556e3829]",
        &context(ContextFacetHint::Anime, "Lantern Orchard"),
    );
    assert_eq!(subtitles, ukr);
    assert!(
        audio.is_empty(),
        "a Ukrainian-subbed copy claims no audio: {audio:?}"
    );
}

/// `UK` in a release name is the United Kingdom (`UK.BluRay`), and a Cyrillic
/// title word that merely starts with the same letters is a title word.
#[test]
fn enrichment_does_not_read_uk_or_cyrillic_title_words_as_ukrainian() {
    let mut target = context(ContextFacetHint::Movie, "Invented River");
    target.known_years.push(2019);
    let (audio, subtitles) =
        projected_languages("Invented.River.2019.UK.BluRay.1080p.x264-GRP", &target);
    assert!(
        audio.is_empty() && subtitles.is_empty(),
        "{audio:?} {subtitles:?}"
    );

    let (audio, subtitles) = projected_languages(
        "Invented River | Укротитель рік [2022] [WEBRip] [1080p] [RUS + JAP]",
        &context(ContextFacetHint::Anime, "Invented River"),
    );
    assert!(!audio.contains(&"ukr".to_string()), "{audio:?}");
    assert!(!subtitles.contains(&"ukr".to_string()), "{subtitles:?}");
}

#[test]
fn enrichment_extracts_english_dub_gap_group_after_episode_identity() {
    let analysis = analyze_release_for_target(
        "[Yameii] Hang In There, Matsuda-kun!! - S01E05 [English Dub] [CR WEB-DL 1080p H264 AAC] [994F6EBD] (Faito! Matsuda-kun!!)",
        &context(ContextFacetHint::Anime, "Hang In There Matsuda-kun"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert_eq!(projected.languages_audio, vec!["eng".to_string()]);
    assert!(projected.is_dubs_only);
}

#[test]
fn enrichment_extracts_release_flags_before_quality_anchor() {
    let analysis = analyze_release_for_target(
        "V33LO.New.Horizon.S01E17.DV.2160p.WEB.h265-EDITH",
        &context(ContextFacetHint::Series, "V33LO New Horizon"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert!(projected.is_dolby_vision);
    assert!(projected.detected_hdr);
}

#[test]
fn enrichment_extracts_fused_and_plural_10bit_markers() {
    let mut target = context(ContextFacetHint::Movie, "Protector");
    target.known_years.push(2025);

    let analysis =
        analyze_release_for_target("protector.2025.108010bit.webri6ch.x265.hevc-psa", &target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let enrichment = enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input);
    let projected = project_final_metadata(candidate.projected.clone(), &enrichment);

    assert!(projected.is_10bit);
}

#[test]
fn remux_is_projected_as_structural_flag_not_edition() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target(
        "Movie.Title.2024.2160p.BluRay.REMUX.HEVC.TrueHD.7.1",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert!(candidate.projected.is_remux);
    assert_ne!(candidate.projected.edition.as_deref(), Some("REMUX"));
}

#[test]
fn remux_survives_when_proper_appears_first() {
    let mut target = context(ContextFacetHint::Movie, "13 Bells");
    target.known_years.push(2014);

    let analysis = analyze_release_for_target(
        "13.Bells.2014.PROPER.BluRay.1080p.DTS-HD.MA.5.1.AVC.HYBRID.REMUX-FraMeSToR",
        &target,
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert!(projected.is_remux);
    assert!(projected.is_proper_upload);
}

#[test]
fn leading_bdmv_group_is_source_not_release_group() {
    let analysis = analyze_release_for_target(
        "[BDMV] Emberfall [BD-BOX] [SET 1- 9]",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert!(projected.is_bd_disk);
    assert_ne!(projected.release_group.as_deref(), Some("BDMV"));
}

#[test]
fn split_dvd_rip_source_projects_as_dvd() {
    let analysis = analyze_release_for_target(
        "[EDG] EMBERFALL EP 1-30 [DVD RIP X264 Hi10]",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("DVD")
    );
}

#[test]
fn range_pack_projects_absolute_range_without_doubling_episode_numbers() {
    let analysis = analyze_release_for_target(
        "[HorribleSubs] Harbor Wraith [01-12] [720p] [Batch]",
        &context(ContextFacetHint::Anime, "Harbor Wraith"),
    );
    let episode = analysis
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .as_ref()
        .expect("episode");

    assert!(episode.episode_numbers.is_empty());
    assert_eq!(
        episode.absolute_episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
}

#[test]
fn numbered_ova_projects_special_absolute_episode_number() {
    let analysis = analyze_release_for_target(
        "[DeadFish] Another Anime Show - 01 - OVA [BD][720p][AAC]",
        &context(ContextFacetHint::Anime, "Another Anime Show"),
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;
    let episode = projected.episode.as_ref().expect("episode");

    assert_eq!(projected.parse_family, ParseFamily::Special);
    assert_eq!(episode.special_kind, Some(crate::ParsedSpecialKind::Ova));
    assert!(episode.special_absolute_episode_numbers.is_empty());
    assert_eq!(episode.absolute_episode_numbers, vec![1]);
}

#[test]
fn season_pack_range_sets_multi_season_contract_flag() {
    let analysis = analyze_release_for_target(
        "The.Regent.S01-S03.NORDiC.1080p.MAX.WEB-DL.H.265-NORViNE",
        &context(ContextFacetHint::Series, "The Regent"),
    );
    let episode = analysis
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .as_ref()
        .expect("episode");

    assert_eq!(episode.season, None);
    assert!(episode.full_season);
    assert!(episode.is_multi_season);
}

#[test]
fn season_runs_without_range_hyphens_and_chained_ranges_declare_every_season() {
    let pack_seasons = |name: &str| {
        let analysis =
            analyze_release_for_target(name, &context(ContextFacetHint::Series, "Quiet Meridian"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.clone())
            .unwrap_or_else(|| panic!("{name}: expected an episodic parse"));
        (
            episode.season_numbers.clone(),
            episode.is_series_pack,
            episode.season,
            episode.episode_numbers.clone(),
        )
    };

    // An indexer that strips hyphens turns `S01-S02` into `S01 S02`; the pack
    // still declares both seasons, as does the dotted scene form.
    assert_eq!(
        pack_seasons("Quiet Meridian 2024 S01 S02 1080p WEB-DL HEVC x265 5 1 GRP"),
        (vec![1, 2], true, None, vec![])
    );
    assert_eq!(
        pack_seasons("Quiet.Meridian.2024.S01.S02.1080p.BluRay.Dual-Audio.Opus.2.0.AV1-GRP"),
        (vec![1, 2], true, None, vec![])
    );
    assert_eq!(
        pack_seasons("Quiet Meridian S01 S02 S03 OVA 1080p BD AV1"),
        (vec![1, 2, 3], true, None, vec![])
    );

    // Chained ranges keep every season, not just the first pair.
    assert_eq!(
        pack_seasons("Quiet Meridian S01-S02-S03 VOSTFR 1080p x265 10bit AAC [GroupTag]"),
        (vec![1, 2, 3], true, None, vec![])
    );
    assert_eq!(
        pack_seasons("[GroupTag] Quiet Meridian S01~S02~S03 - VOSTFR (BD x264 1080p FLAC) v2"),
        (vec![1, 2, 3], true, None, vec![])
    );
    assert_eq!(
        pack_seasons("Quiet.Meridian.S01-S03.1080p.WEB-DL-GRP"),
        (vec![1, 2, 3], true, None, vec![])
    );

    // Two bare seasons with a gap read as the run between them.
    let (seasons, is_series_pack, _, _) = pack_seasons("Quiet Meridian S01 S03 1080p WEB-DL");
    assert_eq!(seasons, vec![1, 2, 3]);
    assert!(is_series_pack);
}

#[test]
fn series_pack_markers_cover_complete_and_multi_season_release_names() {
    let complete = analyze_release_for_target(
        "[GroupTag] Quiet Meridian Complete Series + Specials & Extras",
        &context(ContextFacetHint::Series, "Quiet Meridian"),
    );
    let complete_episode = complete
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("complete series marker should project an episodic pack");
    assert!(complete_episode.is_series_pack);
    assert!(complete_episode.season_numbers.is_empty());

    for (release, expected_seasons) in [
        (
            "Quiet Meridian Complete Series Seasons 1-2 [BD 1080p]",
            vec![1, 2],
        ),
        (
            "Quiet Meridian Complete Series S01-S02+OVAs [BD 1080p]",
            vec![1, 2],
        ),
    ] {
        let analysis = analyze_release_for_target(
            release,
            &context(ContextFacetHint::Series, "Quiet Meridian"),
        );
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}: {:?}", analysis.tokens));
        assert!(episode.is_series_pack, "{release}");
        assert_eq!(episode.season_numbers, expected_seasons, "{release}");
    }

    let complete_season = analyze_release_for_target(
        "Quiet Meridian Complete Season 2 [BD 1080p]",
        &context(ContextFacetHint::Series, "Quiet Meridian"),
    );
    let complete_season_episode = complete_season
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("complete season marker should retain its season restriction");
    assert_eq!(complete_season_episode.season, Some(2));
    assert!(complete_season_episode.full_season);
    assert!(!complete_season_episode.is_series_pack);

    let complete_with_extras = analyze_release_for_target(
        "[GT] No Map No Meridian Complete Series+OVAs+Movie [BD 1080p]",
        &context(ContextFacetHint::Series, "No Map No Meridian"),
    );
    assert!(
        complete_with_extras
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_some_and(|episode| episode.is_series_pack)
    );

    for (release, title, expected_seasons) in [
        (
            "[GroupTag] The Corners of My Study S01+S02+OVAs [BD 1080p]",
            "The Corners of My Study",
            vec![1, 2],
        ),
        (
            "[GroupTag] Salt and Signal (Seasons 01-02) [BD 1080p]",
            "Salt and Signal",
            vec![1, 2],
        ),
        (
            "[GroupTag] Salt and Signal (Seasons 01+04) [BD 1080p]",
            "Salt and Signal",
            vec![1, 4],
        ),
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Series, title));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}: {:?}", analysis.tokens));
        assert!(episode.is_series_pack, "{release}");
        assert_eq!(episode.season_numbers, expected_seasons, "{release}");
    }
}

#[test]
fn complete_qualifiers_advance_only_to_explicit_coverage() {
    let pack = |release: &str| {
        analyze_release_for_target(release, &context(ContextFacetHint::Series, "Show"))
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.clone())
            .unwrap_or_else(|| panic!("{release}"))
    };

    let complete_range = pack("Show Complete 01-24 [BD 1080p]");
    assert_eq!(
        complete_range.absolute_episode_numbers,
        (1..=24).collect::<Vec<_>>()
    );
    assert!(!complete_range.full_season);

    let source_qualified_range = pack("Show Complete BD (01-24) [1080p]");
    assert_eq!(
        source_qualified_range.absolute_episode_numbers,
        (1..=24).collect::<Vec<_>>()
    );
    assert!(!source_qualified_range.full_season);

    let collection_scope = pack("Show Complete Collection [Seasons 1-2 + OVAs]");
    assert!(collection_scope.is_series_pack);
    assert_eq!(collection_scope.season_numbers, vec![1, 2]);

    let all_seasons = pack("Show Complete Collection (All Seasons)");
    assert!(all_seasons.is_series_pack);
    assert!(all_seasons.season_numbers.is_empty());

    let invalid_scope = analyze_release_for_target(
        "Show Complete Series S01-S4294967295",
        &context(ContextFacetHint::Series, "Show"),
    );
    assert!(
        !invalid_scope
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_some_and(|episode| episode.is_series_pack)
    );
}

#[test]
fn explicit_trailing_episode_range_beats_multi_season_whole_coverage() {
    let analysis = analyze_release_for_target(
        "Show S01-S03 Complete E001-E316 [BD 1080p]",
        &context(ContextFacetHint::Series, "Show"),
    );
    let episode = analysis
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("explicit episode range");
    assert!(!episode.is_series_pack);
    assert_eq!(episode.season, None);
    assert!(episode.episode_numbers.is_empty());
    assert_eq!(
        episode.absolute_episode_numbers,
        (1..=316).collect::<Vec<_>>()
    );
    assert!(!episode.absolute_episode_numbers.contains(&317));
    assert!(!episode.full_season);
}

#[test]
fn bounded_range_in_complete_group_beats_all_seasons_marker() {
    let analysis = analyze_release_for_target(
        "Show Remake Complete (1-220, all seasons) [H.264] [Dual Audio]",
        &context(ContextFacetHint::Series, "Show"),
    );
    let episode = analysis
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("bounded range");
    assert!(!episode.is_series_pack);
    assert_eq!(episode.season, None);
    assert_eq!(
        episode.absolute_episode_numbers,
        (1..=220).collect::<Vec<_>>()
    );
    assert!(!episode.full_season);

    let candidate = analysis.best_candidate().expect("bounded range candidate");
    let projected = project_final_metadata(
        candidate.projected.clone(),
        &enrich_candidate(&analysis.tokens, candidate, &analysis.raw_input),
    );
    assert!(projected.is_dual_audio);
}

#[test]
fn complete_season_bounded_ranges_keep_season_relative_coverage() {
    for (release, season, end) in [
        ("Show Season 4 Complete (01-24)", 4, 24),
        ("Show Complete Season 1 01-24", 1, 24),
        ("Show Season 1 Complete EP 01-26", 1, 26),
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Series, "Show"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}"));
        assert_eq!(episode.season, Some(season), "{release}");
        assert_eq!(
            episode.episode_numbers,
            (1..=end).collect::<Vec<_>>(),
            "{release}"
        );
        assert!(!episode.full_season, "{release}");
        assert_eq!(
            episode.release_type,
            ParsedEpisodeReleaseType::RangePack,
            "{release}"
        );
    }

    let intervening_title = analyze_release_for_target(
        "Show Season 1 Complete Interlude 01-24",
        &context(ContextFacetHint::Series, "Show"),
    );
    assert!(
        !intervening_title
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_some_and(|episode| {
                episode.season == Some(1) && episode.episode_numbers == (1..=24).collect::<Vec<_>>()
            })
    );

    let invalid_scope = analyze_release_for_target(
        "Show All Seasons S01-S999",
        &context(ContextFacetHint::Series, "Show"),
    );
    assert!(
        !invalid_scope
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_some_and(|episode| episode.is_series_pack)
    );
}

#[test]
fn series_qualifiers_preserve_direct_bounds_and_singular_restrictions() {
    for release in [
        "Show Complete Series (01-12)",
        "Show All Seasons (01-12)",
        "Show Complete Series S01-S02 (01-12)",
        "Show Complete Series EP 01-12",
        "Show All Seasons Episodes 01-12",
        "Show Complete Series [S01-S02] [EP 001-024]",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}"));
        assert!(!episode.is_series_pack, "{release}");
        assert_eq!(episode.season, None, "{release}");
        assert_eq!(
            episode.absolute_episode_numbers,
            if release.contains("024") {
                (1..=24).collect::<Vec<_>>()
            } else {
                (1..=12).collect::<Vec<_>>()
            },
            "{release}"
        );
        assert!(
            !episode
                .absolute_episode_numbers
                .contains(if release.contains("024") { &25 } else { &13 }),
            "{release}"
        );
        assert!(!episode.full_season, "{release}");
    }

    for release in [
        "Show Complete Series Season 2",
        "Show Complete Series [Season 2]",
        "Show All Seasons Season 2",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}"));
        assert!(!episode.is_series_pack, "{release}");
        assert_eq!(episode.season_numbers, vec![2], "{release}");
    }

    let singular_range = analyze_release_for_target(
        "Show Complete Series Season 2 (01-12)",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let singular_range_episode = singular_range
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("season-relative bounded range");
    assert_eq!(singular_range_episode.season, Some(2));
    assert_eq!(
        singular_range_episode.episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
    assert!(singular_range_episode.absolute_episode_numbers.is_empty());
    assert!(!singular_range_episode.full_season);

    let singular_labeled_range = analyze_release_for_target(
        "Show Complete Series Season 2 EP 01-12",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let singular_labeled_episode = singular_labeled_range
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("season-relative labeled range");
    assert_eq!(singular_labeled_episode.season, Some(2));
    assert_eq!(
        singular_labeled_episode.episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
    assert!(singular_labeled_episode.absolute_episode_numbers.is_empty());

    let explicit_standard_range = analyze_release_for_target(
        "Show Complete Series S02E01-S02E12",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let explicit_standard_episode = explicit_standard_range
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("explicit standard range");
    assert_eq!(explicit_standard_episode.season, Some(2));
    assert_eq!(
        explicit_standard_episode.episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
    assert!(
        explicit_standard_episode
            .absolute_episode_numbers
            .is_empty()
    );

    for release in [
        "Show Complete Series [S01-S02] S02E01-S02E12",
        "Show Complete Series Season 1 S02E01-S02E12",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}"));
        assert_eq!(episode.season, Some(2), "{release}");
        assert_eq!(
            episode.episode_numbers,
            (1..=12).collect::<Vec<_>>(),
            "{release}"
        );
        assert!(episode.absolute_episode_numbers.is_empty(), "{release}");
    }

    let oversized_standard_endpoint = analyze_release_for_target(
        "Show Complete Series S02E01-S02E4294967295",
        &context(ContextFacetHint::Anime, "Show"),
    );
    assert!(
        oversized_standard_endpoint
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_none_or(|episode| episode.episode_numbers.len() <= 1)
    );

    for release in [
        "Show Complete Series Season 999",
        "Show All Seasons Season 999",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        assert!(
            !analysis
                .best_candidate()
                .and_then(|candidate| candidate.projected.episode.as_ref())
                .is_some_and(|episode| episode.is_series_pack),
            "{release}"
        );
    }
}

#[test]
fn extras_only_series_qualifiers_do_not_claim_episode_coverage() {
    for release in [
        "Show Complete Series Movies Only",
        "Show All Seasons OVA Only",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        let candidate = analysis
            .best_candidate()
            .unwrap_or_else(|| panic!("{release}"));
        assert!(
            !candidate
                .projected
                .episode
                .as_ref()
                .is_some_and(|episode| episode.is_series_pack),
            "{release}"
        );
        assert!(
            candidate
                .projected
                .parse_hints
                .iter()
                .any(|hint| hint == "identity:unresolved_pack_scope"),
            "{release}"
        );
    }
}

#[test]
fn localized_and_late_season_ranges_keep_explicit_bounds() {
    let localized = analyze_release_for_target(
        "Show [01-13TV全集+OVA]",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let localized_episode = localized
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("localized collection range");
    assert_eq!(localized_episode.season, None);
    assert_eq!(
        localized_episode.absolute_episode_numbers,
        (1..=13).collect::<Vec<_>>()
    );
    assert!(!localized_episode.full_season);

    let late_scope = analyze_release_for_target(
        "Show 01-12 S01 Batch",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let late_scope_episode = late_scope
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("late bounded season annotation");
    assert_eq!(late_scope_episode.season, Some(1));
    assert_eq!(
        late_scope_episode.episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
    assert!(late_scope_episode.absolute_episode_numbers.is_empty());
    assert!(!late_scope_episode.full_season);

    let roman_season = analyze_release_for_target(
        "Show Season I 1-24 Complete",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let roman_season_episode = roman_season
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("roman season range");
    assert_eq!(roman_season_episode.season, Some(1));
    assert_eq!(
        roman_season_episode.episode_numbers,
        (1..=24).collect::<Vec<_>>()
    );
    assert!(roman_season_episode.absolute_episode_numbers.is_empty());

    let unrelated_suffix =
        analyze_release_for_target("Show [01-13TV]", &context(ContextFacetHint::Anime, "Show"));
    assert!(
        !unrelated_suffix
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_some_and(|episode| episode.absolute_episode_numbers == (1..=13).collect::<Vec<_>>())
    );

    let split_season_range = analyze_release_for_target(
        "Show S2 - 01-13 [Batch]",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let split_season_episode = split_season_range
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("split season range");
    assert_eq!(split_season_episode.season, Some(2));
    assert_eq!(
        split_season_episode.episode_numbers,
        (1..=13).collect::<Vec<_>>()
    );
    assert_eq!(
        split_season_episode.release_type,
        ParsedEpisodeReleaseType::MultiEpisode
    );

    for release in [
        "Show 1-25 Complete [Season 1]",
        "Show (01-24 Complete Batch) (Season 3)",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}"));
        let expected_season = if release.contains("Season 1") { 1 } else { 3 };
        assert_eq!(episode.season, Some(expected_season), "{release}");
        assert!(episode.absolute_episode_numbers.is_empty(), "{release}");
        assert!(!episode.full_season, "{release}");
    }

    let title_season = analyze_release_for_target(
        "Known Anime S2 [01-12TV全集] [1080p]",
        &context(ContextFacetHint::Anime, "Known Anime S2"),
    );
    let title_season_episode = title_season
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("localized global range after title season token");
    assert_eq!(title_season_episode.season, None);
    assert_eq!(
        title_season_episode.absolute_episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );

    let roman_title_season = analyze_release_for_target(
        "Known Anime Season I 1-12 (Complete)",
        &context(ContextFacetHint::Anime, "Known Anime Season I"),
    );
    let roman_title_episode = roman_title_season
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("global range after roman title season token");
    assert_eq!(roman_title_episode.season, None);
    assert_eq!(
        roman_title_episode.absolute_episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
}

#[test]
fn mixed_season_episode_endpoints_remain_partial_named_scope() {
    for release in [
        "Show S01-S03E45",
        "Show S01E001-S02E156",
        "Show S01-S03E82+(S01 Remake)",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        let episode = analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .unwrap_or_else(|| panic!("{release}"));
        assert_eq!(episode.season, None, "{release}");
        assert_eq!(
            episode.season_numbers,
            if release.contains("S03") {
                vec![1, 2, 3]
            } else {
                vec![1, 2]
            },
            "{release}"
        );
        assert!(episode.is_multi_season, "{release}");
        assert!(!episode.full_season, "{release}");
    }
}

#[test]
fn jpbd_is_blu_ray_with_title_and_compound_group_protection() {
    let technical = analyze_release_for_target(
        "Show S01E01 [JPBD] [x264]",
        &context(ContextFacetHint::Anime, "Show"),
    );
    assert_eq!(
        technical
            .best_candidate()
            .and_then(|candidate| source_label(candidate.projected.source.as_ref())),
        Some("BluRay")
    );

    let title = analyze_release_for_target(
        "Known Anime JPBD S01E01",
        &context(ContextFacetHint::Anime, "Known Anime JPBD"),
    );
    assert_eq!(
        title
            .best_candidate()
            .and_then(|candidate| source_label(candidate.projected.source.as_ref())),
        None
    );

    let existing_blu_ray = analyze_release_for_target(
        "[BD] Show S01E01",
        &context(ContextFacetHint::Anime, "Show"),
    );
    assert_eq!(
        existing_blu_ray
            .best_candidate()
            .and_then(|candidate| source_label(candidate.projected.source.as_ref())),
        Some("BluRay")
    );

    let compound_group = analyze_release_for_target(
        "[GroupJPBD] Show S01E01",
        &context(ContextFacetHint::Anime, "Show"),
    );
    assert_eq!(
        compound_group
            .best_candidate()
            .and_then(|candidate| source_label(candidate.projected.source.as_ref())),
        None
    );
}

#[test]
fn oversized_season_ranges_remain_unresolved_without_partial_fallback() {
    for release in [
        "Show S01-S999+OVA",
        "Show S01-S02+S999",
        "Show S999",
        "Show S01-S4294967296+OVA",
        "Show Season101",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        assert!(
            !analysis
                .best_candidate()
                .and_then(|candidate| candidate.projected.episode.as_ref())
                .is_some_and(|episode| {
                    episode.is_series_pack
                        || episode.season_numbers.len() > 100
                        || episode.season.is_some_and(|season| season > 100)
                }),
            "{release}"
        );
    }

    for release in [
        "Show S01-S4294967295+OVA",
        "Show S01-S4294967296+OVA",
        "Show Season101",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Anime, "Show"));
        assert!(
            analysis.best_candidate().is_some_and(|candidate| {
                candidate
                    .projected
                    .parse_hints
                    .iter()
                    .any(|hint| hint == "identity:oversized_season_range_scope")
            }),
            "{release}"
        );
    }

    let standalone = analyze_release_for_target(
        "Show S01E01 S01-S101",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let standalone_episode = standalone
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("explicit standalone episode");
    assert_eq!(standalone_episode.season, Some(1));
    assert_eq!(standalone_episode.episode_numbers, vec![1]);
    assert!(
        !standalone
            .parse_hints
            .iter()
            .any(|hint| hint == "identity:unresolved_pack_scope")
    );

    let protected_title = analyze_release_for_target(
        "Show Season101",
        &context(ContextFacetHint::Anime, "Show Season101"),
    );
    assert!(
        !protected_title
            .parse_hints
            .iter()
            .any(|hint| hint == "identity:unresolved_pack_scope")
    );

    let leading_group = analyze_release_for_target(
        "[Group-S101] Show",
        &context(ContextFacetHint::Movie, "Show"),
    );
    assert!(
        !leading_group
            .parse_hints
            .iter()
            .any(|hint| hint == "identity:unresolved_pack_scope")
    );
}

#[test]
fn multi_season_scope_with_direct_numeric_range_keeps_global_bounds() {
    let analysis = analyze_release_for_target(
        "Show S01-S02+OVA 001-024 [Batch]",
        &context(ContextFacetHint::Anime, "Show"),
    );
    let episode = analysis
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("multi-season bounded range");
    assert_eq!(episode.season, None);
    assert_eq!(
        episode.absolute_episode_numbers,
        (1..=24).collect::<Vec<_>>()
    );
    assert!(!episode.is_series_pack);
    assert!(!episode.full_season);
}

#[test]
fn explicit_single_episode_markers_beat_series_pack_markers() {
    let analysis = analyze_release_for_target(
        "Show.S05E12.The.Complete.Series.720p",
        &context(ContextFacetHint::Series, "Show"),
    );
    let episode = analysis
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("single episode should win over complete-series marker");
    assert_eq!(
        episode.release_type,
        crate::ParsedEpisodeReleaseType::SingleEpisode
    );
    assert_eq!(episode.season, Some(5));
    assert_eq!(episode.episode_numbers, vec![12]);

    for release in [
        "Show.S01-S03.S02E05.mkv",
        "Show.S01+S02.S02E05.1080p.WEB-DL",
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Series, "Show"));
        assert!(
            !analysis
                .best_candidate()
                .and_then(|candidate| candidate.projected.episode.as_ref())
                .is_some_and(|episode| episode.is_series_pack),
            "{release}: {:?}",
            analysis.tokens
        );
    }
}

#[test]
fn movie_ova_and_bare_complete_markers_are_not_series_packs() {
    for (release, title) in [
        (
            "The Harbor of Signals Complete Movie Series [BD 1080p]",
            "The Harbor of Signals",
        ),
        (
            "Meridian Marmalade Complete OVA Series [BD 1080p]",
            "Meridian Marmalade",
        ),
        ("Show Complete Original Series [BD 1080p]", "Show"),
        ("Show Complete Subbed Collection [BD 1080p]", "Show"),
        (
            "Quiet Meridian Season 01 to 09 [BD 1080p]",
            "Quiet Meridian",
        ),
        ("Quietfall Complete [BD 1080p]", "Quietfall"),
        ("Show 01-24 [BD 1080p]", "Show"),
    ] {
        let analysis =
            analyze_release_for_target(release, &context(ContextFacetHint::Series, title));
        assert!(
            !analysis
                .best_candidate()
                .and_then(|candidate| candidate.projected.episode.as_ref())
                .is_some_and(|episode| episode.is_series_pack),
            "{release}"
        );
    }
}

#[test]
fn all_seasons_is_a_scoped_series_marker() {
    let analysis = analyze_release_for_target(
        "Show All Seasons [BD 1080p]",
        &context(ContextFacetHint::Series, "Show"),
    );
    assert!(
        analysis
            .best_candidate()
            .and_then(|candidate| candidate.projected.episode.as_ref())
            .is_some_and(|episode| episode.is_series_pack)
    );
}

#[test]
fn parenthetical_season_batch_keeps_exact_episode_range() {
    let analysis = analyze_release_for_target(
        "Show Complete Season 3 (01-12) [Batch] [BD 1080p]",
        &context(ContextFacetHint::Series, "Show"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");
    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, (1..=12).collect::<Vec<_>>());
    assert!(!episode.full_season);
}

#[test]
fn dimensions_do_not_suppress_explicit_season_ranges() {
    let analysis = analyze_release_for_target(
        "Show S01-S02 1920x1080 [BD]",
        &context(ContextFacetHint::Series, "Show"),
    );
    let episode = analysis
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.as_ref())
        .expect("season range should remain a pack");
    assert!(episode.is_series_pack);
    assert_eq!(episode.season_numbers, vec![1, 2]);
}

#[test]
fn parenthetical_standard_identity_beats_prefixed_absolute_number() {
    let mut target = context(
        ContextFacetHint::Anime,
        "Silver Horizon Beyond Harbor's End",
    );
    target.aliases.push(ContextAlias {
        season: None,
        name: "Sora no Vale".to_string(),
    });

    let analysis = analyze_release_for_target(
        "[YukiSubs] Sora no Vale - 29 (S02E01) (WEB 1080p HEVC EAC-3).mkv",
        &target,
    );
    let episode = analysis
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .as_ref()
        .expect("episode");

    assert_eq!(episode.season, Some(2));
    assert_eq!(episode.episode_numbers, vec![1]);
}

#[test]
fn series_facet_with_episode_context_can_recover_absolute_episode() {
    let mut target = context(ContextFacetHint::Series, "Yalimkan");
    target.known_years.push(2026);
    target.episodes.push(ContextEpisode {
        season: None,
        episode: None,
        absolute_number: Some(29),
        air_date: None,
        title: None,
        title_aliases: Vec::new(),
    });

    let analysis = analyze_release_for_target(
        "Yalimkan.29.Blm.21.04.2026.1080p.DSNP.WEB-DL.TR.AAC2.0.H.264-TURG",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(episode.absolute_episode, Some(29));
    assert_eq!(candidate.projected.quality.as_deref(), Some("1080p"));
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEB-DL")
    );
}

#[test]
fn movie_facet_with_episode_context_can_recover_absolute_episode() {
    let mut target = context(ContextFacetHint::Movie, "Yalimkan");
    target.known_years.push(2026);
    target.episodes.push(ContextEpisode {
        season: None,
        episode: None,
        absolute_number: Some(29),
        air_date: None,
        title: None,
        title_aliases: Vec::new(),
    });

    let analysis = analyze_release_for_target(
        "Yalimkan.29.Blm.21.04.2026.1080p.DSNP.WEB-DL.TR.AAC2.0.H.264-TURG",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(episode.absolute_episode, Some(29));
}

#[test]
fn service_tokens_project_to_canonical_service_names() {
    let mut target = context(ContextFacetHint::Movie, "Askari");
    target.known_years.push(2001);

    let analysis =
        analyze_release_for_target("askari.2001.amzn.web-dl.dd.2.0.h.264-playweb", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        streaming_service_label(candidate.projected.streaming_service.as_ref()),
        Some("Amazon")
    );
}

#[test]
fn distilled_service_tokens_beyond_the_legacy_list_project_to_their_service() {
    let mut series = context(ContextFacetHint::Series, "Umibe Signal");
    series.episodes.push(ContextEpisode {
        season: Some(1),
        episode: Some(1),
        ..Default::default()
    });
    let analysis = analyze_release_for_target("Umibe.Signal.S01.ABEMA.WEB-DL", &series);
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        streaming_service_label(candidate.projected.streaming_service.as_ref()),
        Some("ABEMA")
    );

    let mut movie = context(ContextFacetHint::Movie, "Copper Kettle");
    movie.known_years.push(2019);
    let analysis = analyze_release_for_target("Copper.Kettle.2019.ITVX.WEB-DL", &movie);
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        streaming_service_label(candidate.projected.streaming_service.as_ref()),
        Some("ITVX")
    );
}

#[test]
fn web_adjacent_service_tokens_need_the_web_marker_to_count() {
    // Upstream's own pattern for NOW is `\b(now)\b[ ._-]web[ ._-]?(dl|rip)?\b`,
    // so the token names the service only when a WEB marker follows it.
    let mut series = context(ContextFacetHint::Series, "Glass Harbor");
    series.episodes.push(ContextEpisode {
        season: Some(1),
        episode: Some(3),
        ..Default::default()
    });
    let analysis = analyze_release_for_target("Glass.Harbor.S01E03.NOW.WEB-DL.1080p", &series);
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        streaming_service_label(candidate.projected.streaming_service.as_ref()),
        Some("NOW")
    );

    // The same word inside a title, with no WEB marker after it, is a title word.
    let mut movie = context(ContextFacetHint::Movie, "Now You Return");
    movie.known_years.push(2024);
    let analysis = analyze_release_for_target("Now.You.Return.2024.1080p.BluRay", &movie);
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        streaming_service_label(candidate.projected.streaming_service.as_ref()),
        None
    );
}

#[test]
fn web_adjacent_service_token_inside_a_title_does_not_claim_the_release() {
    // `IT` is upstream's iTunes tag, but only next to a WEB marker. Here the
    // release *is* a WEB-DL, so a policy-free lookup would tag it iTunes on the
    // strength of a title word four tokens earlier.
    let mut movie = context(ContextFacetHint::Movie, "It Rains In Portmere");
    movie.known_years.push(2024);
    let analysis = analyze_release_for_target("It.Rains.In.Portmere.2024.1080p.WEB-DL", &movie);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        streaming_service_label(candidate.projected.streaming_service.as_ref()),
        None
    );
    assert_eq!(candidate.projected.normalized_title, "IT RAINS IN PORTMERE");
}

#[test]
fn unicode_case_and_out_of_corpus_metadata_parse_without_fixture_bias() {
    let mut target = context(ContextFacetHint::Movie, "Éclair Monstra");
    target.known_years.push(2024);

    let analysis =
        analyze_release_for_target("éclair.monstra.2024.576p.WEB-DL.VVC.OPUS.2.0-GRP", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    // Normalized titles are accent-folded matching keys; raw display fields
    // keep their accents.
    assert_eq!(candidate.projected.normalized_title, "ECLAIR MONSTRA");
    assert_eq!(candidate.projected.quality.as_deref(), Some("576p"));
    assert_eq!(
        candidate.projected.video_codec.as_ref(),
        Some(&VideoCodec::Vvc)
    );
    assert_eq!(
        audio_label(candidate.projected.audio.as_ref()),
        Some("OPUS")
    );
    assert_eq!(candidate.projected.audio_channels.as_deref(), Some("2.0"));
}

#[test]
fn fused_standard_episode_suffix_accepts_unseen_resolution() {
    let analysis = analyze_release_for_target(
        "Out.Show.S01E01576p.WEB-DL.VVC-Group",
        &context(ContextFacetHint::Series, "Out Show"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![1]);
    assert_eq!(candidate.projected.quality.as_deref(), Some("576p"));
}

#[test]
fn generic_external_ids_parse_beyond_imdb() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target(
        "Movie.Title.2024.1080p.WEB-DL.TMDB.12345.TVDB.67890.IMDB.tt7654321",
        &target,
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(projected.imdb_id.as_deref(), Some("tt7654321"));
    assert_eq!(projected.tmdb_id.as_deref(), Some("12345"));
    assert_eq!(projected.tvdb_id.as_deref(), Some("67890"));
    assert!(
        projected
            .external_ids
            .iter()
            .any(|id| { id.source == ExternalIdSource::Tmdb && id.value == "12345" })
    );
    assert!(
        projected
            .external_ids
            .iter()
            .any(|id| { id.source == ExternalIdSource::Tvdb && id.value == "67890" })
    );
}

#[test]
fn numeric_anime_title_uses_context_before_absolute_episode() {
    let mut target = context(ContextFacetHint::Anime, "77");
    target.episodes.push(ContextEpisode {
        absolute_number: Some(11),
        ..Default::default()
    });

    let analysis = analyze_release_for_target("77 - 11 [1080p]", &target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.projected.normalized_title, "77");
    assert_eq!(candidate.family, ParseFamily::AnimeAbsolute);
    assert_eq!(episode.absolute_episode_numbers, vec![11]);
}

#[test]
fn an_alias_ending_in_a_number_keeps_the_dash_number_as_the_episode() {
    for alias in ["Harbor Watch 1978", "Harbor Watch 0080", "Harbor 1978"] {
        for with_absolutes in [false, true] {
            let mut target = context(ContextFacetHint::Anime, "Copper Lantern");
            target.aliases.push(ContextAlias {
                name: alias.to_string(),
                season: None,
            });
            if with_absolutes {
                target.episodes = (1..=26)
                    .map(|number| ContextEpisode {
                        season: Some(1),
                        episode: Some(number),
                        absolute_number: Some(number),
                        ..Default::default()
                    })
                    .collect();
            }
            for number in [1, 12, 26] {
                let raw = format!("[Grp] {alias} - {number:02} [BD 1080p FLAC] [A1B2C3D4]");
                let analysis = analyze_release_for_target(&raw, &target);
                let candidate = analysis.best_candidate().expect(&raw);
                let episode = candidate.projected.episode.as_ref().expect(&raw);
                assert_eq!(candidate.family, ParseFamily::AnimeAbsolute, "{raw}");
                assert_eq!(episode.season, None, "{raw}");
                assert_eq!(episode.absolute_episode_numbers, vec![number], "{raw}");
                assert!(episode.episode_numbers.is_empty(), "{raw}");
            }
        }
    }
}

#[test]
fn short_service_alias_can_remain_a_title_word() {
    let mut target = context(ContextFacetHint::Movie, "Max Lantern");
    target.known_years.push(1985);

    let analysis = analyze_release_for_target("Max.Lantern.1985.480p.DVD.MPEG2.MP3-GRP", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "MAX LANTERN");
    assert_eq!(
        candidate.projected.video_codec.as_ref(),
        Some(&VideoCodec::Mpeg2)
    );
    assert_eq!(audio_label(candidate.projected.audio.as_ref()), Some("MP3"));
}

#[test]
fn release_group_preserves_dotted_and_hyphenated_suffixes() {
    let mut target = context(ContextFacetHint::Movie, "The Moment");
    target.known_years.push(2026);

    let analysis =
        analyze_release_for_target("the.moment.2026.1080p.bluray.x264.aac5.1-yts.bz", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.release_group.as_deref(), Some("yts.bz"));
}

#[test]
fn release_group_keeps_dot_separated_tags_out_of_terminal_group() {
    for facet in [
        ContextFacetHint::Movie,
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
    ] {
        for tag in ["TextTag", "iNTERNAL", "RERiP", "NFO", "Goki"] {
            let raw = format!("Quiet.Meridian.2026.WEB-DL.1080p.{tag}-TAoE");
            let analysis = analyze_release_for_target(&raw, &context(facet, "Quiet Meridian"));
            let candidate = analysis.best_candidate().expect("best candidate");
            assert_eq!(
                candidate.projected.release_group.as_deref(),
                Some("TAoE"),
                "{raw}"
            );
            let span = candidate.zones.release_group_span.expect("group span");
            assert_eq!(
                analysis.tokens[span.start_token..span.end_token]
                    .iter()
                    .map(|token| token.raw.as_str())
                    .collect::<Vec<_>>(),
                ["TAoE"],
                "{raw}"
            );
        }
    }
}

#[test]
fn release_group_preserves_dot_delimited_compound_and_its_token_span() {
    for facet in [
        ContextFacetHint::Movie,
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
    ] {
        for marker in ["2026", "S01E01"] {
            let raw = format!("Quiet.Meridian.{marker}.WEB-DL.1080p.Files-x");
            let analysis = analyze_release_for_target(&raw, &context(facet, "Quiet Meridian"));
            let candidate = analysis.best_candidate().expect("best candidate");
            assert_eq!(
                candidate.projected.release_group.as_deref(),
                Some("Files-x"),
                "{raw}"
            );
            let span = candidate
                .zones
                .release_group_span
                .expect("classified group");
            assert_eq!(
                analysis.tokens[span.start_token..span.end_token]
                    .iter()
                    .map(|token| token.raw.as_str())
                    .collect::<Vec<_>>(),
                ["Files", "x"],
                "{raw}",
            );
            assert_eq!(candidate.projected.source, Some(ReleaseSource::WebDl));
            assert_eq!(candidate.projected.quality.as_deref(), Some("1080p"));
        }
    }
}

#[test]
fn leading_fansub_group_beats_trailing_batch_group() {
    let analysis = analyze_release_for_target(
        "[HorribleSubs] Harbor Wraith [01-12] [720p] [Batch]",
        &context(ContextFacetHint::Anime, "Harbor Wraith"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("HorribleSubs")
    );
}

#[test]
fn suffix_group_after_episode_subtitle_beats_earlier_hyphen_text() {
    let analysis = analyze_release_for_target(
        "Barns.Beneath.the.Gavel.S28E75-One.Man.and.His.Cart.WEB-DL.H.264-W45Ps",
        &context(ContextFacetHint::Series, "Barns Beneath the Gavel"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.release_group.as_deref(), Some("W45Ps"));
}

#[test]
fn suffix_group_ignores_parenthetical_alt_title_and_language_markers() {
    let analysis = analyze_release_for_target(
        "Silver Horizon.Beyond.Journeys.End.S02E01.1080p.CR.WEB-DL.AAC2.0.H.264-VARYG.(Sousou.no.Silver Horizon.Multi-Subs)",
        &context(ContextFacetHint::Anime, "Silver Horizon Beyond the Vale"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.release_group.as_deref(), Some("VARYG"));
}

/// An episode title with a parenthesised part, in a name with no technical
/// tag after the episode marker, carries no group.
#[test]
fn parenthesised_part_of_an_untagged_episode_title_is_not_a_group() {
    for (name, title) in [
        (
            "Sample Show (2000) S01E04 Original Name (Translated Name).mkv",
            "Sample Show",
        ),
        (
            "Sample Show (2000) S01E04 Original Name (Translated Name).mkv",
            "",
        ),
        ("Sample Show S01E04 Long Way Home (Part One)", "Sample Show"),
        ("Sample Show S01E04 Long Way Home (Part-One)", "Sample Show"),
        ("Sample Show S01E04 Long Way Home (Pt. 1)", "Sample Show"),
        (
            "Sample.Show.S01E04.Long.Way.Home.(Part-One).mkv",
            "Sample Show",
        ),
        ("Sample Show - 1x04 - Original Name (Alt)", "Sample Show"),
    ] {
        let analysis = analyze_release_for_target(name, &context(ContextFacetHint::Series, title));
        let candidate = analysis.best_candidate().expect("best candidate");
        assert_eq!(candidate.projected.release_group, None, "{name}");
    }
    // A tag after the marker, or a parenthesis straight after it, keeps the
    // parenthesis a group.
    for (name, group) in [
        (
            "Sample Show S01E04 Original Name 1080p WEB-DL (Grouply)",
            "Grouply",
        ),
        ("Sample Show - 01 (Grouply)", "Grouply"),
        // A season pack is never read this way.
        ("Sample Show S01 Complete (Grouply)", "Grouply"),
        // A language or edition tag after the marker is a tag.
        ("Sample Show S01E04 Title German (Grouply)", "Grouply"),
        // Two episodes are not a single-episode name.
        ("Sample Show S01E04E05 Title Words (Grouply)", "Grouply"),
        // A title that already holds a bracketed part keeps the group.
        (
            "Sample Show S01E04 Long Way Home (Part 1) (Grouply)",
            "Grouply",
        ),
        (
            "Sample Show - S01E04 - Long Way Home (Part One) (Grouply).mkv",
            "Grouply",
        ),
    ] {
        let analysis =
            analyze_release_for_target(name, &context(ContextFacetHint::Series, "Sample Show"));
        let candidate = analysis.best_candidate().expect("best candidate");
        assert_eq!(
            candidate.projected.release_group.as_deref(),
            Some(group),
            "{name}"
        );
    }
}

/// A movie name is never read as an episode title: its closing parenthesis
/// after an edition stays the group.
#[test]
fn parenthesised_group_after_a_movie_edition_stays_the_group() {
    let analysis = analyze_release_for_target(
        "Sample Movie (2019) Directors Cut (Grouply)",
        &context(ContextFacetHint::Movie, "Sample Movie"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("Grouply")
    );
}

/// A known release group in the closing parenthesis of an untagged episode
/// name stays the group. The list is process-wide, so the test puts back an
/// empty one.
#[test]
fn a_known_group_closing_an_untagged_episode_name_stays_the_group() {
    crate::set_known_release_groups([crate::KnownReleaseGroupEntry {
        key: "Grouply",
        place: crate::KnownReleaseGroupPlace::Tail,
        word_risk: Some(0.0),
    }]);
    let analysis = analyze_release_for_target(
        "Sample Show S01E04 Original Name (Grouply)",
        &context(ContextFacetHint::Series, "Sample Show"),
    );
    crate::set_known_release_groups([]);
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("Grouply")
    );
}

#[test]
fn suffix_group_does_not_capture_hyphenated_words_in_trailing_title() {
    let analysis = analyze_release_for_target(
        "Emberfall.S17E11.720p.DSNP.WEB-DL.AAC2.0.H.264-PiroRips.mkv (Emberfall - Iron Eclipse)",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("PiroRips")
    );
}

#[test]
fn release_group_skips_embedded_suffix_inside_large_metadata_bracket() {
    let mut target = context(ContextFacetHint::Movie, "The Fieldhands");
    target.known_years.push(2023);

    let analysis = analyze_release_for_target(
        "The.Fieldhands.[2023].[1080p.BluRay.x265.SDR.DDP.5.1.Dual-DarQ.HONE]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.release_group, None);
}

#[test]
fn release_group_preserves_short_hyphenated_prefix() {
    let mut target = context(ContextFacetHint::Movie, "Nilavu Maalai Ulagam");
    target.known_years.push(2026);

    let analysis = analyze_release_for_target(
        "Nilavu.Maalai.Ulagam.2026.Tamil.2160p.SNXT.WEB-DL.DDP5.1.H.265-PMi-XDMovies",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("PMi-XDMovies")
    );
}

#[test]
fn release_group_uses_terminal_component_for_two_part_p2p_suffix() {
    let mut target = context(ContextFacetHint::Series, "Ironbound");
    target.known_years.push(2021);

    let analysis = analyze_release_for_target(
        "Ironbound.2021.S04E07.DONT.DO.ANYTHING.RASH.1080p.AMZN.Webrip.AV1.10bit.EAC3.5.1-Goki-TAoE",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.release_group.as_deref(), Some("TAoE"));
}

#[test]
fn release_group_skips_trailing_repost_tags() {
    let mut target = context(ContextFacetHint::Movie, "Lantern Ridge");
    target.known_years.push(2019);

    for (release, expected) in [
        (
            "Lantern.Ridge.2019.REMUX.UHD.BluRay.2160p.HEVC.10bit.HDR.Atmos.DTS-HD.MA.7.1-VRT3X-AsRequested",
            "VRT3X",
        ),
        (
            "Lantern.Ridge.2019.1080p.BluRay.x264.DTS-VRT3X-Obfuscated",
            "VRT3X",
        ),
        (
            "Lantern.Ridge.2019.1080p.WEB-DL.DDP5.1.H.264-VRT3X-Rakuvfinhel",
            "VRT3X",
        ),
        (
            "Lantern.Ridge.2019.1080p.BluRay.x264.DTS-Qorl-VRT3X",
            "VRT3X",
        ),
    ] {
        let analysis = analyze_release_for_target(release, &target);
        let candidate = analysis.best_candidate().expect("best candidate");
        assert_eq!(
            candidate.projected.release_group.as_deref(),
            Some(expected),
            "{release}"
        );
    }
}

#[test]
fn bracketed_short_hyphenated_release_group_preserves_both_parts() {
    let analysis = analyze_release_for_target(
        "Emberfall - 224 - 3 vs 1 Battle! Rangiku's Crisis [C-W].avi",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.release_group.as_deref(), Some("C-W"));
}

/// An anime group name can be hyphenated. The finalizer used to keep only the
/// final element, because it absorbed a preceding hyphenated token just when it
/// was three characters or shorter.
#[test]
fn anime_release_group_keeps_the_whole_hyphenated_suffix() {
    let target = context(ContextFacetHint::Anime, "Show A");

    for (release, expected) in [
        (
            "Show A S01E02 MULTi 1080p NF WEB-DL AAC2.0 AV1-Group-Raws (READNFO, VF, FRENCH, SUBFRENCH, VOSTFR, Alias)",
            "Group-Raws",
        ),
        (
            "Show A S01E01 1080p WEB-DL AAC2.0 H.264-Group-Raws",
            "Group-Raws",
        ),
        ("Show A S01E01 1080p WEB-DL AAC2.0 H.264-Foo-Bar", "Foo-Bar"),
    ] {
        let analysis = analyze_release_for_target(release, &target);
        let candidate = analysis.best_candidate().expect("best candidate");
        assert_eq!(
            candidate.projected.release_group.as_deref(),
            Some(expected),
            "{release}"
        );
    }
}

#[test]
fn anime_release_group_does_not_absorb_audio_or_subtitle_tags() {
    let target = context(ContextFacetHint::Anime, "Show A");
    for tag in ["Dual-Audio", "Multi-Subs", "Multi-Audio"] {
        for release in [
            format!("Show A S01E01 1080p WEB-DL H.264-{tag}-Group-Raws"),
            format!("Show A S01E01 1080p WEB-DL H.264 [{tag}] [Group-Raws]"),
        ] {
            let analysis = analyze_release_for_target(&release, &target);
            assert_eq!(
                analysis
                    .best_candidate()
                    .unwrap()
                    .projected
                    .release_group
                    .as_deref(),
                Some("Group-Raws"),
                "{release}"
            );
        }
    }
}

#[test]
fn episode_titles_and_edition_tags_do_not_invent_release_groups() {
    let target = context(ContextFacetHint::Series, "Show C");
    let mut unexpected_groups = Vec::new();
    for release in [
        "Show C (2005) - S02E01 - The Episode Name [WEBDL-1080p][EAC3 2.0][x264]",
        "Show C (2005) - S02E01 - Pilot [WEBDL-1080p][EAC3 2.0][x264]",
        "Show C S02E01 [WEBDL-1080p][EAC3 2.0][x264][CAST]",
        "Show C S02E01 [WEBDL-1080p][EAC3 2.0][x264] {Diamond Edition}",
    ] {
        let analysis = analyze_release_for_target(release, &target);
        let candidate = analysis.best_candidate().expect("best candidate");
        if let Some(group) = &candidate.projected.release_group {
            unexpected_groups.push((release, group.clone()));
        }
    }
    assert!(unexpected_groups.is_empty(), "{unexpected_groups:?}");
    for release in [
        "Show C (2005) - S02E01 - The Episode Name [WEBDL-1080p][EAC3 2.0][x264]-ValidGroup",
        "Show C S02E01 [WEBDL-1080p][EAC3 2.0][x264]-ValidGroup [CAST]",
        "Show C S02E01 [WEBDL-1080p][EAC3 2.0][x264]-ValidGroup {Diamond Edition}",
    ] {
        let analysis = analyze_release_for_target(release, &target);
        assert_eq!(
            analysis
                .best_candidate()
                .expect("best candidate")
                .projected
                .release_group
                .as_deref(),
            Some("ValidGroup"),
            "{release}"
        );
    }
}

#[test]
fn terminal_language_adjacent_token_can_be_release_group() {
    let mut target = context(
        ContextFacetHint::Movie,
        "Yarindan Kalan Izler Echoes of Him",
    );
    target.known_years.push(2026);

    let analysis = analyze_release_for_target(
        "Yarindan.Kalan.Izler.Echoes.of.Him.2026.WEBDLRip.m1080p.X265.10bit.AAC.5.1.Turkce.TurkSeeD",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("TurkSeeD")
    );
}

#[test]
fn compound_source_suffix_is_not_captured_as_release_group() {
    let mut target = context(ContextFacetHint::Movie, "Askari");
    target.known_years.push(2001);

    let analysis =
        analyze_release_for_target("askari.2001.amzn.web-dl.dd.2.0.h.264-playWEB", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("playWEB")
    );
}

#[test]
fn enrichment_fills_split_video_codec_and_audio_channels() {
    let mut target = context(ContextFacetHint::Movie, "Kestrel of the Reeds");
    target.known_years.push(1998);

    let analysis = analyze_release_for_target(
        "Kestrel.of.the.Reeds.1998.DVDRip.HebDub.AAC2.0.H.264-T00LBAR",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.video_codec.as_ref(),
        Some(&VideoCodec::H264)
    );
    assert_eq!(candidate.projected.audio_channels.as_deref(), Some("2.0"));
}

#[test]
fn parser_canonicalizes_h264_family_video_codec_tokens() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    for raw in [
        "Movie.Title.2024.1080p.BluRay.h264-GRP",
        "Movie.Title.2024.1080p.BluRay.x264-GRP",
        "Movie.Title.2024.1080p.BluRay.AVC-GRP",
    ] {
        let analysis = analyze_release_for_target(raw, &target);
        let candidate = analysis.best_candidate().expect("best candidate");

        assert_eq!(
            candidate.projected.video_codec.as_ref(),
            Some(&VideoCodec::H264),
            "{raw}"
        );
    }
}

#[test]
fn parser_canonicalizes_h265_family_video_codec_tokens() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    for raw in [
        "Movie.Title.2024.2160p.WEB-DL.hevc-GRP",
        "Movie.Title.2024.2160p.WEB-DL.h265-GRP",
        "Movie.Title.2024.2160p.WEB-DL.x265-GRP",
    ] {
        let analysis = analyze_release_for_target(raw, &target);
        let candidate = analysis.best_candidate().expect("best candidate");

        assert_eq!(
            candidate.projected.video_codec.as_ref(),
            Some(&VideoCodec::H265),
            "{raw}"
        );
    }
}

#[test]
fn enrichment_extracts_split_dts_ma_audio() {
    let mut target = context(ContextFacetHint::Movie, "The Warden of Ash");
    target.known_years.push(1939);

    let analysis = analyze_release_for_target(
        "The.Warden.of.Ash.1939.2160p.MA.WEB-DL.DTS-HD.MA.5.1.H.265-FLUX",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        audio_label(candidate.projected.audio.as_ref()),
        Some("DTSMA")
    );
    assert_eq!(candidate.projected.audio_channels.as_deref(), Some("5.1"));
}

#[test]
fn enrichment_extracts_fused_dts_hd_audio() {
    let mut target = context(ContextFacetHint::Movie, "Boiler Shift");
    target.known_years.push(1990);

    let analysis = analyze_release_for_target(
        "Boiler.Shift.1990.REMASTERED.1080p.BluRay.REMUX.Dts-HDMa5.1.AVC-d3g",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        audio_label(candidate.projected.audio.as_ref()),
        Some("DTSHD")
    );
}

#[test]
fn enrichment_extracts_bare_dd_with_split_channels() {
    let mut target = context(ContextFacetHint::Movie, "Askari");
    target.known_years.push(2001);

    let analysis =
        analyze_release_for_target("askari.2001.amzn.web-dl.dd.2.0.h.264-playweb", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(audio_label(candidate.projected.audio.as_ref()), Some("AC3"));
    assert_eq!(candidate.projected.audio_channels.as_deref(), Some("2.0"));
}

#[test]
fn standalone_channel_count_without_audio_codec_is_not_projected() {
    let mut target = context(ContextFacetHint::Movie, "Tow");
    target.known_years.push(2025);

    let analysis =
        analyze_release_for_target("tow.2025.1080p.10biwebrip.6ch.x265.hevc-psa", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.audio_channels, None);
}

#[test]
fn labeled_episode_range_stays_multi_episode() {
    let analysis = analyze_release_for_target(
        "[EDG] EMBERFALL EP 1-30 [DVD R2 X264 Hi10]",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    assert_eq!(
        candidate
            .projected
            .episode
            .as_ref()
            .map(|episode| episode.release_type),
        Some(ParsedEpisodeReleaseType::RangePack)
    );
}

#[test]
fn labeled_single_episode_does_not_become_range_pack() {
    let mut target = context(ContextFacetHint::Anime, "Clockwork Cat");
    target.known_years.push(2005);
    target.episodes = vec![ContextEpisode {
        absolute_number: Some(911),
        ..Default::default()
    }];

    let analysis = analyze_release_for_target(
        "[Ommex] Clockwork Cat (2005) Episode 911 [ENG SUB][1080p x265 AAC]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate
            .projected
            .episode
            .as_ref()
            .map(|episode| episode.release_type),
        Some(ParsedEpisodeReleaseType::SingleEpisode)
    );
    assert_eq!(
        candidate
            .projected
            .episode
            .as_ref()
            .map(|episode| episode.absolute_episode_numbers.clone()),
        Some(vec![911])
    );
}

fn midnight_alloy_context() -> ReleaseParseContext {
    let mut target = context(ContextFacetHint::Anime, "Midnight Alloy Dark Signal");
    target.aliases = vec![
        ContextAlias {
            season: None,
            name: "Midnight Alloy Dark".to_string(),
        },
        ContextAlias {
            season: None,
            name: "Midnight Alloy Dark Signal".to_string(),
        },
        ContextAlias {
            season: None,
            name: "Midnight Alloy Kage Requiem".to_string(),
        },
        ContextAlias {
            season: None,
            name: "Midnight Alloy".to_string(),
        },
    ];
    target.known_years.push(2022);
    target
}

#[test]
fn midnight_alloy_part_one_and_two_release_projects_full_season_pack() {
    let analysis = analyze_release_for_target(
        "[Studio Nova] MIDNIGHT ALLOY Dark Signal (Season 1) [Part 1 + Part 2] [Dual Audio] [1080p][HEVC 10bit x265][AAC][Multi Sub] [Batch]",
        &midnight_alloy_context(),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::SeasonPack);
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::SeasonPack);
    assert_eq!(episode.season, Some(1));
    assert!(episode.full_season);
    assert!(!episode.is_partial_season);
}

#[test]
fn midnight_alloy_standalone_part_two_release_projects_partial_season_pack() {
    let analysis = analyze_release_for_target(
        "[EMBER] MIDNIGHT ALLOY‼ Dark Signal (2022) (Season 1 | Part 02) [1080p] [Dual Audio HEVC 10 bits WEBRip AAC] (Midnight Alloy Kage Requiem) (Batch)",
        &midnight_alloy_context(),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::SeasonPack);
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::SeasonPack);
    assert_eq!(episode.season, Some(1));
    assert!(episode.is_partial_season);
    assert_eq!(episode.season_part, Some(2));
}

#[test]
fn midnight_alloy_tilde_absolute_range_projects_absolute_episode_numbers() {
    let analysis = analyze_release_for_target(
        "[Erai-raws] Midnight Alloy Kage no Requiem (2022) - 01 ~ 13 [1080p][Multiple Subtitle]",
        &midnight_alloy_context(),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    assert_eq!(episode.season, None);
    assert!(episode.episode_numbers.is_empty());
    assert_eq!(
        episode.absolute_episode_numbers,
        (1..=13).collect::<Vec<_>>()
    );
}

#[test]
fn midnight_alloy_labeled_absolute_range_projects_absolute_episode_numbers() {
    let analysis = analyze_release_for_target(
        "MIDNIGHT ALLOY -Dark Signal- Episodes 14-24 | Midnight Alloy Kage no Requiem [Dual][1080p] - E.N.D (English Dub | Japanese Dub)",
        &midnight_alloy_context(),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    assert_eq!(episode.season, None);
    assert_eq!(
        episode.absolute_episode_numbers,
        (14..=24).collect::<Vec<_>>()
    );
}

#[test]
fn midnight_alloy_season_scoped_labeled_range_projects_episode_numbers() {
    let analysis = analyze_release_for_target(
        "[Anime Chap] MIDNIGHT ALLOY‼ Dark Signal 2022 - Season 1 (ONA) [WEB 1080p] {OP & ED Lyrics} Improved Subs (Episode 1 - 13) {Batch}",
        &midnight_alloy_context(),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(candidate.family, ParseFamily::EpisodeRangePack);
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, (1..=13).collect::<Vec<_>>());
    assert!(episode.absolute_episode_numbers.is_empty());
}

fn starfall_iron_eclipse_context() -> ReleaseParseContext {
    let mut target = context(ContextFacetHint::Anime, "Starfall Iron Eclipse");
    target.aliases = vec![
        ContextAlias {
            season: None,
            name: "Starfall".to_string(),
        },
        ContextAlias {
            season: None,
            name: "Starfall - Iron Eclipse".to_string(),
        },
        ContextAlias {
            season: None,
            name: "Starfall: Iron Eclipse".to_string(),
        },
    ];
    target.known_years.push(2022);
    target.episodes = vec![ContextEpisode {
        absolute_number: Some(14),
        title: Some("The Last 9 Signals".to_string()),
        ..Default::default()
    }];
    target
}

#[test]
fn anime_absolute_release_keeps_release_group_and_metadata_boundaries() {
    let analysis = analyze_release_for_target(
        "[Studio Nova] Starfall - Iron Eclipse - 014 - The Last 9 Signals [BD][1080p][HEVC 10bit x265][AAC] [Dual Audio][ENG Subs]",
        &starfall_iron_eclipse_context(),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::AnimeAbsolute);
    assert_eq!(episode.absolute_episode, Some(14));
    assert_eq!(episode.absolute_episode_numbers, vec![14]);
    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("Studio Nova")
    );
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("BluRay")
    );
    assert_eq!(candidate.projected.quality.as_deref(), Some("1080p"));
    assert_eq!(
        candidate.projected.video_codec.as_ref(),
        Some(&VideoCodec::H265)
    );
    assert!(
        candidate
            .projected
            .audio_codecs
            .iter()
            .any(|codec| codec.as_str() == "AAC")
    );
}

#[test]
fn dotted_hyphen_split_season_episode_parses_as_standard_episode() {
    let analysis = analyze_release_for_target(
        "[SubsPlease] Emberfall S3.-.01.(1080p).[F00DBABE].mkv",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![1]);
    assert_eq!(
        episode.release_type,
        ParsedEpisodeReleaseType::SingleEpisode
    );
    assert!(!episode.full_season);
    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("SubsPlease")
    );
    assert_eq!(candidate.projected.quality.as_deref(), Some("1080p"));
}

#[test]
fn dot_split_season_episode_parses_as_standard_episode() {
    let analysis = analyze_release_for_target(
        "Show.Name.S3.01.1080p.WEB-DL.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![1]);
}

#[test]
fn hyphen_split_season_episode_still_parses() {
    let analysis = analyze_release_for_target(
        "Show.Name.S3-01.1080p.WEB-DL.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![1]);
}

#[test]
fn dot_split_guard_keeps_true_season_packs_and_years() {
    let pack = analyze_release_for_target(
        "Clashing.Lanterns.S02.1080p.WEB-DL",
        &context(ContextFacetHint::Series, "Clashing Lanterns"),
    );
    let pack_candidate = pack.best_candidate().expect("best candidate");
    assert_eq!(pack_candidate.family, ParseFamily::SeasonPack);

    let mut year_target = context(ContextFacetHint::Series, "Show Name");
    year_target.known_years.push(2024);
    let year = analyze_release_for_target("Show.Name.S02.2024.1080p.WEB-DL.x264-GRP", &year_target);
    let year_candidate = year.best_candidate().expect("best candidate");
    let year_episode = year_candidate.projected.episode.as_ref().expect("episode");
    assert_eq!(year_candidate.family, ParseFamily::SeasonPack);
    assert_eq!(year_episode.episode_numbers, Vec::<u32>::new());
    assert_eq!(year_candidate.projected.year, Some(2024));

    let resolution = analyze_release_for_target(
        "Show.Name.S02.720.WEB.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let resolution_candidate = resolution.best_candidate().expect("best candidate");
    assert_eq!(resolution_candidate.family, ParseFamily::SeasonPack);
}

#[test]
fn season_keyword_with_dotted_episode_parses_as_standard_episode() {
    let analysis = analyze_release_for_target(
        "Show.Name.Season.3.-.01.1080p.WEB-DL.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![1]);
}

#[test]
fn fused_season_token_parses_as_season_pack() {
    let analysis = analyze_release_for_target(
        "Show.Name.Season1.1080p.WEB-DL.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::SeasonPack);
    assert_eq!(episode.season, Some(1));
    assert!(episode.full_season);
}

#[test]
fn season_like_title_words_do_not_mint_seasons() {
    let mut target = context(ContextFacetHint::Movie, "Seven Seasons");
    target.known_years.push(2024);
    let analysis = analyze_release_for_target("Seven.Seasons.2024.1080p.WEB-DL.x264-GRP", &target);
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.family, ParseFamily::Movie);
    assert_eq!(candidate.projected.normalized_title, "SEVEN SEASONS");

    let fused_year = analyze_release_for_target(
        "Racing.League.Season2024.1080p.WEB-DL.x264-GRP",
        &context(ContextFacetHint::Series, "Racing League"),
    );
    let fused_candidate = fused_year.best_candidate().expect("best candidate");
    assert_ne!(
        fused_candidate
            .projected
            .episode
            .as_ref()
            .and_then(|episode| episode.season),
        Some(2024)
    );
}

#[test]
fn month_name_daily_dates_parse_in_both_orders() {
    let mut target = context(ContextFacetHint::Series, "Night Signal");
    target.known_years.push(2026);

    let year_first =
        analyze_release_for_target("Night.Signal.2026.Jan.05.720p.WEB.x264-GRP", &target);
    let year_first_episode = year_first
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(
        year_first_episode.air_date,
        Some(NaiveDate::from_ymd_opt(2026, 1, 5).unwrap())
    );

    let day_first =
        analyze_release_for_target("Night.Signal.05.Jan.2026.720p.WEB.x264-GRP", &target);
    let day_first_episode = day_first
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(
        day_first_episode.air_date,
        Some(NaiveDate::from_ymd_opt(2026, 1, 5).unwrap())
    );
}

#[test]
fn fused_eight_digit_air_date_parses_as_daily() {
    let mut target = context(ContextFacetHint::Series, "Show Name");
    target.known_years.push(2026);

    let analysis = analyze_release_for_target("Show.Name.20260105.720p.WEB.x264-GRP", &target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::DailyEpisode);
    assert_eq!(
        episode.air_date,
        Some(NaiveDate::from_ymd_opt(2026, 1, 5).unwrap())
    );
}

#[test]
fn eight_digit_tokens_that_are_not_dates_stay_non_daily() {
    let analysis = analyze_release_for_target(
        "Show.Name.12345678.720p.WEB.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate
            .projected
            .episode
            .as_ref()
            .and_then(|episode| episode.air_date),
        None
    );
}

#[test]
fn dot_split_episode_with_hyphen_range_projects_multi_episode() {
    let analysis = analyze_release_for_target(
        "Show.Name.S3.01-02.1080p.WEB.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![1, 2]);
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::MultiEpisode);
}

#[test]
fn season_dash_episode_with_range_tail_projects_full_span() {
    let analysis = analyze_release_for_target(
        "[Grp] Emberfall - Season 1 - 001-020 (1080p x264 AAC)",
        &context(ContextFacetHint::Anime, "Emberfall"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, (1..=20).collect::<Vec<_>>());
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::MultiEpisode);
}

#[test]
fn hyphen_split_episode_with_range_tail_projects_full_span() {
    let analysis = analyze_release_for_target(
        "Show.Name.S3-01-02.1080p.WEB.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![1, 2]);
}

#[test]
fn bracketed_decimal_hash_that_forms_a_date_stays_a_checksum() {
    let analysis = analyze_release_for_target(
        "Show.Name.S01E05.1080p.WEB.x264.[20261204]",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(episode.episode_numbers, vec![5]);
    assert_eq!(episode.air_date, None);
}

#[test]
fn separated_fps_word_requires_a_standard_frame_rate() {
    let mut target = context(ContextFacetHint::Movie, "Top 10 FPS Games");
    target.known_years.push(2024);
    let analysis = analyze_release_for_target("Top.10.FPS.Games.2024.1080p.WEB.x264-GRP", &target);
    let projected = &analysis.best_candidate().expect("best candidate").projected;
    assert_eq!(projected.fps, None);

    let mut rate_target = context(ContextFacetHint::Movie, "Movie Title");
    rate_target.known_years.push(2024);
    let decimal = analyze_release_for_target(
        "Movie.Title.2024.1080p.23.976.fps.WEB-DL.x264-GRP",
        &rate_target,
    );
    let decimal_projected = &decimal.best_candidate().expect("best candidate").projected;
    assert_eq!(decimal_projected.fps, Some(23.976));

    let separated = analyze_release_for_target(
        "Movie.Title.2024.1080p.60.fps.WEB-DL.x264-GRP",
        &rate_target,
    );
    let separated_projected = &separated
        .best_candidate()
        .expect("best candidate")
        .projected;
    assert_eq!(separated_projected.fps, Some(60.0));
}

#[test]
fn title_words_containing_cam_or_web_are_not_sources() {
    let analysis = analyze_release_for_target(
        "Show.Name.S01E06.I.Became.Human.and.Got.My.Butt.Kicked.1080p.HIDIVE.WEB-DL.DUAL.AAC2.0.H.264.ESub-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(
        source_label(candidate.projected.source.as_ref()),
        Some("WEB-DL")
    );

    let cobweb = analyze_release_for_target(
        "Show.Name.S01E05.Cobweb.Theory.1080p.HDTV.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let cobweb_candidate = cobweb.best_candidate().expect("best candidate");
    assert_eq!(
        source_label(cobweb_candidate.projected.source.as_ref()),
        Some("HDTV")
    );

    let camera = analyze_release_for_target(
        "Show.Name.S01E05.Camera.Shy.1080p.HDTV.x264-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let camera_candidate = camera.best_candidate().expect("best candidate");
    assert_eq!(
        source_label(camera_candidate.projected.source.as_ref()),
        Some("HDTV")
    );
}

#[test]
fn explicit_cam_variants_still_parse_as_cam_sources() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    for raw in [
        "Movie.Title.2024.CAMRip.x264-GRP",
        "Movie.Title.2024.HDCAM.x264-GRP",
        "Movie.Title.2024.HQCAM.x264-GRP",
        "Movie.Title.2024.1080p.CAM.x264-GRP",
    ] {
        let analysis = analyze_release_for_target(raw, &target);
        let candidate = analysis.best_candidate().expect("best candidate");
        assert_eq!(
            source_label(candidate.projected.source.as_ref()),
            Some("CAM"),
            "{raw}"
        );
    }
}

#[test]
fn dolby_vision_alone_is_not_an_hdr_fallback() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2021);

    let dv_only = analyze_release_for_target(
        "Movie.Title.2021.2160p.DSNP.WEB-DL.DDP5.1.DV.H.265-GRP",
        &target,
    );
    let dv_projected = &dv_only.best_candidate().expect("best candidate").projected;
    assert!(dv_projected.is_dolby_vision);
    assert!(dv_projected.detected_hdr);
    assert!(!dv_projected.has_hdr_fallback);

    let hdr10 = analyze_release_for_target(
        "Movie.Title.2021.2160p.WEB-DL.DTS-HD.MA.7.1.HDR10.x265.10bit-GRP",
        &target,
    );
    let hdr10_projected = &hdr10.best_candidate().expect("best candidate").projected;
    assert!(hdr10_projected.detected_hdr);
    assert!(hdr10_projected.has_hdr_fallback);
    assert!(!hdr10_projected.is_dolby_vision);

    let dv_with_fallback =
        analyze_release_for_target("Movie.Title.2021.2160p.WEB-DL.DV.HDR10.H.265-GRP", &target);
    let both_projected = &dv_with_fallback
        .best_candidate()
        .expect("best candidate")
        .projected;
    assert!(both_projected.is_dolby_vision);
    assert!(both_projected.has_hdr_fallback);

    // "DoVi HDR" (either order) declares an HDR10 base under DV.
    for raw in [
        "Movie.Title.2021.2160p.NF.WEB-DL.DD+5.1.Atmos.DoVi.HDR.H.265-GRP",
        "Movie.Title.2021.4K.HDR.DV.2160p.BDRemux.x265-GRP",
    ] {
        let analysis = analyze_release_for_target(raw, &target);
        let projected = &analysis.best_candidate().expect("best candidate").projected;
        assert!(projected.is_dolby_vision, "{raw}");
        assert!(projected.has_hdr_fallback, "{raw}");
    }
}

#[test]
fn fully_hyphenated_dts_hd_ma_extracts_codec_and_channels() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2025);

    let analysis = analyze_release_for_target(
        "Movie.Title.2025.DUAL.1080p.BluRay.REMUX.AVC.DTS-HD-MA.5.1-GRP",
        &target,
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(audio_label(projected.audio.as_ref()), Some("DTSMA"));
    assert_eq!(projected.audio_channels.as_deref(), Some("5.1"));
    assert_eq!(projected.release_group.as_deref(), Some("GRP"));
}

#[test]
fn accented_context_title_matches_ascii_release_without_aliases() {
    let analysis = analyze_release_for_target(
        "Kelune.S20E15.1080p.WEB-DL.AAC2.0.H.264-GRP",
        &context(ContextFacetHint::Anime, "Kelúne"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.projected.normalized_title, "KELUNE");
    assert_eq!(episode.season, Some(20));
    assert_eq!(episode.episode_numbers, vec![15]);
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|code| code == "context:title_canonical_hit"),
        "accent-folded canonical title should match without aliases: {:?}",
        candidate.context_evidence
    );
}

#[test]
fn accented_release_matches_ascii_context_title() {
    let analysis = analyze_release_for_target(
        "Kelúne.S20E15.1080p.WEB-DL.AAC2.0.H.264-GRP",
        &context(ContextFacetHint::Anime, "Kelune"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "KELUNE");
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|code| code == "context:title_canonical_hit")
    );
}

#[test]
fn non_decomposable_letters_fold_for_matching() {
    let analysis = analyze_release_for_target(
        "Vorndby.Stories.2024.1080p.WEB-DL.x264-GRP",
        &context(ContextFacetHint::Movie, "Vørndby Stories"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(candidate.projected.normalized_title, "VORNDBY STORIES");
    assert!(
        candidate
            .context_evidence
            .iter()
            .any(|code| code == "context:title_canonical_hit")
    );
}

#[test]
fn proper_is_a_revision_flag_not_an_edition() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis =
        analyze_release_for_target("Movie.Title.2024.1080p.PROPER.WEB-DL.x264-GRP", &target);
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(projected.edition, None);
    assert!(projected.is_proper_upload);
    assert!(!projected.is_repack);

    let repack =
        analyze_release_for_target("Movie.Title.2024.1080p.REPACK.WEB-DL.x264-GRP", &target);
    let repack_projected = &repack.best_candidate().expect("best candidate").projected;

    assert_eq!(repack_projected.edition, None);
    assert!(repack_projected.is_proper_upload);
    assert!(repack_projected.is_repack);
}

#[test]
fn numbered_revisions_respect_technical_boundaries() {
    let target = context(ContextFacetHint::Movie, "Movie Title");
    for (marker, revision) in [
        ("PROPER", 1),
        ("REPACK", 1),
        ("RERIP", 1),
        ("PROPER2", 2),
        ("REPACK3", 3),
        ("rePaCk4", 4),
        ("REPACK17", 17),
        ("REAL.PROPER", 2),
        ("REAL.REAL.REPACK", 3),
        ("PROPER.REPACK3.REPACK2", 3),
        ("REPACK0", 0),
        ("REPACK2147483648", 0),
        ("REPACK2oops", 0),
    ] {
        let raw = format!("Movie.Title.2024.1080p.WEB-DL.{marker}.x264-GRP");
        let analysis = analyze_release_for_target(&raw, &target);
        let parsed = &analysis.best_candidate().unwrap().projected;
        assert_eq!(parsed.revision, revision, "{raw}");
        assert_eq!(parsed.release_group.as_deref(), Some("GRP"), "{raw}");
        assert_eq!(parsed.is_proper_upload, revision > 0, "{raw}");
    }
    for title in ["The Proper Family", "Real Repack", "Repack2 Adventures"] {
        let target = context(ContextFacetHint::Movie, title);
        let raw = format!("{}.2024.1080p.WEB-DL.x264-GRP", title.replace(' ', "."));
        let analysis = analyze_release_for_target(&raw, &target);
        assert_eq!(
            analysis.best_candidate().unwrap().projected.revision,
            0,
            "{raw}"
        );
    }
}

#[test]
fn proper_does_not_shadow_a_real_edition() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis = analyze_release_for_target(
        "Movie.Title.2024.PROPER.EXTENDED.1080p.WEB-DL.x264-GRP",
        &target,
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(projected.edition.as_deref(), Some("Extended"));
    assert!(projected.is_proper_upload);
}

#[test]
fn beam_editions_project_with_canonical_casing() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis =
        analyze_release_for_target("Movie.Title.2024.UNCUT.1080p.WEB-DL.x264-GRP", &target);
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(projected.edition.as_deref(), Some("Uncut"));
}

fn movie_file_edition(raw: &str, title: &str) -> Option<String> {
    let mut target = context(ContextFacetHint::Movie, title);
    target.known_years.push(2024);
    analyze_release_for_target(raw, &target)
        .best_candidate()
        .expect("best candidate")
        .projected
        .edition
        .clone()
}

#[test]
fn alternate_cut_editions_are_recognised_after_the_title_and_year() {
    for (marker, expected) in [
        ("Directors.Cut", "Director's Cut"),
        ("DIRECTORS.CUT", "Director's Cut"),
        ("Extended", "Extended"),
        ("Extended.Cut", "Extended Cut"),
        ("Extended.Edition", "Extended"),
        ("Special.Edition", "Special Edition"),
        ("Unrated", "Unrated"),
        ("Uncut", "Uncut"),
        ("Final.Cut", "Final Cut"),
        ("Ultimate.Cut", "Ultimate Cut"),
        ("Ultimate.Edition", "Ultimate Edition"),
        ("Redux", "Redux"),
        ("Fan.Edit", "Fan Edit"),
        ("Assembly.Cut", "Assembly Cut"),
    ] {
        let raw = format!("Fixture.Picture.2024.{marker}.1080p.BluRay.x264-GRP");
        let edition = movie_file_edition(&raw, "Fixture Picture");
        assert_eq!(edition.as_deref(), Some(expected), "{raw}");
        assert!(crate::is_alternate_cut_edition(expected), "{expected}");
        assert!(
            crate::is_alternate_cut_edition(&expected.to_ascii_lowercase()),
            "{expected} is matched case-insensitively"
        );
    }
}

#[test]
fn theatrical_framing_restorations_and_labels_are_editions_but_not_alternate_cuts() {
    for (marker, expected) in [
        ("Theatrical", "Theatrical"),
        ("Theatrical.Cut", "Theatrical"),
        ("IMAX", "IMAX"),
        ("IMAX.Enhanced", "IMAX Enhanced"),
        ("Open.Matte", "Open Matte"),
        ("Remastered", "Remaster"),
        ("Criterion", "Criterion"),
    ] {
        let raw = format!("Fixture.Picture.2024.{marker}.1080p.BluRay.x264-GRP");
        let edition = movie_file_edition(&raw, "Fixture Picture");
        assert_eq!(edition.as_deref(), Some(expected), "{raw}");
        assert!(!crate::is_alternate_cut_edition(expected), "{expected}");
    }
}

/// "DC" is a franchise and studio token far more often than an abbreviation
/// of a director's cut, so it is never read as an edition.
#[test]
fn a_bare_dc_token_is_not_an_edition() {
    assert_eq!(
        movie_file_edition(
            "Fixture.Picture.2024.DC.Universe.Animated.1080p.BluRay.x264-GRP",
            "Fixture Picture",
        ),
        None
    );
    assert_eq!(
        movie_file_edition(
            "Fixture.Picture.2024.DC.1080p.BluRay.x264-GRP",
            "Fixture Picture",
        ),
        None
    );
}

#[test]
fn alternate_endings_and_cuts_are_alternate_cut_editions() {
    for (raw, expected) in [
        (
            "Fixture.Picture.2024.Alternate.Ending.1080p.BluRay.x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture.Picture.2024.ALTERNATIVE.ENDING.1080p.BluRay.x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture.Picture.2024.alt.ending.1080p.BluRay.x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture Picture 2024 Alternate Ending 1080p BluRay x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture_Picture_2024_Alternate_Ending_1080p_BluRay_x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture Picture (2024) Alternate Ending Bluray-1080p",
            "Alternate Ending",
        ),
        (
            "Fixture.Picture.2024.Alternate.Cut.1080p.BluRay.x264-GRP",
            "Alternate Cut",
        ),
        (
            "Fixture.Picture.2024.Alternative.Cut.1080p.BluRay.x264-GRP",
            "Alternate Cut",
        ),
        (
            "Fixture.Picture.2024.Alternate.Theatrical.Version.1080p.BluRay.x264-GRP",
            "Alternate Cut",
        ),
        (
            "Fixture.Picture.2024.Alternate.Theatrical.Cut.1080p.BluRay.x264-GRP",
            "Alternate Cut",
        ),
        // The REMUX single-token edition drop does not reach these phrases.
        (
            "Fixture.Picture.2024.Alternate.Ending.1080p.BluRay.REMUX.AVC.DTS-HD.MA.5.1-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture.Picture.2024.Alternate.Cut.2160p.UHD.BluRay.REMUX.HEVC-GRP",
            "Alternate Cut",
        ),
    ] {
        assert_eq!(
            movie_file_edition(raw, "Fixture Picture").as_deref(),
            Some(expected),
            "{raw}"
        );
        assert!(crate::is_alternate_cut_edition(expected), "{expected}");
    }
}

/// When a name carries more than one edition the first is kept, unless a
/// later one is an alternate cut and the first is not.
#[test]
fn an_alternate_ending_beside_another_edition_still_reads_as_an_alternate_cut() {
    for (raw, expected) in [
        (
            "Fixture.Picture.2024.Alternate.Ending.Extended.1080p.BluRay.x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture.Picture.2024.Theatrical.And.Alternate.Ending.1080p.BluRay.x264-GRP",
            "Alternate Ending",
        ),
        (
            "Fixture.Picture.2024.Remastered.Alternate.Cut.1080p.BluRay.x264-GRP",
            "Alternate Cut",
        ),
        (
            "Fixture.Picture.2024.Extended.Alternate.Ending.1080p.BluRay.x264-GRP",
            "Extended",
        ),
    ] {
        let edition = movie_file_edition(raw, "Fixture Picture");
        assert_eq!(edition.as_deref(), Some(expected), "{raw}");
        assert!(crate::is_alternate_cut_edition(expected), "{raw}");
    }
}

#[test]
fn a_bare_alternate_alt_or_ending_is_not_an_edition() {
    for raw in [
        "Fixture.Picture.2024.Alternate.1080p.BluRay.x264-GRP",
        "Fixture.Picture.2024.ALT.1080p.BluRay.x264-GRP",
        "Fixture.Picture.2024.Ending.1080p.BluRay.x264-GRP",
        "Fixture.Picture.2024.Alternate.Theatrical.1080p.BluRay.x264-GRP",
    ] {
        let edition = movie_file_edition(raw, "Fixture Picture");
        assert!(
            edition
                .as_deref()
                .is_none_or(|edition| !edition.starts_with("Alternate")),
            "{raw}: {edition:?}"
        );
    }
}

#[test]
fn an_alternate_ending_inside_the_title_is_title() {
    let edition = movie_file_edition(
        "The.Alternate.Ending.2024.1080p.BluRay.x264-GRP",
        "The Alternate Ending",
    );
    assert_eq!(edition, None);
    let edition = movie_file_edition(
        "Alternate.Cut.Picture.2024.1080p.BluRay.x264-GRP",
        "Alternate Cut Picture",
    );
    assert_eq!(edition, None);
}

#[test]
fn an_edition_word_inside_the_title_is_not_an_edition() {
    let edition = movie_file_edition(
        "The.Extended.Redux.Picture.2024.1080p.BluRay.x264-GRP",
        "The Extended Redux Picture",
    );

    assert_eq!(edition, None);
}

#[test]
fn fps_is_detected_in_dot_separated_names() {
    let mut target = context(ContextFacetHint::Movie, "Movie Title");
    target.known_years.push(2024);

    let analysis =
        analyze_release_for_target("Movie.Title.2024.1080p.60fps.WEB-DL.x264-GRP", &target);
    let projected = &analysis.best_candidate().expect("best candidate").projected;
    assert_eq!(projected.fps, Some(60.0));

    let upscaled =
        analyze_release_for_target("Movie.Title.2024.2160p.144fps.WEB-DL.x264-GRP", &target);
    let upscaled_projected = &upscaled.best_candidate().expect("best candidate").projected;
    assert_eq!(upscaled_projected.fps, Some(144.0));
    assert!(upscaled_projected.is_ai_enhanced);
}

#[test]
fn bare_fps_word_without_adjacent_rate_is_not_fps_metadata() {
    let mut target = context(ContextFacetHint::Movie, "Silent Signal Shooter");
    target.known_years.push(1997);

    let analysis = analyze_release_for_target(
        "Silent.Signal.Shooter.1997.FPS.1080p.WEB-DL.x264-GRP",
        &target,
    );
    let projected = &analysis.best_candidate().expect("best candidate").projected;

    assert_eq!(projected.fps, None);
}

#[test]
fn episode_raw_uses_stable_renderings() {
    let absolute = analyze_release_for_target(
        "[Grp] Show Name - 05v2 [1080p]",
        &context(ContextFacetHint::Anime, "Show Name"),
    );
    let absolute_episode = absolute
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(absolute_episode.raw.as_deref(), Some("05v2"));

    let mut daily_target = context(ContextFacetHint::Series, "Series Title");
    daily_target.known_years.push(2026);
    let daily = analyze_release_for_target(
        "Series.Title.2026.04.22.720p.HULU.WEBRip.AAC2.0.H264-Group",
        &daily_target,
    );
    let daily_episode = daily
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(daily_episode.raw.as_deref(), Some("2026-04-22"));

    let pack = analyze_release_for_target(
        "Clashing.Lanterns.S02.1080p.WEB-DL",
        &context(ContextFacetHint::Series, "Clashing Lanterns"),
    );
    let pack_episode = pack
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(pack_episode.raw.as_deref(), Some("S02"));

    let multi_pack = analyze_release_for_target(
        "The.Regent.S01-S03.NORDiC.1080p.MAX.WEB-DL.H.265-NORViNE",
        &context(ContextFacetHint::Series, "The Regent"),
    );
    let multi_pack_episode = multi_pack
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(multi_pack_episode.raw.as_deref(), Some("S01-S03"));

    let special = analyze_release_for_target(
        "[DeadFish] Another Anime Show - 01 - OVA [BD][720p][AAC]",
        &context(ContextFacetHint::Anime, "Another Anime Show"),
    );
    let special_episode = special
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(special_episode.raw.as_deref(), Some("OVA"));

    let mut part_target = context(ContextFacetHint::Series, "Series Title");
    part_target.known_years.push(2026);
    let daily_part = analyze_release_for_target(
        "Series.Title.2026.04.22.Part.2.720p.HULU.WEBRip.AAC2.0.H264-Group",
        &part_target,
    );
    let daily_part_episode = daily_part
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(daily_part_episode.raw.as_deref(), Some("2026-04-22 Part 2"));
    assert_eq!(daily_part_episode.daily_part, Some(2));
}

#[test]
fn split_color_depth_after_season_is_not_an_episode() {
    let analysis = analyze_release_for_target(
        "Show.Name.S02.10.bit.x265.1080p.WEB-DL-GRP",
        &context(ContextFacetHint::Series, "Show Name"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::SeasonPack);
    assert_eq!(episode.episode_numbers, Vec::<u32>::new());
}

#[test]
fn target_bank_prefers_specific_title_when_alias_and_episode_title_align() {
    let mut classic_starfall = context(ContextFacetHint::Anime, "Starfall");
    classic_starfall.aliases = vec![ContextAlias {
        season: None,
        name: "Starfall".to_string(),
    }];

    let analysis = analyze_release_against_targets(
        "[Studio Nova] Starfall - 014 - The Last 9 Signals [BD][1080p][HEVC 10bit x265][AAC]",
        &[classic_starfall, starfall_iron_eclipse_context()],
    );
    let candidate = analysis
        .best_target()
        .and_then(|target| target.analysis.best_candidate())
        .expect("best candidate");

    assert_eq!(analysis.best_target_index, Some(1));
    assert!(analysis.ambiguity_margin() >= 0);
    assert_eq!(
        candidate.projected.normalized_title,
        "STARFALL IRON ECLIPSE"
    );
}

/// Issue #170: a release whose name says `S01` and nothing more is a season
/// pack. The episode number a context hint can infer is what the search asked
/// for, not what the name says, so the explicit pack must win — unambiguously,
/// with full enrichment, so a required-language rule sees `iTALiAN`.
#[test]
fn explicit_season_pack_outranks_context_inferred_episode_numbering() {
    let mut target = context(ContextFacetHint::Series, "Quiet Meridian");
    target.episodes = vec![ContextEpisode {
        season: Some(1),
        episode: Some(1),
        absolute_number: None,
        air_date: None,
        title: None,
        title_aliases: Vec::new(),
    }];

    let analysis = analyze_release_for_target(
        "Quiet.Meridian.S01.iTALiAN.MULTi.1080p.DSNP.WEB-DL.DDP5.1.H.264-GRP",
        &target,
    );

    assert!(
        !analysis.is_ambiguous,
        "explicit evidence must not be rendered ambiguous by an inferred fallback"
    );
    let best = analysis.best_candidate().expect("best candidate");
    let episode = best.projected.episode.as_ref().expect("episode metadata");
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::SeasonPack);
    assert_eq!(episode.season_numbers, vec![1]);
    assert!(episode.full_season);
    assert!(
        episode.episode_numbers.is_empty(),
        "no episode number appears in the name"
    );
    assert_eq!(best.projected.languages_audio, vec!["ita"]);
    assert!(
        !best
            .reasons
            .iter()
            .any(|reason| reason.code == "identity:inferred_from_context"),
        "the winner's identity is explicit"
    );
    // The inferred reading still exists — penalized and recorded, available
    // when nothing explicit parses.
    assert!(
        analysis.candidates.iter().any(|candidate| candidate
            .reasons
            .iter()
            .any(|reason| reason.code == "identity:inferred_from_context")),
        "context-inferred identity must be recorded as inferred"
    );
}

/// Issue #170: an ambiguous parse keeps title/season/episode unresolved, but
/// structure-independent facts — languages above all — are read from the
/// tokens outside every contender's title zone, so a required-language rule
/// does not reject a release whose language is plainly in the name.
#[test]
fn ambiguous_parse_still_extracts_structure_independent_metadata() {
    let target = context(ContextFacetHint::Series, "Quiet Meridian");

    let analysis = analyze_release_for_target(
        "Quiet.Meridian.S01E05E06.iTALiAN.MULTi.1080p.WEB-DL-GRP",
        &target,
    );

    assert!(
        analysis.is_ambiguous,
        "fixture must stay a genuinely ambiguous parse"
    );
    let best = analysis.best_candidate().expect("best candidate");
    assert_eq!(best.projected.languages_audio, vec!["ita"]);
    assert!(
        best.projected
            .parse_hints
            .iter()
            .any(|hint| hint == "enrichment:ambiguous_structure_independent")
    );
}

/// A fused episode label (`Ep03`, `S01EP04`, `Episode07`) is the same identity
/// claim as `E03` / `S01E04`, so a series target reads it as one.
#[test]
fn parses_fused_episode_label_for_series_target() {
    let analysis = analyze_release_for_target(
        "Umbra.Vector.Ep03.1080p.WEB-DL",
        &context(ContextFacetHint::Series, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::StandardEpisode);
    assert_eq!(candidate.projected.normalized_title, "UMBRA VECTOR");
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![3]);
    assert!(
        analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "lex:fused_episode_label")
    );
}

#[test]
fn parses_fused_episode_label_in_fansub_shape_for_anime_target() {
    for (raw, expected) in [
        ("[Synth-Raws]_Umbra_Vector_Ep03_Dubbed_(1A2B3C4D)", 3u32),
        ("[Synth-Raws]_Umbra_Vector_Ep12_Dubbed_(1A2B3C4D)", 12),
    ] {
        let analysis =
            analyze_release_for_target(raw, &context(ContextFacetHint::Anime, "Umbra Vector"));
        let candidate = analysis.best_candidate().expect("best candidate");
        let episode = candidate
            .projected
            .episode
            .as_ref()
            .unwrap_or_else(|| panic!("episode for {raw}"));

        assert_eq!(candidate.family, ParseFamily::AnimeAbsolute, "{raw}");
        assert_eq!(episode.absolute_episode_numbers, vec![expected], "{raw}");
    }
}

#[test]
fn parses_fused_episode_label_variants_for_series_target() {
    let target = context(ContextFacetHint::Series, "Umbra Vector");

    let analysis = analyze_release_for_target("Umbra.Vector.S01EP04.1080p.AMZN.WEB-DL", &target);
    let episode = analysis
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![4]);

    let analysis = analyze_release_for_target("Umbra.Vector.EPS01-04.Complete.720p", &target);
    let episode = analysis
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(episode.episode_numbers, vec![1, 2, 3, 4]);

    let analysis = analyze_release_for_target("Umbra.Vector.Episode07.1080p", &target);
    let episode = analysis
        .best_candidate()
        .expect("best candidate")
        .projected
        .episode
        .clone()
        .expect("episode");
    assert_eq!(episode.episode_numbers, vec![7]);
}

/// A single unpadded digit after the label is the movie-installment shorthand,
/// not an episode number, so it is deliberately left unparsed.
#[test]
fn single_digit_fused_label_is_not_an_episode_for_series_target() {
    let analysis = analyze_release_for_target(
        "Umbra.Vector.Ep4.1080p",
        &context(ContextFacetHint::Series, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert!(candidate.projected.episode.is_none());
    assert!(
        !analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "lex:fused_episode_label")
    );
}

/// A target that has not said which kind of thing it is still reads a fused
/// episode label without a season as the absolute number.
#[test]
fn fused_episode_label_on_unknown_target_is_an_absolute_episode() {
    let analysis = analyze_release_for_target(
        "Umbra.Vector.Ep03.1080p",
        &context(ContextFacetHint::Unknown, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(episode.season, None);
    assert_eq!(episode.absolute_episode_numbers, vec![3]);
}

/// `EP04` on a movie target is installment shorthand, not an episode label.
#[test]
fn fused_episode_label_is_not_read_on_movie_target() {
    for known_years in [Vec::new(), vec![1977]] {
        let mut target = context(ContextFacetHint::Movie, "Umbra Vector");
        target.known_years = known_years.clone();

        let analysis = analyze_release_for_target(
            "Umbra.Vector.EP04.A.Synthetic.Subtitle.1977.1080p.BluRay",
            &target,
        );
        let candidate = analysis.best_candidate().expect("best candidate");

        assert_eq!(candidate.family, ParseFamily::Movie, "{known_years:?}");
        assert!(candidate.projected.episode.is_none(), "{known_years:?}");
        assert_eq!(candidate.projected.year, Some(1977), "{known_years:?}");
        assert!(
            !analysis
                .parse_hints
                .iter()
                .any(|hint| hint == "lex:fused_episode_label"),
            "{known_years:?}"
        );
    }
}

/// A movie target that cannot seed an episode family must not mint episode or
/// season role candidates either. Those roles still bound the title zone and
/// drive the identity-unit rules even when no episode family survives scoring,
/// so on a movie they cut the title short and can take the year with it.
#[test]
fn movie_target_without_episode_context_mints_no_episode_roles() {
    for raw in [
        "Umbra.Vector.E04.A.Synthetic.Subtitle.1977.1080p.BluRay",
        "Umbra.Vector.S01E04.A.Synthetic.Subtitle.1977.1080p.BluRay",
        "Umbra.Vector.S01.A.Synthetic.Subtitle.1977.1080p.BluRay",
    ] {
        let analysis =
            analyze_release_for_target(raw, &context(ContextFacetHint::Movie, "Umbra Vector"));
        assert!(
            !analysis.annotations.iter().any(|annotation| {
                annotation.primary_role == TokenRole::EpisodeMarker
                    || annotation.primary_role == TokenRole::SeasonMarker
                    || annotation
                        .alternate_roles
                        .contains(&TokenRole::EpisodeMarker)
                    || annotation
                        .alternate_roles
                        .contains(&TokenRole::SeasonMarker)
            }),
            "{raw} still minted an episode or season role on a movie target"
        );

        let analysis = analyze_release_for_target(raw, &context(ContextFacetHint::Series, raw));
        assert!(
            analysis.annotations.iter().any(|annotation| {
                annotation.primary_role == TokenRole::EpisodeMarker
                    || annotation.primary_role == TokenRole::SeasonMarker
            }),
            "{raw} lost its episode or season role on a series target"
        );
    }
}

/// With no context title to anchor on — the shape a contextless movie parse
/// falls back to — the episode-shaped token now stays in the title and the
/// year survives instead of being swallowed with it.
#[test]
fn movie_target_keeps_episode_shaped_tokens_in_its_title() {
    for raw in [
        "Umbra.Vector.E04.A.Synthetic.Subtitle.1977.1080p.BluRay",
        "Umbra.Vector.S01E04.A.Synthetic.Subtitle.1977.1080p.BluRay",
    ] {
        let analysis = analyze_release_for_target(raw, &context(ContextFacetHint::Movie, ""));
        let candidate = analysis.best_candidate().expect("best candidate");

        assert_eq!(candidate.family, ParseFamily::Movie, "{raw}");
        assert!(candidate.projected.episode.is_none(), "{raw}");
        assert!(
            candidate
                .projected
                .normalized_title
                .ends_with("A SYNTHETIC SUBTITLE"),
            "{raw} kept only {:?}",
            candidate.projected.normalized_title
        );
        assert_eq!(candidate.projected.year, Some(1977), "{raw}");
    }
}

/// The same strings on a series target keep reading as episodes.
#[test]
fn series_target_still_reads_episode_shaped_tokens_as_episodes() {
    for (raw, season, number) in [
        (
            "Umbra.Vector.E04.A.Synthetic.Subtitle.1977.1080p.BluRay",
            1u32,
            4u32,
        ),
        (
            "Umbra.Vector.S01E04.A.Synthetic.Subtitle.1977.1080p.BluRay",
            1,
            4,
        ),
    ] {
        let analysis =
            analyze_release_for_target(raw, &context(ContextFacetHint::Series, "Umbra Vector"));
        let candidate = analysis.best_candidate().expect("best candidate");
        let episode = candidate
            .projected
            .episode
            .as_ref()
            .unwrap_or_else(|| panic!("episode for {raw}"));

        assert_eq!(candidate.family, ParseFamily::StandardEpisode, "{raw}");
        assert_eq!(episode.season, Some(season), "{raw}");
        assert_eq!(episode.episode_numbers, vec![number], "{raw}");
    }
}

/// A movie target whose own context carries episode evidence still seeds the
/// episode families, so it keeps the episode roles too.
#[test]
fn movie_target_with_episode_context_still_mints_episode_roles() {
    let mut target = context(ContextFacetHint::Movie, "Umbra Vector");
    target.episodes.push(ContextEpisode {
        season: Some(1),
        episode: Some(4),
        ..Default::default()
    });

    let analysis = analyze_release_for_target("Umbra.Vector.S01E04.1080p.WEB-DL", &target);
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(episode.season, Some(1));
    assert_eq!(episode.episode_numbers, vec![4]);
}

/// The fansub convention `[Group] Title - NN [res][subs][CRC]` with a
/// hyphenated group name used to file the group's own tokens as title words:
/// the group was reported correctly *and* left glued to the front of the title.
#[test]
fn hyphenated_bracketed_group_stays_out_of_the_title_zone() {
    let analysis = analyze_release_for_target(
        "[Lumen-scribe] Lantern Verge - Final Chorus - 20 [1080p][Multiple Subtitle][ABCD1234]",
        // Deliberately unrelated, so nothing in the context can pull the title
        // zone straight — this is the context-free reading.
        &context(ContextFacetHint::Anime, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("Lumen-scribe")
    );
    assert_eq!(
        candidate.projected.normalized_title,
        "LANTERN VERGE FINAL CHORUS"
    );
    assert!(
        !candidate
            .projected
            .normalized_title_variants
            .iter()
            .any(|variant| variant.contains("LUMEN")),
        "no variant may carry the group tag: {:?}",
        candidate.projected.normalized_title_variants
    );
}

/// Taking the group's tokens out of the title zone has to leave the rest of
/// the reading intact — the number the release carries, and the combined
/// series-and-cour name that community-season anchoring later compares against,
/// with nothing of the group in it.
#[test]
fn hyphenated_bracketed_group_release_keeps_its_number_and_cour_variant() {
    let analysis = analyze_release_for_target(
        "[Lumen-scribe] Lantern Verge - Final Chorus - 20 [1080p][Multiple Subtitle][ABCD1234]",
        &context(ContextFacetHint::Anime, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");
    let variants = &candidate.projected.normalized_title_variants;

    assert_eq!(episode.absolute_episode, Some(20));
    assert!(
        variants
            .iter()
            .any(|variant| variant == "LANTERN VERGE FINAL CHORUS"),
        "series-and-cour variant missing: {variants:?}"
    );
    assert!(
        variants.iter().all(|variant| !variant.contains("SCRIBE")),
        "no variant may carry the group tag: {variants:?}"
    );
}

/// Guard against over-correcting: one trailing bracket group with a
/// multi-token tag parsed correctly before and must still.
#[test]
fn hyphenated_bracketed_group_with_one_trailing_bracket_is_unchanged() {
    let analysis = analyze_release_for_target(
        "[Lumen-scribe] Lantern Verge - Final Chorus - 20 [1080p]",
        &context(ContextFacetHint::Anime, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("Lumen-scribe")
    );
    assert_eq!(
        candidate.projected.normalized_title,
        "LANTERN VERGE FINAL CHORUS"
    );
}

/// The same, for a single-token tag with many trailing brackets.
#[test]
fn single_token_bracketed_group_with_many_trailing_brackets_is_unchanged() {
    let analysis = analyze_release_for_target(
        "[Lumenscribe] Lantern Verge - Final Chorus - 20 [1080p][Multiple Subtitle][ABCD1234]",
        &context(ContextFacetHint::Anime, "Umbra Vector"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");

    assert_eq!(
        candidate.projected.release_group.as_deref(),
        Some("Lumenscribe")
    );
    assert_eq!(
        candidate.projected.normalized_title,
        "LANTERN VERGE FINAL CHORUS"
    );
}

/// A leading bracketed group is the group whatever its script, and stays out
/// of the title zone. A joint group's ampersand reads as `and`.
#[test]
fn leading_bracketed_group_in_any_script_is_the_release_group() {
    for (name, expected_group) in [
        (
            "[霜灯工坊&Lumenscribe] Lantern Verge - 26 [WebRip 1080p HEVC-10bit AAC][ABCD1234]",
            "霜灯工坊 and Lumenscribe",
        ),
        (
            "[霜灯工坊] Lantern Verge - 26 [WebRip 1080p HEVC-10bit AAC]",
            "霜灯工坊",
        ),
        (
            "[Звёздный Свиток] Lantern Verge - 26 [1080p]",
            "Звёздный Свиток",
        ),
    ] {
        let analysis =
            analyze_release_for_target(name, &context(ContextFacetHint::Anime, "Umbra Vector"));
        let candidate = analysis.best_candidate().expect("best candidate");

        assert_eq!(
            candidate.projected.release_group.as_deref(),
            Some(expected_group),
            "{name}"
        );
        assert_eq!(
            candidate.projected.normalized_title, "LANTERN VERGE",
            "{name}"
        );
        assert_eq!(
            candidate
                .projected
                .episode
                .as_ref()
                .and_then(|episode| episode.absolute_episode),
            Some(26),
            "{name}"
        );
    }
}

/// Accepting any script in the leading tag must not turn number-only brackets
/// (batch ranges, years, full-width digits) or stereoscopy tags into groups,
/// and the trailing `-GROUP` suffix stays Latin-only.
#[test]
fn leading_brackets_that_are_not_groups_stay_rejected() {
    for name in [
        "[01-12] Lantern Verge [1080p]",
        "[2024] Lantern Verge - 26 [1080p]",
        "[3D] Lantern Verge - 26 [1080p]",
        "[\u{ff12}\u{ff10}\u{ff12}\u{ff14}] Lantern Verge - 26 [1080p]",
        "[\u{ff10}\u{ff11}-\u{ff11}\u{ff12}] Lantern Verge [1080p]",
    ] {
        let analysis =
            analyze_release_for_target(name, &context(ContextFacetHint::Anime, "Umbra Vector"));
        let candidate = analysis.best_candidate().expect("best candidate");

        assert_eq!(candidate.projected.release_group, None, "{name}");
    }

    let analysis = analyze_release_for_target(
        "Lantern.Verge.S01E02.1080p.WEB-DL.H264-霜灯工坊",
        &context(ContextFacetHint::Series, "Lantern Verge"),
    );
    let candidate = analysis.best_candidate().expect("best candidate");
    assert_eq!(candidate.projected.release_group, None);
}

/// A four-digit year alone in parentheses right after the title is a name
/// qualifier — `Shin Chan (1992) - S06E28 - 241 - Episode 241` premiered in
/// 1992 and holds episode 241. Reading that year as an anime absolute episode
/// number discards the file's real coordinates; with a catalog whose episode
/// titles are literally `Episode <absolute>`, the bogus reading even collected
/// an episode-title match and outscored the honest one.
#[test]
fn a_parenthesized_series_year_is_never_an_absolute_episode_number() {
    let mut target = context(ContextFacetHint::Anime, "Shin Chan");
    for absolute in 1..=300u32 {
        target.episodes.push(ContextEpisode {
            season: Some(absolute.div_ceil(50)),
            episode: Some((absolute - 1) % 50 + 1),
            absolute_number: Some(absolute),
            title: Some(format!("Episode {absolute}")),
            ..Default::default()
        });
    }

    let analysis = analyze_release_for_target(
        "Shin Chan (1992) - S06E28 - 241 - Episode 241 [WEBDL-1080p]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.projected.year, Some(1992));
    assert_ne!(
        episode.absolute_episode,
        Some(1992),
        "the premiere year was read as an absolute episode number"
    );
    assert!(
        episode.absolute_episode == Some(241)
            || (episode.season == Some(6) && episode.episode_numbers == vec![28]),
        "the file lost its coordinates: {episode:?}"
    );
}

fn catalog_with_absolutes(facet: ContextFacetHint, title: &str) -> ReleaseParseContext {
    let mut target = context(facet, title);
    for absolute in 1..=36u32 {
        target.episodes.push(ContextEpisode {
            season: Some(absolute.div_ceil(12)),
            episode: Some((absolute - 1) % 12 + 1),
            absolute_number: Some(absolute),
            ..Default::default()
        });
    }
    target
}

/// A channel layout next to an audio codec (`[EAC3 2.0]`) describes the audio
/// track. Its leading digit is never an episode number, even when the catalog
/// happens to hold an episode with that absolute number.
#[test]
fn an_audio_channel_layout_is_never_an_absolute_episode_number() {
    for facet in [ContextFacetHint::Anime, ContextFacetHint::Series] {
        for audio in [
            "EAC3 2.0",
            "EAC3 5.1",
            "AAC 7.1",
            "AAC2.0",
            "DDP5.1",
            "DTS-HD MA 5.1",
            "TrueHD Atmos 7.1",
            "AAC LC 2.0",
        ] {
            let raw = format!(
                "Lantern Verge (2024) - S02E06 - 018 - Ember Tide [WEBDL-1080p][{audio}][JA][x265 10bit]-Cindergroup"
            );
            let target = catalog_with_absolutes(facet, "Lantern Verge");
            let analysis = analyze_release_for_target(&raw, &target);
            let candidate = analysis.best_candidate().expect("candidate");
            let episode = candidate.projected.episode.as_ref().expect("episode");

            assert_eq!(episode.season, Some(2), "{facet:?} {raw}: {episode:?}");
            assert_eq!(episode.episode_numbers, vec![6], "{facet:?} {raw}");
            assert_eq!(episode.absolute_episode, Some(18), "{facet:?} {raw}");
        }
    }
}

/// The channel guard must not cost a genuine absolute-numbered release its
/// number: the episode token sits outside the audio bracket.
#[test]
fn an_absolute_release_with_an_audio_bracket_keeps_its_number() {
    let target = catalog_with_absolutes(ContextFacetHint::Anime, "Lantern Verge");
    let analysis = analyze_release_for_target(
        "[Cindergroup] Lantern Verge - 018 [1080p][AAC 2.0].mkv",
        &target,
    );
    let candidate = analysis.best_candidate().expect("candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");

    assert_eq!(candidate.family, ParseFamily::AnimeAbsolute);
    assert_eq!(episode.absolute_episode, Some(18), "{episode:?}");
}

/// Scene-style dotted names carry the layout between dots, several tokens
/// after the codec it belongs to. Its digits are still the audio track.
#[test]
fn a_dotted_channel_layout_after_a_multi_part_codec_is_not_an_episode() {
    for facet in [ContextFacetHint::Anime, ContextFacetHint::Series] {
        for audio in ["DTS-HD.MA.5.1", "TrueHD.Atmos.7.1", "DDP5.1", "AAC2.0"] {
            let raw = format!("Lantern.Verge.2024.S02E06.1080p.BluRay.{audio}.x264-Cindergroup");
            let target = catalog_with_absolutes(facet, "Lantern Verge");
            let analysis = analyze_release_for_target(&raw, &target);
            let candidate = analysis.best_candidate().expect("candidate");
            let episode = candidate.projected.episode.as_ref().expect("episode");

            assert_eq!(episode.season, Some(2), "{facet:?} {raw}: {episode:?}");
            assert_eq!(episode.episode_numbers, vec![6], "{facet:?} {raw}");
        }
    }
}

/// A number that belongs to the series name (`4-1-1`) is part of the title,
/// never an absolute-episode companion, even when a hyphen precedes it and the
/// catalog holds an episode with that absolute number.
#[test]
fn a_number_inside_the_series_title_is_never_an_absolute_companion() {
    for facet in [ContextFacetHint::Series, ContextFacetHint::Anime] {
        let target = catalog_with_absolutes(facet, "4-1-1");
        for (raw, season, number) in [
            (
                "4-1-1.2018.S02E01.1080p.WEB-DL.H265.SDR.AAC.2.0.English-GRP.mkv",
                2,
                1,
            ),
            (
                "4-1-1 (2018) S03E01 Some Title REPACK (1080p WEBRip x265 10bit EAC3 5.1 English - GRP)[Grp].mkv",
                3,
                1,
            ),
            (
                "4-1-1.2018.S01E01.1080p.WEB-DL.H265.SDR.AAC.2.0.English-GRP.mkv",
                1,
                1,
            ),
        ] {
            let analysis = analyze_release_for_target(raw, &target);
            let candidate = analysis.best_candidate().expect("candidate");
            let episode = candidate.projected.episode.as_ref().expect("episode");

            assert_eq!(episode.season, Some(season), "{facet:?} {raw}: {episode:?}");
            assert_eq!(episode.episode_numbers, vec![number], "{facet:?} {raw}");
            assert!(
                episode.absolute_episode_numbers.is_empty(),
                "{facet:?} {raw}: {episode:?}"
            );
            assert_eq!(episode.absolute_episode, None, "{facet:?} {raw}");
        }
    }

    // A real companion after the title still counts.
    let target = catalog_with_absolutes(ContextFacetHint::Anime, "4-1-1");
    let analysis = analyze_release_for_target(
        "4-1-1 (2018) - S02E06 - 018 - Some Title [WEBDL-1080p]",
        &target,
    );
    let candidate = analysis.best_candidate().expect("candidate");
    let episode = candidate.projected.episode.as_ref().expect("episode");
    assert_eq!(episode.season, Some(2), "{episode:?}");
    assert_eq!(episode.episode_numbers, vec![6]);
    assert_eq!(episode.absolute_episode_numbers, vec![18], "{episode:?}");
}

#[test]
fn enrichment_flags_multi_audio_markers_without_naming_a_language() {
    let projected_for_anime = |raw: &str| {
        crate::best_parse_for_target(raw, &context(ContextFacetHint::Anime, "Amber Lantern"))
    };
    // Name structures taken from real anime listings, with the titles swapped.
    for raw in [
        "Amber Lantern S02E02 A Quiet Morning 1080p CR WEB-DL MULTi AAC2.0 H.264-GRP (Amber Lantern 2nd Season, Multi-Audio, Multi-Subs)",
        "[Enc] Amber Lantern - S01 (BD 1080p x265 10-bit Opus 2.0) [Multi-Audio]",
        "[Enc] Amber Lantern 01-12 (DVDRip VFR HEVC AC3) [MultiAudio][MultiSubs]",
        "Amber Lantern S01 1080p ADN WEB-DL AAC2.0 x264-GRP (Multi Audio, Amber Lantern Uncut)",
        "Amber.Lantern.S01E01.MULTi.AD.1080p.BluRay.x265-GRP",
    ] {
        let parsed = projected_for_anime(raw);
        assert!(parsed.is_multi_audio, "{raw}");
        assert!(!parsed.is_dual_audio, "{raw}");
        assert!(
            !parsed
                .languages_audio
                .iter()
                .any(|language| language == "eng"),
            "{raw}"
        );
    }

    for raw in [
        "Amber Lantern S04E18 A Quiet Morning 1080p CR WEB-DL AAC2.0 H.264-GRP (Amber Lantern, Multi-Subs)",
        "[Enc] Amber Lantern S01E01 [WEBRip 1080p AV1 Opus] (Dual Audio, Multi Subs)",
        "[Enc] Amber Lantern 01-12 (BDRip VFR HEVC FLAC) [DualAudio][MultiSubs]",
    ] {
        assert!(!projected_for_anime(raw).is_multi_audio, "{raw}");
    }
}

#[test]
fn separated_season_and_episode_markers_parse_as_one_episode() {
    let target = context(ContextFacetHint::Series, "Show A");
    for (raw, season, episode) in [
        ("Show.A.S03.E05.720p.HDTV.x264-Grp", 3, 5),
        ("Show.A.S15.E06.Some.Title", 15, 6),
        ("Show A - S15 E06 - Some Title", 15, 6),
        ("Show A S1-E1-WEB-DL-1080p-Grp", 1, 1),
        ("Show A - S02 - E06 - Some Title", 2, 6),
        ("Show.A.S01.Ep06.1080p.BluRay.x264-Grp", 1, 6),
        ("Show.A.S01.Ep.01.1080p.BluRay-Grp", 1, 1),
        ("Show.A.S01.E.01.1080p.BluRay-Grp", 1, 1),
        ("Show.A.S01.E01.English.1080p.BluRay-Grp", 1, 1),
        ("Show A s90 e43 1080p HDTV AAC H264", 90, 43),
        ("Show A - S42 E10591 - 2015-01-27", 42, 10591),
        ("Show A - Season 1 - Episode 01 (720p).avi", 1, 1),
        ("Show A Season 01 Episode 05 720p", 1, 5),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let parsed_episode = parsed.episode.expect(raw);
        assert_eq!(parsed_episode.season, Some(season), "{raw}");
        assert_eq!(parsed_episode.episode_numbers, vec![episode], "{raw}");
        assert_eq!(
            parsed_episode.release_type,
            ParsedEpisodeReleaseType::SingleEpisode,
            "{raw}"
        );
    }
}

#[test]
fn padded_fused_season_ranges_parse_as_multi_season_packs() {
    let target = context(ContextFacetHint::Series, "Show A");
    for (raw, seasons) in [
        ("Show A S01-05 WS BDRip X264-Grp", vec![1, 2, 3, 4, 5]),
        (
            "[Grp] Show A S01-04 (BD 1080p) [Dual Audio]",
            vec![1, 2, 3, 4],
        ),
        (
            "Show A Season 01-07 BluRay 1080p x264-Grp",
            (1..=7).collect(),
        ),
        (
            "Show A Season 01 - Season 07 BluRay 1080p x264-Grp",
            (1..=7).collect(),
        ),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season_numbers, seasons, "{raw}");
        assert!(episode.episode_numbers.is_empty(), "{raw}");
    }
    // Unpadded or spaced forms stay single episodes.
    for (raw, season, number) in [
        ("Show A S4-07 [1080p]", 4, 7),
        ("Show A S01 - 05 [1080p]", 1, 5),
        ("Show.A.S03-01.1080p.WEB-DL.x264-Grp", 3, 1),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, Some(season), "{raw}");
        assert_eq!(episode.episode_numbers, vec![number], "{raw}");
    }
}

#[test]
fn hyphenated_episode_ranges_stay_range_packs() {
    let target = context(ContextFacetHint::Series, "Show A");
    for (raw, season, episodes) in [
        (
            "[Grp] Show A S01E09-E10 1080p WEB-DL AAC2.0 H.264",
            1,
            9..=10,
        ),
        ("[Grp] Show A S03E01-E14 1080p WEB-DL H.264", 3, 1..=14),
        (
            "Show A S01E138-S01E198 (WEBDL 1080p x264 AAC) [Grp]",
            1,
            138..=198,
        ),
        ("[Grp] Show A EP01-EP03 [WEBDL] [1080p]", 1, 1..=3),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, Some(season), "{raw}");
        assert_eq!(
            episode.episode_numbers,
            episodes.collect::<Vec<_>>(),
            "{raw}"
        );
        assert_eq!(
            episode.release_type,
            ParsedEpisodeReleaseType::RangePack,
            "{raw}"
        );
        assert!(!episode.is_split_episode, "{raw}");
    }
    // A separate marker that opens a range is a batch of that season, never
    // one multi-episode file.
    for raw in [
        "[Grp] Show A S01 E01-E26 (BluRay 1080p HEVC) [Dual-Audio]",
        "[Grp] Show A - S01 (E01-12) (WEB 1080p AVC EAC3)",
        "[Grp] Show A Season2 EP01-EP02 [WEBDL] [1080p]",
        "Show A S01 E01-07 1080p WEB-DL AAC2.0 H.265-Grp",
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_matches!(
            episode.release_type,
            ParsedEpisodeReleaseType::SeasonPack | ParsedEpisodeReleaseType::RangePack,
            "{raw}"
        );
    }
}

#[test]
fn season_keyword_after_its_own_season_is_not_a_season_range() {
    let target = context(ContextFacetHint::Anime, "Show A");
    for raw in [
        "[Grp]Show_A_4th_Season_01-19_End_[1920x1080][HEVC]",
        "[Grp] Show A 2nd Season #01-#12 (TV 1280x720 HEVC AAC)",
        "[Grp] Show A Final Season [01-12][WebRip 1080p HEVC-10bit AAC]",
        "[Grp] Show A 4th Season][01-12 Fin][WebRip 1080p HEVC-10bit AAC]",
        "[Grp] Show A 3rd Season - 01-04 (1440x1080 MPEG2 AAC).ts",
    ] {
        for target in [&target, &context(ContextFacetHint::Anime, "")] {
            let parsed = crate::best_parse_for_target(raw, target);
            if let Some(episode) = parsed.episode {
                assert!(!episode.is_series_pack, "{raw}");
                assert!(!episode.is_multi_season, "{raw}");
                assert!(episode.season_numbers.len() <= 1, "{raw}");
            }
        }
    }
}

#[test]
fn hyphenated_web_rip_is_webrip() {
    let target = context(ContextFacetHint::Series, "Show A");
    for raw in [
        "Show.A.S01E01.1080p.WEB-Rip.x264-Grp",
        "Show A S09E13 1.54 GB WEB-RIP 1080p Dual-Audio 2019 MKV",
    ] {
        // An unknown facet reads this as a movie and recovers the source.
        for target in [&target, &context(ContextFacetHint::Unknown, "")] {
            let parsed = crate::best_parse_for_target(raw, target);
            assert_eq!(
                source_label(parsed.source.as_ref()),
                Some("WEBRip"),
                "{raw}"
            );
        }
    }
    let parsed = crate::best_parse_for_target("Show.A.S01E01.1080p.WEB-DL.x264-Grp", &target);
    assert_eq!(source_label(parsed.source.as_ref()), Some("WEB-DL"));
}

#[test]
fn localized_season_words_with_their_number_parse() {
    let target = context(ContextFacetHint::Series, "Show A");
    for (raw, season) in [
        ("Show.A.Saison3.VOSTFR.HDTV.XviD-Grp", 3),
        ("Show.A.SAISON.1.VFQ.PDTV.H264-Grp", 1),
        ("Show.A.Stagione.3.HDTV.XviD-Grp", 3),
        ("Show A (1994) - Temporada 10", 10),
        ("Show A [Sezon 3] [1080p] [WEB-DL] [H264]", 3),
        ("[Grp] Show A - Saison 2 - 1080p.MULTI.x264", 2),
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, Some(season), "{raw}");
        assert!(episode.full_season, "{raw}");
    }
    // A season word with no number is a title word.
    let parsed = crate::best_parse_for_target(
        "Show De Saison S01E02 720p-Grp",
        &context(ContextFacetHint::Series, "Show De Saison"),
    );
    assert_eq!(parsed.episode.expect("episode").episode_numbers, vec![2]);
}

/// What a name in the issue 472 tables says.
#[derive(Clone, Debug)]
enum Issue472Reading {
    Episodes(u32, Vec<u32>),
    Seasons(Vec<u32>),
    /// A run of episodes in one season, read as a batch of exactly those.
    EpisodeRun(u32, Vec<u32>),
    AirDate(i32, u32, u32, Option<u32>),
    WebRip,
}

fn assert_issue_472_readings(rows: &[(&str, Issue472Reading)]) {
    let target = context(ContextFacetHint::Series, "Show A");
    for (raw, reading) in rows {
        let parsed = crate::best_parse_for_target(raw, &target);
        let episode = parsed.episode.as_ref();
        match reading {
            Issue472Reading::Episodes(season, numbers) => {
                let episode = episode.expect(raw);
                assert_eq!(episode.season, Some(*season), "{raw}: {episode:?}");
                assert_eq!(&episode.episode_numbers, numbers, "{raw}: {episode:?}");
                assert!(!episode.full_season, "{raw}: {episode:?}");
            }
            Issue472Reading::Seasons(seasons) => {
                let episode = episode.expect(raw);
                assert_eq!(&episode.season_numbers, seasons, "{raw}: {episode:?}");
                assert!(episode.episode_numbers.is_empty(), "{raw}: {episode:?}");
            }
            Issue472Reading::EpisodeRun(season, numbers) => {
                let episode = episode.expect(raw);
                assert_eq!(episode.season, Some(*season), "{raw}: {episode:?}");
                assert_eq!(&episode.episode_numbers, numbers, "{raw}: {episode:?}");
                assert!(!episode.full_season, "{raw}: {episode:?}");
                assert_eq!(
                    episode.release_type,
                    ParsedEpisodeReleaseType::RangePack,
                    "{raw}: {episode:?}"
                );
            }
            Issue472Reading::AirDate(year, month, day, part) => {
                let episode = episode.expect(raw);
                assert_eq!(
                    episode.air_date,
                    NaiveDate::from_ymd_opt(*year, *month, *day),
                    "{raw}: {episode:?}"
                );
                assert_eq!(episode.daily_part, *part, "{raw}: {episode:?}");
            }
            Issue472Reading::WebRip => {
                assert_eq!(
                    source_label(parsed.source.as_ref()),
                    Some("WEBRip"),
                    "{raw}"
                );
            }
        }
    }
}

#[test]
fn issue_472_names_read_as_listed() {
    use Issue472Reading::{AirDate, Episodes, Seasons, WebRip};
    let rows = [
        // Season and episode as separate markers.
        ("Show.A.S03.E05.720p.HDTV.x264-Grp", Episodes(3, vec![5])),
        ("Show A - S15 E06 - Some Title", Episodes(15, vec![6])),
        ("Show A S1-E1-WEB-DL-1080p-Grp", Episodes(1, vec![1])),
        (
            "Show.A.S01.Ep06.1080p.BluRay.x264-Grp",
            Episodes(1, vec![6]),
        ),
        ("Show.A.S01.E.01.1080p.BluRay-Grp", Episodes(1, vec![1])),
        (
            "Show A - Season 1 - Episode 01 (720p).avi",
            Episodes(1, vec![1]),
        ),
        ("Show A Season 01 Episode 05 720p", Episodes(1, vec![5])),
        // Season ranges.
        (
            "Show A S01-05 WS BDRip X264-Grp",
            Seasons(vec![1, 2, 3, 4, 5]),
        ),
        (
            "Show A Season 01-07 BluRay 1080p x264-Grp",
            Seasons(vec![1, 2, 3, 4, 5, 6, 7]),
        ),
        (
            "Show A Season 01 - Season 07 BluRay 1080p x264-Grp",
            Seasons(vec![1, 2, 3, 4, 5, 6, 7]),
        ),
        // Repeated episode markers.
        (
            "Show.A.S03E01.S03E02.720p.HDTV.x264-Grp",
            Episodes(3, vec![1, 2]),
        ),
        ("Show A S02E09 E10 HDTV x264-Grp", Episodes(2, vec![9, 10])),
        ("Show.A.2x04.2x05.720p.BluRay-Grp", Episodes(2, vec![4, 5])),
        ("Show.A.2x04x05.720p.BluRay-Grp", Episodes(2, vec![4, 5])),
        ("Show A - [02x01-x02] - Some Title", Episodes(2, vec![1, 2])),
        // Hyphenated WEB-Rip.
        ("Show.A.S01E01.1080p.WEB-Rip.x264-Grp", WebRip),
        (
            "Show A S09E13 1.54 GB WEB-RIP 1080p Dual-Audio 2019 MKV",
            WebRip,
        ),
        // Air dates.
        (
            "Show_A_04.28.2014_hdtv.x264.Grp.mp4",
            AirDate(2014, 4, 28, None),
        ),
        (
            "Show.A.140722.720p.HDTV.x264-Grp",
            AirDate(2014, 7, 22, None),
        ),
        (
            "Show A 2011 04 18 Guest Name HDTV XviD-Grp",
            AirDate(2011, 4, 18, None),
        ),
        (
            "Show_A_2018_06_22_Guest_720p_HEVC_x265-Grp",
            AirDate(2018, 6, 22, None),
        ),
        (
            "Show.A.2012.16.02.PDTV.XviD-Grp",
            AirDate(2012, 2, 16, None),
        ),
        ("Show A 5th Mar 2025 1080 (Grp)", AirDate(2025, 3, 5, None)),
        (
            "Show.A.2015.09.07.Part2.720p.WEBRip.x264-Grp",
            AirDate(2015, 9, 7, Some(2)),
        ),
        // Season words in other languages.
        ("Show.A.Saison3.VOSTFR.HDTV.XviD-Grp", Seasons(vec![3])),
        ("Show.A.SAISON.1.VFQ.PDTV.H264-Grp", Seasons(vec![1])),
        ("Show.A.Stagione.3.HDTV.XviD-Grp", Seasons(vec![3])),
        ("Show A (1994) - Temporada 10", Seasons(vec![10])),
        ("Show A [Sezon 3] [1080p] [WEB-DL] [H264]", Seasons(vec![3])),
        // A three-digit number after `Cap.` splits into season and episode.
        (
            "Show A - Temporada 2 [HDTV 720p][Cap.201][AC3 5.1]",
            Episodes(2, vec![1]),
        ),
        (
            "Show A [HDTV][Cap.104](site.example).avi",
            Episodes(1, vec![4]),
        ),
    ];
    assert_eq!(rows.len(), 31);
    assert_issue_472_readings(&rows);
}

/// The names of the same tables whose listed reading the parser does not give:
/// an episode run written with a hyphen after a separate marker is a batch of
/// its season.
#[test]
fn issue_472_names_that_keep_another_reading() {
    use Issue472Reading::EpisodeRun;
    let rows = [
        (
            "Show.A.S6.E1-E3.Some Title.1080p.WEB-DL",
            EpisodeRun(6, vec![1, 2, 3]),
        ),
        (
            "Show A Season 01 Episode 05-06 720p",
            EpisodeRun(1, vec![5, 6]),
        ),
        (
            "Show A - S42 Ep10718 - Ep10720",
            EpisodeRun(42, vec![10718, 10719, 10720]),
        ),
    ];
    assert_eq!(rows.len(), 3);
    assert_issue_472_readings(&rows);
}

#[test]
fn localized_season_words_without_their_own_number_stay_as_written() {
    // The ordinal names the season; the number after the hyphen is an episode.
    for (raw, word) in [
        ("[Grp] Show A (2a temporada) - 11 (subs)", "TEMPORADA"),
        (
            "[Grp] [BD][1080p] Show A 3.ª Temporada - 13 (Show B)",
            "TEMPORADA",
        ),
        ("[Grp] Show A 2eme Saison 05 [1080p]", "SAISON"),
        (
            "Show A [Season IV - Stagione IV] (1994) [BD 1080p]",
            "STAGIONE",
        ),
        ("Show A Prima Stagione [1080p]", "STAGIONE"),
    ] {
        for facet in [ContextFacetHint::Series, ContextFacetHint::Anime] {
            let parsed = crate::best_parse_for_target(raw, &context(facet, "Show A"));
            assert!(
                parsed.normalized_tokens.iter().any(|token| token == word),
                "{raw}"
            );
            for number in [11, 13, 5] {
                assert!(
                    !parsed.episode.as_ref().is_some_and(|episode| {
                        episode.full_season && episode.season == Some(number)
                    }),
                    "{raw}"
                );
            }
        }
    }
    let parsed = crate::best_parse_for_target(
        "[Grp] Show A (2a temporada) - 11 (subs)",
        &context(ContextFacetHint::Anime, "Show A"),
    );
    let episode = parsed.episode.expect("episode");
    assert_eq!(episode.absolute_episode_numbers, vec![11]);
    assert!(!episode.full_season);
}

fn anime_context_with_absolutes(title: &str, count: u32) -> ReleaseParseContext {
    let mut target = context(ContextFacetHint::Anime, title);
    target.episodes = (1..=count)
        .map(|number| ContextEpisode {
            season: Some(1),
            episode: Some(number),
            absolute_number: Some(number),
            ..Default::default()
        })
        .collect();
    target
}

/// The parse of `raw` with its raw text blanked, so two spellings of one name
/// compare field for field.
fn parse_without_raw(raw: &str, target: &ReleaseParseContext) -> crate::ParsedReleaseMetadata {
    let mut parsed = crate::best_parse_for_target(raw, target);
    parsed.raw_title = String::new();
    parsed
}

#[test]
fn a_bracketed_4k_tag_reads_exactly_as_2160p() {
    let anime = anime_context_with_absolutes("Show A", 200);
    let targets = [
        anime.clone(),
        context(ContextFacetHint::Anime, "Show A"),
        context(ContextFacetHint::Series, "Show A"),
        context(ContextFacetHint::Movie, "Show A"),
        context(ContextFacetHint::Unknown, "Show A"),
    ];
    let names = [
        "[Grp][4K] Show A / 影 / Alias B - EP167",
        "[Grp][4k] Show A / 影 / Alias B - EP167",
        "[Grp][4K] Show A - S01E09",
        "[Grp][4K] Show A - 167",
        "[Grp][4K] Show A - EP167 [E1234567]",
        "[Grp][4K] Show A - EP167 [5F72041A]",
        "[Grp][4K] Show A - 1080",
        "[Grp] Show A - 167 [4K]",
        "[Grp] Show A - S01E09 [4K][HEVC]",
        "[Grp][4K] Show A (Book 6) - Episodes 104-132",
        "Show.A.2024.[4K].WEB-DL.x265-Grp",
    ];
    for target in &targets {
        for name in names {
            let with_tag = parse_without_raw(name, target);
            let spelled = name.replace("[4K]", "[2160p]").replace("[4k]", "[2160p]");
            assert_eq!(
                with_tag,
                parse_without_raw(&spelled, target),
                "{name} reads as {spelled} for {:?}",
                target.facet_hint
            );
            assert_eq!(with_tag.quality.as_deref(), Some("2160p"), "{name}");
            if let Some(episode) = &with_tag.episode {
                assert!(
                    !episode.episode_numbers.contains(&4)
                        && !episode.absolute_episode_numbers.contains(&4)
                        && episode.season != Some(4),
                    "{name}: the tag is never an episode or season: {episode:?}"
                );
            }
        }
    }

    // An episode label without a season reads as the absolute number.
    for raw in [
        "[Grp][4K] Show A / 影 / Alias B - EP167",
        "[Grp][4k] Show A / 影 / Alias B - EP167",
    ] {
        let parsed = crate::best_parse_for_target(raw, &targets[1]);
        assert_eq!(parsed.quality.as_deref(), Some("2160p"), "{raw}");
        assert_eq!(parsed.release_group.as_deref(), Some("Grp"), "{raw}");
        assert_eq!(parsed.normalized_title, "SHOW A", "{raw}");
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, None, "{raw}");
        assert_eq!(episode.absolute_episode_numbers, vec![167], "{raw}");
    }

    {
        let (raw, episode_number) = ("[Grp][4K] Show A - S01E09", 9);
        let parsed = crate::best_parse_for_target(raw, &targets[1]);
        assert_eq!(parsed.quality.as_deref(), Some("2160p"), "{raw}");
        assert_eq!(parsed.release_group.as_deref(), Some("Grp"), "{raw}");
        assert_eq!(parsed.normalized_title, "SHOW A", "{raw}");
        let episode = parsed.episode.expect(raw);
        assert_eq!(episode.season, Some(1), "{raw}");
        assert_eq!(episode.episode_numbers, vec![episode_number], "{raw}");
        assert_eq!(
            episode.release_type,
            ParsedEpisodeReleaseType::SingleEpisode,
            "{raw}"
        );
    }

    // The episode side reads as the `[2160p]` spelling does, with an episode.
    for name in [
        "[Grp][4K] Show A - 167",
        "[Grp][4K] Show A - EP167 [E1234567]",
    ] {
        let parsed = crate::best_parse_for_target(name, &anime);
        let episode = parsed.episode.expect(name);
        assert!(
            episode.episode_numbers == vec![167] || episode.absolute_episode_numbers == vec![167],
            "{name}: {episode:?}"
        );
    }
    let analysis = analyze_release_for_target("[Grp] Show A - 167 [4K]", &anime);
    assert!(
        analysis
            .parse_hints
            .iter()
            .any(|hint| hint == "lex:bracketed_4k_resolution")
    );
}

#[test]
fn a_bracketed_4k_tag_never_overrides_a_named_resolution_or_reads_bare_4k() {
    let target = context(ContextFacetHint::Anime, "Show A");
    for name in [
        "[Grp][4K] Show A - S01E09 [1080p]",
        "[Grp] Show A - S01E09 (1920x1080) [4K]",
        "[Grp][4K][720p] Show A - S01E09",
    ] {
        let analysis = analyze_release_for_target(name, &target);
        assert!(
            !analysis
                .parse_hints
                .iter()
                .any(|hint| hint == "lex:bracketed_4k_resolution"),
            "{name}"
        );
        let parsed = crate::best_parse_for_target(name, &target);
        let untagged = crate::best_parse_for_target(&name.replace("[4K]", ""), &target);
        assert_eq!(parsed.quality, untagged.quality, "{name}");
        assert_ne!(parsed.quality.as_deref(), Some("2160p"), "{name}");
    }
    assert_eq!(
        crate::best_parse_for_target("[Grp][4K] Show A - S01E09 [1080p]", &target)
            .quality
            .as_deref(),
        Some("1080p")
    );

    // `4K` outside a tag of its own, in the title or beside other words in one
    // bracket group, is left exactly as before.
    for name in [
        "[Grp] Show A 4K - S01E09",
        "[Grp][4K HDR] Show A - S01E09",
        "[Grp] Show A (4K) - S01E09",
    ] {
        let analysis = analyze_release_for_target(name, &target);
        assert!(
            !analysis
                .parse_hints
                .iter()
                .any(|hint| hint == "lex:bracketed_4k_resolution"),
            "{name}"
        );
        assert!(
            !analysis
                .best_candidate()
                .expect(name)
                .projected
                .normalized_tokens
                .iter()
                .any(|token| token == "2160P"),
            "{name}"
        );
    }
}

#[test]
fn a_resolution_is_never_read_as_a_season_and_episode() {
    for facet in [
        ContextFacetHint::Series,
        ContextFacetHint::Anime,
        ContextFacetHint::Unknown,
    ] {
        let target = context(facet, "");
        let raw = "[Grp] Show A Season 1 Episode 01 (1920x1080) Dubbed";
        let parsed = crate::best_parse_for_target(raw, &target);
        assert_eq!(parsed.quality.as_deref(), Some("1080p"), "{raw}");
        assert_eq!(parsed.normalized_title, "SHOW A", "{raw}");
        let episode = parsed.episode.expect("episode");
        assert_eq!(episode.season, Some(1), "{raw}");
        assert_eq!(episode.episode_numbers, vec![1], "{raw}");
        assert_eq!(
            episode.release_type,
            ParsedEpisodeReleaseType::SingleEpisode,
            "{raw}"
        );

        // Without the season and episode words the name carries no numbering.
        let raw = "[Grp] Show A (1920x1080) Dubbed";
        let parsed = crate::best_parse_for_target(raw, &target);
        assert_eq!(parsed.quality.as_deref(), Some("1080p"), "{raw}");
        assert_eq!(parsed.normalized_title, "SHOW A", "{raw}");
        assert!(parsed.episode.is_none(), "{raw}");
    }
}

#[test]
fn a_width_by_height_token_gives_the_quality_of_its_height() {
    for (raw, quality) in [
        ("[Grp] Show A - 06 (TV 1440x1080 MPEG2 AAC).ts", "1080p"),
        ("[Grp] Show A - 06 (TV 1440x1080i MPEG2 AAC).ts", "1080i"),
        ("[Grp] Show A - 06 (TV 1920x1080 MPEG2 AAC).ts", "1080p"),
        ("[Grp] Show A - 06 (TV 1280x720 x264 AAC).mkv", "720p"),
        ("[Grp] Show A - 06 (TV 720x480 MPEG2 AAC).ts", "480p"),
        ("[Grp] Show A - 06 (WEB 1440p x264 AAC).mkv", "1440p"),
    ] {
        let parsed = crate::best_parse_for_target(raw, &context(ContextFacetHint::Anime, "Show A"));
        assert_eq!(parsed.quality.as_deref(), Some(quality), "{raw}");
    }
}

#[test]
fn a_spaced_episode_label_without_a_season_is_one_episode() {
    for raw in [
        "Show A Ep. 04 (1080p WEB x265)",
        "[Grp] Show A EP 04 [1080p]",
        "[Grp] Show A - ep 04 (English Subbed)",
        "[Grp]Show_A_-_Ep_04[1080p][x264]",
    ] {
        let parsed = crate::best_parse_for_target(raw, &context(ContextFacetHint::Series, ""));
        assert_eq!(parsed.normalized_title, "SHOW A", "{raw}");
        let episode = parsed.episode.expect("series episode");
        assert_eq!(episode.season, Some(1), "{raw}");
        assert_eq!(episode.episode_numbers, vec![4], "{raw}");
        assert!(episode.absolute_episode_numbers.is_empty(), "{raw}");
        assert_eq!(
            episode.release_type,
            ParsedEpisodeReleaseType::SingleEpisode,
            "{raw}"
        );

        let parsed = crate::best_parse_for_target(raw, &context(ContextFacetHint::Anime, ""));
        assert_eq!(parsed.normalized_title, "SHOW A", "{raw}");
        let episode = parsed.episode.expect("anime episode");
        assert_eq!(episode.absolute_episode_numbers, vec![4], "{raw}");
        assert!(episode.episode_numbers.is_empty(), "{raw}");
    }
}

#[test]
fn a_spaced_episode_label_keeps_its_existing_limits() {
    let series = context(ContextFacetHint::Series, "");
    // A season before the label owns it.
    let episode = crate::best_parse_for_target("Show A S03 Ep 06 1080p WEB", &series)
        .episode
        .expect("season episode");
    assert_eq!(episode.season, Some(3));
    assert_eq!(episode.episode_numbers, vec![6]);

    // A hyphenated continuation stays a batch.
    let episode = crate::best_parse_for_target("[Grp] Show A Ep 01-12 [1080p]", &series)
        .episode
        .expect("batch");
    assert_eq!(episode.release_type, ParsedEpisodeReleaseType::RangePack);

    // A single digit and a comma-joined list are not read as one episode.
    for raw in ["Show A EP 4 1080p WEB", "Show A EP 04,05,06 1080p WEB"] {
        assert!(
            crate::best_parse_for_target(raw, &series).episode.is_none(),
            "{raw}"
        );
    }

    // A movie target leaves the label alone; an unknown target reads it as
    // the absolute number, like the fused `EP04`.
    let raw = "Show A EP 04 1080p WEB";
    assert!(
        crate::best_parse_for_target(raw, &context(ContextFacetHint::Movie, ""))
            .episode
            .is_none(),
        "{raw}"
    );
    let episode = crate::best_parse_for_target(raw, &context(ContextFacetHint::Unknown, ""))
        .episode
        .expect(raw);
    assert_eq!(episode.absolute_episode_numbers, vec![4], "{raw}");
}

#[test]
fn hyphenated_video_codec_number_is_not_an_episode() {
    for facet in [
        ContextFacetHint::Anime,
        ContextFacetHint::Series,
        ContextFacetHint::Unknown,
    ] {
        let mut target = context(facet, "Show A");
        target.known_years = vec![1987];
        for raw in [
            "Show A 1987 S01 576i DVD REMUX MPEG-2 DD 2.0-GRP",
            "Show.A.1987.S01.576i.DVD.REMUX.MPEG-2.DD.2.0-GRP",
            "Show A 1987 S01 1080p BluRay REMUX MPEG-2 DD 2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-2 DD 5.1-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-2 FLAC 2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG2 DD 2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG.2 DD 2.0-GRP",
            "Show A S01 576i DVD REMUX MPEG-2 DD 2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-2 DD-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-2-GRP",
            "Show A 1987 S01 1080p BluRay REMUX H-264 DD 2.0-GRP",
            "Show A 1987 S01 1080p BluRay REMUX H-265 DD 5.1-GRP",
            "Show A 1987 S01 1080p BluRay REMUX X-264 DD 2.0-GRP",
            "Show A 1987 S01 1080p BluRay REMUX VC-1 DD 2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-4 DD 2.0-GRP",
            "Show.A.1987.S01.576i.DVD.REMUX.MPEG-4.DD.2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG2 AC-3 2.0-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-2 AC-3 2.0-GRP",
            "Show.A.1987.S01.576i.DVD.REMUX.MPEG2.AC-3.2.0-GRP",
            "Show A 1987 S01 1080p BluRay REMUX H-264 E-AC-3 5.1-GRP",
            "Show A 1987 S01 576i DVD REMUX MPEG-4 AC-3 2.0-GRP",
        ] {
            let parsed = crate::best_parse_for_target(raw, &target);
            let episode = parsed.episode.expect(raw);
            assert_eq!(episode.season, Some(1), "{facet:?} {raw}: {episode:?}");
            assert!(episode.full_season, "{facet:?} {raw}: {episode:?}");
            assert!(
                episode.episode_numbers.is_empty(),
                "{facet:?} {raw}: {episode:?}"
            );
            assert!(
                episode.absolute_episode_numbers.is_empty(),
                "{facet:?} {raw}: {episode:?}"
            );
        }
    }
}

#[test]
fn ordinal_season_before_agreeing_episode_marker_is_not_title() {
    let mut aliased = context(ContextFacetHint::Anime, "Show A");
    aliased.aliases.push(ContextAlias {
        season: None,
        name: "Romaji A".to_string(),
    });
    for target in [
        aliased,
        context(ContextFacetHint::Anime, "Show A"),
        context(ContextFacetHint::Series, "Show A"),
    ] {
        // The dashed form already reads the ordinal as season information.
        let dashed = crate::best_parse_for_target(
            "[GRP] Romaji A 3rd Season - 05 [1080p WEB-DL AVC AAC][MultiSub][ABCD1234]",
            &target,
        );
        assert!(
            !dashed.normalized_title.contains("SEASON"),
            "{:?}",
            dashed.normalized_title
        );
        for (raw, season) in [
            (
                "[GRP] Romaji A 3rd Season S3E05 [1080p WEB-DL AVC AAC][MultiSub][ABCD1234]",
                3,
            ),
            (
                "[GRP] Romaji A 3rd Season S3E05-2026 [1080p WEB-DL AVC AAC][MultiSub][ABCD1234]",
                3,
            ),
            (
                "[GRP] Romaji A 2nd Season S2E05-2026 [1080p WEBRip HEVC AAC][MultiSub][ABCD1234]",
                2,
            ),
            (
                "[GRP] Romaji A 4th Season S04E05 [1080p WEB-DL AVC AAC][MultiSub][ABCD1234]",
                4,
            ),
        ] {
            let parsed = crate::best_parse_for_target(raw, &target);
            assert_eq!(parsed.normalized_title, dashed.normalized_title, "{raw}");
            let episode = parsed.episode.expect(raw);
            assert_eq!(episode.season, Some(season), "{raw}: {episode:?}");
            assert_eq!(episode.episode_numbers, vec![5], "{raw}: {episode:?}");
        }
    }
}

#[test]
fn ordinal_season_before_agreeing_season_marker_is_not_title() {
    let mut aliased = context(ContextFacetHint::Anime, "Show A");
    aliased.aliases.push(ContextAlias {
        season: None,
        name: "Romaji A".to_string(),
    });
    for target in [
        aliased,
        context(ContextFacetHint::Anime, "Show A"),
        context(ContextFacetHint::Series, "Show A"),
    ] {
        let dashed = crate::best_parse_for_target(
            "[GRP] Romaji A 3rd Season - 05 [1080p WEB-DL AVC AAC][MultiSub][ABCD1234]",
            &target,
        );
        for (raw, season) in [
            ("[GRP] Romaji A 3rd Season S03 [1080p WEB-DL AVC AAC]", 3),
            ("[GRP] Romaji A 3rd Season S3 [1080p WEB-DL AVC AAC]", 3),
            (
                "[GRP] Romaji A 2nd Season S02 [1080p WEBRip HEVC AAC][MultiSub]",
                2,
            ),
        ] {
            let parsed = crate::best_parse_for_target(raw, &target);
            assert_eq!(parsed.normalized_title, dashed.normalized_title, "{raw}");
            let episode = parsed.episode.expect(raw);
            assert_eq!(episode.season, Some(season), "{raw}: {episode:?}");
            assert!(episode.full_season, "{raw}: {episode:?}");
            assert!(episode.episode_numbers.is_empty(), "{raw}: {episode:?}");
        }
    }
}

#[test]
fn ordinal_season_before_disagreeing_season_marker_stays_title() {
    let target = context(ContextFacetHint::Anime, "Show A");
    let raw = "[GRP] Romaji A 3rd Season S02 [1080p WEB-DL AVC AAC]";
    let parsed = crate::best_parse_for_target(raw, &target);
    assert_eq!(parsed.normalized_title, "ROMAJI A 3RD SEASON", "{raw}");
    let episode = parsed.episode.expect(raw);
    assert_eq!(episode.season, Some(2), "{raw}: {episode:?}");
    assert!(episode.full_season, "{raw}: {episode:?}");
}

#[test]
fn ordinal_word_in_a_real_title_stays_title() {
    let target = context(ContextFacetHint::Series, "3rd Lantern of the Quarry");
    for raw in [
        "3rd.Lantern.of.the.Quarry.S03.1080p.WEB-DL.AAC2.0.H.264-GRP",
        "3rd.Lantern.of.the.Quarry.S03E05.1080p.WEB-DL.AAC2.0.H.264-GRP",
    ] {
        let parsed = crate::best_parse_for_target(raw, &target);
        assert_eq!(
            parsed.normalized_title, "3RD LANTERN OF THE QUARRY",
            "{raw}"
        );
        assert_eq!(parsed.episode.expect(raw).season, Some(3), "{raw}");
    }
}

#[test]
fn ordinal_season_before_disagreeing_episode_marker_stays_title() {
    let target = context(ContextFacetHint::Anime, "Show A");
    let raw = "[GRP] Romaji A 3rd Season S2E05 [1080p WEB-DL AVC AAC][MultiSub][ABCD1234]";
    let parsed = crate::best_parse_for_target(raw, &target);
    assert_eq!(parsed.normalized_title, "ROMAJI A 3RD SEASON", "{raw}");
    let episode = parsed.episode.expect(raw);
    assert_eq!(episode.season, Some(2), "{raw}: {episode:?}");
    assert_eq!(episode.episode_numbers, vec![5], "{raw}: {episode:?}");
}

fn series_episode(raw: &str) -> crate::ParsedEpisodeMetadata {
    let target = context(ContextFacetHint::Series, "Show A");
    crate::best_parse_for_target(raw, &target)
        .episode
        .unwrap_or_else(|| panic!("{raw}: no episode"))
}

#[test]
fn stripped_punctuation_episode_run_reads_every_episode() {
    let raw = "Show A S02E09 E10 HDTV x264-Grp";
    let episode = series_episode(raw);
    assert_eq!(episode.season, Some(2), "{raw}: {episode:?}");
    assert_eq!(episode.episode_numbers, vec![9, 10], "{raw}: {episode:?}");
    assert!(!episode.full_season, "{raw}: {episode:?}");
}

#[test]
fn chained_x_episode_numbers_read_every_episode() {
    let raw = "Show.A.2x04x05.720p.BluRay-Grp";
    let episode = series_episode(raw);
    assert_eq!(episode.season, Some(2), "{raw}: {episode:?}");
    assert_eq!(episode.episode_numbers, vec![4, 5], "{raw}: {episode:?}");
    assert!(!episode.full_season, "{raw}: {episode:?}");
}

#[test]
fn bracketed_x_episode_range_reads_every_episode() {
    let raw = "Show A - [02x01-x02] - Some Title";
    let episode = series_episode(raw);
    assert_eq!(episode.season, Some(2), "{raw}: {episode:?}");
    assert_eq!(episode.episode_numbers, vec![1, 2], "{raw}: {episode:?}");
    assert!(!episode.full_season, "{raw}: {episode:?}");
}

#[test]
fn space_delimited_date_reads_as_an_air_date() {
    let raw = "Show A 2011 04 18 Guest Name HDTV XviD-Grp";
    let episode = series_episode(raw);
    assert_eq!(
        episode.air_date,
        NaiveDate::from_ymd_opt(2011, 4, 18),
        "{raw}: {episode:?}"
    );
}

#[test]
fn underscore_delimited_date_reads_as_an_air_date() {
    let raw = "Show_A_2018_06_22_Guest_720p_HEVC_x265-Grp";
    let episode = series_episode(raw);
    assert_eq!(
        episode.air_date,
        NaiveDate::from_ymd_opt(2018, 6, 22),
        "{raw}: {episode:?}"
    );
}

#[test]
fn day_first_dotted_date_reads_as_an_air_date() {
    let raw = "Show.A.2012.16.02.PDTV.XviD-Grp";
    let episode = series_episode(raw);
    assert_eq!(
        episode.air_date,
        NaiveDate::from_ymd_opt(2012, 2, 16),
        "{raw}: {episode:?}"
    );
}

#[test]
fn dotted_date_with_a_fused_part_reads_the_part() {
    let raw = "Show.A.2015.09.07.Part2.720p.WEBRip.x264-Grp";
    let episode = series_episode(raw);
    assert_eq!(
        episode.air_date,
        NaiveDate::from_ymd_opt(2015, 9, 7),
        "{raw}: {episode:?}"
    );
    assert_eq!(episode.daily_part, Some(2), "{raw}: {episode:?}");
}

#[test]
fn a_spaced_episode_mark_joins_only_a_space_written_name_and_only_when_adjacent() {
    for raw in [
        "Show.A.S02E09.E12.HDTV.x264-Grp",
        "Show A S02E09 Some Title E12 HDTV x264-Grp",
    ] {
        let episode = series_episode(raw);
        assert_eq!(episode.season, Some(2), "{raw}: {episode:?}");
        assert_eq!(episode.episode_numbers, vec![9], "{raw}: {episode:?}");
    }
}

#[test]
fn a_stripped_date_is_not_read_for_a_movie_or_an_anime() {
    for facet in [ContextFacetHint::Movie, ContextFacetHint::Anime] {
        for raw in [
            "Show A 2011 04 18 Guest Name HDTV XviD-Grp",
            "Show_A_2018_06_22_Guest_720p_HEVC_x265-Grp",
        ] {
            let target = context(facet, "Show A");
            let air_date = crate::best_parse_for_target(raw, &target)
                .episode
                .and_then(|episode| episode.air_date);
            assert_eq!(air_date, None, "{raw} as {facet:?}");
        }
    }
}
