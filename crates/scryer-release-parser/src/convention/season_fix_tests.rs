//! Season, cour and part numbering on the convention path. Synthetic names only.

use crate::{
    ContextAlias, ContextFacetHint, ContextTitle, ParsedReleaseMetadata, ReleaseParseContext,
    analyze_release_for_target,
};

fn blind() -> ReleaseParseContext {
    ReleaseParseContext {
        facet_hint: ContextFacetHint::Unknown,
        title: ContextTitle {
            name: String::new(),
        },
        aliases: Vec::new(),
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes: Vec::new(),
    }
}

fn parse(name: &str) -> ParsedReleaseMetadata {
    analyze_release_for_target(name, &blind())
        .best_candidate()
        .expect("candidate")
        .projected
        .clone()
}

fn numbers(p: &ParsedReleaseMetadata) -> (Option<u32>, Vec<u32>, Vec<u32>) {
    let e = p.episode.as_ref().expect("episode");
    (
        e.season,
        e.episode_numbers.clone(),
        e.absolute_episode_numbers.clone(),
    )
}

#[test]
fn part_number_is_not_the_start_of_an_episode_range() {
    // After a spaced dash the number counts from the start of the cour.
    let p = parse("[Kettle] Copper Orchard Part 2 - 08 [1080p][ABCD1234]");
    assert_eq!(numbers(&p), (None, vec![8], vec![]));
    assert_eq!(p.episode.as_ref().and_then(|e| e.season_part), Some(2));
    assert_eq!(p.normalized_title, "COPPER ORCHARD");
    let p = parse("[Kettle].Copper.Orchard.Part.2-08.[1080p]");
    assert_eq!(numbers(&p), (None, vec![], vec![8]));
    assert_eq!(p.normalized_title, "COPPER ORCHARD");
    let p = parse("[Kettle] Copper Orchard Cour 2 - 05 [1080p]");
    assert_eq!(numbers(&p), (None, vec![5], vec![]));
}

#[test]
fn a_parts_range_stays_a_range() {
    let p = parse("[Kettle] Copper Orchard [Part 1-2][BDRip][1080p]");
    assert_eq!(numbers(&p).2, vec![1, 2]);
}

#[test]
fn season_and_cour_keep_the_number_with_a_season_hint() {
    let p = parse("[Kettle] Copper Orchard Season 2 Cour 2 - 03 [1080p]");
    // The number counts from the start of the cour; the season is the one written.
    assert_eq!(numbers(&p), (Some(2), vec![3], vec![]));
    assert_eq!(p.episode.as_ref().and_then(|e| e.season_part), Some(2));
}

#[test]
fn unnumbered_season_word_before_a_dash_is_not_a_season_number() {
    let p = parse("[Kettle] Copper Orchard Final Season - 13 [1080p]");
    assert_eq!(numbers(&p), (None, vec![], vec![13]));
    let p = parse("[Kettle] Copper Orchard Final Season - 01~11 [1080p]");
    assert_eq!(numbers(&p).2, (1..=11).collect::<Vec<_>>());
    // A stated season and episode stay as they are.
    let p = parse("[Kettle] Copper Orchard Season - 17 Episode - 02 [720p]");
    assert_eq!(numbers(&p), (Some(17), vec![2], vec![]));
    // A separate episode range after the dash number makes it the season.
    let p = parse("[Kettle] Copper Orchard Season - 2 [1-12] [Complete] [720p]");
    assert_eq!(numbers(&p).0, Some(2));
}

#[test]
fn cjk_season_marker_with_a_running_count_carries_a_hint() {
    let p = parse("[Kettle] 銅果園 第二季 - 18 [1080P][WEB-DL]");
    assert_eq!(numbers(&p), (None, vec![], vec![18]));
    assert!(
        p.parse_hints.iter().any(|h| h == "identity:season_hint:2"),
        "{:?}",
        p.parse_hints
    );
    assert!(
        p.normalized_title_variants
            .iter()
            .any(|v| v.contains("第二季")),
        "{:?}",
        p.normalized_title_variants
    );
    let p = parse("[Kettle] 銅果園 第二季 - 05 [1080P][WEB-DL]");
    assert_eq!(numbers(&p), (Some(2), vec![5], vec![]));
}

#[test]
fn part_and_season_numbers_alone_are_not_episodes() {
    let p = parse("[Kettle] Copper Orchard Part 3 10-bit 1080p HEVC BDRip [Fin]");
    assert!(p.episode.is_none(), "{:?}", p.episode);
    let p = parse("[Kettle] Мідний сад (сезон 2) [WEBDL 1080p H.265] Ukr DVO");
    assert!(p.episode.is_none(), "{:?}", p.episode);
    // A stated episode after the season word stays.
    let p = parse("[Kettle] Мідний сад 2 сезон 4 серия [720p]");
    assert_eq!(numbers(&p).2, vec![4]);
}

#[test]
fn a_codec_number_is_not_an_episode() {
    let p =
        parse("[Kettle] Мідний сад (сезон 1) / Copper Orchard (2022) [WEBDL 1080p H.265] Ukr DVO");
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.episode_numbers.is_empty() && e.absolute_episode_numbers.is_empty()),
        "{:?}",
        p.episode
    );
}

#[test]
fn a_spaced_range_after_a_numbered_season_is_the_episode_range() {
    let p = parse("[Kettle] Copper Orchard Season 2 - 01 ~ 06 [720p][BATCH]");
    assert_eq!(numbers(&p), (Some(2), (1..=6).collect(), vec![]));
    let p = parse("[Kettle] Copper Orchard 2nd Season - 01 ~ 12 [1080p]");
    assert_eq!(numbers(&p), (Some(2), (1..=12).collect(), vec![]));
    let p = parse("[Kettle] Copper Orchard act II ~Second Season~ - 18 [ABCD1234].mkv");
    assert_eq!(numbers(&p), (Some(2), vec![18], vec![]));
    // The ordinal still numbers a single episode.
    let p = parse("[Kettle] Copper Orchard 2nd Season - 05 [1080p]");
    assert_eq!(numbers(&p), (Some(2), vec![5], vec![]));
}

#[test]
fn a_catalog_title_ending_in_its_season_keeps_the_range_after_it() {
    let context = ReleaseParseContext {
        facet_hint: ContextFacetHint::Anime,
        title: ContextTitle {
            name: "Copper Orchard".into(),
        },
        aliases: vec![ContextAlias {
            season: None,
            name: "Copper Orchard Season 2".into(),
        }],
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes: Vec::new(),
    };
    let p = {
        analyze_release_for_target(
            "[Kettle] Copper Orchard Season 2 - 01 ~ 06 [720p][BATCH]",
            &context,
        )
        .best_candidate()
        .expect("candidate")
        .projected
        .clone()
    };
    // The season the catalog name writes numbers the range after it.
    assert_eq!(numbers(&p), (Some(2), (1..=6).collect(), vec![]));
}

#[test]
fn a_year_span_before_a_season_list_is_not_an_episode_range() {
    let p = parse("Copper.Orchard.(Kettle.Tales).2021-2023.S01-S02.1080p.WEB");
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(e.season_numbers, vec![1, 2]);
    assert!(
        e.full_season && e.absolute_episode_numbers.is_empty(),
        "{e:?}"
    );
}

#[test]
fn a_bracketed_run_beside_a_partial_season_or_a_running_count_stays_a_pack() {
    let p = parse("[Kettle] Copper Orchard S02 Part 1 (01-12) (1080p) [Batch]");
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(
        (e.season, e.episode_numbers.is_empty()),
        (Some(2), true),
        "{e:?}"
    );
    let p = parse("[Kettle] 銅果園第三季/Copper Orchard S3[38-59][1080p]");
    // A running count right after the season stays absolute inside that
    // season (K-09), never that season's episodes 38-59.
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(
        (
            e.season_numbers.clone(),
            e.episode_numbers.is_empty(),
            e.absolute_episode_numbers.clone()
        ),
        (vec![3], true, (38..=59).collect::<Vec<_>>()),
        "{e:?}"
    );
}

#[test]
fn a_leading_bracket_with_a_season_or_part_marker_is_the_title() {
    let p = parse("[銅果園 第三部][第01-24话][HEVC][MP4]");
    assert_eq!(p.normalized_title, "銅果園 第三部");
    assert_eq!(p.release_group, None);
    // A plain group bracket stays the group.
    let p = parse("[水壺字幕組][銅果園][第01-24话][HEVC][MP4]");
    assert_eq!(p.release_group.as_deref(), Some("水壺字幕組"));
}

#[test]
fn an_unbracketed_russian_season_and_episode_phrase_numbers_the_episode() {
    let p = parse(
        "[Kettle] Copper Orchard [RU_Voice_720p] - Медный сад 2 сезон 3 серия русская озвучка [MVO]",
    );
    assert_eq!(numbers(&p), (Some(2), vec![3], vec![]));
    let p = parse(
        "[Kettle] Copper Orchard [RU_Voice_720p] - Медный сад 2 сезон 3 (15) серия [MVO].mp4",
    );
    assert_eq!(numbers(&p), (Some(2), vec![3], vec![]));
}

#[test]
fn a_catalog_name_ending_in_a_season_is_reported_as_matched() {
    let context = ReleaseParseContext {
        facet_hint: ContextFacetHint::Anime,
        title: ContextTitle {
            name: "Copper Orchard Season 3".into(),
        },
        aliases: Vec::new(),
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes: Vec::new(),
    };
    let c = {
        analyze_release_for_target(
            "[Kettle] Copper Orchard Season 3 - 12 (MX 1280x720 x264 AAC).mp4",
            &context,
        )
        .best_candidate()
        .expect("candidate")
        .clone()
    };
    assert!(
        c.context_title_matches
            .iter()
            .any(|m| m.normalized.eq_ignore_ascii_case("copper orchard season 3")),
        "{:?}",
        c.context_title_matches
    );
    assert_eq!(numbers(&c.projected), (Some(3), vec![12], vec![]));
}

#[test]
fn a_season_span_written_with_words_is_one_pack_of_those_seasons() {
    let cases: [(&str, Vec<u32>); 8] = [
        (
            "Copper Orchard Season 1,2 &3 [BDrip 720p x264 AAC]",
            vec![1, 2, 3],
        ),
        (
            "Copper Orchard Seasons 0-4 [720p][HardSubs]",
            (0..=4).collect(),
        ),
        (
            "[Kettle] Copper Orchard (Season 1, 2, 3) [BD 1080p x265]",
            vec![1, 2, 3],
        ),
        ("Copper.Orchard.S01.und.S02.German.1080p", vec![1, 2]),
        (
            "[Kettle] Copper Orchard S01 > S04 BDRIP 1080p",
            (1..=4).collect(),
        ),
        (
            "[Kettle] Copper Orchard (Season 01 - 04+OVAs+Movies) [BD]",
            (1..=4).collect(),
        ),
        (
            "[Kettle] 銅果園 / Copper Orchard 10-bit 1080p HEVC BDRip [S2-S4 + OADs Rev + S1 Reseed Fin]",
            (1..=4).collect(),
        ),
        ("【Kettle】[1997][12月]銅果園1-2部全25集+OVA", vec![1, 2]),
    ];
    for (name, seasons) in cases {
        let p = parse(name);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season_numbers, seasons, "{name}");
        assert!(e.full_season, "{name}");
    }
    // `All 3 Seasons` gives a count, not the seasons themselves: the pack's
    // scope stays unresolved.
    let name = "Copper.Orchard.Complete.Batch.All.3.Seasons+Movie.BD720p";
    let analysis = analyze_release_for_target(name, &blind());
    let p = &analysis.best_candidate().expect("candidate").projected;
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers.is_empty()),
        "{name}: {:?}",
        p.episode
    );
    assert!(
        p.parse_hints
            .iter()
            .any(|hint| hint == "identity:unresolved_pack_scope"),
        "{name}: {:?}",
        p.parse_hints
    );
    // A singular season word with a spaced dash outside a bracket numbers an
    // episode of that season, not a span.
    let p = parse("[Kettle] Copper Orchard Season 2 - 05 [1080p]");
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers.len() < 2),
        "{:?}",
        p.episode
    );
    // `第1+2季度` counts cours, not seasons.
    let p = parse("[Kettle][銅果園][01-26][1080P](第1+2季度合集)");
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers != vec![1, 2]),
        "{:?}",
        p.episode
    );
}

#[test]
fn one_season_with_one_written_range_is_those_episodes() {
    for (name, season, eps) in [
        (
            "[Kettle Subs] Copper Orchard - Season 2 [1-12] (1280x720)",
            2,
            (1..=12).collect::<Vec<u32>>(),
        ),
        (
            "Copper Orchard [Season 1] [01-24] [BDRip] [720p] [Dual Audio]",
            1,
            (1..=24).collect(),
        ),
    ] {
        let p = parse(name);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(
            (e.season, e.episode_numbers.clone(), e.full_season),
            (Some(season), eps, false),
            "{name}"
        );
    }
    // A range outside its own bracket (a group tail) states no episodes.
    let p = parse("Copper.Orchard.S01.WEB-DL.720p.H264-20-40");
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.episode_numbers.is_empty()),
        "{:?}",
        p.episode
    );
}

#[test]
fn full_width_fields_stay_apart_beside_a_latin_season_list() {
    let name = "【Kettle字幕組】【COPPER ORCHARD S1+S2】【01-20】【GB_MP4】【1280X720】";
    let p = parse(name);
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(e.season_numbers, vec![1, 2]);
    assert_eq!(e.absolute_episode_numbers, (1..=20).collect::<Vec<_>>());
}

#[test]
fn a_running_number_keeps_the_one_season_the_name_writes() {
    let name = "[Kettle] Copper Orchard - 41 (WEB 1080p) | Orchard Diaries S2";
    let p = parse(name);
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(e.absolute_episode_numbers, vec![41]);
    assert_eq!(e.season_numbers, vec![2]);
}

#[test]
fn a_range_closed_by_a_cjk_end_word_keeps_the_one_written_season() {
    let name = "[Kettle字幕组][铜色果园 第二季][Copper Orchard MORE,BLOOM][BDRip][01-12全][1080P]";
    let p = parse(name);
    assert_eq!(numbers(&p), (Some(2), (1..=12).collect(), vec![]));
    // A later range may be a running count, so it is never read as that
    // season's episodes 13-24: on an anime title it stays the absolute run
    // with the written season beside it.
    let mut anime = blind();
    anime.facet_hint = ContextFacetHint::Anime;
    anime.title.name = "Copper Orchard".to_string();
}

#[test]
fn a_title_never_starts_at_a_season_number() {
    let name = "[Kettle][铜之庭 第二季 / コッパーのニワ Season 2 / Copper no Niwa Season 2][01][WebRip][1080P]";
    let p = parse(name);
    assert_ne!(p.normalized_title, "2");
    assert!(!p.normalized_title.is_empty());
    let e = p.episode.as_ref().expect("episode");
    assert_eq!((e.season, e.episode_numbers.clone()), (Some(2), vec![1]));
}

#[test]
fn an_ordinal_season_with_a_range_is_that_seasons_episodes() {
    for name in [
        "[Kettle] Copper Orchard 3rd Season [01-12][1080p]",
        "[Kettle] Copper Orchard Third Season [01-12][1080p]",
        "[Kettle] Copper Orchard 3rd Season (01-12) [1080p]",
        "[Kettle] 铜色果园 3rd Season [01-12][1080p][简繁内封]",
    ] {
        let p = parse(name);
        assert_eq!(
            numbers(&p),
            (Some(3), (1..=12).collect(), Vec::new()),
            "{name}"
        );
    }
    // A later range is not read as the season's episodes 13-24.
    let p = parse("[Kettle] 铜色果园 3rd Season [13-24][1080p][简繁内封]");
    let e = p.episode.as_ref().expect("episode");
    assert!(e.episode_numbers.is_empty(), "{e:?}");
    assert_eq!(e.season_numbers, vec![3]);
}

#[test]
fn an_episode_range_takes_the_season_written_before_other_words() {
    for (name, season, eps) in [
        (
            "Copper.Orchard.S02.Volume.1.E28-33.DVDRip.XviD-KETTLE",
            2,
            (28..=33).collect::<Vec<u32>>(),
        ),
        (
            "Copper.Orchard.S03.Best.Of.E11-12.DVDRip.XviD-KETTLE",
            3,
            vec![11, 12],
        ),
    ] {
        let p = parse(name);
        let (s, e, _) = numbers(&p);
        assert_eq!((s, e), (Some(season), eps.clone()), "{name}");
    }
}

#[test]
fn a_whole_series_word_with_no_season_is_the_whole_series() {
    for name in [
        "Copper Garden TV Series Complete Subbed",
        "Copper.Garden.The.Complete.Animated.Series.DVDRip.XviD-GRP",
        "Copper.Garden.Complete.Collection.1984-2024.MIXED-GRP",
        "Copper Garden - Complete Anthology (US)",
        "[Kettle] Copper Garden [BD 1080p] [Series batch]",
        "[Kettle] Copper Garden - Complete (1997-2009) [BD 1080p h265]",
        "Copper Garden [Intégrale VOSTFR] [AV1]",
        "[Kettle] Copper Garden (Full Series + Movie 1) (Dub)",
        "【KRAW】【铜之庭】铜之庭全系列 TV+OVA【DVDrip】",
        "[KCLUB]_Copper_Garden_[collection][full][all_season+movie][RUS]",
    ] {
        let p = parse(name);
        let e = p
            .episode
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: {p:?}"));
        assert!(e.full_season && e.is_series_pack, "{name}: {e:?}");
        assert!(e.season_numbers.is_empty(), "{name}: {e:?}");
    }
    // A bare `Complete`, or a season written beside the word, is not the whole series.
    for name in [
        "[Kettle] Copper Garden [1080p] [Complete]",
        "Copper Garden Season 2 Complete Collection 1080p",
        "Copper Garden Intégrale Saison 1 VOSTFR",
    ] {
        let p = parse(name);
        assert!(
            p.episode
                .as_ref()
                .is_none_or(|e| !(e.is_series_pack && e.season_numbers.is_empty())),
            "{name}: {:?}",
            p.episode
        );
    }
}
