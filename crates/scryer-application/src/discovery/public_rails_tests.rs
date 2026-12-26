use super::super::tests::affinity_test_item;
use super::*;
use crate::types::TitleExternalRating;
use chrono::TimeZone;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("a valid instant")
}

fn card(
    id: &str,
    content_type: &str,
    with: impl FnOnce(&mut DiscoveryItemRecord),
) -> DiscoveryItemRecord {
    let mut item = affinity_test_item(id, content_type, &[]);
    item.year = Some(2026);
    with(&mut item);
    item
}

fn votes(item: &mut DiscoveryItemRecord, rating: f64, votes: i32) {
    item.rating = Some(rating);
    item.external_ratings = vec![TitleExternalRating {
        source: "tmdb".to_string(),
        value: Some(rating),
        score: Some(rating),
        normalized: rating / 10.0,
        votes: Some(votes),
        url: String::new(),
    }];
}

fn section(section_type: &str, items: &[DiscoveryItemRecord]) -> DiscoverySectionResult {
    DiscoverySectionResult {
        section_id: section_type.to_ascii_lowercase(),
        section_type: section_type.to_string(),
        title: section_type.to_string(),
        surface: "public".to_string(),
        total_count: items.len() as i64,
        items: items.to_vec(),
        label_key: None,
        seed: None,
    }
}

/// The ids each section keeps, by section type.
fn screened(
    sections: Vec<DiscoverySectionResult>,
    rating_floor: bool,
) -> Vec<(String, Vec<String>)> {
    screen_discovery_public_sections(sections, &HashMap::new(), rating_floor, now())
        .into_iter()
        .map(|section| {
            assert_eq!(section.total_count, section.items.len() as i64);
            (
                section.section_type,
                section.items.into_iter().map(|item| item.id).collect(),
            )
        })
        .collect()
}

fn kept(section_type: &str, items: &[DiscoveryItemRecord]) -> Vec<String> {
    screened(vec![section(section_type, items)], true)
        .pop()
        .map(|(_, ids)| ids)
        .unwrap_or_default()
}

#[test]
fn popular_rails_hold_no_broadcast_programmes_and_no_poorly_rated_titles() {
    let programme = |id: &str, term: &str| {
        card(id, "series", |item| {
            item.facet_terms = vec![term.to_string()]
        })
    };
    let items = [
        programme("talk", "canonical:genre:talk-show"),
        programme("news", "canonical:genre:news"),
        programme("soap", "canonical:genre:soap"),
        programme("reality", "canonical:genre:reality"),
        programme("drama", "canonical:genre:drama"),
        card("poor", "series", |item| item.rating = Some(4.9)),
        card("fair", "series", |item| item.rating = Some(5.0)),
        card("unrated", "series", |item| item.rating = None),
        card("obscure", "series", |item| {
            votes(item, 9.5, 3);
            item.year = Some(2020);
        }),
        card("fresh", "series", |item| votes(item, 9.5, 3)),
    ];
    for section_type in [
        "TRENDING_NOW",
        "POPULAR_RIGHT_NOW",
        "POPULAR_MOVIES",
        "POPULAR_SERIES",
    ] {
        assert_eq!(
            kept(section_type, &items),
            ["drama", "fair", "unrated", "fresh"],
            "{section_type}"
        );
    }
    // The lever turns off the rating rules and leaves the others.
    assert_eq!(
        screened(vec![section("POPULAR_SERIES", &items)], false)[0].1,
        ["drama", "poor", "fair", "unrated", "obscure", "fresh"]
    );
}

#[test]
fn new_rails_hold_this_year_and_the_last() {
    let items = [2027, 2026, 2025, 2024, 1980]
        .map(|year| card(&year.to_string(), "movie", |item| item.year = Some(year)))
        .into_iter()
        .chain([card("undated", "movie", |item| item.year = None)])
        .collect::<Vec<_>>();
    for section_type in ["NEW_ON_STREAMING", "NEW_ON_PHYSICAL"] {
        assert_eq!(
            kept(section_type, &items),
            ["2027", "2026", "2025", "undated"],
            "{section_type}"
        );
    }
}

#[test]
fn airing_and_anticipated_anime_leave_out_what_is_over() {
    let anime = |id: &str, year: i32, tags: &[&str]| {
        card(id, "anime", |item| {
            item.year = Some(year);
            item.status_tags = tags.iter().map(ToString::to_string).collect();
        })
    };
    let items = [
        anime("running", 1999, &["Continuing", "available"]),
        anime("mixed", 2024, &["ended", "Continuing"]),
        anime("over", 2010, &["ended", "available"]),
        anime("upcoming", 2027, &["upcoming"]),
        anime("silent", 2015, &[]),
        card("old-film", "movie", |item| item.year = Some(2019)),
        card("new-film", "movie", |_| {}),
    ];
    let expected = ["running", "mixed", "upcoming", "silent", "new-film"];
    for section_type in [
        "ANIME_THIS_WEEK",
        "MOST_ANTICIPATED_ANIME",
        "UPCOMING_NEXT_SEASON",
    ] {
        assert_eq!(kept(section_type, &items), expected, "{section_type}");
    }

    // The fans' chart is held to "this week" only where it is folded into it.
    assert_eq!(kept("POPULAR_WITH_ANIME_FANS", &items).len(), items.len());
    let both = screened(
        vec![
            section("POPULAR_WITH_ANIME_FANS", &items),
            section("ANIME_THIS_WEEK", &items),
        ],
        true,
    );
    assert_eq!(both[0].1, expected);
}

#[test]
fn other_sections_are_left_as_they_come_and_an_emptied_one_goes() {
    let items = [card("poor-old-news", "series", |item| {
        item.rating = Some(2.0);
        item.year = Some(1990);
        item.status_tags = vec!["ended".to_string()];
        item.facet_terms = vec!["canonical:genre:news".to_string()];
    })];
    for section_type in ["CURATED", "UPCOMING_MOVIES", "A_LATER_TYPE"] {
        assert_eq!(
            kept(section_type, &items),
            ["poor-old-news"],
            "{section_type}"
        );
    }
    assert!(screened(vec![section("POPULAR_SERIES", &items)], true).is_empty());
}

#[test]
fn a_rail_is_filled_from_what_the_screen_keeps() {
    let items = (0..40)
        .map(|index| {
            card(&format!("card-{index}"), "movie", |item| {
                item.year = Some(if index % 2 == 0 { 2001 } else { 2026 });
            })
        })
        .collect::<Vec<_>>();
    let screened = screen_discovery_public_sections(
        vec![section("NEW_ON_STREAMING", &items)],
        &HashMap::new(),
        true,
        now(),
    );
    let rails = fill_discovery_public_rails(screened, &[], None, None, 15);
    assert_eq!(rails.len(), 1);
    assert_eq!(
        rails[0]
            .items
            .iter()
            .map(|item| item.id.clone())
            .collect::<Vec<_>>(),
        (0..15)
            .map(|index| format!("card-{}", index * 2 + 1))
            .collect::<Vec<_>>()
    );
    assert_eq!(rails[0].total_count, 20);
}

#[test]
fn every_stored_programme_term_is_decoded() {
    for term in DiscoveryProgrammeType::FACET_TERMS {
        assert!(
            DiscoveryProgrammeType::from_facet_term(term).is_some(),
            "{term}"
        );
    }
    for term in ["canonical:genre:drama", "canonical:theme:news", "news", ""] {
        assert_eq!(DiscoveryProgrammeType::from_facet_term(term), None);
    }
}
