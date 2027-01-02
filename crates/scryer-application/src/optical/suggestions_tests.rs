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

/// Make the import one for a series as SMG serves one: known by its TVDB id
/// and holding its TMDB id as well.
pub(in crate::optical) async fn for_series(harness: &Harness, facet: MediaFacet) {
    for_series_with(
        harness,
        facet,
        vec![
            ExternalId::new("tvdb".to_owned(), "7070".to_owned()),
            ExternalId::new("tmdb".to_owned(), "515151".to_owned()),
        ],
    )
    .await;
}

/// Make the import one for a series holding exactly `ids`.
async fn for_series_with(harness: &Harness, facet: MediaFacet, ids: Vec<ExternalId>) {
    let mut title = crate::lib_tests::make_due_hydration_title(SERIES_ID, facet, 7070);
    title.external_ids = ids;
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

/// A series episode with its official numbers and title, holding a TVDB and
/// a TMDB id as SMG serves them.
pub(in crate::optical) fn catalog_episode(
    season: u32,
    number: u32,
    name: Option<&str>,
) -> scryer_domain::Episode {
    scryer_domain::Episode {
        layout: None,
        id: format!("episode-{season}-{number}"),
        title_id: SERIES_ID.into(),
        collection_id: None,
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some(number.to_string()),
        season_number: Some(season.to_string()),
        episode_label: None,
        title: name.map(str::to_owned),
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: Some(format!("70{season}{number}")),
        tmdb_id: Some(format!("90{season}{number}")),
        image_url: None,
        monitored: true,
        created_at: chrono::Utc::now(),
    }
}

/// Give the series `episodes`.
pub(in crate::optical) async fn seed_episodes(
    harness: &Harness,
    episodes: Vec<scryer_domain::Episode>,
) {
    for episode in episodes {
        harness
            .app
            .services
            .catalog
            .shows
            .create_episode(episode)
            .await
            .unwrap();
    }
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
        .optical_episode_suggestions(actor, IMPORT_ID, None, None, None)
        .await
}

/// An answer that suggests nothing.
#[cfg(feature = "runtime-media-analysis")]
fn nothing(status: Status, menu_text: OpticalMenuTextStatus) -> OpticalEpisodeSuggestionPage {
    OpticalEpisodeSuggestionPage {
        status,
        menu_text,
        suggestions: Vec::new(),
        end_cursor: None,
        has_next_page: false,
    }
}

#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn nothing_is_asked_while_the_lookup_is_off() {
    // No lookup in this assembly.
    let harness = Harness::new(OpticalReadPhase::Queued);
    let page = ask(&harness, &harness.admin).await.unwrap();
    assert_eq!(page.status, Status::Off);
    assert!(page.suggestions.is_empty());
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

#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn a_caller_without_import_permission_is_refused_and_nothing_is_asked() {
    let (harness, stub) = harness(Answer::Miss, true).await;
    for_series(&harness, MediaFacet::Series).await;
    store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
    let error = ask(&harness, &stranger()).await.unwrap_err();
    assert_eq!(
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::LibraryAccessDenied)
    );
    assert_eq!(stub.asks(), 0);
}

#[cfg_attr(unit_test_group = "8", tokio::test)]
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
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::ImportNotFound.code())
    );
    assert_eq!(stub.asks(), 0);
}

#[cfg(feature = "runtime-media-analysis")]
mod reading {
    use super::*;

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn the_owner_is_answered() {
        let (harness, stub) = harness(Answer::Miss, true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_disc(&harness);
        // The disc has a menu, and while it is read the menu may still come.
        let phase = |phase| {
            harness
                .imports
                .row
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .read_phase = phase;
        };
        phase(OpticalReadPhase::Reading);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(page.menu_text, OpticalMenuTextStatus::NotReady);
        // Its read ended without one: nothing more comes.
        phase(OpticalReadPhase::Ready);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(
            page,
            nothing(Status::NoRecord, OpticalMenuTextStatus::NoMenu)
        );
        assert_eq!(stub.asks(), 1);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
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

    #[cfg_attr(unit_test_group = "8", tokio::test)]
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

    #[cfg_attr(unit_test_group = "8", tokio::test)]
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
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::ImportNotReady.code())
        );
        assert_eq!(stub.asks(), 0);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn an_outage_is_asked_again_and_an_answer_is_kept() {
        let (harness, stub) = harness(Answer::Outage, true).await;
        for_series(&harness, MediaFacet::Series).await;
        // No worker told of the disc's menu yet: what the navigation files
        // name says nothing of it.
        store_listing(&harness, &["BDMV/STREAM/00001.m2ts"]);
        for asks in [1, 2] {
            assert_eq!(
                ask(&harness, &harness.admin).await.unwrap(),
                nothing(Status::Unavailable, OpticalMenuTextStatus::NotReady)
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

    /// A series record: playlist 00001 is season 1 episode 1, 00002 is
    /// episode 2, named as given.
    fn series_record(tmdb_id: &str, names: [Option<&str>; 2]) -> DiscDbRecord {
        let episode =
            |source: &str, map: &str, number: u32, name: Option<&str>| crate::ports::DiscDbTitle {
                item_kind: Some(crate::ports::DiscDbItemKind::Episode),
                season: Some(1),
                episode: Some(number),
                name: name.map(str::to_owned),
                source_file: Some(source.into()),
                segment_map: Some(map.into()),
                ..Default::default()
            };
        DiscDbRecord {
            tmdb_id: Some(tmdb_id.into()),
            imdb_id: None,
            media_kind: crate::ports::DiscDbMediaKind::Series,
            titles: vec![
                episode("00001.mpls", "1", 1, names[0]),
                episode("00002.mpls", "1,1", 2, names[1]),
            ],
        }
    }

    const NAMED: [Option<&str>; 2] = [Some("First Light"), Some("Second Light")];

    /// The series' first two episodes, titled as the record names them.
    fn named_episodes() -> Vec<scryer_domain::Episode> {
        vec![
            catalog_episode(1, 1, Some("First Light")),
            catalog_episode(1, 2, Some("Second Light")),
        ]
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

    fn placed(title_id: &str, episode_id: &str) -> OpticalEpisodeSuggestion {
        OpticalEpisodeSuggestion {
            title_id: title_id.into(),
            episode_id: episode_id.into(),
            sources: vec![OpticalEpisodeSuggestionSource::TheDiscDb],
        }
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn suggestions_come_in_disc_title_order_a_page_at_a_time_from_one_ask() {
        let (harness, stub) = harness(Answer::Record(series_record("515151", NAMED)), true).await;
        for_series(&harness, MediaFacet::Series).await;
        seed_episodes(&harness, named_episodes()).await;
        store_disc(&harness);
        let page = |after: Option<&'static str>| {
            let app = &harness.app;
            let admin = &harness.admin;
            async move {
                app.optical_episode_suggestions(admin, IMPORT_ID, Some(1), after, None)
                    .await
            }
        };
        let first = page(None).await.unwrap();
        assert_eq!(first.status, Status::Available);
        assert_eq!(first.suggestions, [placed("00001", "episode-1-1")]);
        assert!(first.has_next_page);
        assert_eq!(first.end_cursor.as_deref(), Some("00001"));
        let second = page(Some("00001")).await.unwrap();
        assert_eq!(second.suggestions, [placed("00002", "episode-1-2")]);
        assert!(!second.has_next_page);
        let error = page(Some("00009")).await.unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::CursorInvalid.code())
        );
        // Every page and the default page size came from one ask.
        let all = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(all.suggestions.len(), 2);
        assert_eq!(stub.asks(), 1);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_series_without_a_tmdb_or_imdb_id_asks_nothing() {
        let (harness, stub) = harness(Answer::Record(series_record("515151", NAMED)), true).await;
        // Only TVDB and a film's TMDB id, numbered apart from series ids.
        for_series_with(
            &harness,
            MediaFacet::Anime,
            vec![
                ExternalId::new("tvdb".to_owned(), "7070".to_owned()),
                ExternalId::with_kind("tmdb", "movie", "515151".to_owned()),
            ],
        )
        .await;
        store_disc(&harness);
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap(),
            nothing(Status::NoComparableId, OpticalMenuTextStatus::NotReady)
        );
        assert_eq!(stub.asks(), 0);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_record_known_by_the_series_imdb_id_is_matched() {
        let mut record = series_record("999999", NAMED);
        record.tmdb_id = None;
        record.imdb_id = Some("tt5151510".into());
        let (harness, stub) = harness(Answer::Record(record), true).await;
        for_series_with(
            &harness,
            MediaFacet::Series,
            vec![
                ExternalId::new("tvdb".to_owned(), "7070".to_owned()),
                ExternalId::new("imdb".to_owned(), "tt5151510".to_owned()),
            ],
        )
        .await;
        seed_episodes(&harness, named_episodes()).await;
        store_disc(&harness);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(page.status, Status::Available);
        assert_eq!(page.suggestions.len(), 2);
        assert_eq!(stub.asks(), 1);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_tvdb_backed_series_holding_both_ids_is_suggested_its_episodes() {
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            let (harness, stub) =
                harness(Answer::Record(series_record("515151", NAMED)), true).await;
            for_series(&harness, facet).await;
            seed_episodes(&harness, named_episodes()).await;
            store_disc(&harness);
            let page = ask(&harness, &harness.admin).await.unwrap();
            assert_eq!(page.status, Status::Available);
            assert_eq!(
                page.suggestions,
                [
                    placed("00001", "episode-1-1"),
                    placed("00002", "episode-1-2")
                ]
            );
            assert_eq!(stub.asks(), 1);
        }
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_dvd_order_disc_is_placed_through_the_order_stored_for_the_series() {
        // The record numbers the disc in DVD order, which swaps the first two.
        let names = [Some("Second Light"), Some("First Light")];
        let (harness, _) = harness(Answer::Record(series_record("515151", names)), true).await;
        for_series(&harness, MediaFacet::Series).await;
        seed_episodes(&harness, named_episodes()).await;
        harness
            .app
            .services
            .catalog
            .shows
            .replace_anime_numbering_bridge(SERIES_ID, Some(&super::dvd_bridge()))
            .await
            .unwrap();
        store_disc(&harness);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(
            page.suggestions,
            [
                placed("00001", "episode-1-2"),
                placed("00002", "episode-1-1")
            ]
        );
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn another_titles_record_suggests_nothing() {
        let (harness, stub) = harness(Answer::Record(series_record("999999", NAMED)), true).await;
        for_series(&harness, MediaFacet::Series).await;
        store_disc(&harness);
        assert_eq!(
            ask(&harness, &harness.admin).await.unwrap(),
            nothing(Status::OtherTitle, OpticalMenuTextStatus::NotReady)
        );
        assert_eq!(stub.asks(), 1);
    }

    /// The menu's text comes with its pages and suggests on its own, with the
    /// lookup off.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn the_menus_text_suggests_episodes_with_the_lookup_off() {
        use crate::optical::menu::OpticalMenuTextRead;
        use crate::optical::menu_text::tests::keep_menu;
        let (harness, stub) = harness(Answer::Miss, false).await;
        for_series(&harness, MediaFacet::Series).await;
        seed_episodes(&harness, named_episodes()).await;
        store_disc(&harness);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(page.menu_text, OpticalMenuTextStatus::NotReady);

        let unread = [("00002", None), ("00001", None)];
        keep_menu(
            &harness,
            &unread,
            Some("en"),
            OpticalMenuTextRead::NotAttempted,
        );
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(page.menu_text, OpticalMenuTextStatus::Unavailable);
        assert!(page.suggestions.is_empty());

        let [first, second] = NAMED.map(|name| name.unwrap());
        let (first, second) = (format!("01. {first}"), format!("02, {second}!"));
        let read = [
            ("00002", Some(second.as_str())),
            ("00001", Some(first.as_str())),
        ];
        keep_menu(&harness, &read, Some("en"), OpticalMenuTextRead::Read);
        let page = ask(&harness, &harness.admin).await.unwrap();
        assert_eq!(page.status, Status::Off);
        assert_eq!(page.menu_text, OpticalMenuTextStatus::Read);
        let from_menu = |title_id: &str, episode_id: &str| OpticalEpisodeSuggestion {
            sources: vec![OpticalEpisodeSuggestionSource::MenuText],
            ..placed(title_id, episode_id)
        };
        assert_eq!(
            page.suggestions,
            [
                from_menu("00001", "episode-1-1"),
                from_menu("00002", "episode-1-2")
            ]
        );
        assert_eq!(stub.asks(), 0);
        // No pass is started for it.
        assert!(harness.link.started.lock().unwrap().is_empty());
    }

    /// A disc whose Japanese menu was read as two buttons, `texts`, leading
    /// to 00001 and 00002, of a series with English titles.
    async fn japanese_menu(
        texts: [&str; 2],
    ) -> (Harness, Arc<crate::optical::episode_names::tests::Names>) {
        use crate::optical::menu::OpticalMenuTextRead;
        use crate::optical::menu_text::tests::keep_menu;
        let (mut harness, _) = harness(Answer::Miss, false).await;
        let gateway = Arc::new(crate::optical::episode_names::tests::Names::default());
        harness.app.services.library.metadata_gateway = gateway.clone();
        for_series(&harness, MediaFacet::Anime).await;
        seed_episodes(&harness, named_episodes()).await;
        store_disc(&harness);
        let [first, second] = texts;
        let read = [("00001", Some(first)), ("00002", Some(second))];
        keep_menu(&harness, &read, Some("ja"), OpticalMenuTextRead::Read);
        assert!(gateway.asked.lock().unwrap().is_empty(), "nothing read yet");
        (harness, gateway)
    }

    async fn suggested(harness: &Harness) -> Vec<(String, String)> {
        let page = ask(harness, &harness.admin).await.unwrap();
        assert_eq!(page.menu_text, OpticalMenuTextStatus::Read);
        page.suggestions
            .into_iter()
            .map(|each| (each.title_id, each.episode_id))
            .collect()
    }

    fn both() -> [(String, String); 2] {
        [
            ("00001".into(), "episode-1-1".into()),
            ("00002".into(), "episode-1-2".into()),
        ]
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_japanese_menu_is_matched_through_the_japanese_names_asked_for_once() {
        use crate::optical::episode_names::tests::served;
        let (harness, gateway) = japanese_menu(["第1話「春が来た朝」", "第2話 港の灯り"]).await;
        *gateway.episodes.lock().unwrap() =
            Some(vec![served(1, 1, "春が来た朝"), served(1, 2, "港の灯り")]);
        let (first, second) = tokio::join!(suggested(&harness), suggested(&harness));
        assert_eq!(first, both());
        assert_eq!(second, both());
        assert_eq!(suggested(&harness).await, both());
        assert_eq!(*gateway.asked.lock().unwrap(), ["jpn"]);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn without_names_in_the_menus_language_the_stored_titles_still_match() {
        use crate::optical::episode_names::tests::served;
        let (harness, gateway) = japanese_menu(["01. First Light", "第2話 港の灯り"]).await;
        let stored_only = &both()[..1];
        // An outage is not kept.
        assert_eq!(suggested(&harness).await, stored_only);
        assert_eq!(suggested(&harness).await, stored_only);
        assert_eq!(gateway.asked.lock().unwrap().len(), 2);
        // An answer without names is.
        *gateway.episodes.lock().unwrap() = Some(vec![served(1, 1, " "), served(1, 2, "")]);
        assert_eq!(suggested(&harness).await, stored_only);
        assert_eq!(suggested(&harness).await, stored_only);
        assert_eq!(gateway.asked.lock().unwrap().len(), 3);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn two_episodes_of_one_name_in_the_menus_language_are_not_suggested() {
        use crate::optical::episode_names::tests::served;
        let (harness, gateway) = japanese_menu(["第1話 帰り道", "第2話 帰り道"]).await;
        *gateway.episodes.lock().unwrap() =
            Some(vec![served(1, 1, "帰り道"), served(1, 2, "帰り道")]);
        assert!(suggested(&harness).await.is_empty());
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_menu_in_the_language_of_the_stored_titles_asks_for_no_names() {
        let (mut harness, gateway) = japanese_menu(["第1話 春が来た朝", "第2話 港の灯り"]).await;
        harness.app.services.config.settings =
            crate::lib_tests::stored_system_setting(crate::METADATA_LANGUAGE_KEY, "jpn").await;
        assert!(suggested(&harness).await.is_empty());
        assert!(gateway.asked.lock().unwrap().is_empty());
    }
}

// ── placement on the series' episodes ────────────────────────────────────

fn series_title(facet: MediaFacet) -> scryer_domain::Title {
    crate::lib_tests::make_due_hydration_title(SERIES_ID, facet, 7070)
}

/// One record episode for disc title `title_id`.
fn record_episode(
    title_id: &str,
    season: u32,
    episode: u32,
    name: Option<&str>,
) -> crate::import::thediscdb::EpisodeSuggestion {
    crate::import::thediscdb::EpisodeSuggestion {
        title_id: title_id.into(),
        season,
        episode,
        name: name.map(str::to_owned),
    }
}

/// An order entry for TVDB episode `tvdb_id` at `(season, episode)`.
fn order_entry(tvdb_id: i64, season: i32, episode: i32) -> scryer_domain::EpisodeOrderEntry {
    scryer_domain::EpisodeOrderEntry {
        tvdb_id,
        season_number: Some(season),
        episode_number: Some(episode),
        absolute_number: None,
        contiguous_absolute_number: None,
        name: String::new(),
        ..Default::default()
    }
}

/// The DVD order of a four-episode season that swaps episodes 1 and 2 and
/// episodes 3 and 4, built as hydration builds it from SMG's episode orders.
fn dvd_bridge() -> scryer_domain::AnimeNumberingBridge {
    let official: Vec<_> = (1..=4)
        .map(|n| order_entry(100 + i64::from(n), 1, n))
        .collect();
    let dvd = [
        order_entry(102, 1, 1),
        order_entry(101, 1, 2),
        order_entry(104, 1, 3),
        order_entry(103, 1, 4),
    ];
    scryer_domain::numbering_bridge_from_episode_orders(
        &official,
        &dvd,
        scryer_domain::NumberingBridgeSource::TvdbDvd,
    )
    .expect("the orders differ")
}

/// Four official episodes the DVD order reorders.
fn dvd_season() -> Vec<scryer_domain::Episode> {
    vec![
        catalog_episode(1, 1, Some("First Light")),
        catalog_episode(1, 2, Some("Second Light")),
        catalog_episode(1, 3, Some("Third Light")),
        catalog_episode(1, 4, Some("Fourth Light")),
    ]
}

/// A community order whose second season is official season 1 episodes
/// 13 to 24.
fn community_bridge() -> scryer_domain::AnimeNumberingBridge {
    let season = |index: i32, start: i32| scryer_domain::AnimeCommunitySeason {
        season_number: None,
        display_title: None,
        index,
        anidb_id: None,
        anilist_id: None,
        mal_id: None,
        titles: Vec::new(),
        ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
            community_episode_start: 1,
            community_episode_end: Some(12),
            tvdb_season: 1,
            tvdb_episode_start: start,
            tvdb_episode_end: Some(start + 11),
        }],
        absolute_start: None,
        contiguous_absolute_start: None,
        episode_count: Some(12),
    };
    scryer_domain::AnimeNumberingBridge {
        generated_on: "2026-08-30".into(),
        corroborating_order: None,
        source: scryer_domain::NumberingBridgeSource::AnimeCommunity,
        seasons: vec![season(1, 1), season(2, 13)],
    }
}

fn ids(placed: &[OpticalEpisodeSuggestion]) -> Vec<(&str, &str)> {
    placed
        .iter()
        .map(|each| (each.title_id.as_str(), each.episode_id.as_str()))
        .collect()
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_literal_reading_the_record_names_is_placed() {
    let title = series_title(MediaFacet::Series);
    let mut episodes = dvd_season();
    // Numbers held as text, zero-padded or not.
    episodes[1].season_number = Some("01".into());
    episodes[1].episode_number = Some("02".into());
    let found = [
        record_episode("00001", 1, 1, Some("First Light")),
        // The catalog title carried whole inside a longer record name.
        record_episode("00002", 1, 2, Some("Second Light (Extended Cut)")),
    ];
    assert_eq!(
        ids(&place_on_episodes(&found, &title, &episodes, None)),
        [("00001", "episode-1-1"), ("00002", "episode-1-2")]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_pair_landing_on_two_episodes_or_none_is_placed_nowhere() {
    let title = series_title(MediaFacet::Series);
    let mut episodes = dvd_season();
    episodes.push(scryer_domain::Episode {
        id: "episode-1-2-twin".into(),
        ..catalog_episode(1, 2, Some("Second Light"))
    });
    let found = [
        record_episode("00001", 1, 1, Some("First Light")),
        record_episode("00002", 1, 2, Some("Second Light")),
        record_episode("00003", 1, 9, Some("Ninth Light")),
    ];
    assert_eq!(
        ids(&place_on_episodes(&found, &title, &episodes, None)),
        [("00001", "episode-1-1")]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_dvd_order_disc_lands_through_the_bridge_where_the_names_corroborate_it() {
    let title = series_title(MediaFacet::Series);
    let found = [
        record_episode("00001", 1, 1, Some("Second Light")),
        record_episode("00002", 1, 2, Some("First Light")),
        record_episode("00003", 1, 3, Some("Fourth Light")),
    ];
    assert_eq!(
        ids(&place_on_episodes(
            &found,
            &title,
            &dvd_season(),
            Some(&dvd_bridge())
        )),
        [
            ("00001", "episode-1-2"),
            ("00002", "episode-1-1"),
            ("00003", "episode-1-4")
        ]
    );
    // An official-order disc of the same series stays on the literal reading.
    let official = [record_episode("00001", 1, 1, Some("First Light"))];
    assert_eq!(
        ids(&place_on_episodes(
            &official,
            &title,
            &dvd_season(),
            Some(&dvd_bridge())
        )),
        [("00001", "episode-1-1")]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_bridge_the_titles_numbering_setting_refuses_is_not_read() {
    let mut title = series_title(MediaFacet::Series);
    title.options.release_numbering = Some(scryer_domain::ReleaseNumbering::Official);
    let found = [record_episode("00001", 1, 1, Some("Second Light"))];
    // Read only literally, S1E1 is "First Light", which the name disagrees with.
    assert!(place_on_episodes(&found, &title, &dvd_season(), Some(&dvd_bridge())).is_empty());
}

#[cfg_attr(unit_test_group = "8", test)]
fn an_anime_disc_lands_through_its_community_order() {
    let title = series_title(MediaFacet::Anime);
    let episodes: Vec<_> = (1..=24)
        .map(|n| catalog_episode(1, n, Some(&format!("Bell of Hour {n}"))))
        .collect();
    let found = [
        record_episode("00001", 2, 1, Some("Bell of Hour 13")),
        record_episode("00002", 2, 2, Some("Bell of Hour 14")),
    ];
    assert_eq!(
        ids(&place_on_episodes(
            &found,
            &title,
            &episodes,
            Some(&community_bridge())
        )),
        [("00001", "episode-1-13"), ("00002", "episode-1-14")]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn two_readings_on_different_episodes_with_nothing_to_tell_them_apart_place_nothing() {
    let title = series_title(MediaFacet::Series);
    // The name carries both readings' titles, so it settles neither.
    let found = [record_episode(
        "00001",
        1,
        1,
        Some("First Light Second Light"),
    )];
    assert!(place_on_episodes(&found, &title, &dvd_season(), Some(&dvd_bridge())).is_empty());
    // The same doubt in a release keeps the literal reading.
    let parsed = crate::ParsedEpisodeMetadata {
        season: Some(1),
        episode_numbers: vec![1],
        raw: Some("First Light Second Light".into()),
        ..Default::default()
    };
    let resolve = |uncorroborated_is_ambiguous| {
        crate::anime_numbering::resolve_numbering(&crate::anime_numbering::NumberingInput {
            bridge: &dvd_bridge(),
            title: &title,
            episodes: &dvd_season(),
            parsed: &parsed,
            parsed_title_variants: &[],
            reference_date: None,
            forced_alternate_numbering: false,
            uncorroborated_is_ambiguous,
        })
    };
    assert!(matches!(
        resolve(false),
        crate::anime_numbering::NumberingResolution::Unchanged
    ));
    assert!(matches!(
        resolve(true),
        crate::anime_numbering::NumberingResolution::Ambiguous(readings) if readings.len() == 2
    ));
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_name_that_disagrees_says_only_a_number_or_is_missing_places_nothing() {
    let title = series_title(MediaFacet::Series);
    let mut episodes = dvd_season();
    episodes.push(catalog_episode(2, 1, Some("Episode 1")));
    episodes.push(catalog_episode(2, 2, None));
    for name in [Some("Lantern Harbor"), Some("Episode 1"), Some("1"), None] {
        let found = [record_episode("00001", 1, 1, name)];
        assert!(
            place_on_episodes(&found, &title, &episodes, None).is_empty(),
            "{name:?}"
        );
    }
    // A catalog title that only numbers the episode, or none, says nothing.
    for (number, name) in [(1, "Episode 1"), (2, "Second Gate")] {
        let found = [record_episode("00001", 2, number, Some(name))];
        assert!(
            place_on_episodes(&found, &title, &episodes, None).is_empty(),
            "{name}"
        );
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn an_episode_two_titles_land_on_goes_to_neither() {
    let title = series_title(MediaFacet::Series);
    // The DVD reading of 1 and the literal reading of 2 are both
    // "Second Light"; 3 is placed literally.
    let found = [
        record_episode("00001", 1, 1, Some("Second Light")),
        record_episode("00002", 1, 2, Some("Second Light")),
        record_episode("00003", 1, 3, Some("Third Light")),
    ];
    assert_eq!(
        ids(&place_on_episodes(
            &found,
            &title,
            &dvd_season(),
            Some(&dvd_bridge())
        )),
        [("00003", "episode-1-3")]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_one_season_record_whose_titles_land_in_two_seasons_places_nothing() {
    let title = series_title(MediaFacet::Anime);
    let mut episodes: Vec<_> = (1..=24)
        .map(|n| catalog_episode(1, n, Some(&format!("Bell of Hour {n}"))))
        .collect();
    episodes.push(catalog_episode(2, 2, Some("Spring Gate")));
    // Season 2 of the record: one name follows the community order into
    // official season 1, the other the literal reading into season 2.
    let found = [
        record_episode("00001", 2, 1, Some("Bell of Hour 13")),
        record_episode("00002", 2, 2, Some("Spring Gate")),
    ];
    assert!(place_on_episodes(&found, &title, &episodes, Some(&community_bridge())).is_empty());
    // Either alone is placed.
    assert_eq!(
        ids(&place_on_episodes(
            &found[1..],
            &title,
            &episodes,
            Some(&community_bridge())
        )),
        [("00002", "episode-2-2")]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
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

/// The merged suggestions of (disc title, episode) pairs of each source, on
/// a disc of titles "3", "1" and "2".
fn merged(
    disc_db: &[(&str, &str)],
    menu: &[(&str, &str)],
) -> Vec<(String, String, Vec<OpticalEpisodeSuggestionSource>)> {
    merge(
        ["3", "1", "2"].into_iter(),
        disc_db
            .iter()
            .map(|(title_id, episode_id)| OpticalEpisodeSuggestion {
                title_id: (*title_id).into(),
                episode_id: (*episode_id).into(),
                sources: vec![OpticalEpisodeSuggestionSource::TheDiscDb],
            })
            .collect(),
        menu.iter()
            .map(|(title_id, episode_id)| {
                let named = crate::optical::menu_match::MenuEpisode {
                    episode_id: (*episode_id).into(),
                    sources: vec![OpticalEpisodeSuggestionSource::MenuText],
                };
                ((*title_id).into(), named)
            })
            .collect(),
    )
    .into_iter()
    .map(|each| (each.title_id, each.episode_id, each.sources))
    .collect()
}

#[cfg_attr(unit_test_group = "8", test)]
fn both_sources_make_one_list_in_disc_order_that_says_which_each_rests_on() {
    use OpticalEpisodeSuggestionSource::{MenuText, TheDiscDb};
    assert_eq!(
        merged(&[("1", "a"), ("2", "b")], &[("2", "b"), ("3", "c")]),
        [
            ("3".into(), "c".into(), vec![MenuText]),
            ("1".into(), "a".into(), vec![TheDiscDb]),
            ("2".into(), "b".into(), vec![TheDiscDb, MenuText]),
        ]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn sources_that_disagree_suggest_nothing() {
    // On which episode a title is.
    assert!(merged(&[("1", "a")], &[("1", "b")]).is_empty());
    // On which title an episode is.
    assert!(merged(&[("1", "a")], &[("2", "a")]).is_empty());
    // A title dropped for the first reason still speaks for the second.
    assert!(merged(&[("1", "a")], &[("1", "b"), ("2", "a")]).is_empty());
}
