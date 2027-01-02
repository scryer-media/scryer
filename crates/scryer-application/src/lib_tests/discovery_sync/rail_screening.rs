//! What the home's rails and their pages leave out, read through the use cases
//! the API calls.

use super::*;

async fn home_of(fixture: &DiscoverySectionFixture) -> crate::ports::DiscoveryHomeResult {
    fixture
        .app
        .discovery_home(
            &fixture.viewer,
            DiscoveryHomeQuery {
                include_unresolved: true,
                limit_per_section: 25,
                ..DiscoveryHomeQuery::default()
            },
        )
        .await
        .expect("home should load")
}

fn key_of(index: usize) -> String {
    format!("tmdb:movie:{}", 20_000 + index)
}

async fn whole_section(fixture: &DiscoverySectionFixture, section_id: &str) -> Vec<String> {
    let (pages, total_count) = discovery_section_pages(fixture, |offset| {
        discovery_section_items_query(section_id, 25, offset, 25)
    })
    .await;
    let listed = pages.into_iter().flatten().collect::<Vec<_>>();
    assert_eq!(listed.len() as i64, total_count);
    listed
}

#[tokio::test]
async fn rails_and_pages_hold_the_rating_floor_and_top_rated_repeats_no_rail() {
    let fixture = discovery_section_fixture("rail-rating-floor", 120).await;
    // The first ten are rated too low, the next ten not at all, and the rest
    // better the later they rank, but one of those is not out yet.
    for (index, item) in fixture.discovery.items.lock().await.iter_mut().enumerate() {
        item.recommendation_score = Some(100.0 - index as f64 * 0.1);
        item.rating = match index {
            0..10 => Some(5.9),
            10..20 => None,
            _ => Some(7.0 + index as f64 * 0.01),
        };
        if index == 119 {
            item.status_tags = vec!["upcoming".to_string()];
        }
    }
    let low_rated = (0..10).map(key_of).collect::<HashSet<_>>();

    let home = home_of(&fixture).await;
    let rails = home
        .personalized_sections
        .iter()
        .map(|section| {
            (
                section.section_id.as_str(),
                section
                    .items
                    .iter()
                    .map(|item| item.target_key.clone())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<HashMap<_, _>>();
    let for_you = &rails["for_you"];
    let top_rated = &rails["top_rated"];
    assert_eq!(*for_you, (10..35).map(key_of).collect::<Vec<_>>());
    assert_eq!(
        *top_rated,
        (94..119).rev().map(key_of).collect::<Vec<_>>(),
        "the best rated titles that are out"
    );

    let for_you_page = whole_section(&fixture, "for_you").await;
    assert_eq!(for_you_page[..25], for_you[..]);
    assert!(for_you_page.iter().all(|key| !low_rated.contains(key)));
    assert_eq!(for_you_page.len(), 110);

    let top_rated_page = whole_section(&fixture, "top_rated").await;
    assert_eq!(top_rated_page[..25], top_rated[..]);
    assert!(!top_rated_page.contains(&key_of(119)));
    assert!(
        (0..20).all(|index| !top_rated_page.contains(&key_of(index))),
        "neither a low rating nor an unknown one is top rated"
    );
}

#[tokio::test]
async fn top_rated_takes_the_titles_the_rails_above_it_left() {
    let fixture = discovery_section_fixture("rail-top-rated-left", 60).await;
    for (index, item) in fixture.discovery.items.lock().await.iter_mut().enumerate() {
        item.recommendation_score = Some(100.0 - index as f64 * 0.1);
        item.rating = Some(9.0 - index as f64 * 0.01);
    }
    let home = home_of(&fixture).await;
    let mut shown = HashSet::new();
    let mut top_rated = Vec::new();
    for section in &home.personalized_sections {
        for item in &section.items {
            assert!(
                shown.insert(item.target_key.clone()),
                "{} is shown twice",
                item.target_key
            );
        }
        if section.section_id == "top_rated" {
            top_rated = section
                .items
                .iter()
                .map(|item| item.target_key.clone())
                .collect();
        }
    }
    assert_eq!(top_rated, (25..50).map(key_of).collect::<Vec<_>>());
}

#[tokio::test]
async fn a_public_rail_and_its_page_hold_only_what_its_name_allows() {
    let fixture = discovery_section_fixture("rail-public-screen", 0).await;
    fixture
        .discovery
        .sections
        .lock()
        .await
        .extend([discovery_section_record(
            "section-public",
            "streaming",
            "NEW_ON_STREAMING",
            "public",
        )]);
    let this_year = Utc::now().year();
    fixture
        .discovery
        .items
        .lock()
        .await
        .extend((0..80).map(|index| {
            let mut item = discovery_item_record(
                "section-public",
                "section-public",
                Some("streaming"),
                &key_of(index),
                &format!("Streaming Candidate {index}"),
                "movie",
                100.0 - index as f64,
                &["Drama"],
                &[],
                false,
                true,
            );
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
            item.library_provenance.clear();
            // Every other title is old.
            item.year = Some(if index % 2 == 0 {
                this_year - 20
            } else {
                this_year
            });
            // Nothing for Top Rated to take.
            item.rating = None;
            item
        }));
    let expected = (0..40)
        .map(|index| key_of(index * 2 + 1))
        .collect::<Vec<_>>();
    let home = home_of(&fixture).await;
    let rail = home
        .public_sections
        .iter()
        .find(|section| section.section_id == "streaming")
        .expect("the rail is on the home");
    let shown = rail
        .items
        .iter()
        .map(|item| item.target_key.clone())
        .collect::<Vec<_>>();
    // The hero may take one of them; the rail is full either way.
    assert_eq!(shown.len(), 25);
    assert!(shown.iter().all(|key| expected.contains(key)));
    let page = whole_section(&fixture, "streaming").await;
    assert_eq!(page[..25], shown[..]);
    assert_eq!(page.len() as i64, rail.total_count);
    assert!(page.iter().all(|key| expected.contains(key)));
}
