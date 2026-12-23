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
