use super::*;

const ALTERNATE: NumberingBridgeSource = NumberingBridgeSource::TvdbAlternate;
const DVD: NumberingBridgeSource = NumberingBridgeSource::TvdbDvd;

fn metadata(tvdb_id: i64, season_number: i32, episode_number: i32) -> EpisodeMetadata {
    EpisodeMetadata {
        tvdb_id,
        tmdb_id: None,
        episode_number,
        name: format!("Aired {tvdb_id}"),
        aired: "2031-04-01".to_string(),
        runtime_minutes: 44,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number,
        image_url: String::new(),
    }
}

fn entry(tvdb_id: i64, season: i32, episode: i32) -> EpisodeOrderEntry {
    EpisodeOrderEntry {
        tvdb_id,
        season_number: Some(season),
        episode_number: Some(episode),
        name: format!("Disc {tvdb_id}"),
        aired: "2031-05-02".to_string(),
        runtime_minutes: Some(22),
        overview: "The short part.".to_string(),
        ..Default::default()
    }
}

fn season(number: i32) -> SeasonMetadata {
    SeasonMetadata {
        tvdb_id: 9_000 + i64::from(number),
        tmdb_id: None,
        number,
        label: format!("Arc {number}"),
        episode_type: "official".to_string(),
        poster_url: None,
    }
}

/// A two-episode first season whose aired finale, 12, is two shorter parts,
/// 21 and 22, on disc.
fn aired() -> Vec<EpisodeMetadata> {
    vec![metadata(11, 1, 1), metadata(12, 1, 2)]
}

fn disc() -> Vec<EpisodeOrderEntry> {
    vec![entry(11, 1, 1), entry(21, 1, 2), entry(22, 1, 3)]
}

fn row(id: &str, tvdb_id: Option<i64>, numbers: Option<(i32, i32)>) -> Episode {
    Episode {
        id: id.to_string(),
        title_id: "title".to_string(),
        collection_id: numbers.map(|(season, _)| format!("season-{season}")),
        episode_type: if numbers.is_some_and(|(season, _)| season == 0) {
            scryer_domain::EpisodeType::Special
        } else {
            scryer_domain::EpisodeType::Standard
        },
        episode_number: numbers.map(|(_, episode)| episode.to_string()),
        season_number: numbers.map(|(season, _)| season.to_string()),
        episode_label: None,
        title: None,
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: tvdb_id.map(|id| id.to_string()),
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
        layout: None,
    }
}

fn collections() -> HashMap<i32, String> {
    (0..=2)
        .map(|number| (number, format!("season-{number}")))
        .collect()
}

fn numbers(episodes: &[EpisodeMetadata]) -> Vec<(i64, i32, i32)> {
    episodes
        .iter()
        .map(|episode| {
            (
                episode.tvdb_id,
                episode.season_number,
                episode.episode_number,
            )
        })
        .collect()
}

fn moved(switch: &EpisodeOrderSwitch) -> Vec<(&str, &str, &str)> {
    switch
        .renumbered
        .iter()
        .map(|row| {
            (
                row.episode_id.as_str(),
                row.season_number.as_str(),
                row.episode_number.as_str(),
            )
        })
        .collect()
}

#[test]
fn an_order_shows_the_episodes_the_aired_one_lacks() {
    let episodes = episodes_in_order(&disc(), &aired());
    assert_eq!(numbers(&episodes), [(11, 1, 1), (21, 1, 2), (22, 1, 3)]);
    assert_eq!(
        episodes[0].name, "Aired 11",
        "an episode both hold keeps the localized metadata"
    );
    let extra = &episodes[2];
    assert_eq!(
        (
            extra.name.as_str(),
            extra.aired.as_str(),
            extra.runtime_minutes,
            extra.overview.as_str()
        ),
        ("Disc 22", "2031-05-02", 22, "The short part.")
    );
}

#[test]
fn a_season_the_order_does_not_cover_keeps_its_aired_episodes() {
    let mut official = aired();
    official.extend([metadata(31, 0, 1), metadata(13, 2, 1)]);
    let mut entries = disc();
    // The second season's only episode is a fourth of the first here.
    entries.push(entry(13, 1, 4));
    let episodes = episodes_in_order(&entries, &official);
    assert_eq!(
        numbers(&episodes),
        [(11, 1, 1), (21, 1, 2), (22, 1, 3), (13, 1, 4), (31, 0, 1)]
    );

    let seasons = seasons_for(&episodes, &[season(1), season(2)]);
    assert_eq!(
        seasons
            .iter()
            .map(|season| (season.number, season.label.as_str()))
            .collect::<Vec<_>>(),
        [(1, "Arc 1"), (0, "Specials")]
    );
}

#[test]
fn an_order_without_usable_numbers_places_nothing() {
    let entries = [
        EpisodeOrderEntry {
            season_number: None,
            ..entry(21, 1, 1)
        },
        entry(22, 1, 0),
        entry(0, 1, 2),
    ];
    assert!(episodes_in_order(&entries, &aired()).is_empty());
}

#[test]
fn the_rows_follow_the_pin_only_when_its_order_was_delivered() {
    let orders = [EpisodeOrderSet {
        season_type: "dvd".to_string(),
        entries: disc(),
    }];
    let seasons = [season(1)];
    let official = aired();
    let choose = |pinned, followed, orders: &[EpisodeOrderSet]| {
        row_numbering(pinned, followed, orders, &seasons, &official)
    };
    assert!(matches!(
        choose(None, Some(DVD), &orders),
        RowNumbering::Official
    ));
    assert!(matches!(
        choose(Some(DVD), None, &orders),
        RowNumbering::Pinned { order: DVD, .. }
    ));
    assert!(
        matches!(
            choose(Some(ALTERNATE), None, &orders),
            RowNumbering::Official
        ),
        "a series without the pinned order keeps the aired one"
    );
    assert!(matches!(
        choose(Some(DVD), Some(DVD), &[]),
        RowNumbering::Unknown
    ));
    assert!(matches!(
        choose(Some(DVD), None, &[]),
        RowNumbering::Official
    ));
}

#[test]
fn only_an_explicit_order_under_official_library_numbering_is_followed() {
    use scryer_domain::ReleaseNumbering;
    let mut title = crate::lib_tests::make_due_hydration_title("title", MediaFacet::Anime, 7_070);
    for (setting, expected) in [
        (ReleaseNumbering::Auto, None),
        (ReleaseNumbering::Official, None),
        (ReleaseNumbering::Alternate, Some(ALTERNATE)),
        (ReleaseNumbering::Dvd, Some(DVD)),
    ] {
        title.options.release_numbering = Some(setting);
        assert_eq!(pinned_row_order(&title), expected, "{setting:?}");
    }
    title.options.library_numbering = Some(LibraryNumbering::Community);
    assert_eq!(pinned_row_order(&title), None);
}

#[test]
fn a_split_part_does_not_take_the_row_of_the_double_length_episode() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), Some((1, 2))),
    ];
    let switch = plan_switch(&rows, None, Some(DVD), &target, &official, &collections());
    assert!(switch.renumbered.is_empty());
    assert_eq!(switch.unplaced_episode_ids, ["finale"]);
    assert_eq!(switch.follows, Some(DVD));
}

#[test]
fn switching_back_returns_a_row_to_its_number() {
    let official = aired();
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), None),
        row("part-one", Some(21), Some((1, 2))),
        row("part-two", Some(22), Some((1, 3))),
    ];
    let switch = plan_switch(&rows, Some(DVD), None, &official, &official, &collections());
    assert_eq!(moved(&switch), [("finale", "1", "2")]);
    assert_eq!(
        switch.renumbered[0].collection_id.as_deref(),
        Some("season-1")
    );
    assert_eq!(switch.renumbered[0].episode_type, None);
    assert_eq!(switch.unplaced_episode_ids, ["part-one", "part-two"]);
    assert_eq!(switch.follows, None);
}

#[test]
fn a_stale_or_missing_id_is_identified_by_number_only_in_the_official_order() {
    let official = aired();
    let target = episodes_in_order(&[entry(11, 1, 2), entry(12, 1, 1)], &official);
    let rows = [
        row("stale", Some(99), Some((1, 1))),
        row("no-id", None, Some((1, 2))),
    ];
    let switch = plan_switch(&rows, None, Some(DVD), &target, &official, &collections());
    assert_eq!(moved(&switch), [("stale", "1", "2"), ("no-id", "1", "1")]);
    assert!(switch.unplaced_episode_ids.is_empty());

    // The same numbers in another order name other episodes.
    let switch = plan_switch(
        &rows,
        Some(DVD),
        Some(ALTERNATE),
        &target,
        &official,
        &collections(),
    );
    assert!(switch.renumbered.is_empty());
    assert_eq!(switch.unplaced_episode_ids, ["stale", "no-id"]);
}

#[test]
fn a_row_of_an_unknown_type_keeps_its_number() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let mut unknown = row("unknown", Some(12), Some((1, 2)));
    unknown.episode_type = scryer_domain::EpisodeType::Unknown;
    let rows = [unknown, row("part-one", Some(21), None)];
    let switch = plan_switch(&rows, None, Some(DVD), &target, &official, &collections());
    assert!(
        switch.renumbered.is_empty(),
        "its number is not given to another row"
    );
    assert_eq!(switch.unplaced_episode_ids, ["part-one"]);
}

#[test]
fn an_episode_crossing_into_or_out_of_the_specials_changes_type() {
    let official = vec![metadata(11, 1, 1), metadata(31, 0, 1)];
    let target = episodes_in_order(&[entry(31, 1, 1), entry(11, 0, 1)], &official);
    let rows = [
        row("regular", Some(11), Some((1, 1))),
        row("special", Some(31), Some((0, 1))),
    ];
    let switch = plan_switch(&rows, None, Some(DVD), &target, &official, &collections());
    assert_eq!(
        moved(&switch),
        [("regular", "0", "1"), ("special", "1", "1")]
    );
    assert_eq!(
        switch
            .renumbered
            .iter()
            .map(|row| (row.episode_type, row.collection_id.as_deref()))
            .collect::<Vec<_>>(),
        [
            (Some(scryer_domain::EpisodeType::Special), Some("season-0")),
            (Some(scryer_domain::EpisodeType::Standard), Some("season-1")),
        ]
    );
}
