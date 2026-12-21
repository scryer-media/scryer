use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use scryer_domain::{ExternalId, MediaFacet, OpticalReadPhase};

use super::*;
use crate::import::thediscdb::CachedDiscDbLookup;
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER};
use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};
use crate::ports::{DiscDbLookup, DiscDbOutage, DiscDbRecord};
use crate::services::RuntimeFeature;

use OpticalEpisodeSuggestionStatus as Status;

const SERIES_ID: &str = "title-lanternfall";

/// What the stub database answers.
enum Answer {
    Outage,
    Miss,
    Record(DiscDbRecord),
}

/// Answers every hash the same way and counts the asks.
struct Stub {
    answer: Mutex<Answer>,
    asks: AtomicUsize,
}

#[async_trait]
impl DiscDbLookup for Stub {
    async fn lookup(&self, _: &str) -> Result<Option<DiscDbRecord>, DiscDbOutage> {
        self.asks.fetch_add(1, Ordering::SeqCst);
        match &*self.answer.lock().unwrap() {
            Answer::Outage => Err(DiscDbOutage),
            Answer::Miss => Ok(None),
            Answer::Record(record) => Ok(Some(record.clone())),
        }
    }
}

impl Stub {
    fn asks(&self) -> usize {
        self.asks.load(Ordering::SeqCst)
    }
}

/// The harness with the lookup wired as production wires it (behind its
/// cache), the setting `on`, and the import inspected.
async fn harness(answer: Answer, on: bool) -> (Harness, Arc<Stub>) {
    let mut harness = Harness::new(OpticalReadPhase::Queued);
    let stub = Arc::new(Stub {
        answer: Mutex::new(answer),
        asks: AtomicUsize::new(0),
    });
    harness.app.services.integrations.disc_db_lookup =
        RuntimeFeature::enabled(Arc::new(CachedDiscDbLookup::new(stub.clone())));
    if on {
        harness.app.services.config.settings =
            crate::lib_tests::stored_system_setting(crate::THEDISCDB_LOOKUP_ENABLED_KEY, "true")
                .await;
    }
    harness
        .imports
        .row
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .disc_fingerprint = Some("fingerprint".into());
    (harness, stub)
}

/// Make the import one for a series Scryer knows by its TMDB id.
async fn for_series(harness: &Harness, facet: MediaFacet) {
    for_series_with(
        harness,
        facet,
        ExternalId::new("tmdb".to_owned(), "515151".to_owned()),
    )
    .await;
}

/// Make the import one for a series holding `id` beside its TVDB id.
async fn for_series_with(harness: &Harness, facet: MediaFacet, id: ExternalId) {
    let mut title = crate::lib_tests::make_due_hydration_title(SERIES_ID, facet, 7070);
    title.external_ids.push(id);
    harness
        .app
        .services
        .catalog
        .titles
        .create(title)
        .await
        .unwrap();
    harness
        .imports
        .row
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .title_id = Some(SERIES_ID.into());
}

/// Store a listing of `paths` as the navigation pass would.
fn store_listing(harness: &Harness, paths: &[&str]) {
    let folder = harness.import_folder();
    let files = paths
        .iter()
        .map(|path| ListedFile {
            path: (*path).into(),
            length: 4096,
            navigation: false,
        })
        .collect();
    std::fs::write(
        folder.join(NAV_FOLDER).join(LISTING_FILE),
        serde_json::to_vec(&Listing { files }).unwrap(),
    )
    .unwrap();
}

async fn ask(harness: &Harness, actor: &User) -> AppResult<OpticalEpisodeSuggestionPage> {
    harness
        .app
        .optical_episode_suggestions(actor, IMPORT_ID, None, None)
        .await
}

#[tokio::test]
async fn nothing_is_asked_while_the_lookup_is_off() {
    // No lookup in this assembly.
    let harness = Harness::new(OpticalReadPhase::Queued);
    let page = ask(&harness, &harness.admin).await.unwrap();
    assert_eq!(page, OpticalEpisodeSuggestionPage::empty(Status::Off));
    // The lookup is there, the setting is not on.
    let (harness, stub) = harness_off().await;
    for_series(&harness, MediaFacet::Series).await;
    store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
    assert_eq!(
        ask(&harness, &harness.admin).await.unwrap().status,
        Status::Off
    );
    assert_eq!(stub.asks(), 0);
}

async fn harness_off() -> (Harness, Arc<Stub>) {
    harness(Answer::Miss, false).await
}

#[tokio::test]
async fn a_caller_without_import_permission_is_refused_and_nothing_is_asked() {
    let (harness, stub) = harness(Answer::Miss, true).await;
    for_series(&harness, MediaFacet::Series).await;
    store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
    let error = ask(&harness, &stranger()).await.unwrap_err();
    assert_eq!(
        error.reason(),
        Some(crate::error_reasons::integration::LIBRARY_ACCESS_DENIED)
    );
    assert_eq!(stub.asks(), 0);
}

#[tokio::test]
async fn another_users_import_is_not_found_and_nothing_is_asked() {
    let (harness, stub) = harness(Answer::Miss, true).await;
    for_series(&harness, MediaFacet::Series).await;
    store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
    // May resolve imports, is not an administrator, did not start it.
    let mut other = User::new_admin("other");
    other.authorization = scryer_domain::UserAuthorization {
        default_library: scryer_domain::LibraryPermissionMask::from_permissions([
            scryer_domain::LibraryPermission::View,
            scryer_domain::LibraryPermission::ResolveImports,
        ]),
        loaded: true,
        ..Default::default()
    };
    let error = ask(&harness, &other).await.unwrap_err();
    assert_eq!(error.reason(), Some(refusal::IMPORT_NOT_FOUND));
    assert_eq!(stub.asks(), 0);
}

#[cfg(feature = "runtime-media-analysis")]
mod reading {
    use super::*;

    #[tokio::test]
    async fn the_owner_is_answered() {
        let (harness, stub) = harness(Answer::Miss, true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(page, OpticalEpisodeSuggestionPage::empty(Status::NoRecord));
        assert_eq!(stub.asks(), 1);
    }

    #[tokio::test]
    async fn a_film_or_an_import_without_a_title_asks_nothing() {
        let (harness, stub) = harness(Answer::Miss, true).await;
        store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap().status,
            Status::NotSeries
        );
        for_series(&harness, MediaFacet::Movie).await;
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap().status,
            Status::NotSeries
        );
        assert_eq!(stub.asks(), 0);
    }

    #[tokio::test]
    async fn a_dvd_has_no_key_and_asks_nothing() {
        let (harness, stub) = harness(Answer::Miss, true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_listing(
            &harness,
            &["VIDEO_TS/VTS_01_1.VOB", "BDMV/STREAM/SSIF/00001.ssif"],
        );
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap().status,
            Status::NoRecord
        );
        assert_eq!(stub.asks(), 0);
    }

    #[tokio::test]
    async fn an_import_not_inspected_yet_is_refused() {
        let (harness, stub) = harness(Answer::Miss, true).await;
        for_series(&harness, MediaFacet::Series).await;
        harness
            .imports
            .row
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .disc_fingerprint = None;
        let error = ask(&harness, &harness.admin).await.unwrap_err();
        assert_eq!(error.reason(), Some(refusal::IMPORT_NOT_READY));
        assert_eq!(stub.asks(), 0);
    }

    #[tokio::test]
    async fn an_outage_is_asked_again_and_an_answer_is_kept() {
        let (harness, stub) = harness(Answer::Outage, true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
        for asks in [1, 2] {
            assert_eq!(
                ask(&harness, &harness.admin).await.unwrap(),
                OpticalEpisodeSuggestionPage::empty(Status::Unavailable)
            );
            assert_eq!(stub.asks(), asks);
        }
        *stub.answer.lock().unwrap() = Answer::Miss;
        for _ in 0..2 {
            assert_eq!(
                ask(&harness, &harness.admin).await.unwrap().status,
                Status::NoRecord
            );
        }
        assert_eq!(stub.asks(), 3);
    }

    fn series_record(tmdb_id: &str) -> DiscDbRecord {
        let episode = |source: &str, map: &str, number: u32| crate::ports::DiscDbTitle {
            item_kind: Some(crate::ports::DiscDbItemKind::Episode),
            season: Some(1),
            episode: Some(number),
            source_file: Some(source.into()),
            segment_map: Some(map.into()),
            ..Default::default()
        };
        DiscDbRecord {
            tmdb_id: Some(tmdb_id.into()),
            imdb_id: None,
            media_kind: crate::ports::DiscDbMediaKind::Series,
            titles: vec![
                episode("00001.mpls", "1", 1),
                episode("00002.mpls", "1,1", 2),
            ],
        }
    }

    /// The import's navigation stored from the shared synthetic disc: one
    /// clip, played half by 00001 and whole by 00002.
    fn store_disc(harness: &Harness) {
        let (files, _) = crate::optical::titles::tests::disc();
        crate::optical::folder::store_navigation_blocking(
            harness.scratch(),
            IMPORT_ID,
            &crate::optical::titles::tests::frame(&files),
        )
        .unwrap();
    }

    #[tokio::test]
    async fn suggestions_come_in_disc_title_order_a_page_at_a_time_from_one_ask() {
        let (harness, stub) = harness(Answer::Record(series_record("515151")), true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_disc(&harness);
        let page = |after: Option<&'static str>| {
            let app = &harness.app;
            let admin = &harness.admin;
            async move {
                app.optical_episode_suggestions(admin, IMPORT_ID, Some(1), after)
                    .await
            }
        };
        let first = page(None).await.unwrap();
        assert_eq!(first.status, Status::Available);
        assert_eq!(
            first.suggestions,
            [OpticalEpisodeSuggestion {
                title_id: "00001".into(),
                season_number: 1,
                episode_number: 1,
            }]
        );
        assert!(first.has_next_page);
        assert_eq!(first.end_cursor.as_deref(), Some("00001"));
        let second = page(Some("00001")).await.unwrap();
        assert_eq!(
            second.suggestions,
            [OpticalEpisodeSuggestion {
                title_id: "00002".into(),
                season_number: 1,
                episode_number: 2,
            }]
        );
        assert!(!second.has_next_page);
        let error = page(Some("00009")).await.unwrap_err();
        assert_eq!(error.reason(), Some(refusal::CURSOR_INVALID));
        // Every page and the default page size came from one ask.
        let all = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(all.suggestions.len(), 2);
        assert_eq!(stub.asks(), 1);
    }

    #[tokio::test]
    async fn a_series_without_a_tmdb_or_imdb_id_asks_nothing() {
        let (harness, stub) = harness(Answer::Record(series_record("515151")), true).await;
        // Only TVDB and a film's TMDB id, numbered apart from series ids.
        for_series_with(
            &harness,
            MediaFacet::Anime,
            ExternalId::with_kind("tmdb", "movie", "515151".to_owned()),
        )
        .await;
        store_disc(&harness);
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap(),
            OpticalEpisodeSuggestionPage::empty(Status::NoComparableId)
        );
        assert_eq!(stub.asks(), 0);
    }

    #[tokio::test]
    async fn a_series_known_by_its_imdb_id_alone_is_matched() {
        let mut record = series_record("999999");
        record.tmdb_id = None;
        record.imdb_id = Some("tt5151510".into());
        let (harness, stub) = harness(Answer::Record(record), true).await;
        for_series_with(
            &harness,
            MediaFacet::Series,
            ExternalId::new("imdb".to_owned(), "tt5151510".to_owned()),
        )
        .await;
        store_disc(&harness);
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap().status,
            Status::Available
        );
        assert_eq!(stub.asks(), 1);
    }

    #[tokio::test]
    async fn another_titles_record_suggests_nothing() {
        let (harness, stub) = harness(Answer::Record(series_record("999999")), true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_disc(&harness);
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap(),
            OpticalEpisodeSuggestionPage::empty(Status::OtherTitle)
        );
        assert_eq!(stub.asks(), 1);
    }
}

#[test]
fn only_clips_directly_under_the_stream_folder_count() {
    let listing = Listing {
        files: [
            ("BDMV/STREAM/00001.m2ts", 10),
            ("bdmv/stream/00002.M2TS", 20),
            ("BDMV/STREAM/SSIF/00001.ssif", 30),
            ("BDMV/STREAM/SUB/00003.m2ts", 40),
            ("BDMV/BACKUP/STREAM/00004.m2ts", 50),
            ("BDMV/PLAYLIST/00001.mpls", 60),
        ]
        .into_iter()
        .map(|(path, length)| ListedFile {
            path: path.into(),
            length,
            navigation: false,
        })
        .collect(),
    };
    assert_eq!(
        stream_clips(&listing),
        [("00001.m2ts".to_owned(), 10), ("00002.M2TS".to_owned(), 20)]
    );
}
