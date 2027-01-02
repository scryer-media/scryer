//! One film tracked twice, as a series movie and as a movie title, sharing one
//! file through a hard link. These tests run against real directories so the
//! assertions are about names, inodes and bytes on disk.
#![cfg(unix)]

use super::*;
use crate::{FilmFileLink, FilmFileLinkState};
use std::os::unix::fs::MetadataExt;

const FILM_TMDB_ID: &str = "940001";

struct PairFixture {
    app: AppUseCase,
    user: User,
    _root: tempfile::TempDir,
    series: Title,
    movie: Title,
    link: scryer_domain::SeriesMovieLink,
    series_folder: PathBuf,
    movie_folder: PathBuf,
}

async fn register_root(app: &AppUseCase, facet: MediaFacet, root: &Path) {
    let library = app
        .services
        .catalog
        .libraries
        .default_for_facet(facet)
        .await
        .expect("library lookup")
        .expect("fixture library exists");
    app.services
        .catalog
        .libraries
        .update(
            &library.id,
            library.name.clone(),
            library.slug.clone(),
            vec![LibraryRootDraft {
                id: None,
                path: root.to_string_lossy().into_owned(),
                is_default: true,
            }],
        )
        .await
        .expect("register the fixture root");
}

impl PairFixture {
    /// A series with a series movie and a movie title naming the same film
    /// through TMDB, both libraries on one volume, neither holding a file.
    async fn new() -> Self {
        Self::with_movie_tmdb_id(FILM_TMDB_ID).await
    }

    async fn with_movie_tmdb_id(movie_tmdb_id: &str) -> Self {
        let (base, user) = bootstrap_with_cleanup_tracking(
            Arc::new(StubDownloadClient::default()),
            Arc::new(TrackingDownloadSubmissionRepo::default()),
            Arc::new(TrackingPendingReleaseRepo::default()),
        );
        let media_files = Arc::new(MockMediaFileRepo::default());
        let app = base.with_test_overrides(|services| services.with_media_files(media_files));
        // A delete reloads the actor's grants, so the administrator's are
        // stored as well as carried.
        set_test_app_permissions(&app, &user.id, user.authorization.app)
            .await
            .expect("store the administrator's permissions");

        let root = tempfile::tempdir().expect("fixture root");
        let movie_root = root.path().join("movies");
        let series_root = root.path().join("series");
        std::fs::create_dir_all(&movie_root).expect("create the movie root");
        std::fs::create_dir_all(&series_root).expect("create the series root");
        register_root(&app, MediaFacet::Movie, &movie_root).await;
        register_root(&app, MediaFacet::Series, &series_root).await;

        let movie = app
            .add_title(
                &user,
                NewTitle {
                    name: "Quillwater Crossing".to_string(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    year: Some(2021),
                    external_ids: vec![ExternalId::new("tmdb", movie_tmdb_id)],
                    ..Default::default()
                },
            )
            .await
            .expect("create the movie title");
        let series = app
            .add_title(
                &user,
                NewTitle {
                    name: "Quillwater Harbour".to_string(),
                    facet: MediaFacet::Series,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create the series title");

        let movie_folder = movie_root.join("Quillwater Crossing (2021)");
        let series_folder = series_root.join("Quillwater Harbour");
        for (title, folder) in [(&movie, &movie_folder), (&series, &series_folder)] {
            std::fs::create_dir_all(folder).expect("create the title folder");
            app.services
                .catalog
                .titles
                .set_folder_path(&title.id, &folder.to_string_lossy())
                .await
                .expect("set the title folder");
        }

        let mut link =
            test_series_movie_link(&series.id, "Quillwater Crossing", Some(2021), None, None);
        link.movie.tmdb_id = Some(FILM_TMDB_ID.to_string());
        let link = app
            .services
            .catalog
            .shows
            .upsert_series_movie_link(link)
            .await
            .expect("create the series movie");

        let movie = title_by_id(&app, &movie.id).await;
        let series = title_by_id(&app, &series.id).await;
        Self {
            app,
            user,
            _root: root,
            series,
            movie,
            link,
            series_folder,
            movie_folder,
        }
    }

    /// Write a film file under `folder` and catalog it as the film's file on
    /// one side of the pair.
    async fn seed_film(
        &self,
        series_side: bool,
        relative: &str,
        content: &[u8],
        quality: &str,
    ) -> (String, PathBuf) {
        let folder = if series_side {
            &self.series_folder
        } else {
            &self.movie_folder
        };
        let path = folder.join(relative);
        std::fs::create_dir_all(path.parent().expect("film parent")).expect("create parent");
        std::fs::write(&path, content).expect("write the film");
        let id = self.catalog_film(series_side, &path, quality).await;
        (id, path)
    }

    async fn catalog_film(&self, series_side: bool, path: &Path, quality: &str) -> String {
        let title = if series_side {
            &self.series
        } else {
            &self.movie
        };
        let size = std::fs::metadata(path).expect("film metadata").len() as i64;
        let id = self
            .app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().into_owned(),
                size_bytes: size,
                role: MediaFileRole::Primary,
                quality_label: Some(quality.to_string()),
                resolution: Some(quality.to_string()),
                ..Default::default()
            })
            .await
            .expect("catalog the film");
        if series_side {
            self.app
                .services
                .library
                .media_files
                .link_file_to_series_movie(&id, &self.link.id)
                .await
                .expect("attach the film to the series movie");
        }
        id
    }

    async fn files(&self, title: &Title) -> Vec<TitleMediaFile> {
        self.app
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files")
    }

    async fn record(&self) -> Option<FilmFileLink> {
        self.app
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&[self.series.id.clone(), self.movie.id.clone()])
            .await
            .expect("list film links")
            .into_iter()
            .find(|record| record.series_movie_link_id == self.link.id)
    }

    async fn record_linked(&self) {
        self.app
            .services
            .catalog
            .shows
            .set_film_file_link(&FilmFileLink {
                series_movie_link_id: self.link.id.clone(),
                series_title_id: self.series.id.clone(),
                movie_title_id: self.movie.id.clone(),
                state: FilmFileLinkState::Linked,
                reason: None,
                linked_at: Some(Utc::now().to_rfc3339()),
            })
            .await
            .expect("record the pair");
    }

    async fn link(&self) -> AppResult<FilmFileLink> {
        self.app
            .link_same_film_files(&self.user, &self.link.id, &self.movie.id)
            .await
    }

    async fn turn_off(&self, facet: &MediaFacet) {
        self.app
            .services
            .config
            .settings
            .upsert_setting_json(
                crate::SETTINGS_SCOPE_SYSTEM,
                crate::DISABLED_FACETS_KEY,
                None,
                serde_json::to_string(&vec![facet.as_str()]).expect("serialize facets"),
                "test",
                None,
            )
            .await
            .expect("turn the facet off");
    }
}

async fn title_by_id(app: &AppUseCase, id: &str) -> Title {
    app.services
        .catalog
        .titles
        .get_by_id(id)
        .await
        .expect("load title")
        .expect("title exists")
}

fn inode(path: &str) -> u64 {
    std::fs::metadata(path).expect("stat the name").ino()
}

fn refusal_code(error: &AppError) -> Option<&str> {
    error.validation_reason()
}

#[tokio::test]
async fn linking_hard_links_the_film_into_the_title_without_it() {
    let fixture = PairFixture::new().await;
    let (series_file_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;

    let record = fixture.link().await.expect("the pair links");
    assert_eq!(record.state, FilmFileLinkState::Linked);

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    let movie_path = &movie_files[0].file_path;
    assert!(
        Path::new(movie_path).starts_with(&fixture.movie_folder),
        "{movie_path}"
    );
    assert_eq!(
        inode(movie_path),
        inode(&series_path.to_string_lossy()),
        "the movie's name is a hard link to the series movie's file"
    );
    let series_files = fixture.files(&fixture.series).await;
    assert_eq!(series_files.len(), 1);
    assert_eq!(series_files[0].id, series_file_id);
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

#[tokio::test]
async fn linking_content_the_empty_title_marked_bad_places_nothing_and_records_no_pair() {
    let mut fixture = PairFixture::new().await;
    let (series_file_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"film the movie title refuses",
            "1080p",
        )
        .await;
    let proof = crate::fs_integrity::recorded_content_proof_async(&series_path)
        .await
        .expect("sample the film");
    let blocklist = Arc::new(MockBlocklistRepo::default());
    blocklist.entries.lock().await.push(BlocklistEntry {
        id: "movie-bad-film".to_string(),
        title_id: fixture.movie.id.clone(),
        release_name: String::new(),
        normalized_release_name: String::new(),
        indexer_id: String::new(),
        info_hash: None,
        reason: Some("corrupted".to_string()),
        created_at: chrono::Utc::now().to_rfc3339(),
        content: Some(crate::media_issues::content_identity(&proof)),
    });
    fixture.app = fixture
        .app
        .with_test_overrides(|services| services.with_blocklist_repo(blocklist.clone()));

    let error = fixture.link().await.expect_err("the link is refused");

    assert_eq!(
        refusal_code(&error),
        Some(crate::MediaReason::ImportMatchesBadFile.code())
    );
    assert!(fixture.files(&fixture.movie).await.is_empty());
    let entries = std::fs::read_dir(&fixture.movie_folder)
        .expect("list the movie folder")
        .count();
    assert_eq!(entries, 0, "nothing was placed in the movie title's folder");
    assert!(fixture.record().await.is_none(), "no pair is recorded");
    let series_files = fixture.files(&fixture.series).await;
    assert_eq!(
        series_files.iter().map(|f| &f.id).collect::<Vec<_>>(),
        vec![&series_file_id]
    );
    assert_eq!(
        std::fs::read(&series_path).expect("read"),
        b"film the movie title refuses"
    );
}

#[tokio::test]
async fn linking_with_neither_title_holding_the_film_records_the_pair_only() {
    let fixture = PairFixture::new().await;
    let record = fixture.link().await.expect("the pair is recorded");
    assert_eq!(record.state, FilmFileLinkState::Linked);
    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert!(fixture.files(&fixture.series).await.is_empty());
}

#[tokio::test]
async fn linking_two_different_files_is_refused_and_keeps_both() {
    let fixture = PairFixture::new().await;
    let (_, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"series copy",
            "1080p",
        )
        .await;
    let (_, movie_path) = fixture
        .seed_film(false, "Quillwater.Crossing.mkv", b"movie copy", "1080p")
        .await;

    let error = fixture.link().await.expect_err("two files are refused");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::BothSidesHaveFiles)
    );
    assert_eq!(std::fs::read(&series_path).expect("read"), b"series copy");
    assert_eq!(std::fs::read(&movie_path).expect("read"), b"movie copy");
    assert_ne!(
        inode(&series_path.to_string_lossy()),
        inode(&movie_path.to_string_lossy())
    );
    assert!(fixture.record().await.is_none());
}

#[tokio::test]
async fn linking_two_names_of_one_file_records_the_pair_and_touches_neither() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    let movie_path = fixture.movie_folder.join("Quillwater.Crossing.mkv");
    std::fs::hard_link(&series_path, &movie_path).expect("link the movie's name");
    let movie_id = fixture.catalog_film(false, &movie_path, "1080p").await;

    let record = fixture.link().await.expect("the pair is recorded");
    assert_eq!(record.state, FilmFileLinkState::Linked);
    let series_files = fixture.files(&fixture.series).await;
    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(
        series_files.iter().map(|f| &f.id).collect::<Vec<_>>(),
        vec![&series_id]
    );
    assert_eq!(
        movie_files.iter().map(|f| &f.id).collect::<Vec<_>>(),
        vec![&movie_id]
    );
    assert_eq!(
        inode(&series_path.to_string_lossy()),
        inode(&movie_path.to_string_lossy())
    );
}

#[tokio::test]
async fn linking_a_different_film_is_refused() {
    let fixture = PairFixture::with_movie_tmdb_id("940002").await;
    let (_, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    let error = fixture.link().await.expect_err("another film is refused");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::NotSameFilm)
    );
    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert!(series_path.exists());
    assert!(fixture.record().await.is_none());
}

#[tokio::test]
async fn an_occupied_destination_refuses_the_link_and_keeps_what_is_there() {
    let fixture = PairFixture::new().await;
    let (_, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    // An untracked file already holds the name the link would take.
    let squatter = fixture.movie_folder.join("Quillwater.Crossing.mkv");
    std::fs::write(&squatter, b"someone else's bytes").expect("write the squatter");

    let error = fixture.link().await.expect_err("the name is taken");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::DestinationOccupied)
    );
    assert_eq!(
        std::fs::read(&squatter).expect("read"),
        b"someone else's bytes"
    );
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert!(fixture.record().await.is_none());
}

#[tokio::test]
async fn linking_while_either_facet_is_off_is_refused() {
    let fixture = PairFixture::new().await;
    fixture.turn_off(&MediaFacet::Movie).await;
    let error = fixture.link().await.expect_err("a frozen facet is refused");
    assert_eq!(
        refusal_code(&error),
        Some(crate::SettingsReason::FacetDisabled.code())
    );
    assert!(fixture.record().await.is_none());
}

#[tokio::test]
async fn a_follow_links_the_film_into_the_paired_title_that_has_none() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_eq!(
        inode(&movie_files[0].file_path),
        inode(&series_path.to_string_lossy())
    );
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

#[tokio::test]
async fn a_follow_of_a_held_row_links_the_film_as_a_follow_by_id_does() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    let held = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&series_id)
        .await
        .expect("read the placed row")
        .expect("the placed row exists");

    crate::import_workflow::film_link::follow_placed_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &held,
    )
    .await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_eq!(
        inode(&movie_files[0].file_path),
        inode(&series_path.to_string_lossy())
    );
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

/// The pairs of many records, read together, are the pairs each record
/// reads on its own, in the records' order; a record whose series movie is
/// gone fails as it does on its own.
#[tokio::test]
async fn the_pairs_of_many_records_match_the_pair_of_each() {
    use crate::import_workflow::film_link::{FilmPair, load_film_pair, load_film_pairs};
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let linked = fixture.record().await.expect("the pair is recorded");
    let gone = FilmFileLink {
        series_movie_link_id: "qw-missing-series-movie".to_string(),
        ..linked.clone()
    };
    let records = [&linked, &gone, &linked];

    fn shape(pair: &AppResult<FilmPair>) -> String {
        match pair {
            Ok(pair) => format!(
                "{} {} {} {}",
                pair.link.id, pair.link.series_title_id, pair.series.id, pair.movie.id
            ),
            Err(error) => format!("{error:?}"),
        }
    }
    let batched = load_film_pairs(&fixture.app, &records).await;
    assert_eq!(batched.len(), records.len());
    for (record, pair) in records.iter().zip(&batched) {
        let own = load_film_pair(
            &fixture.app,
            &record.series_movie_link_id,
            &record.movie_title_id,
        )
        .await;
        assert_eq!(shape(pair), shape(&own));
    }
    assert!(batched[0].is_ok() && batched[1].is_err() && batched[2].is_ok());
}

/// The pair a file belongs to, read the way the follow read it before it
/// skipped files that cannot be a film's file: every link of the title.
async fn pair_from_every_link(
    fixture: &PairFixture,
    title: &Title,
    file: &TitleMediaFile,
) -> Option<(String, crate::import_workflow::film_link::FilmSide)> {
    use crate::import_workflow::film_link::{FilmSide, is_film_file};
    if !file.role.is_primary() {
        return None;
    }
    let records = fixture
        .app
        .services
        .catalog
        .shows
        .list_film_file_links_for_titles(std::slice::from_ref(&title.id))
        .await
        .expect("list film links");
    records.into_iter().find_map(|record| {
        if record.state != FilmFileLinkState::Linked {
            return None;
        }
        if record.series_title_id == title.id
            && is_film_file(FilmSide::Series, &record.series_movie_link_id, file)
        {
            return Some((record.series_movie_link_id, FilmSide::Series));
        }
        if record.movie_title_id == title.id
            && title.facet == MediaFacet::Movie
            && is_film_file(FilmSide::Movie, &record.series_movie_link_id, file)
        {
            return Some((record.series_movie_link_id, FilmSide::Movie));
        }
        None
    })
}

#[tokio::test]
async fn the_pair_of_a_file_matches_a_read_of_every_link_for_every_kind_of_file() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"series film",
            "1080p",
        )
        .await;
    fixture
        .seed_film(false, "Quillwater.Crossing.mkv", b"movie film", "1080p")
        .await;
    // An ordinary episode file of the series, and a movie extra: neither can
    // be the film's file.
    let episode_path = fixture
        .series_folder
        .join("Season 01/Quillwater.S01E01.mkv");
    std::fs::create_dir_all(episode_path.parent().expect("episode parent")).expect("mkdir");
    std::fs::write(&episode_path, b"episode").expect("write the episode");
    fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: fixture.series.id.clone(),
            file_path: episode_path.to_string_lossy().into_owned(),
            size_bytes: 7,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("catalog the episode");
    let extra_path = fixture.movie_folder.join("Quillwater.Crossing.trailer.mkv");
    std::fs::write(&extra_path, b"trailer").expect("write the extra");
    fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: fixture.movie.id.clone(),
            file_path: extra_path.to_string_lossy().into_owned(),
            size_bytes: 7,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("catalog the extra");

    let mut compared = 0;
    let mut paired = 0;
    for title in [&fixture.series, &fixture.movie] {
        for file in fixture.files(title).await {
            let expected = pair_from_every_link(&fixture, title, &file).await;
            let actual =
                crate::import_workflow::film_link::linked_pair_for_file(&fixture.app, title, &file)
                    .await
                    .expect("read the pair")
                    .map(|(record, side)| (record.series_movie_link_id, side));
            assert_eq!(actual, expected, "{}", file.file_path);
            compared += 1;
            paired += usize::from(actual.is_some());
        }
    }
    assert_eq!(compared, 4, "every kind of file was compared");
    assert_eq!(paired, 2, "both film files belong to the pair");
}

#[tokio::test]
async fn a_follow_the_paired_profile_declines_marks_the_pair_broken_and_keeps_its_file() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (movie_id, movie_path) = fixture
        .seed_film(
            false,
            "Quillwater.Crossing.1080p.mkv",
            b"better movie copy",
            "1080p",
        )
        .await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.720p.mkv",
            b"lesser copy",
            "720p",
        )
        .await;

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(
        movie_files.iter().map(|f| &f.id).collect::<Vec<_>>(),
        vec![&movie_id]
    );
    assert_eq!(
        std::fs::read(&movie_path).expect("read"),
        b"better movie copy"
    );
    assert_eq!(std::fs::read(&series_path).expect("read"), b"lesser copy");
    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::OtherSideDeclined)
    );
}

#[tokio::test]
async fn a_follow_into_a_frozen_facet_marks_the_pair_broken_and_places_nothing() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, _) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    fixture.turn_off(&MediaFacet::Movie).await;

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    assert!(fixture.files(&fixture.movie).await.is_empty());
    let entries = std::fs::read_dir(&fixture.movie_folder)
        .expect("list the movie folder")
        .count();
    assert_eq!(
        entries, 0,
        "nothing was placed in the frozen title's folder"
    );
    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::FacetDisabled)
    );
}

#[tokio::test]
async fn a_follow_of_content_the_paired_title_marked_bad_places_nothing_and_breaks_the_pair() {
    let mut fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"film the movie title refuses",
            "1080p",
        )
        .await;
    let proof = crate::fs_integrity::recorded_content_proof_async(&series_path)
        .await
        .expect("sample the film");
    let blocklist = Arc::new(MockBlocklistRepo::default());
    blocklist.entries.lock().await.push(BlocklistEntry {
        id: "movie-bad-film".to_string(),
        title_id: fixture.movie.id.clone(),
        release_name: String::new(),
        normalized_release_name: String::new(),
        indexer_id: String::new(),
        info_hash: None,
        reason: Some("corrupted".to_string()),
        created_at: chrono::Utc::now().to_rfc3339(),
        content: Some(crate::media_issues::content_identity(&proof)),
    });
    fixture.app = fixture
        .app
        .with_test_overrides(|services| services.with_blocklist_repo(blocklist.clone()));

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    assert!(fixture.files(&fixture.movie).await.is_empty());
    let entries = std::fs::read_dir(&fixture.movie_folder)
        .expect("list the movie folder")
        .count();
    assert_eq!(entries, 0, "nothing was placed in the movie title's folder");
    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record.reason.as_deref(),
        Some(crate::MediaReason::ImportMatchesBadFile.code())
    );
}

#[tokio::test]
async fn a_follow_the_paired_profile_takes_replaces_its_file_with_a_link() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (old_movie_id, old_movie_path) = fixture
        .seed_film(
            false,
            "Quillwater.Crossing.720p.mkv",
            b"old movie copy",
            "720p",
        )
        .await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.1080p.mkv",
            b"better copy",
            "1080p",
        )
        .await;

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_ne!(movie_files[0].id, old_movie_id);
    assert_eq!(
        inode(&movie_files[0].file_path),
        inode(&series_path.to_string_lossy())
    );
    // The link takes the old name (same extension), and the old copy's bytes
    // left the movie folder through the upgrade finalization.
    assert_eq!(
        std::fs::read(&old_movie_path).expect("the old name holds the link"),
        b"better copy"
    );
    let old_copy_left = std::fs::read_dir(&fixture.movie_folder)
        .expect("list the movie folder")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .all(|entry| std::fs::read(entry.path()).expect("read") != b"old movie copy");
    assert!(old_copy_left, "the old copy is gone from the movie folder");
    assert_eq!(std::fs::read(&series_path).expect("read"), b"better copy");
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

/// A movie title matched to another film after it was paired keeps its pair
/// record. A follow then carries nothing across and the pair stops following.
#[tokio::test]
async fn a_follow_of_a_pair_that_no_longer_names_one_film_places_nothing_and_breaks_the_pair() {
    let fixture = PairFixture::with_movie_tmdb_id("940002").await;
    fixture.record_linked().await;
    let (old_movie_id, old_movie_path) = fixture
        .seed_film(
            false,
            "Quillwater.Crossing.720p.mkv",
            b"the other film",
            "720p",
        )
        .await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.1080p.mkv",
            b"better copy",
            "1080p",
        )
        .await;

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_eq!(movie_files[0].id, old_movie_id);
    assert_eq!(
        std::fs::read(&old_movie_path).expect("the movie keeps its file"),
        b"the other film"
    );
    assert_eq!(std::fs::read(&series_path).expect("read"), b"better copy");
    let record = fixture.record().await.expect("the pair is recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::NotSameFilm)
    );
}

/// A linked pair whose film sits in the series movie and is hard linked into
/// the movie title: (series file id, series path, movie file id, movie path).
async fn linked_pair(fixture: &PairFixture) -> (String, PathBuf, String, PathBuf) {
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    fixture.link().await.expect("the pair links");
    let movie_file = fixture
        .files(&fixture.movie)
        .await
        .into_iter()
        .next()
        .expect("the movie holds a name");
    let movie_path = PathBuf::from(&movie_file.file_path);
    (series_id, series_path, movie_file.id, movie_path)
}

impl PairFixture {
    async fn title_fingerprint(&self, title: &Title) -> String {
        self.app
            .preview_delete_title_files(&self.user, &title.id)
            .await
            .expect("preview the title delete")
            .fingerprint
    }

    async fn file_fingerprint(&self, file_id: &str) -> String {
        self.app
            .preview_delete_media_file(&self.user, file_id)
            .await
            .expect("preview the file delete")
            .fingerprint
    }

    async fn delete_title(
        &self,
        actor: &User,
        title: &Title,
        linked: Option<crate::LinkedFilmDelete>,
    ) -> AppResult<()> {
        let fingerprint = self.title_fingerprint(title).await;
        self.app
            .delete_title_with_linked_film(
                actor,
                &title.id,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: fingerprint,
                    typed_confirmation: None,
                }),
                linked,
            )
            .await
    }

    async fn delete_file(
        &self,
        file_id: &str,
        linked: Option<crate::LinkedFilmDelete>,
    ) -> AppResult<()> {
        let fingerprint = self.file_fingerprint(file_id).await;
        self.app
            .delete_media_file_with_linked_film(
                &self.user,
                file_id,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: fingerprint,
                    typed_confirmation: None,
                }),
                linked,
                None,
            )
            .await
            .map(|_| ())
    }

    async fn title_exists(&self, title: &Title) -> bool {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await
            .expect("load title")
            .is_some()
    }
}

/// Two titles name the film; each follows its own name under the Stop default.
#[tokio::test]
async fn deleting_one_name_of_a_shared_film_stops_monitoring_that_side_only() {
    for (series_side, both) in [(true, false), (false, false), (true, true), (false, true)] {
        let case = format!("series side: {series_side}, both names: {both}");
        let fixture = PairFixture::new().await;
        let (series_id, _, movie_id, _) = linked_pair(&fixture).await;
        let (chosen, other) = if series_side {
            (&series_id, &movie_id)
        } else {
            (&movie_id, &series_id)
        };
        let choice = if both {
            both_names(other, fixture.file_fingerprint(other).await)
        } else {
            this_name_only()
        };
        fixture
            .delete_file(chosen, choice)
            .await
            .expect("delete the name");

        let link = fixture
            .app
            .services
            .catalog
            .shows
            .get_series_movie_link_by_id(&fixture.link.id)
            .await
            .expect("read the series movie")
            .expect("the series movie stays");
        assert_eq!(link.monitored, !(series_side || both), "{case}");
        assert_eq!(
            title_by_id(&fixture.app, &fixture.movie.id).await.monitored,
            series_side && !both,
            "{case}"
        );
        assert!(
            title_by_id(&fixture.app, &fixture.series.id)
                .await
                .monitored,
            "{case}"
        );
    }
}

fn this_name_only() -> Option<crate::LinkedFilmDelete> {
    Some(crate::LinkedFilmDelete {
        choice: crate::LinkedFilmChoice::ThisNameOnly,
        others: Vec::new(),
    })
}

fn both_names(other_id: &str, preview_fingerprint: String) -> Option<crate::LinkedFilmDelete> {
    Some(crate::LinkedFilmDelete {
        choice: crate::LinkedFilmChoice::BothNames,
        others: vec![crate::LinkedFilmOther {
            id: other_id.to_string(),
            preview_fingerprint,
        }],
    })
}

#[tokio::test]
async fn deleting_a_paired_title_with_files_needs_a_choice_and_removes_nothing_without_one() {
    let fixture = PairFixture::new().await;
    let (_, series_path, _, movie_path) = linked_pair(&fixture).await;

    let error = fixture
        .delete_title(&fixture.user, &fixture.movie, None)
        .await
        .expect_err("a choice is required");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::DeleteChoiceRequired)
    );
    assert!(fixture.title_exists(&fixture.movie).await);
    assert!(fixture.title_exists(&fixture.series).await);
    assert!(movie_path.exists());
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert!(fixture.record().await.is_some());
}

#[tokio::test]
async fn deleting_this_name_only_keeps_the_other_title_its_name_and_the_bytes() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, _, movie_path) = linked_pair(&fixture).await;

    fixture
        .delete_title(&fixture.user, &fixture.movie, this_name_only())
        .await
        .expect("delete this title only");
    assert!(!fixture.title_exists(&fixture.movie).await);
    assert!(!movie_path.exists(), "this title's name is gone");
    assert!(fixture.title_exists(&fixture.series).await);
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    let series_files = fixture.files(&fixture.series).await;
    assert_eq!(
        series_files.iter().map(|f| &f.id).collect::<Vec<_>>(),
        vec![&series_id]
    );
    assert!(fixture.record().await.is_none(), "the pair is cleared");
}

#[tokio::test]
async fn deleting_both_names_deletes_this_title_and_the_other_titles_film_file() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, _, movie_path) = linked_pair(&fixture).await;
    let series_fingerprint = fixture.file_fingerprint(&series_id).await;

    // The preview shows the other title losing its film file, not its name.
    let preview = fixture
        .app
        .preview_delete_title_files(&fixture.user, &fixture.movie.id)
        .await
        .expect("preview the title delete")
        .linked_film
        .expect("the film is shared");
    let [other] = preview.others.as_slice() else {
        panic!("one other title: {:?}", preview.others);
    };
    assert_eq!(other.title_id.as_deref(), Some(fixture.series.id.as_str()));
    assert_eq!(other.file_id.as_deref(), Some(series_id.as_str()));
    assert_eq!(
        other.preview_fingerprint.as_deref(),
        Some(series_fingerprint.as_str())
    );
    assert_eq!(preview.both_names.title_ids, vec![fixture.movie.id.clone()]);
    assert!(
        preview
            .both_names
            .paths
            .iter()
            .any(|path| std::path::Path::new(path) == series_path),
        "both names lists the other film file: {:?}",
        preview.both_names.paths
    );

    fixture
        .delete_title(
            &fixture.user,
            &fixture.movie,
            both_names(&fixture.series.id, series_fingerprint),
        )
        .await
        .expect("delete both names");
    assert!(!fixture.title_exists(&fixture.movie).await);
    assert!(!movie_path.exists());
    assert!(
        fixture.title_exists(&fixture.series).await,
        "the other title stays"
    );
    assert!(!series_path.exists(), "the shared film leaves the disk");
    assert!(fixture.files(&fixture.series).await.is_empty());
    assert!(fixture.record().await.is_none(), "the pair is cleared");
}

impl PairFixture {
    /// Write a file under one title's folder and catalog it with `role`,
    /// outside the series movie.
    async fn seed_other_file(
        &self,
        title: &Title,
        folder: &Path,
        relative: &str,
        role: MediaFileRole,
    ) -> (String, PathBuf) {
        let path = folder.join(relative);
        std::fs::create_dir_all(path.parent().expect("file parent")).expect("create parent");
        std::fs::write(&path, relative.as_bytes()).expect("write the file");
        let id = self
            .app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().into_owned(),
                size_bytes: relative.len() as i64,
                role,
                ..Default::default()
            })
            .await
            .expect("catalog the file");
        (id, path)
    }

    async fn file_ids(&self, title: &Title) -> Vec<String> {
        let mut ids = self
            .files(title)
            .await
            .into_iter()
            .map(|file| file.id)
            .collect::<Vec<_>>();
        ids.sort();
        ids
    }
}

#[tokio::test]
async fn deleting_the_series_with_both_names_removes_only_the_movie_titles_film_file() {
    let fixture = PairFixture::new().await;
    let (_, series_path, movie_id, movie_path) = linked_pair(&fixture).await;
    let (extra_id, extra_path) = fixture
        .seed_other_file(
            &fixture.movie,
            &fixture.movie_folder,
            "Featurettes/Synthetic.Featurette.mkv",
            MediaFileRole::Additional,
        )
        .await;
    let movie_fingerprint = fixture.file_fingerprint(&movie_id).await;

    fixture
        .delete_title(
            &fixture.user,
            &fixture.series,
            both_names(&fixture.movie.id, movie_fingerprint),
        )
        .await
        .expect("delete both names from the series side");

    assert!(!fixture.title_exists(&fixture.series).await);
    assert!(!series_path.exists());
    assert!(
        fixture.title_exists(&fixture.movie).await,
        "the movie title stays"
    );
    assert!(!movie_path.exists(), "only its film file leaves the disk");
    assert_eq!(
        fixture.file_ids(&fixture.movie).await,
        vec![extra_id],
        "the movie title keeps its extra"
    );
    assert_eq!(
        std::fs::read(&extra_path).expect("read the extra"),
        b"Featurettes/Synthetic.Featurette.mkv"
    );
    assert!(
        title_by_id(&fixture.app, &fixture.movie.id).await.monitored,
        "deleting a whole title leaves the other title's monitoring alone"
    );
    assert!(fixture.record().await.is_none(), "the pair is cleared");
}

#[tokio::test]
async fn a_bulk_delete_with_both_names_removes_only_the_series_film_file() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, _, movie_path) = linked_pair(&fixture).await;
    let (episode_id, episode_path) = fixture
        .seed_other_file(
            &fixture.series,
            &fixture.series_folder,
            "Season 01/Synthetic.Harbour.S01E01.mkv",
            MediaFileRole::Primary,
        )
        .await;
    let (extra_id, extra_path) = fixture
        .seed_other_file(
            &fixture.series,
            &fixture.series_folder,
            "Extras/Synthetic.Harbour.Extra.mkv",
            MediaFileRole::Additional,
        )
        .await;
    let series_fingerprint = fixture.file_fingerprint(&series_id).await;
    let movie_fingerprint = fixture.title_fingerprint(&fixture.movie).await;

    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = fixture
        .app
        .with_test_overrides(|services| services.with_job_runs(jobs.clone()));
    let accepted = app
        .start_delete_titles_job_with_linked_film(
            &fixture.user,
            DeleteTitlesJobRequest {
                items: vec![DeleteTitlesJobItem {
                    title_id: fixture.movie.id.clone(),
                    preview_fingerprint: Some(movie_fingerprint),
                }],
                delete_files_on_disk: true,
                typed_confirmation: Some(
                    crate::library::user_delete::DELETE_TYPED_CONFIRMATION_VALUE.to_string(),
                ),
            },
            both_names(&fixture.series.id, series_fingerprint),
        )
        .await
        .expect("start the bulk delete");
    let run = crate::test_wait::wait_for("the bulk delete to finish", || async {
        jobs.runs
            .lock()
            .await
            .iter()
            .find(|run| run.id == accepted.job_run.id && run.status.is_terminal())
            .cloned()
    })
    .await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    let summary: serde_json::Value =
        serde_json::from_str(run.summary_json.as_deref().expect("a summary")).unwrap();
    assert_eq!(summary["total"], 1);
    assert_eq!(summary["succeeded"], 1);
    assert_eq!(summary["failed"], 0);
    assert_eq!(summary["linkedFilmFileFailures"], serde_json::json!([]));

    assert!(!fixture.title_exists(&fixture.movie).await);
    assert!(!movie_path.exists());
    assert!(
        fixture.title_exists(&fixture.series).await,
        "the series stays"
    );
    assert!(!series_path.exists(), "only its film file leaves the disk");
    let mut kept = vec![episode_id, extra_id];
    kept.sort();
    assert_eq!(
        fixture.file_ids(&fixture.series).await,
        kept,
        "the series keeps its episode file and its extra"
    );
    assert!(episode_path.exists());
    assert!(extra_path.exists());
    assert!(fixture.record().await.is_none(), "the pair is cleared");
}

#[tokio::test]
async fn deleting_both_names_without_rights_on_the_other_title_removes_nothing() {
    let fixture = PairFixture::new().await;
    let (_, series_path, _, movie_path) = linked_pair(&fixture).await;
    let series_fingerprint = fixture.title_fingerprint(&fixture.series).await;
    let mut movie_manager =
        test_user_with_app_permissions("movie-manager", AppPermissionMask::NONE);
    let mut mask = scryer_domain::LibraryPermissionMask::VIEW;
    mask.insert(scryer_domain::LibraryPermissionMask::MANAGE_TITLES);
    movie_manager.authorization.libraries = [(
        fixture.movie.library_id.clone(),
        mask.normalized_for_storage(),
    )]
    .into_iter()
    .collect();

    let error = fixture
        .delete_title(
            &movie_manager,
            &fixture.movie,
            both_names(&fixture.series.id, series_fingerprint),
        )
        .await
        .expect_err("the other title is out of reach");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::DeleteOtherPermissionDenied)
    );
    assert!(fixture.title_exists(&fixture.movie).await);
    assert!(fixture.title_exists(&fixture.series).await);
    assert!(movie_path.exists());
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
}

#[tokio::test]
async fn a_stale_preview_of_the_other_title_refuses_the_delete_and_removes_nothing() {
    let fixture = PairFixture::new().await;
    let (_, series_path, _, movie_path) = linked_pair(&fixture).await;

    let error = fixture
        .delete_title(
            &fixture.user,
            &fixture.movie,
            both_names(&fixture.series.id, "stale-or-forged".to_string()),
        )
        .await
        .expect_err("the other title's preview is stale");
    assert_eq!(
        refusal_code(&error),
        Some(crate::title_delete::TitleDeleteReason::PreviewStale.code())
    );
    assert!(fixture.title_exists(&fixture.movie).await);
    assert!(movie_path.exists());
    assert!(fixture.title_exists(&fixture.series).await);
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert!(fixture.record().await.is_some());
}

#[tokio::test]
async fn a_second_removal_that_fails_keeps_the_other_film_file_and_says_which() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, _, movie_path) = linked_pair(&fixture).await;
    let series_fingerprint = fixture.file_fingerprint(&series_id).await;
    // A move holds the series, so its film file cannot be removed.
    fixture.app.runtime.library.location_ownership.claim_all(
        "synthetic-move",
        &[crate::location::ownership_guard::OwnedEntity::Title(
            fixture.series.id.clone(),
        )],
    );

    let error = fixture
        .delete_title(
            &fixture.user,
            &fixture.movie,
            both_names(&fixture.series.id, series_fingerprint),
        )
        .await
        .expect_err("the second removal fails");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::SecondDeleteFailed)
    );
    assert!(!fixture.title_exists(&fixture.movie).await);
    assert!(!movie_path.exists());
    assert!(fixture.title_exists(&fixture.series).await);
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert_eq!(
        fixture
            .files(&fixture.series)
            .await
            .iter()
            .map(|file| &file.id)
            .collect::<Vec<_>>(),
        vec![&series_id],
        "the other film file is kept"
    );
}

#[tokio::test]
async fn deleting_a_paired_title_but_keeping_files_clears_the_pair_and_keeps_both_names() {
    let fixture = PairFixture::new().await;
    let (_, series_path, _, movie_path) = linked_pair(&fixture).await;

    fixture
        .app
        .delete_title(&fixture.user, &fixture.movie.id, false, None)
        .await
        .expect("delete the title and keep its files");
    assert!(!fixture.title_exists(&fixture.movie).await);
    assert!(movie_path.exists(), "the kept file stays");
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert!(fixture.record().await.is_none(), "the pair is cleared");
}

#[tokio::test]
async fn deleting_a_paired_file_needs_a_choice_and_removes_nothing_without_one() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, movie_id, movie_path) = linked_pair(&fixture).await;

    let error = fixture
        .delete_file(&movie_id, None)
        .await
        .expect_err("a choice is required");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::DeleteChoiceRequired)
    );
    assert!(movie_path.exists());
    assert!(series_path.exists());
    assert_eq!(fixture.files(&fixture.movie).await.len(), 1);
    assert_eq!(
        fixture
            .files(&fixture.series)
            .await
            .iter()
            .map(|f| &f.id)
            .collect::<Vec<_>>(),
        vec![&series_id]
    );
}

#[tokio::test]
async fn a_file_only_delete_of_a_paired_file_is_refused_and_changes_nothing() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, movie_id, movie_path) = linked_pair(&fixture).await;

    let error = fixture
        .app
        .start_remove_media_file_only_job(&fixture.user, &movie_id)
        .await
        .expect_err("a shared film file is refused");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::FileOnlyDeleteSharedFile)
    );
    assert!(movie_path.exists());
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert_eq!(
        fixture
            .files(&fixture.movie)
            .await
            .iter()
            .map(|f| &f.id)
            .collect::<Vec<_>>(),
        vec![&movie_id]
    );
    assert_eq!(
        fixture
            .files(&fixture.series)
            .await
            .iter()
            .map(|f| &f.id)
            .collect::<Vec<_>>(),
        vec![&series_id]
    );
    assert!(fixture.record().await.is_some(), "the pair is kept");
}

#[tokio::test]
async fn deleting_one_paired_file_this_name_only_leaves_the_bytes_under_the_other_name() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, movie_id, movie_path) = linked_pair(&fixture).await;

    fixture
        .delete_file(&movie_id, this_name_only())
        .await
        .expect("delete this name only");
    assert!(!movie_path.exists());
    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert_eq!(
        fixture
            .files(&fixture.series)
            .await
            .iter()
            .map(|f| &f.id)
            .collect::<Vec<_>>(),
        vec![&series_id]
    );
    assert!(fixture.title_exists(&fixture.movie).await);
    assert!(fixture.record().await.is_none(), "the pair is cleared");
}

#[tokio::test]
async fn deleting_both_paired_file_names_keeps_both_titles() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, movie_id, movie_path) = linked_pair(&fixture).await;
    let movie_fingerprint = fixture.file_fingerprint(&movie_id).await;

    fixture
        .delete_file(&series_id, both_names(&movie_id, movie_fingerprint))
        .await
        .expect("delete both names");
    assert!(!series_path.exists());
    assert!(!movie_path.exists());
    assert!(fixture.files(&fixture.series).await.is_empty());
    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert!(fixture.title_exists(&fixture.movie).await);
    assert!(fixture.title_exists(&fixture.series).await);
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked),
        "both titles stay paired"
    );
}

#[tokio::test]
async fn a_stale_preview_of_the_other_file_refuses_the_delete_and_removes_nothing() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, movie_id, movie_path) = linked_pair(&fixture).await;

    let error = fixture
        .delete_file(
            &series_id,
            both_names(&movie_id, "stale-or-forged".to_string()),
        )
        .await
        .expect_err("the other file's preview is stale");
    assert_eq!(
        refusal_code(&error),
        Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
    );
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert_eq!(
        fixture
            .files(&fixture.series)
            .await
            .iter()
            .map(|f| &f.id)
            .collect::<Vec<_>>(),
        vec![&series_id]
    );
    assert_eq!(std::fs::read(&movie_path).expect("read"), b"one film");
    assert_eq!(
        fixture
            .files(&fixture.movie)
            .await
            .iter()
            .map(|f| &f.id)
            .collect::<Vec<_>>(),
        vec![&movie_id]
    );
}

impl PairFixture {
    /// A wanted row for the movie title, as the walk would hold it.
    async fn seed_movie_wanted(&self) {
        let now = Utc::now().to_rfc3339();
        self.app
            .services
            .workflow
            .acquisition_scope_states
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: Id::new().0,
                title_id: self.movie.id.clone(),
                title_name: Some(self.movie.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: None,
                collection_id: None,
                series_movie_link_id: None,
                season_number: None,
                episode_number: None,
                media_type: "movie".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: now.clone(),
                updated_at: now,
            })
            .await
            .expect("seed the movie's wanted row");
    }

    async fn movie_wanted_status(&self) -> Option<AcquisitionScopeStatus> {
        self.app
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_for_title(&self.movie.id, None)
            .await
            .expect("read the movie's wanted row")
            .map(|state| state.status)
    }

    async fn follow_from_series(&self, series_file_id: &str) {
        crate::import_workflow::film_link::follow_film_file_into_paired_title(
            &self.app,
            &self.user,
            "film-import",
            &self.series,
            series_file_id,
        )
        .await;
    }

    fn movie_folder_entries(&self) -> usize {
        std::fs::read_dir(&self.movie_folder)
            .expect("list the movie folder")
            .count()
    }
}

#[tokio::test]
async fn a_follow_into_a_title_being_deleted_is_skipped_and_marks_the_pair_broken() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, _) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    // A delete of the movie title is under way while the series import
    // follows: the follow must not wait on it or place anything.
    fixture
        .app
        .runtime
        .acquisition
        .titles_in_deletion
        .write()
        .expect("mark the movie as being deleted")
        .insert(fixture.movie.id.clone());

    fixture.follow_from_series(&series_id).await;

    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert_eq!(fixture.movie_folder_entries(), 0);
    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::OtherTitleBusy)
    );
}

#[tokio::test]
async fn a_follow_waits_on_no_placement_already_holding_the_destination() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, _) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    // Another import holds the name the link would take.
    let destination = fixture.movie_folder.join("Quillwater.Crossing.mkv");
    let _held = fixture
        .app
        .runtime
        .imports
        .execution_coordinator
        .acquire_destination(&destination)
        .await;

    fixture.follow_from_series(&series_id).await;

    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert_eq!(fixture.movie_folder_entries(), 0);
    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::OtherTitleBusy)
    );
}

#[tokio::test]
async fn a_follow_of_a_quality_the_paired_profile_does_not_allow_places_nothing() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    fixture.seed_movie_wanted().await;
    // The movie's profile has no 480p tier.
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.480p.mkv",
            b"small copy",
            "480p",
        )
        .await;

    fixture.follow_from_series(&series_id).await;

    assert!(fixture.files(&fixture.movie).await.is_empty());
    assert_eq!(fixture.movie_folder_entries(), 0);
    assert_eq!(std::fs::read(&series_path).expect("read"), b"small copy");
    assert_eq!(
        fixture.movie_wanted_status().await,
        Some(AcquisitionScopeStatus::Wanted)
    );
    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::OtherSideDeclined)
    );
}

#[tokio::test]
async fn deleting_both_file_names_of_a_broken_pair_keeps_it_broken() {
    let fixture = PairFixture::new().await;
    let (series_id, _, movie_id, _) = linked_pair(&fixture).await;
    let mut broken = fixture.record().await.expect("the pair is recorded");
    broken.state = FilmFileLinkState::Broken;
    broken.reason = Some(crate::FilmLinkReason::OtherSideDeclined.code().to_string());
    fixture
        .app
        .services
        .catalog
        .shows
        .set_film_file_link(&broken)
        .await
        .expect("record the pair as broken");
    let movie_fingerprint = fixture.file_fingerprint(&movie_id).await;

    fixture
        .delete_file(&series_id, both_names(&movie_id, movie_fingerprint))
        .await
        .expect("delete both names");

    let record = fixture.record().await.expect("the pair stays recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::OtherSideDeclined)
    );
}

#[tokio::test]
async fn a_batch_file_delete_refuses_a_shared_film_file_and_removes_nothing() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, _, movie_path) = linked_pair(&fixture).await;

    let error = fixture
        .app
        .delete_preapproved_media_file(&fixture.user, &series_id, &[], true)
        .await
        .expect_err("a batch carries no shared-film choice");
    assert_eq!(
        refusal_code(&error).and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::DeleteChoiceRequired)
    );
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert!(movie_path.exists());
    assert_eq!(fixture.files(&fixture.series).await.len(), 1);
    assert_eq!(fixture.files(&fixture.movie).await.len(), 1);
}

#[tokio::test]
async fn a_bulk_delete_of_chosen_files_leaves_a_shared_film_file_alone() {
    let fixture = PairFixture::new().await;
    let (series_id, series_path, movie_id, movie_path) = linked_pair(&fixture).await;
    let extra_path = fixture.series_folder.join("Quillwater.Harbour.extra.mkv");
    std::fs::write(&extra_path, b"extra").expect("write the extra file");
    let extra_id = fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: fixture.series.id.clone(),
            file_path: extra_path.to_string_lossy().into_owned(),
            size_bytes: 5,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("catalog the extra file");
    let chosen = vec![series_id.clone(), extra_id.clone()];

    let preview = fixture
        .app
        .preview_delete_media_files(&fixture.user, &chosen)
        .await
        .expect("preview the choice");
    let shared = preview
        .items
        .iter()
        .find(|item| item.file_id == series_id)
        .expect("the film is previewed");
    assert_eq!(
        shared.exclusion,
        Some(crate::MediaFileDeletionExclusion::SharedWithAnotherTitle)
    );
    assert!(shared.preview.is_none());

    // From disk, and then the same film by its catalog record alone.
    let accepted = fixture
        .app
        .start_delete_media_files_job(
            &fixture.user,
            &chosen,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint,
                typed_confirmation: None,
            }),
            crate::MediaFileDisposal::Permanent,
            None,
        )
        .await
        .expect("the other file is accepted");
    assert_eq!(accepted.accepted_file_ids, vec![extra_id]);
    assert_eq!(accepted.excluded.len(), 1);
    assert_eq!(accepted.excluded[0].file_id, series_id);
    wait_for("the extra file to go", || async {
        (fixture.files(&fixture.series).await.len() == 1).then_some(())
    })
    .await;
    assert!(!extra_path.exists());
    for film in [series_id, movie_id] {
        let error = fixture
            .app
            .start_delete_media_files_job(
                &fixture.user,
                &[film],
                false,
                None,
                crate::MediaFileDisposal::Permanent,
                None,
            )
            .await
            .expect_err("only the shared film is named");
        assert_eq!(
            refusal_code(&error),
            Some(crate::MediaFileRequestRefusal::NoFileDeletable.code())
        );
    }
    assert_eq!(std::fs::read(&series_path).expect("read"), b"one film");
    assert_eq!(std::fs::read(&movie_path).expect("read"), b"one film");
    assert_eq!(fixture.files(&fixture.series).await.len(), 1);
    assert_eq!(fixture.files(&fixture.movie).await.len(), 1);
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

#[tokio::test]
async fn a_series_movie_follows_only_a_monitored_movie_title_of_a_linked_pair() {
    let fixture = PairFixture::new().await;
    let following = |app: AppUseCase, series_id: String| async move {
        crate::import_workflow::film_link::following_series_movie_link_ids(&app, &series_id)
            .await
            .expect("read the following series movies")
    };
    assert!(
        following(fixture.app.clone(), fixture.series.id.clone())
            .await
            .is_empty(),
        "an unpaired series movie grabs for itself"
    );

    fixture.record_linked().await;
    fixture
        .app
        .services
        .catalog
        .titles
        .update_monitored(&fixture.movie.id, true)
        .await
        .expect("monitor the movie");
    assert!(
        following(fixture.app.clone(), fixture.series.id.clone())
            .await
            .contains(&fixture.link.id),
        "the movie title grabs; the series movie follows it"
    );

    fixture
        .app
        .services
        .catalog
        .titles
        .update_monitored(&fixture.movie.id, false)
        .await
        .expect("unmonitor the movie");
    assert!(
        following(fixture.app.clone(), fixture.series.id.clone())
            .await
            .is_empty(),
        "with the movie title unmonitored the series movie grabs for itself"
    );
}

#[tokio::test]
async fn following_series_movies_read_together_match_each_series_read_alone() {
    let fixture = PairFixture::new().await;
    let app = &fixture.app;
    async fn add(fixture: &PairFixture, name: &str, facet: MediaFacet, monitored: bool) -> String {
        fixture
            .app
            .add_title(
                &fixture.user,
                NewTitle {
                    name: name.to_string(),
                    facet,
                    monitored,
                    ..Default::default()
                },
            )
            .await
            .expect("create the title")
            .id
    }
    async fn link(fixture: &PairFixture, series_id: &str, name: &str) -> String {
        fixture
            .app
            .services
            .catalog
            .shows
            .upsert_series_movie_link(test_series_movie_link(series_id, name, None, None, None))
            .await
            .expect("create the series movie")
            .id
    }
    async fn pair(
        fixture: &PairFixture,
        link_id: &str,
        series_id: &str,
        movie_id: &str,
        state: FilmFileLinkState,
    ) {
        fixture
            .app
            .services
            .catalog
            .shows
            .set_film_file_link(&FilmFileLink {
                series_movie_link_id: link_id.to_string(),
                series_title_id: series_id.to_string(),
                movie_title_id: movie_id.to_string(),
                state,
                reason: None,
                linked_at: None,
            })
            .await
            .expect("record the pair");
    }

    // The fixture pair follows a monitored movie title.
    fixture.record_linked().await;
    // A second series with one series movie following a monitored movie and
    // one paired with an unmonitored movie.
    let second = add(&fixture, "Saltmarsh Lanterns", MediaFacet::Series, true).await;
    let watched = add(
        &fixture,
        "Saltmarsh Lanterns Film One",
        MediaFacet::Movie,
        true,
    )
    .await;
    let unwatched = add(
        &fixture,
        "Saltmarsh Lanterns Film Two",
        MediaFacet::Movie,
        false,
    )
    .await;
    let follows = link(&fixture, &second, "Saltmarsh Lanterns Film One").await;
    let grabs = link(&fixture, &second, "Saltmarsh Lanterns Film Two").await;
    pair(
        &fixture,
        &follows,
        &second,
        &watched,
        FilmFileLinkState::Linked,
    )
    .await;
    pair(
        &fixture,
        &grabs,
        &second,
        &unwatched,
        FilmFileLinkState::Linked,
    )
    .await;
    // A third series whose only pair is broken.
    let third = add(&fixture, "Copperfen Tides", MediaFacet::Series, true).await;
    let broken_movie = add(&fixture, "Copperfen Tides Film", MediaFacet::Movie, true).await;
    let broken = link(&fixture, &third, "Copperfen Tides Film").await;
    pair(
        &fixture,
        &broken,
        &third,
        &broken_movie,
        FilmFileLinkState::Broken,
    )
    .await;
    // A series without series movies.
    let fourth = add(&fixture, "Brindle Shoals", MediaFacet::Series, true).await;

    let title_ids = vec![
        fixture.series.id.clone(),
        second.clone(),
        third.clone(),
        fourth.clone(),
        fixture.movie.id.clone(),
        watched,
    ];
    let together = crate::import_workflow::film_link::following_series_movie_link_ids_for_titles(
        app, &title_ids,
    )
    .await
    .expect("read the following series movies together");

    for title_id in &title_ids {
        let alone =
            crate::import_workflow::film_link::following_series_movie_link_ids(app, title_id)
                .await
                .expect("read one series");
        assert_eq!(
            together.get(title_id).cloned().unwrap_or_default(),
            alone,
            "{title_id}"
        );
    }
    let expected = HashMap::from([
        (
            fixture.series.id.clone(),
            HashSet::from([fixture.link.id.clone()]),
        ),
        (second, HashSet::from([follows])),
    ]);
    assert_eq!(together, expected);
    assert!(
        crate::import_workflow::film_link::following_series_movie_link_ids_for_titles(app, &[])
            .await
            .expect("no titles")
            .is_empty()
    );
}

/// A series holding two series movies' film files under names the library
/// does not use. Returns the two file ids.
async fn two_misnamed_series_films(fixture: &mut PairFixture) -> [String; 2] {
    fixture.app.services.library.library_renamer =
        Arc::new(super::rename_folder_record::MovingRenamer);
    let (first, _) = fixture
        .seed_film(true, "Specials/qc.first.mkv", b"first film", "1080p")
        .await;
    let mut second_link = test_series_movie_link(
        &fixture.series.id,
        "Quillwater Returns",
        Some(2023),
        None,
        None,
    );
    second_link.movie.tmdb_id = Some("940002".to_string());
    let second_link = fixture
        .app
        .services
        .catalog
        .shows
        .upsert_series_movie_link(second_link)
        .await
        .expect("create the second series movie");
    let path = fixture.series_folder.join("Specials/qr.second.mkv");
    std::fs::write(&path, b"second film").expect("write the second film");
    let second = fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: fixture.series.id.clone(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: 11,
            role: MediaFileRole::Primary,
            quality_label: Some("720p".to_string()),
            resolution: Some("720p".to_string()),
            ..Default::default()
        })
        .await
        .expect("catalog the second film");
    fixture
        .app
        .services
        .library
        .media_files
        .link_file_to_series_movie(&second, &second_link.id)
        .await
        .expect("attach the second film");
    [first, second]
}

/// Where each outcome left its file, relative to the series folder.
fn relative_outcomes(
    fixture: &PairFixture,
    outcomes: Vec<crate::library::rename::ReassignedFileRename>,
) -> Vec<crate::library::rename::ReassignedFileRename> {
    use crate::library::rename::ReassignedFileRename;
    let relative = |path: String| {
        Path::new(&path)
            .strip_prefix(&fixture.series_folder)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or(path)
    };
    outcomes
        .into_iter()
        .map(|outcome| match outcome {
            ReassignedFileRename::Placed {
                previous_path,
                file_path,
            } => ReassignedFileRename::Placed {
                previous_path: relative(previous_path),
                file_path: relative(file_path),
            },
            other => other,
        })
        .collect()
}

#[tokio::test]
async fn renaming_several_files_of_a_title_together_matches_renaming_each_alone() {
    let mut together = PairFixture::new().await;
    let ids = two_misnamed_series_films(&mut together).await;
    let outcomes = together
        .app
        .rename_files_with(
            &together.user,
            &together.series,
            &[
                ids[0].as_str(),
                ids[1].as_str(),
                ids[0].as_str(),
                "no-such-file",
            ],
            false,
        )
        .await
        .expect("rename together");
    let together_outcomes = relative_outcomes(&together, outcomes);

    let mut alone = PairFixture::new().await;
    let ids = two_misnamed_series_films(&mut alone).await;
    let mut outcomes = Vec::new();
    for file_id in [
        ids[0].as_str(),
        ids[1].as_str(),
        ids[0].as_str(),
        "no-such-file",
    ] {
        outcomes.push(
            alone
                .app
                .rename_reassigned_episode_file_without_follow(&alone.user, &alone.series, file_id)
                .await
                .expect("rename alone"),
        );
    }
    let mut alone_outcomes = relative_outcomes(&alone, outcomes);
    // Alone, the repeat finds its file already in place.
    if let crate::library::rename::ReassignedFileRename::Placed {
        previous_path,
        file_path,
    } = &alone_outcomes[0]
    {
        assert_ne!(
            previous_path, file_path,
            "the first file moved: {alone_outcomes:?}"
        );
        alone_outcomes[2] = alone_outcomes[0].clone();
    } else {
        panic!("the first file moved: {alone_outcomes:?}");
    }

    assert!(
        matches!(
            &together_outcomes[1],
            crate::library::rename::ReassignedFileRename::Placed { previous_path, file_path }
                if previous_path != file_path
        ),
        "the second file moved: {together_outcomes:?}"
    );
    assert_eq!(together_outcomes, alone_outcomes);
    async fn paths(fixture: &PairFixture) -> Vec<PathBuf> {
        let mut paths = fixture
            .files(&fixture.series)
            .await
            .into_iter()
            .map(|file| {
                Path::new(&file.file_path)
                    .strip_prefix(&fixture.series_folder)
                    .expect("under the series folder")
                    .to_path_buf()
            })
            .collect::<Vec<_>>();
        paths.sort();
        paths
    }
    assert_eq!(paths(&together).await, paths(&alone).await);
}

#[tokio::test]
async fn a_multi_title_delete_preview_lists_the_other_film_file_both_names_also_removes() {
    let fixture = PairFixture::new().await;
    let (series_id, ..) = linked_pair(&fixture).await;

    let lean = fixture
        .app
        .preview_delete_titles_files(&fixture.user, std::slice::from_ref(&fixture.movie.id))
        .await
        .expect("preview without the other titles");
    assert_eq!(lean.linked_film_title_ids, vec![fixture.movie.id.clone()]);
    assert!(
        lean.linked_film_others.is_empty(),
        "computed only on demand"
    );

    let preview = fixture
        .app
        .preview_delete_titles_files_with(
            &fixture.user,
            std::slice::from_ref(&fixture.movie.id),
            true,
        )
        .await
        .expect("preview with the other titles");
    assert_eq!(preview.items.len(), 1, "the requested titles only");
    let [other] = preview.linked_film_others.as_slice() else {
        panic!("one other title: {:?}", preview.linked_film_others);
    };
    assert!(other.visible);
    assert_eq!(other.title_id.as_deref(), Some(fixture.series.id.as_str()));
    assert_eq!(
        other.title_name.as_deref(),
        Some(fixture.series.name.as_str())
    );
    assert_eq!(
        other.preview_fingerprint.as_deref(),
        Some(fixture.file_fingerprint(&series_id).await.as_str()),
        "the other film file's fingerprint a both-names delete confirms"
    );
    assert!(other.file_count.is_some_and(|count| count >= 1));
    let series_size = fixture
        .files(&fixture.series)
        .await
        .into_iter()
        .find(|file| file.id == series_id)
        .expect("the series film file")
        .size_bytes;
    assert_eq!(other.size_bytes, Some(series_size), "the film file's size");
    assert_eq!(
        other.file_id.as_deref(),
        Some(series_id.as_str()),
        "the other film file a both-names delete names"
    );
}

#[tokio::test]
async fn a_bulk_delete_of_two_movies_paired_into_one_series_confirms_each_series_film_file() {
    let fixture = PairFixture::new().await;
    let (first_series_film, first_series_path, _, first_movie_path) = linked_pair(&fixture).await;

    // A second movie title paired with a second series movie of the same
    // series.
    let second_movie = fixture
        .app
        .add_title(
            &fixture.user,
            NewTitle {
                name: "Quillwater Returns".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2023),
                external_ids: vec![ExternalId::new("tmdb", "940002")],
                ..Default::default()
            },
        )
        .await
        .expect("create the second movie title");
    let second_folder = fixture
        .movie_folder
        .parent()
        .expect("movie root")
        .join("Quillwater Returns (2023)");
    std::fs::create_dir_all(&second_folder).expect("create the second movie folder");
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(&second_movie.id, &second_folder.to_string_lossy())
        .await
        .expect("set the second movie folder");
    let mut second_link = test_series_movie_link(
        &fixture.series.id,
        "Quillwater Returns",
        Some(2023),
        None,
        None,
    );
    second_link.movie.tmdb_id = Some("940002".to_string());
    let second_link = fixture
        .app
        .services
        .catalog
        .shows
        .upsert_series_movie_link(second_link)
        .await
        .expect("create the second series movie");
    let second_series_path = fixture
        .series_folder
        .join("Specials/Quillwater.Returns.mkv");
    std::fs::write(&second_series_path, b"second film").expect("write the second film");
    let second_series_film = fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: fixture.series.id.clone(),
            file_path: second_series_path.to_string_lossy().into_owned(),
            size_bytes: 11,
            role: MediaFileRole::Primary,
            quality_label: Some("1080p".to_string()),
            resolution: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("catalog the second film");
    fixture
        .app
        .services
        .library
        .media_files
        .link_file_to_series_movie(&second_series_film, &second_link.id)
        .await
        .expect("attach the second film");
    fixture
        .app
        .link_same_film_files(&fixture.user, &second_link.id, &second_movie.id)
        .await
        .expect("the second pair links");
    let second_movie = title_by_id(&fixture.app, &second_movie.id).await;
    let second_movie_path = PathBuf::from(
        &fixture
            .files(&second_movie)
            .await
            .first()
            .expect("the second movie holds a name")
            .file_path,
    );

    let movie_ids = vec![fixture.movie.id.clone(), second_movie.id.clone()];
    let preview = fixture
        .app
        .preview_delete_titles_files_with(&fixture.user, &movie_ids, true)
        .await
        .expect("preview both movies");
    assert_eq!(preview.linked_film_others.len(), 2, "{preview:?}");
    assert!(
        preview
            .linked_film_others
            .iter()
            .all(|other| other.title_id.as_deref() == Some(fixture.series.id.as_str())),
        "both other films live in the one series"
    );
    let mut named = preview
        .linked_film_others
        .iter()
        .map(|other| other.file_id.clone().expect("a single film file"))
        .collect::<Vec<_>>();
    named.sort();
    let mut expected = vec![first_series_film.clone(), second_series_film.clone()];
    expected.sort();
    assert_eq!(named, expected, "each other film file is named on its own");

    let others = preview
        .linked_film_others
        .iter()
        .map(|other| crate::LinkedFilmOther {
            id: other.file_id.clone().expect("a single film file"),
            preview_fingerprint: other.preview_fingerprint.clone().expect("a fingerprint"),
        })
        .collect::<Vec<_>>();
    let items = preview
        .items
        .iter()
        .map(|item| DeleteTitlesJobItem {
            title_id: item.title_id.clone(),
            preview_fingerprint: item
                .preview
                .as_ref()
                .map(|preview| preview.fingerprint.clone()),
        })
        .collect::<Vec<_>>();
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = fixture
        .app
        .with_test_overrides(|services| services.with_job_runs(jobs.clone()));
    let accepted = app
        .start_delete_titles_job_with_linked_film(
            &fixture.user,
            DeleteTitlesJobRequest {
                items,
                delete_files_on_disk: true,
                typed_confirmation: Some(
                    crate::library::user_delete::DELETE_TYPED_CONFIRMATION_VALUE.to_string(),
                ),
            },
            Some(crate::LinkedFilmDelete {
                choice: crate::LinkedFilmChoice::BothNames,
                others,
            }),
        )
        .await
        .expect("start the bulk delete");
    let run = crate::test_wait::wait_for("the bulk delete to finish", || async {
        jobs.runs
            .lock()
            .await
            .iter()
            .find(|run| run.id == accepted.job_run.id && run.status.is_terminal())
            .cloned()
    })
    .await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    let summary: serde_json::Value =
        serde_json::from_str(run.summary_json.as_deref().expect("a summary")).unwrap();
    assert_eq!(summary["succeeded"], 2, "{summary}");
    assert_eq!(summary["linkedFilmFileFailures"], serde_json::json!([]));

    assert!(!first_movie_path.exists());
    assert!(!second_movie_path.exists());
    assert!(!first_series_path.exists());
    assert!(!second_series_path.exists());
    assert!(
        fixture.title_exists(&fixture.series).await,
        "the series stays"
    );
}

#[tokio::test]
async fn the_other_film_file_preview_matches_the_file_preview_and_its_refusals() {
    let fixture = PairFixture::new().await;
    let (series_id, _, movie_id, _) = linked_pair(&fixture).await;
    let series = title_by_id(&fixture.app, &fixture.series.id).await;
    let movie = title_by_id(&fixture.app, &fixture.movie.id).await;

    let mut roots = std::collections::HashMap::new();
    for (file_id, title) in [
        (&series_id, &series),
        (&movie_id, &movie),
        (&movie_id, &series),
    ] {
        let own = fixture
            .app
            .preview_delete_media_file_unpaired(&fixture.user, file_id)
            .await
            .expect("the file's own preview");
        let other = fixture
            .app
            .preview_delete_other_film_file(&fixture.user, file_id, title, &mut roots)
            .await
            .expect("the other film file's preview");
        assert_eq!(other, own, "same files, counts and fingerprint");
    }
    assert!(roots.values().all(Option::is_some), "roots read once each");

    let mut movie_manager =
        test_user_with_app_permissions("movie-manager", AppPermissionMask::NONE);
    let mut mask = scryer_domain::LibraryPermissionMask::VIEW;
    mask.insert(scryer_domain::LibraryPermissionMask::MANAGE_TITLES);
    movie_manager.authorization.libraries = [(
        fixture.movie.library_id.clone(),
        mask.normalized_for_storage(),
    )]
    .into_iter()
    .collect();
    for (file_id, title) in [(&series_id, &series), (&series_id, &movie)] {
        let own = fixture
            .app
            .preview_delete_media_file_unpaired(&movie_manager, file_id)
            .await
            .expect_err("the series is out of reach");
        let other = fixture
            .app
            .preview_delete_other_film_file(
                &movie_manager,
                file_id,
                title,
                &mut std::collections::HashMap::new(),
            )
            .await
            .expect_err("the series is out of reach");
        assert_eq!(format!("{other:?}"), format!("{own:?}"), "the same refusal");
    }
}

/// A series movie pairs with a movie title kept in a movie library that is
/// not the facet's default, with its own root. The add flow offers the pair
/// for that library's root, and linking places the film under that root.
#[tokio::test]
async fn a_series_movie_pairs_with_a_movie_in_a_second_movie_library() {
    // The default library's movie names another film, so only the second
    // library's movie names the series movie's film.
    let fixture = PairFixture::with_movie_tmdb_id("940999").await;
    let second_root = fixture._root.path().join("movies-second");
    std::fs::create_dir_all(&second_root).expect("create the second movie root");
    let second_root_path = second_root.to_string_lossy().into_owned();
    let now = Utc::now();
    let library = fixture
        .app
        .services
        .catalog
        .libraries
        .create(
            scryer_domain::Library {
                id: "synthetic-movies-second".to_string(),
                facet: MediaFacet::Movie,
                name: "Synthetic Movies Second".to_string(),
                slug: "synthetic-movies-second".to_string(),
                is_default: false,
                roots: Vec::new(),
                created_at: now,
                updated_at: now,
            },
            vec![LibraryRootDraft {
                id: None,
                path: second_root_path.clone(),
                is_default: true,
            }],
        )
        .await
        .expect("create the second movie library");

    let movie = fixture
        .app
        .add_title_with_options_patch_outcome_in_library(
            &fixture.user,
            NewTitle {
                name: "Quillwater Crossing".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2021),
                external_ids: vec![ExternalId::new("tmdb", FILM_TMDB_ID)],
                ..Default::default()
            },
            library.id.clone(),
            Default::default(),
        )
        .await
        .expect("add the movie to the second library")
        .title;
    assert_eq!(movie.library_id, library.id);
    assert!(
        !fixture
            .app
            .services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await
            .expect("library")
            .expect("exists")
            .is_default
    );

    // The add flow offers the series movie for the second library's root, and
    // for no root that library does not have.
    let candidates = fixture
        .app
        .film_link_add_candidates(&fixture.user, FILM_TMDB_ID, &library.id, &second_root_path)
        .await
        .expect("candidates");
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0].series_movie_link_id, fixture.link.id);
    assert!(candidates[0].shares_volume);
    let default_root = fixture
        ._root
        .path()
        .join("movies")
        .to_string_lossy()
        .into_owned();
    assert!(
        fixture
            .app
            .film_link_add_candidates(&fixture.user, FILM_TMDB_ID, &library.id, &default_root)
            .await
            .expect("candidates")
            .is_empty(),
        "another library's root offers nothing"
    );

    let (_, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one film",
            "1080p",
        )
        .await;
    let record = fixture
        .app
        .link_same_film_files(&fixture.user, &fixture.link.id, &movie.id)
        .await
        .expect("the pair links");
    assert_eq!(record.state, FilmFileLinkState::Linked);
    assert_eq!(record.movie_title_id, movie.id);

    let movie_files = fixture.files(&movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    let movie_path = &movie_files[0].file_path;
    assert!(
        Path::new(movie_path).starts_with(&second_root),
        "the film is named under the second library's root: {movie_path}"
    );
    assert_eq!(inode(movie_path), inode(&series_path.to_string_lossy()));
    assert!(
        fixture.files(&fixture.movie).await.is_empty(),
        "the default library's movie is untouched"
    );
}

/// Record the film file `file_id` as a transcode Scryer placed, made from
/// a synthetic original elsewhere in the series folder.
async fn mark_as_transcode(fixture: &PairFixture, file_id: &str) -> String {
    let media_files = &fixture.app.services.library.media_files;
    let file = media_files
        .get_media_file_by_id(file_id)
        .await
        .expect("read the film")
        .expect("the film exists");
    let original_path = fixture
        .series_folder
        .join("Specials/Quillwater.Crossing.original.mp4")
        .to_string_lossy()
        .into_owned();
    let mut source = crate::MediaFileSource::external_encode_of(&file, chrono::Utc::now());
    source.facts.kind = crate::MediaFileSourceKind::Transcode;
    source.facts.file_path = original_path.clone();
    assert!(
        media_files
            .record_media_file_source(&source)
            .await
            .expect("record the source")
    );
    original_path
}

/// A transcode that follows into a paired title with no file for the film
/// gives that title's link the same source, so the link is judged by the
/// file the encode was made from.
#[tokio::test]
async fn a_transcode_that_follows_into_an_empty_paired_title_carries_its_source() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (series_id, _series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mkv",
            b"one encode",
            "1080p",
        )
        .await;
    let original_path = mark_as_transcode(&fixture, &series_id).await;

    crate::import_workflow::film_link::follow_film_file_into_paired_title(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &series_id,
    )
    .await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    let source = movie_files[0]
        .source
        .as_deref()
        .expect("the link carries the source");
    assert_eq!(source.kind, crate::MediaFileSourceKind::Transcode);
    assert_eq!(source.file_path, original_path);
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

/// One film file of the pair: the movie's name and the series' name of one
/// file through a hard link, a download client's hard-linked copy of it, and
/// the series' row. Returns the movie's row id, the movie's name, the
/// series' row id and name, and the download copy.
async fn seed_linked_original(
    fixture: &PairFixture,
) -> (String, PathBuf, String, PathBuf, PathBuf) {
    let (movie_id, movie_path) = fixture
        .seed_film(false, "Quillwater.Crossing.mkv", b"the original", "720p")
        .await;
    let series_path = fixture
        .series_folder
        .join("Specials/Quillwater.Crossing.mp4");
    std::fs::create_dir_all(series_path.parent().expect("parent")).expect("create parent");
    std::fs::hard_link(&movie_path, &series_path).expect("link the series' name");
    let series_id = fixture.catalog_film(true, &series_path, "720p").await;
    let downloads = fixture._root.path().join("downloads");
    std::fs::create_dir_all(&downloads).expect("create the download folder");
    let download = downloads.join("Quillwater.Crossing.mp4");
    std::fs::hard_link(&movie_path, &download).expect("link the download copy");
    (movie_id, movie_path, series_id, series_path, download)
}

/// What a transcode that replaced the series' original leaves on the series
/// side: the original's name gone and its row with it, and the encode at
/// `<stem>.mkv` recorded as a transcode of the original as `kind`.
async fn replace_series_original_with_encode(
    fixture: &PairFixture,
    original_id: &str,
    original_path: &Path,
    kind: crate::MediaFileSourceKind,
) -> (String, PathBuf) {
    let media_files = &fixture.app.services.library.media_files;
    let original = media_files
        .get_media_file_by_id(original_id)
        .await
        .expect("read the original")
        .expect("the original exists");
    let encode_path = original_path.with_extension("mkv");
    std::fs::write(&encode_path, b"the encode").expect("write the encode");
    let encode_id = fixture.catalog_film(true, &encode_path, "720p").await;
    let mut source = crate::MediaFileSource::external_encode_of(&original, chrono::Utc::now());
    source.media_file_id = encode_id.clone();
    source.facts.kind = kind;
    assert!(
        media_files
            .record_media_file_source(&source)
            .await
            .expect("record the source")
    );
    if kind == crate::MediaFileSourceKind::Transcode {
        media_files
            .delete_media_file(original_id)
            .await
            .expect("the original's row goes");
        std::fs::remove_file(original_path).expect("the original's name goes");
    }
    (encode_id, encode_path)
}

async fn follow_encode(
    fixture: &PairFixture,
    encode_id: &str,
    proof: Option<&crate::import_workflow::film_link::PairedLinkProof>,
) {
    let encode = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(encode_id)
        .await
        .expect("read the encode")
        .expect("the encode exists");
    crate::import_workflow::film_link::follow_placed_film_file_with_proof(
        &fixture.app,
        &fixture.user,
        "film-import",
        &fixture.series,
        &encode,
        proof,
    )
    .await;
}

async fn series_row(fixture: &PairFixture, id: &str) -> TitleMediaFile {
    fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(id)
        .await
        .expect("read the row")
        .expect("the row exists")
}

/// A transcode that replaced one name of the pair's file follows over the
/// proven hard link: both titles' names are the encode, the movie's row is
/// judged by the original, and the download client's hard-linked copy of
/// the original keeps its bytes.
#[tokio::test]
async fn a_replacing_transcode_follows_over_the_proven_link() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (old_movie_id, movie_path, series_id, series_path, download) =
        seed_linked_original(&fixture).await;
    let proof = crate::import_workflow::film_link::prove_paired_link(
        &fixture.app,
        &fixture.series,
        &series_row(&fixture, &series_id).await,
    )
    .await
    .expect("a proof is taken");
    assert!(
        matches!(
            proof,
            crate::import_workflow::film_link::PairedLinkProof::Shared { .. }
        ),
        "{proof:?}"
    );
    let (encode_id, encode_path) = replace_series_original_with_encode(
        &fixture,
        &series_id,
        &series_path,
        crate::MediaFileSourceKind::Transcode,
    )
    .await;

    follow_encode(&fixture, &encode_id, Some(&proof)).await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_ne!(movie_files[0].id, old_movie_id);
    assert_eq!(PathBuf::from(&movie_files[0].file_path), movie_path);
    assert_eq!(
        inode(&movie_files[0].file_path),
        inode(&encode_path.to_string_lossy())
    );
    assert_eq!(std::fs::read(&movie_path).expect("read"), b"the encode");
    let source = movie_files[0]
        .source
        .as_deref()
        .expect("judged by its source");
    assert_eq!(source.kind, crate::MediaFileSourceKind::Transcode);
    assert_eq!(source.file_path, series_path.to_string_lossy());
    assert_eq!(
        std::fs::read(&download).expect("the download copy stays"),
        b"the original"
    );
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}

/// A paired title holding a different file than the original the transcode
/// replaced keeps it, and the pair is marked broken with the reason.
#[tokio::test]
async fn a_replacing_transcode_leaves_a_paired_title_holding_another_file() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (old_movie_id, movie_path) = fixture
        .seed_film(
            false,
            "Quillwater.Crossing.mkv",
            b"the movie's own copy",
            "720p",
        )
        .await;
    let (series_id, series_path) = fixture
        .seed_film(
            true,
            "Specials/Quillwater.Crossing.mp4",
            b"the original",
            "720p",
        )
        .await;
    let proof = crate::import_workflow::film_link::prove_paired_link(
        &fixture.app,
        &fixture.series,
        &series_row(&fixture, &series_id).await,
    )
    .await
    .expect("a proof is taken");
    assert_eq!(
        proof,
        crate::import_workflow::film_link::PairedLinkProof::NotShared
    );
    let (encode_id, _) = replace_series_original_with_encode(
        &fixture,
        &series_id,
        &series_path,
        crate::MediaFileSourceKind::Transcode,
    )
    .await;

    follow_encode(&fixture, &encode_id, Some(&proof)).await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_eq!(movie_files[0].id, old_movie_id);
    assert_eq!(
        std::fs::read(&movie_path).expect("the movie keeps its file"),
        b"the movie's own copy"
    );
    let record = fixture.record().await.expect("the pair is recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::NotShared)
    );
}

/// Without a proof that the paired title's file is the original's hard
/// link, a replacing transcode leaves that title untouched.
#[tokio::test]
async fn a_replacing_transcode_without_a_proven_link_leaves_the_paired_title() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (old_movie_id, movie_path, series_id, series_path, download) =
        seed_linked_original(&fixture).await;
    let (encode_id, _) = replace_series_original_with_encode(
        &fixture,
        &series_id,
        &series_path,
        crate::MediaFileSourceKind::Transcode,
    )
    .await;

    follow_encode(&fixture, &encode_id, None).await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_eq!(movie_files[0].id, old_movie_id);
    assert_eq!(std::fs::read(&movie_path).expect("read"), b"the original");
    assert_eq!(std::fs::read(&download).expect("read"), b"the original");
    let record = fixture.record().await.expect("the pair is recorded");
    assert_eq!(record.state, FilmFileLinkState::Broken);
    assert_eq!(
        record
            .reason
            .as_deref()
            .and_then(crate::FilmLinkReason::parse),
        Some(crate::FilmLinkReason::SharingUnknown)
    );
}

/// An encode kept beside its original replaces nothing on either side and
/// leaves the pair as it was.
#[tokio::test]
async fn a_kept_transcode_follows_nowhere() {
    let fixture = PairFixture::new().await;
    fixture.record_linked().await;
    let (old_movie_id, movie_path, series_id, series_path, _download) =
        seed_linked_original(&fixture).await;
    let (encode_id, _) = replace_series_original_with_encode(
        &fixture,
        &series_id,
        &series_path,
        crate::MediaFileSourceKind::KeptTranscode,
    )
    .await;

    follow_encode(&fixture, &encode_id, None).await;

    let movie_files = fixture.files(&fixture.movie).await;
    assert_eq!(movie_files.len(), 1, "{movie_files:?}");
    assert_eq!(movie_files[0].id, old_movie_id);
    assert_eq!(std::fs::read(&movie_path).expect("read"), b"the original");
    assert_eq!(
        fixture.record().await.map(|record| record.state),
        Some(FilmFileLinkState::Linked)
    );
}
