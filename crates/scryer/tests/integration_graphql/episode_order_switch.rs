//! A series moved between the aired and a disc order over a real store and a
//! real folder: its episode list follows, and every file stays where it is.

use super::*;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use scryer_application::{
    AppError, AppResult, BulkMetadataResult, EpisodeMetadata, MetadataGateway, MetadataSearchItem,
    MetadataSearchQuery, MovieMetadata, MultiMetadataSearchResult, RichMetadataSearchItem,
    SeasonMetadata, SeriesMetadata, SeriesTitleBulkResult, SeriesTitleRef,
};
use scryer_domain::{EpisodeOrderEntry, EpisodeOrderSet, ReleaseNumbering};

const SERIES: i64 = 95_001;
const OPENING: i64 = 950_011;
/// Aired as one double-length episode.
const FINALE: i64 = 950_012;
/// The finale's two parts, which only the disc order holds.
const PART_ONE: i64 = 950_021;
const PART_TWO: i64 = 950_022;

/// Aired after the finale and not listed in the disc order yet.
const LATEST: i64 = 950_014;

#[derive(Default)]
struct SplitFinaleGateway {
    running: bool,
}

fn unused<T>() -> AppResult<T> {
    Err(AppError::Repository("not used by this test".into()))
}

fn aired_episode(tvdb_id: i64, episode_number: i32) -> EpisodeMetadata {
    EpisodeMetadata {
        tvdb_id,
        tmdb_id: None,
        episode_number,
        name: format!("Aired {episode_number}"),
        aired: "2024-01-01".to_string(),
        runtime_minutes: 44,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    }
}

fn order(season_type: &str, episodes: &[(i64, i32)]) -> EpisodeOrderSet {
    EpisodeOrderSet {
        season_type: season_type.to_string(),
        entries: episodes
            .iter()
            .map(|(tvdb_id, episode_number)| EpisodeOrderEntry {
                tvdb_id: *tvdb_id,
                season_number: Some(1),
                episode_number: Some(*episode_number),
                name: format!("Disc {episode_number}"),
                aired: "2024-02-02".to_string(),
                runtime_minutes: Some(22),
                ..Default::default()
            })
            .collect(),
    }
}

#[async_trait::async_trait]
impl MetadataGateway for SplitFinaleGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        unused()
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<std::collections::HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        unused()
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        unused()
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        unused()
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        unused()
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        unused()
    }

    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        _language: &str,
        _include_episodes: bool,
        include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        let series = SeriesMetadata {
            primary_source: "tvdb".to_string(),
            tvdb_id: SERIES,
            name: "Tidal Ledger".to_string(),
            sort_name: "Tidal Ledger".to_string(),
            slug: "tidal-ledger".to_string(),
            year: Some(2024),
            content_status: "ended".to_string(),
            first_aired: "2024-01-01".to_string(),
            seasons: vec![SeasonMetadata {
                tvdb_id: 95_011,
                tmdb_id: None,
                number: 1,
                label: "Season 1".to_string(),
                episode_type: "official".to_string(),
                poster_url: None,
            }],
            episodes: [aired_episode(OPENING, 1), aired_episode(FINALE, 2)]
                .into_iter()
                .chain(self.running.then(|| aired_episode(LATEST, 4)))
                .collect(),
            episode_orders: if include_episode_orders {
                vec![
                    order("official", &[(OPENING, 1), (FINALE, 2)]),
                    order("dvd", &[(OPENING, 1), (PART_ONE, 2), (PART_TWO, 3)]),
                ]
            } else {
                Vec::new()
            },
            ..Default::default()
        };
        Ok(SeriesTitleBulkResult {
            by_ref_index: (0..refs.len())
                .map(|index| (index, series.clone()))
                .collect(),
            ..Default::default()
        })
    }
}

/// Episode number by TVDB id for every stored row; `None` for a row the order
/// has no place for.
async fn listed(ctx: &TestContext, title_id: &str) -> BTreeMap<i64, Option<String>> {
    ctx.shows
        .list_episodes_for_title(title_id)
        .await
        .expect("list episodes")
        .into_iter()
        .map(|episode| {
            (
                episode
                    .tvdb_id
                    .expect("episode has an id")
                    .parse()
                    .expect("numeric id"),
                episode.episode_number,
            )
        })
        .collect()
}

fn list(rows: &[(i64, Option<&str>)]) -> BTreeMap<i64, Option<String>> {
    rows.iter()
        .map(|(id, number)| (*id, number.map(str::to_string)))
        .collect()
}

/// Save the setting and wait for the hydration it starts to leave the list as
/// `expected`.
async fn set_numbering(
    ctx: &TestContext,
    actor: &User,
    title_id: &str,
    numbering: ReleaseNumbering,
    expected: &BTreeMap<i64, Option<String>>,
) {
    ctx.app
        .update_title_metadata(
            actor,
            title_id,
            None,
            None,
            Some(scryer_domain::TitleSettingsPatch {
                release_numbering: Some(Some(numbering)),
                ..Default::default()
            }),
        )
        .await
        .expect("save the release numbering");
    let followed = tokio::time::timeout(std::time::Duration::from_secs(60), async {
        while listed(ctx, title_id).await != *expected {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await;
    if followed.is_err() {
        let listed = listed(ctx, title_id).await;
        panic!("the episode list never followed {numbering:?}: {listed:?}, expected {expected:?}");
    }
}

/// The TVDB id of every episode each tracked file is linked to, by path, with
/// the file's row id and role.
async fn files(
    ctx: &TestContext,
    title_id: &str,
) -> BTreeMap<PathBuf, Vec<(i64, String, scryer_application::MediaFileRole)>> {
    let ids = ctx
        .shows
        .list_episodes_for_title(title_id)
        .await
        .expect("list episodes")
        .into_iter()
        .filter_map(|episode| Some((episode.id, episode.tvdb_id?.parse::<i64>().ok()?)))
        .collect::<BTreeMap<_, _>>();
    let mut files = BTreeMap::<PathBuf, Vec<_>>::new();
    for file in ctx
        .media_files
        .list_media_files_for_title(title_id)
        .await
        .expect("list media files")
    {
        let episode = file.episode_id.as_deref().expect("file keeps its episode");
        files
            .entry(PathBuf::from(&file.file_path))
            .or_default()
            .push((ids[episode], file.id, file.role));
    }
    files
}

fn linked_ids(
    files: &BTreeMap<PathBuf, Vec<(i64, String, scryer_application::MediaFileRole)>>,
) -> Vec<(String, i64)> {
    files
        .iter()
        .flat_map(|(path, links)| {
            links.iter().map(|(episode, _, _)| {
                (
                    path.file_name()
                        .expect("file name")
                        .to_string_lossy()
                        .into_owned(),
                    *episode,
                )
            })
        })
        .collect()
}

fn write(folder: &Path, name: &str) -> PathBuf {
    let path = folder.join(name);
    std::fs::write(&path, name.as_bytes()).expect("write episode file");
    path
}

struct Series {
    ctx: TestContext,
    actor: User,
    title: Title,
    folder: PathBuf,
    _media_root: tempfile::TempDir,
}

async fn series(gateway: SplitFinaleGateway) -> Series {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx
        .app
        .with_test_overrides(|builder| builder.with_metadata_gateway(std::sync::Arc::new(gateway)));
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Series, media_root.path()).await;
    let title = create_catalog_title(
        &ctx,
        "Tidal Ledger",
        MediaFacet::Series,
        vec![ExternalId::new("tvdb".to_string(), SERIES.to_string())],
        vec![],
        true,
    )
    .await;
    let folder = media_root.path().join("Tidal Ledger");
    std::fs::create_dir_all(&folder).expect("create title dir");
    set_title_folder_path(&ctx, &title.id, &folder).await;
    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    Series {
        ctx,
        actor,
        title,
        folder,
        _media_root: media_root,
    }
}

async fn monitored(ctx: &TestContext, title_id: &str) -> BTreeSet<i64> {
    ctx.shows
        .list_episodes_for_title(title_id)
        .await
        .expect("list episodes")
        .into_iter()
        .filter(|episode| episode.monitored)
        .filter_map(|episode| episode.tvdb_id?.parse().ok())
        .collect()
}

/// The episode numbers the Missing view lists, which is what gets searched.
async fn missing(ctx: &TestContext, actor: &User) -> Vec<Option<String>> {
    ctx.app
        .list_wanted_scope_views(
            actor,
            scryer_application::WantedKind::Missing,
            None,
            Vec::new(),
            None,
            Default::default(),
            50,
            0,
            scryer_application::ExplanationRead::Read,
        )
        .await
        .expect("list what is missing")
        .0
        .into_iter()
        .map(|view| view.episode_number)
        .collect()
}

#[tokio::test]
async fn switching_the_episode_order_back_and_forth_keeps_every_file() {
    const OPENING_FILE: &str = "Tidal Ledger - S01E01.mkv";
    const FINALE_FILE: &str = "Tidal Ledger - S01E02.mkv";
    const PART_TWO_FILE: &str = "Tidal Ledger - S01E03.mkv";

    let Series {
        ctx,
        actor,
        title,
        folder,
        _media_root,
    } = series(SplitFinaleGateway::default()).await;

    // The series has no alternate order, so that pin lists the aired one.
    let aired = list(&[(OPENING, Some("1")), (FINALE, Some("2"))]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Alternate, &aired).await;
    write(&folder, OPENING_FILE);
    write(&folder, FINALE_FILE);
    ctx.app
        .scan_title_library(&actor, &title.id)
        .await
        .expect("scan the aired files");
    let before = files(&ctx, &title.id).await;
    assert_eq!(
        linked_ids(&before),
        [
            (OPENING_FILE.to_string(), OPENING),
            (FINALE_FILE.to_string(), FINALE)
        ]
    );

    // The disc order lists both parts. The aired finale's file stays with it
    // and not with the short part that now has its number.
    let disc = list(&[
        (OPENING, Some("1")),
        (FINALE, None),
        (PART_ONE, Some("2")),
        (PART_TWO, Some("3")),
    ]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Dvd, &disc).await;
    assert_eq!(files(&ctx, &title.id).await, before);

    // A file numbered to the episode only this order holds is matched to it,
    // and the scan leaves the finale's file alone.
    write(&folder, PART_TWO_FILE);
    ctx.app
        .scan_title_library(&actor, &title.id)
        .await
        .expect("scan the disc file");
    let on_disc_order = files(&ctx, &title.id).await;
    assert_eq!(
        linked_ids(&on_disc_order),
        [
            (OPENING_FILE.to_string(), OPENING),
            (FINALE_FILE.to_string(), FINALE),
            (PART_TWO_FILE.to_string(), PART_TWO)
        ]
    );

    // Renaming leaves a file whose episode has no number under its name.
    let plan = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Series)
        .await
        .expect("preview a rename");
    let finale = plan
        .items
        .iter()
        .find(|item| item.current_path.ends_with(FINALE_FILE))
        .expect("the finale's file is listed");
    assert_eq!(
        finale.reason_code.to_string(),
        "RENAME_EPISODE_OUTSIDE_ORDER"
    );

    // Back to the aired order: the finale has its number again, the part with
    // a file is kept and the one without is gone.
    let aired_again = list(&[(OPENING, Some("1")), (FINALE, Some("2")), (PART_TWO, None)]);
    set_numbering(
        &ctx,
        &actor,
        &title.id,
        ReleaseNumbering::Official,
        &aired_again,
    )
    .await;
    assert_eq!(files(&ctx, &title.id).await, on_disc_order);

    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Dvd, &disc).await;
    assert_eq!(files(&ctx, &title.id).await, on_disc_order);
    for name in [OPENING_FILE, FINALE_FILE, PART_TWO_FILE] {
        assert_eq!(
            std::fs::read(folder.join(name)).expect("file is still there"),
            name.as_bytes()
        );
    }
}

#[tokio::test]
async fn a_complete_library_wants_nothing_after_its_order_changes() {
    let Series {
        ctx,
        actor,
        title,
        folder,
        _media_root,
    } = series(SplitFinaleGateway::default()).await;
    let aired = list(&[(OPENING, Some("1")), (FINALE, Some("2"))]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Alternate, &aired).await;
    write(&folder, "Tidal Ledger - S01E01.mkv");
    write(&folder, "Tidal Ledger - S01E02.mkv");
    ctx.app
        .scan_title_library(&actor, &title.id)
        .await
        .expect("scan the aired files");
    assert!(missing(&ctx, &actor).await.is_empty());

    let disc = list(&[
        (OPENING, Some("1")),
        (FINALE, None),
        (PART_ONE, Some("2")),
        (PART_TWO, Some("3")),
    ]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Dvd, &disc).await;
    assert_eq!(
        monitored(&ctx, &title.id).await,
        BTreeSet::from([OPENING, FINALE]),
        "the parts of an owned finale are not asked for"
    );
    let finale = ctx
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes")
        .into_iter()
        .find(|row| row.tvdb_id == Some(FINALE.to_string()))
        .expect("the finale keeps its row");
    let refused = ctx
        .app
        .start_acquisition_search_job(
            &actor,
            scryer_application::AcquisitionSearchRequest {
                wanted_item_id: Some(format!("episode:{}", finale.id)),
                ..Default::default()
            },
        )
        .await
        .expect_err("an episode without a number is not searched");
    assert_eq!(
        refused.reason(),
        Some(scryer_application::CatalogReason::EpisodeMissingEpisodeNumber.code())
    );
    assert!(missing(&ctx, &actor).await.is_empty());

    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Auto, &aired).await;
    assert_eq!(
        monitored(&ctx, &title.id).await,
        BTreeSet::from([OPENING, FINALE])
    );
    assert!(missing(&ctx, &actor).await.is_empty());
}

#[tokio::test]
async fn a_complete_disc_library_wants_nothing_back_on_the_aired_order() {
    const PART_ONE_FILE: &str = "Tidal Ledger - S01E02.mkv";
    const PART_TWO_FILE: &str = "Tidal Ledger - S01E03.mkv";

    let Series {
        ctx,
        actor,
        title,
        folder,
        _media_root,
    } = series(SplitFinaleGateway::default()).await;
    let disc = list(&[
        (OPENING, Some("1")),
        (PART_ONE, Some("2")),
        (PART_TWO, Some("3")),
    ]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Dvd, &disc).await;
    assert_eq!(
        missing(&ctx, &actor).await.len(),
        3,
        "without files every episode is wanted as usual"
    );
    write(&folder, "Tidal Ledger - S01E01.mkv");
    write(&folder, PART_ONE_FILE);
    write(&folder, PART_TWO_FILE);
    ctx.app
        .scan_title_library(&actor, &title.id)
        .await
        .expect("scan the disc files");
    let on_disc_order = files(&ctx, &title.id).await;
    assert!(missing(&ctx, &actor).await.is_empty());

    let aired = list(&[
        (OPENING, Some("1")),
        (FINALE, Some("2")),
        (PART_ONE, None),
        (PART_TWO, None),
    ]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Auto, &aired).await;
    assert!(!monitored(&ctx, &title.id).await.contains(&FINALE));
    assert!(missing(&ctx, &actor).await.is_empty());

    // The file still carries the part's disc number, which is the finale's
    // number now. Even with other bytes in it, a scan leaves it with the part.
    std::fs::write(folder.join(PART_ONE_FILE), b"another copy of the same part")
        .expect("replace the file's bytes");
    ctx.app
        .scan_title_library(&actor, &title.id)
        .await
        .expect("scan after the order changed back");
    assert_eq!(
        linked_ids(&files(&ctx, &title.id).await),
        linked_ids(&on_disc_order)
    );
}

#[tokio::test]
async fn a_running_season_keeps_what_the_disc_order_does_not_list() {
    let Series {
        ctx,
        actor,
        title,
        folder: _,
        _media_root,
    } = series(SplitFinaleGateway { running: true }).await;
    let aired = list(&[
        (OPENING, Some("1")),
        (FINALE, Some("2")),
        (LATEST, Some("4")),
    ]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Alternate, &aired).await;
    let rows = ctx
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    let row_id = |tvdb_id: i64| {
        rows.iter()
            .find(|row| row.tvdb_id == Some(tvdb_id.to_string()))
            .expect("the episode has a row")
            .id
            .clone()
    };
    ctx.app
        .set_episode_monitored(&actor, &row_id(LATEST), false)
        .await
        .expect("unmonitor the latest episode");
    let held = hold_release(&ctx, &title.id, &row_id(FINALE)).await;

    let disc = list(&[
        (OPENING, Some("1")),
        (PART_ONE, Some("2")),
        (PART_TWO, Some("3")),
        (LATEST, Some("4")),
    ]);
    set_numbering(&ctx, &actor, &title.id, ReleaseNumbering::Dvd, &disc).await;
    let latest = ctx
        .shows
        .get_episode_by_id(&row_id(LATEST))
        .await
        .expect("read the episode")
        .expect("the row is the same one");
    assert!(!latest.monitored, "and keeps its monitoring choice");

    let held = ctx
        .library_state
        .pending_releases
        .get_pending_release(&held)
        .await
        .expect("read the held release")
        .expect("the held release stays on record");
    assert_eq!(
        held.status,
        scryer_application::PendingReleaseStatus::Expired,
        "a release held for the removed finale no longer waits"
    );
}

/// A release held for `episode_id`, by the held release's id.
async fn hold_release(ctx: &TestContext, title_id: &str, episode_id: &str) -> String {
    let now = chrono::Utc::now();
    let wanted = scryer_application::AcquisitionScopeState {
        id: scryer_domain::Id::new().0,
        title_id: title_id.to_string(),
        title_name: None,
        title_slug: None,
        title_facet: Some("series".to_string()),
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: Some(episode_id.to_string()),
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "episode".to_string(),
        last_search_at: None,
        status: scryer_application::AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.to_rfc3339(),
        updated_at: now.to_rfc3339(),
    };
    let wanted_item_id = ctx
        .library_state
        .wanted
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed the wanted item");
    ctx.library_state
        .pending_releases
        .insert_pending_release(&scryer_application::PendingRelease {
            http_release: None,
            id: scryer_domain::Id::new().0,
            wanted_item_id,
            title_id: title_id.to_string(),
            release_title: "Tidal.Ledger.S01E02.1080p.WEB-DL".to_string(),
            release_url: Some("https://example.com/nzb/1".to_string()),
            source_kind: Some(scryer_application::DownloadSourceKind::NzbUrl),
            release_size_bytes: Some(1_500_000_000),
            release_score: 10,
            scoring_log_json: None,
            indexer_source: None,
            indexer_id: None,
            release_guid: Some("guid-1".to_string()),
            added_at: now.to_rfc3339(),
            last_observed_at: now.to_rfc3339(),
            delay_until: (now + chrono::Duration::days(1)).to_rfc3339(),
            status: scryer_application::PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: String::new(),
            coverage_identity: String::new(),
            role: scryer_application::PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("hold a release")
}
