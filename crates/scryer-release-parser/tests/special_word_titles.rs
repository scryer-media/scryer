//! A `Special` in a series or episode name never displaces explicit season and
//! episode numbering.

use scryer_release_parser::{
    ContextEpisode, ContextFacetHint, ContextTitle, ReleaseParseContext, analyze_release_for_target,
};

fn context(facet_hint: ContextFacetHint, title: &str, with_episodes: bool) -> ReleaseParseContext {
    let episodes = if with_episodes {
        (1..=2u32)
            .flat_map(|season| (1..=8u32).map(move |episode| (season, episode)))
            .map(|(season, episode)| ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: None,
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            })
            .collect()
    } else {
        Vec::new()
    };
    ReleaseParseContext {
        facet_hint,
        title: ContextTitle {
            name: title.to_string(),
        },
        aliases: Vec::new(),
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes,
    }
}

/// (series title, file name, season, episode)
const CASES: &[(&str, &str, u32, u32)] = &[
    // `Special` opens the series name.
    (
        "Special Unit",
        "Special UNIT - S01E01 - Paper Flowers",
        1,
        1,
    ),
    ("Special Unit", "Special Unit - S02E06 - Wednesday", 2, 6),
    (
        "Special Unit (2020)",
        "Special Unit (2020) - S01E04 - Paper",
        1,
        4,
    ),
    ("Special Unit", "Special Unit - 1x05 - Wednesday", 1, 5),
    // `Special` next to a number in the series name.
    (
        "Special Unit 1.5",
        "Special Unit 1.5 - S01E01 - The Long Story",
        1,
        1,
    ),
    (
        "Special Unit 1.5",
        "Special.Unit.1.5.S01E02.1080p.WEB.H264-GRP",
        1,
        2,
    ),
    ("Special 40", "Special 40 - S01E03 - Pilot", 1, 3),
    ("Special 40", "Special.40.S01E03.1080p.WEB.H264-GRP", 1, 3),
    ("Special 2", "Special 2 - S01E01 - Opening", 1, 1),
    // A numbered special in the episode name.
    ("Known Series", "Known Series - S01E05 - Special 2", 1, 5),
    (
        "Known Series",
        "Known Series - S01E05 - The Special 2",
        1,
        5,
    ),
    ("Known Series", "Known Series - S01E05 - Special 01", 1, 5),
    (
        "Known Series",
        "Known.Series.S01E05.Special.2.1080p.WEB.H264-GRP",
        1,
        5,
    ),
    (
        "Known Series",
        "Known.Series.S01E05.Special.02.1080p.WEB-GRP",
        1,
        5,
    ),
    (
        "Known Series",
        "Known.Series.S01E05.SP02.1080p.WEB-GRP",
        1,
        5,
    ),
    (
        "Known Series",
        "Known Series - S01E05 - Special Episode 3",
        1,
        5,
    ),
    ("Known Series", "Known Series - S01E05 - Special #3", 1, 5),
    // A bare `Special` in the episode name.
    (
        "Known Series",
        "Known Series - S01E06 - Christmas Special",
        1,
        6,
    ),
    (
        "Known Series",
        "Known Series - S02E01 - Special Agent 47",
        2,
        1,
    ),
];

fn assert_keeps_numbering(context: &ReleaseParseContext, name: &str, season: u32, episode: u32) {
    let analysis = analyze_release_for_target(name, context);
    let parsed = analysis
        .best_candidate()
        .and_then(|candidate| candidate.projected.episode.clone())
        .unwrap_or_else(|| panic!("{name}: no episode parsed"));
    assert_eq!(parsed.season, Some(season), "{name}: season");
    assert_eq!(parsed.episode_numbers, vec![episode], "{name}: episodes");
    assert_eq!(parsed.special_kind, None, "{name}: read as a special");
}

#[test]
fn special_word_keeps_numbering_against_the_series_and_its_episodes() {
    for &(title, name, season, episode) in CASES {
        assert_keeps_numbering(
            &context(ContextFacetHint::Series, title, true),
            name,
            season,
            episode,
        );
    }
}

#[test]
fn special_word_keeps_numbering_without_a_known_facet() {
    for &(title, name, season, episode) in CASES {
        assert_keeps_numbering(
            &context(ContextFacetHint::Unknown, title, false),
            name,
            season,
            episode,
        );
    }
}
