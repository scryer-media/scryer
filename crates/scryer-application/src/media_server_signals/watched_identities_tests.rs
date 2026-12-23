use super::*;

fn at(day: u32) -> DateTime<Utc> {
    chrono::NaiveDate::from_ymd_opt(2026, 3, day)
        .and_then(|date| date.and_hms_opt(12, 0, 0))
        .expect("a valid synthetic date")
        .and_utc()
}

fn ids(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(source, id)| (source.to_string(), id.to_string()))
        .collect()
}

fn movie(id: &str, external_ids: &[(&str, &str)], day: u32) -> ProviderPlayedItem {
    ProviderPlayedItem {
        provider_item_id: id.to_string(),
        kind: MediaServerSignalKind::Movie,
        external_ids: ids(external_ids),
        played: true,
        last_played_at: Some(at(day)),
        ..ProviderPlayedItem::default()
    }
}

fn episode(id: &str, number: i64, day: u32) -> ProviderPlayedItem {
    ProviderPlayedItem {
        provider_item_id: id.to_string(),
        kind: MediaServerSignalKind::Episode,
        external_ids: ids(&[("tvdb", "999")]),
        series_external_ids: ids(&[("tvdb", "42")]),
        season_number: Some(1),
        episode_number: Some(number),
        played: true,
        last_played_at: Some(at(day)),
        ..ProviderPlayedItem::default()
    }
}

fn keys(identities: &[WatchedIdentity]) -> Vec<String> {
    identities
        .iter()
        .map(|identity| identity.key.discovery_key())
        .collect()
}

fn stored(rows: Vec<StoredWatchedIdentity>) -> HashMap<WatchedIdentityKey, StoredWatchedIdentity> {
    rows.into_iter()
        .map(|row| (row.identity.key.clone(), row))
        .collect()
}

#[test]
fn stored_words_round_trip_and_unknown_ones_are_refused() {
    for kind in [WatchedMediaKind::Movie, WatchedMediaKind::Series] {
        assert_eq!(
            WatchedMediaKind::parse_storage(kind.as_storage_str()),
            Some(kind)
        );
    }
    for source in WatchedIdentitySource::ALL {
        assert_eq!(
            WatchedIdentitySource::parse_storage(source.as_storage_str()),
            Some(source)
        );
    }
    assert_eq!(WatchedMediaKind::parse_storage("episode"), None);
    assert_eq!(WatchedIdentitySource::parse_storage("anidb"), None);
}

#[test]
fn every_id_of_a_movie_names_it() {
    let found = watched_identities(&[movie("m", &[("tmdb", " 603 "), ("imdb", "TT0133093")], 1)]);
    assert_eq!(keys(&found), ["tmdb:movie:603", "imdb:movie:tt0133093"]);
}

#[test]
fn a_value_no_source_would_issue_is_ignored() {
    let found = watched_identities(&[movie(
        "m",
        &[
            ("tmdb", "0"),
            ("tvdb", "synthetic-film"),
            ("imdb", "133093"),
        ],
        1,
    )]);
    assert!(found.is_empty());
}

#[test]
fn an_unfinished_item_is_not_watched() {
    let mut unfinished = movie("m", &[("tmdb", "603")], 1);
    unfinished.played = false;
    assert!(watched_identities(&[unfinished]).is_empty());
}

#[test]
fn episodes_count_once_for_their_series() {
    let found = watched_identities(&[
        episode("e1", 1, 1),
        episode("e1-other-version", 1, 2),
        episode("e2", 2, 5),
    ]);
    assert_eq!(keys(&found), ["tvdb:series:42"]);
    assert_eq!(found[0].finished_items, 2);
    assert_eq!(found[0].last_played_at, Some(at(5)));
}

#[test]
fn a_repeated_read_changes_nothing_until_the_sighting_is_old() {
    let seen = watched_identities(&[movie("m", &[("tmdb", "603")], 1)]);
    let first = changed_watched_identities(&HashMap::new(), &seen, "viewer", at(2));
    assert_eq!(first.len(), 1);
    let stored = stored(first);
    assert!(changed_watched_identities(&stored, &seen, "viewer", at(20)).is_empty());
    let later = at(2) + Duration::days(SEEN_REFRESH_DAYS);
    let refreshed = changed_watched_identities(&stored, &seen, "viewer", later);
    assert_eq!(refreshed.len(), 1);
    assert_eq!(refreshed[0].last_seen_at, later);
}

#[test]
fn a_smaller_read_takes_nothing_back() {
    let all = watched_identities(&[
        episode("e1", 1, 1),
        episode("e2", 2, 2),
        episode("e3", 3, 3),
    ]);
    let stored = stored(changed_watched_identities(
        &HashMap::new(),
        &all,
        "viewer",
        at(4),
    ));
    let fewer = watched_identities(&[episode("e1", 1, 6)]);
    let changed = changed_watched_identities(&stored, &fewer, "viewer", at(7));
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].identity.finished_items, 3);
    assert_eq!(changed[0].identity.last_played_at, Some(at(6)));
}

#[test]
fn another_users_row_is_replaced_and_not_added_to() {
    let all = watched_identities(&[episode("e1", 1, 1), episode("e2", 2, 2)]);
    let stored = stored(changed_watched_identities(
        &HashMap::new(),
        &all,
        "former-viewer",
        at(4),
    ));
    let one = watched_identities(&[episode("e1", 1, 1)]);
    let changed = changed_watched_identities(&stored, &one, "viewer", at(5));
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].scryer_user_id, "viewer");
    assert_eq!(changed[0].identity.finished_items, 1);
}
