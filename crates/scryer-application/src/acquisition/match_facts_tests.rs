use std::collections::{HashMap, HashSet};

use chrono::Utc;
use scryer_domain::{ExternalId, Id, MediaFacet, Title};

use super::*;
use crate::reference_bundle::{SceneName, SceneNumberingShow, SceneRange, SeasonName};

fn title(name: &str, facet: MediaFacet, aliases: &[&str], tvdb: Option<&str>) -> Title {
    Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: Id::new().0,
        name: name.to_string(),
        library_id: scryer_domain::default_library_id_for_facet(&facet),
        root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
        facet,
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: tvdb
            .map(|value| {
                vec![ExternalId {
                    source: "tvdb".to_string(),
                    kind: None,
                    value: value.to_string(),
                }]
            })
            .unwrap_or_default(),
        created_by: None,
        created_at: Utc::now(),
        year: None,
        overview: None,
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: None,
        catalog_sort_key: String::new(),
        slug: None,
        imdb_id: None,
        runtime_minutes: None,
        popularity: None,
        content_status: None,
        language: None,
        first_aired: None,
        network: None,
        studio: None,
        country: None,
        aliases: aliases.iter().map(|value| value.to_string()).collect(),
        tagged_aliases: vec![],
        metadata_language: None,
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        folder_path: None,
    }
}

fn scene_name(name: &str, scene_season: Option<i32>) -> SceneName {
    SceneName {
        name: name.to_string(),
        scene_season,
    }
}

fn range(tvdb_season: i32, scene_season: i32) -> SceneRange {
    SceneRange {
        tvdb_season,
        tvdb_episode_start: 1,
        tvdb_episode_end: 12,
        scene_season,
        scene_episode_start: 1,
        scene_absolute_start: None,
    }
}

fn show(tvdb_id: i64, names: Vec<SceneName>, ranges: Vec<SceneRange>) -> SceneNumberingShow {
    SceneNumberingShow {
        tvdb_id,
        follows_tvdb: false,
        names,
        ranges,
    }
}

fn episode(season: &str, number: &str, air_date: &str, name: Option<&str>) -> TitleMatchEpisode {
    TitleMatchEpisode {
        season_number: Some(season.to_string()),
        episode_number: Some(number.to_string()),
        air_date: Some(air_date.to_string()),
        title: name.map(str::to_string),
    }
}

#[test]
fn scene_aliases_skip_held_prefixes_and_owned_season_names() {
    let series = show(
        900201,
        vec![
            scene_name("Quill Harbor", None),
            scene_name("Quill", None),
            scene_name("Quill Harbor Tides", None),
            scene_name("QuillHarbor Second", Some(2)),
            scene_name("Quill Harbor Third", Some(3)),
        ],
        vec![],
    );
    let added = scene_aliases_for_title(&["Quill Harbor"], &series, |compact| {
        compact == "quillharborthird"
    });
    // Held already, a word-prefix of a held name, and a season's name some
    // catalog name compacts to are all left out.
    assert_eq!(added, vec!["Quill Harbor Tides", "QuillHarbor Second"]);
    // A season's name that the title's own names compact to is left out too.
    let added =
        scene_aliases_for_title(&["Quill Harbor", "Quill Harbor Second"], &series, |_| false);
    assert!(
        !added.iter().any(|name| name == "QuillHarbor Second"),
        "{added:?}"
    );
}

#[test]
fn written_forms_spell_apostrophes_and_ampersands_and_free_asides() {
    let forms = written_forms_for_title(
        &MediaFacet::Series,
        &[
            "Wren's Cove",
            "Salt & Ash",
            "Copper Vale (drama)",
            "Iron Gate (Remake)",
        ],
        &[],
        |head| head == "iron gate",
    );
    assert_eq!(forms, vec!["Wrens Cove", "Salt  and  Ash", "Copper Vale",]);
    // A head another title holds is still written when the aside names the
    // title's own kind.
    let forms = written_forms_for_title(&MediaFacet::Movie, &["Iron Gate (film)"], &[], |_| true);
    assert_eq!(forms, vec!["Iron Gate"]);
    // A name's `&` is written as its own language's conjunction, then `and`.
    let forms = written_forms_for_title(
        &MediaFacet::Series,
        &["Salt & Ash", "Reed & Fen"],
        &[Some("de")],
        |_| false,
    );
    assert_eq!(
        forms,
        vec!["Salt  und  Ash", "Salt  and  Ash", "Reed  and  Fen"]
    );
    // A numeric aside is a year or a number, never dropped.
    assert!(
        written_forms_for_title(&MediaFacet::Series, &["Iron Gate (2004)"], &[], |_| false)
            .is_empty()
    );
}

#[test]
fn catalog_names_mark_season_names_scoped() {
    let mut titles = vec![
        title("Quill Harbor", MediaFacet::Anime, &[], Some("900201")),
        title("Bramble Run", MediaFacet::Series, &[], None),
    ];
    let reference = ReferenceNames::new([SeriesReferenceNames {
        tvdb_id: 900201,
        scene: Some(show(
            900201,
            vec![
                scene_name("Quill Harbor Encore", Some(2)),
                scene_name("Quill Saga", None),
                scene_name("BrambleRun", Some(3)),
            ],
            vec![range(2, 2)],
        )),
        season_names: vec![],
    }]);
    let scoped = derive_catalog_names(&mut titles, &reference);
    assert_eq!(titles[0].aliases, vec!["Quill Harbor Encore", "Quill Saga"]);
    assert_eq!(
        scoped.get(&titles[0].id),
        Some(&HashSet::from(["quill harbor encore".to_string()]))
    );
    assert!(titles[1].aliases.is_empty());

    // The repository path names the same keys from the title's own names.
    let keys = season_scoped_keys(&["Quill Harbor"], reference.scene("900201").unwrap());
    assert!(keys.contains("quill harbor encore"));
}

#[tokio::test]
async fn a_matcher_over_a_catalog_answers_with_the_derived_names_and_facts() {
    let series = title("Quill Harbor", MediaFacet::Anime, &[], Some("900201"));
    let other = title("Bramble Run", MediaFacet::Series, &[], None);
    let episodes = HashMap::from([(
        series.id.clone(),
        vec![episode("2", "3", "2021-01-08", None)],
    )]);
    let reference = ReferenceNames::new([SeriesReferenceNames {
        tvdb_id: 900201,
        scene: Some(show(
            900201,
            vec![scene_name("Quill Harbor Encore", Some(2))],
            vec![range(2, 2)],
        )),
        season_names: vec![],
    }]);
    let matcher = crate::import_title_resolution::MonitoredTitleMatcher::over_catalog(
        vec![series.clone(), other.clone()],
        &episodes,
        &reference,
    );
    let facts = matcher
        .match_facts(&[&series, &other])
        .await
        .expect("match facts");
    assert!(facts.holds_season_scoped(&series.id));
    assert!(!facts.holds_season_scoped(&other.id));
    assert_eq!(facts.air_years(&series.id), Some(&HashSet::from([2021])));
}

#[test]
fn facts_read_episodes_and_reference_names() {
    let series = title("Quill Harbor", MediaFacet::Anime, &[], Some("900201"));
    let film = title("Quill Harbor", MediaFacet::Movie, &[], Some("900201"));
    let episodes = HashMap::from([(
        series.id.clone(),
        vec![
            episode("1", "1", "2019-04-02", Some("The Lamp's First Light!")),
            episode("1", "12", "2019-06-20", None),
            episode("2", "3", "2021-01-08", None),
            episode("0", "1", "2030-01-01", None),
        ],
    )]);
    let reference = ReferenceNames::new([SeriesReferenceNames {
        tvdb_id: 900201,
        scene: Some(show(
            900201,
            vec![scene_name("Quill Harbor Encore", Some(2))],
            vec![range(2, 2)],
        )),
        season_names: vec![SeasonName {
            name: "Quill Harbor Long Voyage".to_string(),
            season: 2,
        }],
    }]);
    let facts = TitleMatchFacts::build([&series, &film], &episodes, &reference, &HashMap::new());

    // A special's air year is not a season's year.
    assert_eq!(
        facts.air_years(&series.id),
        Some(&HashSet::from([2019, 2021]))
    );
    assert_eq!(facts.episode_total(&series.id), Some(15));
    assert_eq!(
        facts.episode_title(&series.id, 1, 1),
        Some("the lamps first light")
    );
    assert_eq!(
        facts.alias_seasons(&series.id).get("quill harbor encore"),
        Some(&2)
    );
    // A movie carries no episode facts.
    assert_eq!(facts.air_years(&film.id), None);
    assert!(
        facts
            .subset([film.id.as_str()])
            .air_years(&series.id)
            .is_none()
    );
}
