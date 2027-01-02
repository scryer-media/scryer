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

/// Plans the move of `rows` with a file linked to each of `linked`, where the
/// order they follow now lists `followed_ids`.
fn plan(
    rows: &[Episode],
    followed: Option<NumberingBridgeSource>,
    follows: Option<NumberingBridgeSource>,
    target: &[EpisodeMetadata],
    official: &[EpisodeMetadata],
    followed_ids: &[i64],
    linked: &[&str],
) -> OrderPlan {
    OrderChange {
        rows,
        followed,
        follows,
        target,
        official,
        followed_ids: &followed_ids.iter().copied().collect(),
        linked: &linked.iter().map(|id| id.to_string()).collect(),
        season_collections: &collections(),
    }
    .plan()
}

fn sorted(ids: HashSet<i64>) -> Vec<i64> {
    let mut ids = ids.into_iter().collect::<Vec<_>>();
    ids.sort_unstable();
    ids
}

fn changes_nothing(switch: &EpisodeOrderSwitch) -> bool {
    switch.renumbered.is_empty()
        && switch.retired_episode_ids.is_empty()
        && switch.displaced_episode_ids.is_empty()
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
fn a_fully_covered_season_is_the_orders_own_list() {
    let target = episodes_in_order(&disc(), &aired());
    assert_eq!(numbers(&target), [(11, 1, 1), (21, 1, 2), (22, 1, 3)]);
    assert_eq!(sorted(replaced_episodes(&target, &aired())), [12]);
}

#[test]
fn an_episode_the_order_does_not_list_yet_stays_in_a_running_season() {
    let mut official = aired();
    official.extend([metadata(13, 1, 3), metadata(14, 1, 4)]);
    // The disc order stops after two episodes, one of them its own.
    let target = episodes_in_order(&[entry(11, 1, 1), entry(21, 1, 2)], &official);
    assert_eq!(
        numbers(&target),
        [(11, 1, 1), (21, 1, 2), (13, 1, 3), (14, 1, 4)]
    );
    let mut unwanted = row("fourth", Some(14), Some((1, 4)));
    unwanted.monitored = false;
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("third", Some(13), Some((1, 3))),
        unwanted,
    ];
    let planned = plan(&rows, None, Some(DVD), &target, &official, &[], &[]);
    assert!(
        changes_nothing(&planned.switch),
        "the rows keep their place, files or not"
    );
    assert!(planned.created_unmonitored.is_empty());
}

#[test]
fn one_disc_special_leaves_the_other_specials_alone() {
    let official = vec![
        metadata(11, 1, 1),
        metadata(31, 0, 1),
        metadata(32, 0, 2),
        metadata(33, 0, 3),
    ];
    let target = episodes_in_order(&[entry(11, 1, 1), entry(39, 0, 2)], &official);
    assert_eq!(
        numbers(&target),
        [(11, 1, 1), (39, 0, 2), (31, 0, 1), (33, 0, 3)]
    );
    assert!(
        replaced_episodes(&target, &official).is_empty(),
        "a shared number does not make two specials the same"
    );
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("special-1", Some(31), Some((0, 1))),
        row("special-2", Some(32), Some((0, 2))),
        row("special-3", Some(33), Some((0, 3))),
    ];
    let planned = plan(&rows, None, Some(DVD), &target, &official, &[], &[]);
    assert!(planned.switch.renumbered.is_empty());
    assert!(planned.switch.retired_episode_ids.is_empty());
    assert_eq!(
        planned.switch.displaced_episode_ids,
        ["special-2"],
        "it loses its number and keeps its row"
    );
}

#[test]
fn an_order_that_only_rearranges_a_season_replaces_nothing() {
    let official = vec![metadata(11, 1, 1), metadata(12, 1, 2), metadata(13, 1, 3)];
    // The order swaps in a later episode and does not mention 12.
    let target = episodes_in_order(&[entry(11, 1, 1), entry(13, 1, 2)], &official);
    assert_eq!(numbers(&target), [(11, 1, 1), (13, 1, 2)]);
    assert!(replaced_episodes(&target, &official).is_empty());
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("second", Some(12), Some((1, 2))),
        row("third", Some(13), Some((1, 3))),
    ];
    let planned = plan(&rows, None, Some(DVD), &target, &official, &[], &[]);
    assert_eq!(moved(&planned.switch), [("third", "1", "2")]);
    assert_eq!(planned.switch.displaced_episode_ids, ["second"]);
    assert!(planned.switch.retired_episode_ids.is_empty());
}

#[test]
fn an_episode_pushed_off_its_number_by_a_partial_order_is_not_removed() {
    let official = vec![metadata(11, 1, 1), metadata(12, 1, 2), metadata(13, 1, 3)];
    // The order has an episode of its own and has not got to 13 yet.
    let target = episodes_in_order(
        &[entry(11, 1, 1), entry(21, 1, 2), entry(12, 1, 3)],
        &official,
    );
    let rows = [
        row("second", Some(12), Some((1, 2))),
        row("third", Some(13), Some((1, 3))),
    ];
    let planned = plan(&rows, None, Some(DVD), &target, &official, &[], &[]);
    assert_eq!(moved(&planned.switch), [("second", "1", "3")]);
    assert!(planned.switch.retired_episode_ids.is_empty());
    assert_eq!(planned.switch.displaced_episode_ids, ["third"]);
}

#[test]
fn a_split_opening_replaces_only_the_double_length_episode() {
    let official = vec![metadata(11, 1, 1), metadata(12, 1, 2)];
    let target = episodes_in_order(
        &[entry(21, 1, 1), entry(22, 1, 2), entry(12, 1, 3)],
        &official,
    );
    assert_eq!(numbers(&target), [(21, 1, 1), (22, 1, 2), (12, 1, 3)]);
    assert_eq!(sorted(replaced_episodes(&target, &official)), [11]);
}

#[test]
fn a_split_part_does_not_take_the_row_of_the_double_length_episode() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), Some((1, 2))),
    ];
    let planned = plan(&rows, None, Some(DVD), &target, &official, &[], &[]);
    assert!(planned.switch.renumbered.is_empty());
    assert_eq!(planned.switch.retired_episode_ids, ["finale"]);
    assert!(planned.switch.displaced_episode_ids.is_empty());
    assert_eq!(planned.switch.follows, Some(DVD));
    assert!(
        planned.created_unmonitored.is_empty(),
        "nothing is owned, so the parts follow the series' own rule"
    );
}

#[test]
fn the_parts_of_an_owned_finale_are_created_unmonitored() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let mut rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), Some((1, 2))),
    ];
    let linked = ["first", "finale"];
    let planned = plan(&rows, None, Some(DVD), &target, &official, &[], &linked);
    assert_eq!(sorted(planned.created_unmonitored), [11, 21, 22]);

    // A stop before the parts were created leaves the finale without its
    // number; the next refresh still holds the parts back.
    (rows[1].season_number, rows[1].episode_number) = (None, None);
    let followed_ids = [11, 21, 22];
    let planned = plan(
        &rows,
        Some(DVD),
        Some(DVD),
        &target,
        &official,
        &followed_ids,
        &linked,
    );
    assert!(changes_nothing(&planned.switch));
    assert_eq!(sorted(planned.created_unmonitored), [21, 22]);
}

#[test]
fn an_unmonitored_finale_does_not_come_back_as_wanted_parts() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let mut finale = row("finale", Some(12), Some((1, 2)));
    finale.monitored = false;
    let planned = plan(&[finale], None, Some(DVD), &target, &official, &[], &[]);
    assert_eq!(planned.switch.retired_episode_ids, ["finale"]);
    assert_eq!(sorted(planned.created_unmonitored), [11, 21, 22]);
}

#[test]
fn going_back_creates_the_finale_unmonitored_while_its_parts_are_owned() {
    let official = aired();
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("part-one", Some(21), Some((1, 2))),
        row("part-two", Some(22), Some((1, 3))),
    ];
    let linked = ["first", "part-one", "part-two"];
    let planned = plan(
        &rows,
        Some(DVD),
        None,
        &official,
        &official,
        &[11, 21, 22],
        &linked,
    );
    assert_eq!(planned.switch.retired_episode_ids, ["part-one", "part-two"]);
    assert!(planned.created_unmonitored.contains(&12));
}

#[test]
fn a_new_episode_of_a_followed_order_is_wanted_as_usual() {
    let mut official = aired();
    official.push(metadata(13, 2, 1));
    let mut entries = disc();
    entries.push(entry(13, 1, 4));
    let target = episodes_in_order(&entries, &official);
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), None),
        row("part-one", Some(21), Some((1, 2))),
        row("part-two", Some(22), Some((1, 3))),
    ];
    let planned = plan(
        &rows,
        Some(DVD),
        Some(DVD),
        &target,
        &official,
        &[11, 21, 22, 13],
        &["finale"],
    );
    assert!(!planned.created_unmonitored.contains(&13));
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
    let planned = plan(
        &rows,
        Some(DVD),
        None,
        &official,
        &official,
        &[11, 21, 22],
        &["finale"],
    );
    let switch = planned.switch;
    assert_eq!(moved(&switch), [("finale", "1", "2")]);
    assert_eq!(
        switch.renumbered[0].collection_id.as_deref(),
        Some("season-1")
    );
    assert_eq!(switch.renumbered[0].episode_type, None);
    assert_eq!(switch.retired_episode_ids, ["part-one", "part-two"]);
    assert_eq!(switch.follows, None);
}

#[test]
fn leaving_an_order_removes_only_what_that_order_listed() {
    let official = aired();
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("unlisted", Some(77), Some((1, 2))),
        row("unlisted-too", Some(78), Some((1, 9))),
    ];
    let planned = plan(
        &rows,
        Some(DVD),
        None,
        &official,
        &official,
        &[11, 21, 22],
        &[],
    );
    assert!(planned.switch.retired_episode_ids.is_empty());
    assert_eq!(planned.switch.displaced_episode_ids, ["unlisted"]);
}

#[test]
fn a_refresh_with_nothing_to_change_plans_nothing() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), None),
        row("part-one", Some(21), Some((1, 2))),
        row("part-two", Some(22), Some((1, 3))),
    ];
    let refresh = |linked: &[&str]| {
        plan(
            &rows,
            Some(DVD),
            Some(DVD),
            &target,
            &official,
            &[11, 21, 22],
            linked,
        )
        .switch
    };
    assert!(changes_nothing(&refresh(&["finale"])));
    assert_eq!(
        refresh(&[]).retired_episode_ids,
        ["finale"],
        "once its file is gone the row has nothing to stay for"
    );
}

#[test]
fn an_episode_upstream_gave_a_new_id_keeps_its_row() {
    let official = aired();
    let target = episodes_in_order(
        &[entry(11, 1, 1), entry(21, 1, 2), entry(23, 1, 3)],
        &official,
    );
    let rows = [
        row("first", Some(11), Some((1, 1))),
        row("finale", Some(12), None),
        row("part-one", Some(21), Some((1, 2))),
        row("part-two", Some(22), Some((1, 3))),
    ];
    let planned = plan(
        &rows,
        Some(DVD),
        Some(DVD),
        &target,
        &official,
        &[11, 21, 23],
        &["finale"],
    );
    assert!(changes_nothing(&planned.switch));
}

#[test]
fn a_stale_or_missing_id_is_identified_by_number_only_in_its_own_order() {
    let official = aired();
    let target = episodes_in_order(&[entry(11, 1, 2), entry(12, 1, 1)], &official);
    let rows = [
        row("stale", Some(99), Some((1, 1))),
        row("no-id", None, Some((1, 2))),
    ];
    let switch = plan(&rows, None, Some(DVD), &target, &official, &[], &[]).switch;
    assert_eq!(moved(&switch), [("stale", "1", "2"), ("no-id", "1", "1")]);
    assert!(switch.retired_episode_ids.is_empty());
    assert!(switch.displaced_episode_ids.is_empty());

    // The same numbers in another order name other episodes, and no order
    // says these are gone.
    let switch = plan(
        &rows,
        Some(DVD),
        Some(ALTERNATE),
        &target,
        &official,
        &[11, 12],
        &[],
    )
    .switch;
    assert!(switch.renumbered.is_empty());
    assert!(switch.retired_episode_ids.is_empty());
    assert_eq!(switch.displaced_episode_ids, ["stale", "no-id"]);
}

#[test]
fn a_row_of_an_unknown_type_keeps_its_number() {
    let official = aired();
    let target = episodes_in_order(&disc(), &official);
    let mut unknown = row("unknown", Some(12), Some((1, 2)));
    unknown.episode_type = scryer_domain::EpisodeType::Unknown;
    let rows = [unknown, row("part-one", Some(21), None)];
    let switch = plan(
        &rows,
        None,
        Some(DVD),
        &target,
        &official,
        &[],
        &["part-one"],
    )
    .switch;
    assert!(
        changes_nothing(&switch),
        "its number is not given to another row"
    );
}

#[test]
fn an_episode_crossing_into_or_out_of_the_specials_changes_type() {
    let official = vec![metadata(11, 1, 1), metadata(31, 0, 1)];
    let target = episodes_in_order(&[entry(31, 1, 1), entry(11, 0, 1)], &official);
    let rows = [
        row("regular", Some(11), Some((1, 1))),
        row("special", Some(31), Some((0, 1))),
    ];
    let switch = plan(&rows, None, Some(DVD), &target, &official, &[], &[]).switch;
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
