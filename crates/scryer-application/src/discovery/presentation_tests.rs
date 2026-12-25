use super::super::tests::affinity_test_item;
use super::*;

fn item(target_kind: &str, content_type: Option<&str>) -> DiscoveryItemRecord {
    let mut item = affinity_test_item("candidate", "movie", &[]);
    item.target_kind = target_kind.to_string();
    item.content_type = content_type.map(str::to_string);
    item
}

fn visibility(presentation: DiscoveryPresentation) -> DiscoveryVisibility {
    DiscoveryVisibility {
        allowed_media_kinds: HashSet::from(["anime", "movie", "series"]),
        presentation,
        ..DiscoveryVisibility::default()
    }
}

#[test]
fn a_hidden_anime_facet_keeps_its_films_as_movies_and_drops_its_series() {
    let film = item("movie", Some("anime"));
    let series = item("series", Some("anime"));
    for presentation in [
        DiscoveryPresentation::new(&[], &[UiSettingsFacet::Anime]),
        DiscoveryPresentation::new(&[MediaFacet::Anime], &[]),
    ] {
        assert_eq!(presentation.item_facet(&film), Some(MediaFacet::Movie));
        assert_eq!(presentation.item_facet(&series), Some(MediaFacet::Anime));
        let visibility = visibility(presentation);
        assert!(visibility.allows_item(&film));
        assert!(!visibility.allows_item(&series));
        assert!(visibility.allows_item(&item("series", None)));
        assert_eq!(visibility.sorted_allowed_media_kinds(), ["movie", "series"]);
    }
}

#[test]
fn an_anime_film_is_left_out_when_movies_are_hidden_as_well() {
    let presentation = DiscoveryPresentation::new(&[MediaFacet::Movie], &[UiSettingsFacet::Anime]);
    assert!(!presentation.anime_films_as_movies());
    assert!(!visibility(presentation).allows_item(&item("movie", Some("anime"))));
}

#[test]
fn an_anime_film_stays_anime_while_anime_is_shown() {
    let presentation = DiscoveryPresentation::new(&[], &[UiSettingsFacet::Movies]);
    let film = item("movie", Some("anime"));
    assert_eq!(presentation.item_facet(&film), Some(MediaFacet::Anime));
    assert!(visibility(presentation).allows_item(&film));
}

#[test]
fn hiding_what_the_instance_left_on_leaves_only_the_instance_choice() {
    let presentation = DiscoveryPresentation::new(
        &[MediaFacet::Anime],
        &[UiSettingsFacet::Movies, UiSettingsFacet::Series],
    );
    assert_eq!(
        presentation,
        DiscoveryPresentation::new(&[MediaFacet::Anime], &[])
    );
}

#[test]
fn only_a_title_known_to_be_adult_is_left_out_and_only_until_the_viewer_is_shown_them() {
    let plain = item("movie", None);
    let mut adult = item("movie", None);
    adult.is_adult = true;
    let settings = crate::UiSettings::defaults_for_user("viewer".to_string());
    for presentation in [
        DiscoveryPresentation::default(),
        DiscoveryPresentation::new(&[], &[]),
    ] {
        assert!(
            !visibility(presentation).allows_item(&adult),
            "a read that never asked about its viewer leaves them out"
        );
    }
    let mut visibility = visibility(DiscoveryPresentation::default());
    assert!(visibility.allows_item(&plain));
    assert!(visibility.presentation.home_filters().leave_out_adult);

    visibility.follow_viewer(&settings, AdultTitles::LeaveOut, false);
    assert!(!visibility.allows_item(&adult));
    assert!(visibility.allows_item(&plain));
    assert!(visibility.presentation.home_filters().leave_out_adult);

    visibility.follow_viewer(&settings, AdultTitles::Include, false);
    assert!(visibility.allows_item(&adult));
    assert!(!visibility.presentation.home_filters().leave_out_adult);
}

#[test]
fn hidden_facets_and_the_adult_setting_hold_together() {
    let mut settings = crate::UiSettings::defaults_for_user("viewer".to_string());
    settings.hidden_facets = vec![UiSettingsFacet::Anime];
    let mut visibility = visibility(DiscoveryPresentation::default());
    visibility.follow_viewer(&settings, AdultTitles::LeaveOut, true);
    visibility.leave_out_hidden_facets(&settings.hidden_facets);

    let mut film = item("movie", Some("anime"));
    assert!(visibility.allows_item(&film));
    film.is_adult = true;
    assert!(!visibility.allows_item(&film));
    assert!(!visibility.allows_item(&item("series", Some("anime"))));
}
