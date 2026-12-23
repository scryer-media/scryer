use super::*;

#[test]
fn codes_are_distinct_prefixed_and_read_back() {
    let codes = DiscoveryDismissalRefusal::ALL
        .iter()
        .map(|refusal| refusal.code())
        .collect::<BTreeSet<_>>();
    assert_eq!(codes.len(), DiscoveryDismissalRefusal::ALL.len());
    for refusal in DiscoveryDismissalRefusal::ALL {
        assert!(refusal.code().starts_with("DISCOVERY_DISMISSAL_"));
        assert_eq!(
            DiscoveryDismissalRefusal::parse(refusal.code()),
            Some(*refusal)
        );
    }
    assert_eq!(
        DiscoveryDismissalRefusal::parse("DISCOVERY_DISMISSAL_OTHER"),
        None
    );
}

#[test]
fn a_dismissed_title_is_matched_whatever_the_case_of_its_key() {
    let exclusions = DiscoveryViewerExclusions::new(["tmdb:movie:7".to_string()]);
    assert!(exclusions.key_is_dismissed(" TMDB:Movie:7 "));
    assert!(!exclusions.key_is_dismissed("tmdb:movie:70"));
}

#[test]
fn owned_and_dismissed_keys_merge_sorted_and_once() {
    let owned = vec!["tmdb:movie:9".to_string(), "tmdb:movie:7".to_string()];
    assert_eq!(
        DiscoveryViewerExclusions::default().dismissed_keys_with(owned.clone()),
        owned
    );
    assert_eq!(
        DiscoveryViewerExclusions::new(["tmdb:movie:7".to_string(), "tmdb:movie:1".to_string()])
            .dismissed_keys_with(owned),
        ["tmdb:movie:1", "tmdb:movie:7", "tmdb:movie:9"]
    );
}

#[test]
fn the_revision_follows_the_set_and_not_the_order() {
    let revision = |keys: &[&str]| {
        DiscoveryViewerExclusions::new(keys.iter().map(|key| key.to_string())).revision()
    };
    assert_eq!(revision(&["a", "b"]), revision(&["b", "a"]));
    assert_ne!(revision(&["a", "b"]), revision(&["a"]));
    assert_ne!(revision(&["a", "b"]), revision(&["ab"]));
    assert_ne!(revision(&["a"]), revision(&[]));
}

#[test]
fn a_request_names_each_title_once_and_is_bounded() {
    assert_eq!(
        requested_dismissal_keys(&[" TMDB:movie:1".to_string(), "tmdb:movie:1".to_string()])
            .expect("a small request"),
        ["tmdb:movie:1"]
    );
    let too_many = (0..=DISCOVERY_DISMISSAL_BATCH_LIMIT)
        .map(|index| format!("tmdb:movie:{index}"))
        .collect::<Vec<_>>();
    assert!(matches!(
        requested_dismissal_keys(&too_many),
        Err(AppError::ValidationRefused { reason, .. })
            if reason == DiscoveryDismissalRefusal::BatchTooLarge.code()
    ));
}

#[test]
fn watched_movies_leave_suggestions_and_known_series_only_rank_lower() {
    use crate::media_server_signals::{WatchedIdentitySource, WatchedMediaKind};
    let key = |kind, id: &str| WatchedIdentityKey {
        kind,
        source: WatchedIdentitySource::Tmdb,
        external_id: id.to_string(),
    };
    let dismissed = DiscoveryViewerExclusions::new(["tmdb:movie:1".to_string()]);
    let exclusions = dismissed.clone().with_watched(&WatchedDiscoveryIdentities {
        movies: vec![key(WatchedMediaKind::Movie, "2")],
        series: vec![key(WatchedMediaKind::Series, "3")],
    });
    assert_eq!(exclusions.dismissed_keys(), ["tmdb:movie:1"]);
    assert_eq!(
        exclusions.suggestion_keys(),
        ["tmdb:movie:1", "tmdb:movie:2"]
    );
    assert!(exclusions.lowered_series.contains("tmdb:series:3"));
    assert_ne!(exclusions.revision(), dismissed.revision());
}

#[test]
fn only_the_newest_dismissals_are_compared_with_other_cards() {
    let exclusions = DiscoveryViewerExclusions::new(
        (0..DISCOVERY_DISMISSED_LIKENESS_LOOKBACK + 5).map(|index| format!("tmdb:movie:{index}")),
    );
    assert_eq!(
        exclusions.newest_dismissed,
        (0..DISCOVERY_DISMISSED_LIKENESS_LOOKBACK)
            .map(|index| format!("tmdb:movie:{index}"))
            .collect::<Vec<_>>()
    );
    assert!(exclusions.key_is_dismissed("tmdb:movie:104"));
}
