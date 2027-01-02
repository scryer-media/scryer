//! What deleting a library file does to monitoring: the setting's tiers, the
//! one step every user delete ends with, and the deletes that never touch
//! monitoring.

use super::*;
use crate::{MediaFileDisposal, StopMonitoringDefault};
use scryer_domain::AfterFileDelete;

/// The ways a user deletes library files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeletePath {
    /// The single-file delete that answers when it is done.
    Direct,
    /// The single-file job.
    SingleJob,
    /// The files of chosen episodes.
    EpisodeBatch,
    /// Chosen files.
    ChosenBatch,
}

const EPISODE_PATHS: [DeletePath; 4] = [
    DeletePath::Direct,
    DeletePath::SingleJob,
    DeletePath::EpisodeBatch,
    DeletePath::ChosenBatch,
];

/// A film has no episode to choose, so three paths reach its files.
const FILM_PATHS: [DeletePath; 3] = [
    DeletePath::Direct,
    DeletePath::SingleJob,
    DeletePath::ChosenBatch,
];

/// What a delete said it stopped monitoring.
#[derive(Debug, Default, PartialEq, Eq)]
struct Reported {
    episodes: Vec<String>,
    seasons: Vec<String>,
    films: Vec<String>,
    series_movies: Vec<String>,
}

fn confirmed(preview_fingerprint: String) -> Option<DeleteExecutionConfirmation> {
    Some(DeleteExecutionConfirmation {
        preview_fingerprint,
        typed_confirmation: None,
    })
}

impl EpisodeDeleteFixture {
    async fn set_facet_choice(&self, facet: MediaFacet, choice: AfterFileDelete) {
        self.app
            .update_media_settings(
                &self.admin,
                facet,
                UpdateMediaSettings {
                    after_file_delete: Some(choice),
                    ..empty_update_media_settings()
                },
            )
            .await
            .expect("save the facet's choice");
    }

    async fn set_library_choice(&self, library_id: &str, choice: Option<AfterFileDelete>) {
        self.app
            .update_library_settings(
                &self.admin,
                library_id,
                LibrarySettingsOverrideDraft {
                    after_file_delete: choice,
                    ..empty_library_settings_override()
                },
            )
            .await
            .expect("save the library's choice");
    }

    async fn title_is_monitored(&self, title_id: &str) -> bool {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .expect("read the title")
            .expect("the title stays")
            .monitored
    }

    async fn reported(&self, run_id: &str) -> Reported {
        let run = self.wait_for_run(run_id).await;
        assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
        let summary = self.run_summary(&run);
        Reported {
            episodes: summary_ids(&summary, "unmonitoredEpisodeIds"),
            seasons: summary_ids(&summary, "unmonitoredCollectionIds"),
            films: summary_ids(&summary, "unmonitoredTitleIds"),
            series_movies: summary_ids(&summary, "unmonitoredSeriesMovieLinkIds"),
        }
    }

    /// Delete one file through `path`, naming `episode_id` where the path
    /// takes episodes.
    async fn delete_through(
        &self,
        path: DeletePath,
        file_id: &str,
        episode_id: Option<&str>,
        delete_from_disk: bool,
        stop_monitoring: Option<bool>,
    ) -> Reported {
        let file_ids = [file_id.to_string()];
        match path {
            DeletePath::Direct => {
                let preview = self
                    .app
                    .preview_delete_media_file(&self.admin, file_id)
                    .await
                    .expect("preview the file");
                let unmonitored = self
                    .app
                    .delete_media_file(
                        &self.admin,
                        file_id,
                        delete_from_disk,
                        confirmed(preview.fingerprint),
                        stop_monitoring,
                    )
                    .await
                    .expect("delete the file");
                let mut episodes = unmonitored.episode_ids;
                episodes.sort();
                Reported {
                    episodes,
                    seasons: unmonitored.collection_ids,
                    films: unmonitored.title_ids,
                    series_movies: unmonitored.series_movie_link_ids,
                }
            }
            DeletePath::SingleJob => {
                let preview = self
                    .app
                    .preview_delete_media_file(&self.admin, file_id)
                    .await
                    .expect("preview the file");
                let accepted = self
                    .app
                    .start_delete_media_file_job(
                        &self.admin,
                        file_id,
                        delete_from_disk,
                        confirmed(preview.fingerprint),
                        stop_monitoring,
                    )
                    .await
                    .expect("start the delete");
                self.reported(&accepted.job_run.id).await
            }
            DeletePath::EpisodeBatch => {
                let episode_ids = [episode_id.expect("this path takes an episode").to_string()];
                let preview = self
                    .app
                    .preview_delete_episode_files(&self.admin, &self.title_id, &episode_ids)
                    .await
                    .expect("preview the episode's files");
                let accepted = self
                    .app
                    .start_delete_episode_files_job(
                        &self.admin,
                        &self.title_id,
                        &episode_ids,
                        delete_from_disk,
                        confirmed(preview.preview.fingerprint),
                        stop_monitoring,
                    )
                    .await
                    .expect("start the delete");
                self.reported(&accepted.job_run.id).await
            }
            DeletePath::ChosenBatch => {
                let preview = self
                    .app
                    .preview_delete_media_files(&self.admin, &file_ids)
                    .await
                    .expect("preview the file");
                let accepted = self
                    .app
                    .start_delete_media_files_job(
                        &self.admin,
                        &file_ids,
                        delete_from_disk,
                        confirmed(preview.preview.fingerprint),
                        MediaFileDisposal::Permanent,
                        stop_monitoring,
                    )
                    .await
                    .expect("start the delete");
                self.reported(&accepted.job_run.id).await
            }
        }
    }

    /// Delete one file the way the Arr-compatible API does: that file only,
    /// with no choice about monitoring in the request.
    async fn delete_as_an_arr(&self, file_id: &str) -> Reported {
        let accepted = self
            .app
            .start_remove_media_file_only_job(&self.admin, file_id)
            .await
            .expect("start the delete");
        self.reported(&accepted.job_run.id).await
    }

    /// A monitored film linked into the fixture's series.
    async fn series_movie(&self, name: &str) -> String {
        self.app
            .services
            .catalog
            .shows
            .upsert_series_movie_link(test_series_movie_link(
                &self.title_id,
                name,
                Some(2026),
                None,
                None,
            ))
            .await
            .expect("link the film into the series")
            .id
    }

    /// A file of the series movie `link_id`, and of `episode_ids` too.
    async fn series_movie_file(
        &self,
        name: &str,
        link_id: &str,
        episode_ids: &[&str],
        role: MediaFileRole,
    ) -> String {
        let file_id = self
            .add_file_with_role(
                &format!("Emberfall/Specials/{name}.mkv"),
                episode_ids,
                role,
                name.as_bytes(),
            )
            .await;
        self.media_files
            .link_file_to_series_movie(&file_id, link_id)
            .await
            .expect("link the file to the film");
        file_id
    }

    async fn series_movie_is_monitored(&self, link_id: &str) -> bool {
        self.app
            .services
            .catalog
            .shows
            .get_series_movie_link_by_id(link_id)
            .await
            .expect("read the film")
            .expect("the film stays linked")
            .monitored
    }

    async fn film_file(&self, name: &str, role: MediaFileRole) -> String {
        self.add_file_with_role(
            &format!("Emberfall (2026)/{name}.mkv"),
            &[],
            role,
            name.as_bytes(),
        )
        .await
    }
}

async fn file_of_episode(fixture: &EpisodeDeleteFixture, episode_id: &str) -> String {
    fixture
        .media_files
        .store
        .lock()
        .await
        .iter()
        .find(|file| file.episode_id.as_deref() == Some(episode_id))
        .expect("the episode has a file")
        .id
        .clone()
}

#[tokio::test]
async fn the_librarys_choice_wins_then_its_facets_then_stop() {
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        let fixture = seed_episode_delete_fixture_for(facet.clone()).await;
        let library_id = scryer_domain::default_library_id_for_facet(&facet);
        let resolved = || async {
            let settings = fixture
                .app
                .get_library_settings(&fixture.admin, &library_id)
                .await
                .expect("load the library's settings");
            (
                settings.after_file_delete_override,
                settings.after_file_delete,
            )
        };
        let preview_default = || async {
            fixture
                .app
                .stop_monitoring_default_for_titles(
                    &fixture.admin,
                    std::slice::from_ref(&fixture.title_id),
                )
                .await
                .expect("resolve the preview default")
        };

        assert_eq!(
            fixture
                .app
                .get_media_settings(&fixture.admin, facet.clone())
                .await
                .expect("load the facet's settings")
                .after_file_delete,
            AfterFileDelete::StopMonitoring
        );
        assert_eq!(resolved().await, (None, AfterFileDelete::StopMonitoring));
        assert_eq!(preview_default().await, StopMonitoringDefault::Stop);

        fixture
            .set_facet_choice(facet.clone(), AfterFileDelete::KeepMonitoring)
            .await;
        assert_eq!(resolved().await, (None, AfterFileDelete::KeepMonitoring));
        assert_eq!(preview_default().await, StopMonitoringDefault::Keep);

        fixture
            .set_library_choice(&library_id, Some(AfterFileDelete::StopMonitoring))
            .await;
        assert_eq!(
            resolved().await,
            (
                Some(AfterFileDelete::StopMonitoring),
                AfterFileDelete::StopMonitoring
            )
        );
        assert_eq!(preview_default().await, StopMonitoringDefault::Stop);

        fixture.set_library_choice(&library_id, None).await;
        assert_eq!(resolved().await, (None, AfterFileDelete::KeepMonitoring));
    }
}

#[tokio::test]
async fn an_unknown_stored_choice_falls_to_the_next_tier() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        Arc::new(StoredQualityProfileRepo::default()),
        Arc::new(MockIndexerClient),
    );
    for (scope, value) in [
        (library_id.as_str(), "\"forget_it\""),
        ("movie", "\"keep_monitoring\""),
    ] {
        settings
            .set_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::AFTER_FILE_DELETE_KEY,
                scope,
                value,
            )
            .await;
    }
    let loaded = app
        .get_library_settings(&user, &library_id)
        .await
        .expect("an unknown value is not an error");
    assert_eq!(loaded.after_file_delete_override, None);
    assert_eq!(loaded.after_file_delete, AfterFileDelete::KeepMonitoring);

    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::AFTER_FILE_DELETE_KEY,
            "movie",
            "\"forget_it\"",
        )
        .await;
    assert_eq!(
        app.get_media_settings(&user, MediaFacet::Movie)
            .await
            .expect("an unknown value is not an error")
            .after_file_delete,
        AfterFileDelete::StopMonitoring
    );
}

#[tokio::test]
async fn every_path_follows_the_setting_and_the_requests_own_choice_for_an_episode() {
    for path in EPISODE_PATHS {
        for (setting, request, stops) in [
            (AfterFileDelete::StopMonitoring, None, true),
            (AfterFileDelete::KeepMonitoring, None, false),
            (AfterFileDelete::StopMonitoring, Some(false), false),
            (AfterFileDelete::KeepMonitoring, Some(true), true),
        ] {
            let case = format!("{path:?} {setting:?} {request:?}");
            let setup = scoped_lifecycle_fixture().await;
            let f = &setup.fixture;
            f.set_facet_choice(MediaFacet::Series, setting).await;
            let episode_id = setup.episodes[2].id.clone();
            let sibling_id = setup.episodes[3].id.clone();
            let season_id = setup.seasons[1].id.clone();
            let file_id = file_of_episode(f, &episode_id).await;

            let reported = f
                .delete_through(path, &file_id, Some(&episode_id), true, request)
                .await;
            assert!(!f.remaining_file_ids().await.contains(&file_id), "{case}");
            assert_eq!(
                reported,
                Reported {
                    episodes: stops.then(|| episode_id.clone()).into_iter().collect(),
                    ..Default::default()
                },
                "{case}"
            );
            assert_eq!(
                episode_is_monitored(&f.app, &episode_id).await,
                !stops,
                "{case}"
            );
            assert!(episode_is_monitored(&f.app, &sibling_id).await, "{case}");
            assert!(collection_is_monitored(&f.app, &season_id).await, "{case}");

            // The season's last monitored episode takes the season with it.
            let sibling_file = file_of_episode(f, &sibling_id).await;
            let reported = f
                .delete_through(path, &sibling_file, Some(&sibling_id), true, request)
                .await;
            assert_eq!(
                reported.seasons,
                stops
                    .then(|| season_id.clone())
                    .into_iter()
                    .collect::<Vec<_>>(),
                "{case}"
            );
            assert_eq!(
                collection_is_monitored(&f.app, &season_id).await,
                !stops,
                "{case}"
            );
            assert!(f.title_is_monitored(&f.title_id).await, "{case}");
        }
    }
}

#[tokio::test]
async fn every_path_follows_the_setting_and_the_requests_own_choice_for_a_film() {
    for path in FILM_PATHS {
        for (setting, request, stops) in [
            (AfterFileDelete::StopMonitoring, None, true),
            (AfterFileDelete::KeepMonitoring, None, false),
            (AfterFileDelete::StopMonitoring, Some(false), false),
            (AfterFileDelete::KeepMonitoring, Some(true), true),
        ] {
            let case = format!("{path:?} {setting:?} {request:?}");
            let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
            f.set_facet_choice(MediaFacet::Movie, setting).await;
            let file_id = f.film_file("Emberfall", MediaFileRole::Primary).await;

            let reported = f.delete_through(path, &file_id, None, true, request).await;
            assert!(f.remaining_file_ids().await.is_empty(), "{case}");
            assert_eq!(
                reported,
                Reported {
                    films: stops.then(|| f.title_id.clone()).into_iter().collect(),
                    ..Default::default()
                },
                "{case}"
            );
            assert_eq!(f.title_is_monitored(&f.title_id).await, !stops, "{case}");
        }
    }
}

#[tokio::test]
async fn a_film_stops_only_with_its_last_main_file() {
    for path in FILM_PATHS {
        let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
        let first = f.film_file("Emberfall 1080p", MediaFileRole::Primary).await;
        let second = f.film_file("Emberfall 2160p", MediaFileRole::Primary).await;
        let version = f
            .film_file("Emberfall cut", MediaFileRole::Additional)
            .await;
        let kept_version = f
            .film_file("Emberfall alt", MediaFileRole::Additional)
            .await;

        for file_id in [&version, &first] {
            let reported = f.delete_through(path, file_id, None, true, None).await;
            assert_eq!(reported, Reported::default(), "{path:?}");
            assert!(f.title_is_monitored(&f.title_id).await, "{path:?}");
        }
        let reported = f.delete_through(path, &second, None, true, None).await;
        assert_eq!(reported.films, vec![f.title_id.clone()], "{path:?}");
        assert!(!f.title_is_monitored(&f.title_id).await, "{path:?}");
        assert_eq!(f.remaining_file_ids().await, vec![kept_version], "{path:?}");
    }
}

#[tokio::test]
async fn an_arr_file_delete_follows_the_setting_for_an_episode() {
    for (setting, stops) in [
        (AfterFileDelete::StopMonitoring, true),
        (AfterFileDelete::KeepMonitoring, false),
    ] {
        let setup = scoped_lifecycle_fixture().await;
        let f = &setup.fixture;
        f.set_facet_choice(MediaFacet::Series, setting).await;
        let episode_id = setup.episodes[2].id.clone();
        let sibling_id = setup.episodes[3].id.clone();
        let file_id = file_of_episode(f, &episode_id).await;

        let reported = f.delete_as_an_arr(&file_id).await;
        assert!(!f.remaining_file_ids().await.contains(&file_id));
        assert_eq!(
            reported,
            Reported {
                episodes: stops.then(|| episode_id.clone()).into_iter().collect(),
                ..Default::default()
            },
            "{setting:?}"
        );
        assert_eq!(
            episode_is_monitored(&f.app, &episode_id).await,
            !stops,
            "{setting:?}"
        );
        assert!(
            episode_is_monitored(&f.app, &sibling_id).await,
            "{setting:?}"
        );
    }
}

#[tokio::test]
async fn an_arr_file_delete_follows_the_setting_for_a_film() {
    for (setting, stops) in [
        (AfterFileDelete::StopMonitoring, true),
        (AfterFileDelete::KeepMonitoring, false),
    ] {
        let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
        // The library's own choice, over the opposite one of its facet.
        f.set_facet_choice(
            MediaFacet::Movie,
            if stops {
                AfterFileDelete::KeepMonitoring
            } else {
                AfterFileDelete::StopMonitoring
            },
        )
        .await;
        f.set_library_choice(
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            Some(setting),
        )
        .await;
        let file_id = f.film_file("Emberfall", MediaFileRole::Primary).await;

        let reported = f.delete_as_an_arr(&file_id).await;
        assert!(f.remaining_file_ids().await.is_empty());
        assert_eq!(
            reported,
            Reported {
                films: stops.then(|| f.title_id.clone()).into_iter().collect(),
                ..Default::default()
            },
            "{setting:?}"
        );
        assert_eq!(
            f.title_is_monitored(&f.title_id).await,
            !stops,
            "{setting:?}"
        );
    }
}

/// An anime film is a film of its series too, so both episode facets are here.
#[tokio::test]
async fn a_film_linked_into_a_series_follows_the_setting_on_every_path() {
    for facet in [MediaFacet::Series, MediaFacet::Anime] {
        for path in FILM_PATHS {
            for (setting, request, stops) in [
                (AfterFileDelete::StopMonitoring, None, true),
                (AfterFileDelete::KeepMonitoring, None, false),
                (AfterFileDelete::StopMonitoring, Some(false), false),
                (AfterFileDelete::KeepMonitoring, Some(true), true),
            ] {
                let case = format!("{facet:?} {path:?} {setting:?} {request:?}");
                let f = seed_episode_delete_fixture_for(facet.clone()).await;
                f.set_facet_choice(facet.clone(), setting).await;
                let link_id = f.series_movie("Emberfall Ashes").await;
                let other_id = f.series_movie("Emberfall Cinders").await;
                let file_id = f
                    .series_movie_file("Ashes", &link_id, &[], MediaFileRole::Primary)
                    .await;

                let reported = f.delete_through(path, &file_id, None, true, request).await;
                assert!(f.remaining_file_ids().await.is_empty(), "{case}");
                assert_eq!(
                    reported,
                    Reported {
                        series_movies: stops.then(|| link_id.clone()).into_iter().collect(),
                        ..Default::default()
                    },
                    "{case}"
                );
                assert_eq!(
                    f.series_movie_is_monitored(&link_id).await,
                    !stops,
                    "{case}"
                );
                assert!(f.series_movie_is_monitored(&other_id).await, "{case}");
                assert!(f.title_is_monitored(&f.title_id).await, "{case}");
            }
        }
    }
}

#[tokio::test]
async fn a_film_linked_into_a_series_stops_only_with_its_last_main_file() {
    for path in FILM_PATHS {
        let f = seed_episode_delete_fixture().await;
        let link_id = f.series_movie("Emberfall Ashes").await;
        let first = f
            .series_movie_file("Ashes 1080p", &link_id, &[], MediaFileRole::Primary)
            .await;
        let second = f
            .series_movie_file("Ashes 2160p", &link_id, &[], MediaFileRole::Primary)
            .await;
        let version = f
            .series_movie_file("Ashes cut", &link_id, &[], MediaFileRole::Additional)
            .await;
        f.series_movie_file("Ashes alt", &link_id, &[], MediaFileRole::Additional)
            .await;

        for file_id in [&version, &first] {
            let reported = f.delete_through(path, file_id, None, true, None).await;
            assert_eq!(reported, Reported::default(), "{path:?}");
            assert!(f.series_movie_is_monitored(&link_id).await, "{path:?}");
        }
        let reported = f.delete_through(path, &second, None, true, None).await;
        assert_eq!(reported.series_movies, vec![link_id.clone()], "{path:?}");
        assert!(!f.series_movie_is_monitored(&link_id).await, "{path:?}");
    }
}

/// A special that is the film: one file of the episode and of the film.
#[tokio::test]
async fn a_file_of_an_episode_and_a_film_stops_both() {
    for path in EPISODE_PATHS {
        let setup = scoped_lifecycle_fixture().await;
        let f = &setup.fixture;
        let episode_id = setup.episodes[2].id.clone();
        f.media_files
            .store
            .lock()
            .await
            .retain(|file| file.episode_id.as_deref() != Some(episode_id.as_str()));
        let link_id = f.series_movie("Emberfall Ashes").await;
        let file_id = f
            .series_movie_file("Ashes", &link_id, &[&episode_id], MediaFileRole::Primary)
            .await;

        let reported = f
            .delete_through(path, &file_id, Some(&episode_id), true, None)
            .await;
        assert_eq!(
            reported,
            Reported {
                episodes: vec![episode_id.clone()],
                series_movies: vec![link_id.clone()],
                ..Default::default()
            },
            "{path:?}"
        );
        assert!(!episode_is_monitored(&f.app, &episode_id).await, "{path:?}");
        assert!(!f.series_movie_is_monitored(&link_id).await, "{path:?}");
    }
}

#[tokio::test]
async fn an_additional_version_alone_never_changes_a_films_monitoring() {
    for path in FILM_PATHS {
        let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
        let version = f
            .film_file("Emberfall cut", MediaFileRole::Additional)
            .await;
        // Even asked for outright: no main file was deleted.
        let reported = f
            .delete_through(path, &version, None, true, Some(true))
            .await;
        assert_eq!(reported, Reported::default(), "{path:?}");
        assert!(f.title_is_monitored(&f.title_id).await, "{path:?}");
    }
}

#[tokio::test]
async fn an_episode_with_two_files_stops_when_the_second_goes() {
    for path in [
        DeletePath::Direct,
        DeletePath::SingleJob,
        DeletePath::ChosenBatch,
    ] {
        let setup = scoped_lifecycle_fixture().await;
        let f = &setup.fixture;
        let episode_id = setup.episodes[2].id.clone();
        let first = file_of_episode(f, &episode_id).await;
        let second = f
            .add_episode_file(
                "Emberfall/Season 01/Emberfall - second cut.mkv",
                &episode_id,
            )
            .await;

        let reported = f.delete_through(path, &first, None, true, None).await;
        assert_eq!(reported, Reported::default(), "{path:?}");
        assert!(episode_is_monitored(&f.app, &episode_id).await, "{path:?}");

        let reported = f.delete_through(path, &second, None, true, None).await;
        assert_eq!(reported.episodes, vec![episode_id.clone()], "{path:?}");
        assert!(!episode_is_monitored(&f.app, &episode_id).await, "{path:?}");
    }
}

/// A file of two episodes takes both with it, also when only one of them was
/// chosen; an episode that has another file stays.
#[tokio::test]
async fn a_file_of_several_episodes_stops_each_one_it_leaves_without_a_file() {
    for path in EPISODE_PATHS {
        for other_has_a_file in [false, true] {
            let case = format!("{path:?} other has a file: {other_has_a_file}");
            let setup = scoped_lifecycle_fixture().await;
            let f = &setup.fixture;
            let chosen = setup.episodes[2].id.clone();
            let other = setup.episodes[3].id.clone();
            let shared = file_of_episode(f, &chosen).await;
            f.media_files.link_additional_episode(&shared, &other).await;
            if !other_has_a_file {
                f.media_files.store.lock().await.retain(|file| {
                    file.id == shared || file.episode_id.as_deref() != Some(other.as_str())
                });
            }

            let reported = f
                .delete_through(path, &shared, Some(&chosen), true, None)
                .await;
            let mut expected = vec![chosen.clone()];
            if !other_has_a_file {
                expected.push(other.clone());
            }
            expected.sort();
            assert_eq!(reported.episodes, expected, "{case}");
            assert!(!episode_is_monitored(&f.app, &chosen).await, "{case}");
            assert_eq!(
                episode_is_monitored(&f.app, &other).await,
                other_has_a_file,
                "{case}"
            );
        }
    }
}

#[tokio::test]
async fn a_batch_over_two_libraries_follows_each_ones_setting() {
    let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
    let stopping = f.film_file("Emberfall", MediaFileRole::Primary).await;
    let other_root = f.root.with_file_name("other-films");
    let folder = other_root.join("Cinderwake");
    std::fs::create_dir_all(&folder).expect("create the other library");
    let library = f
        .app
        .create_library(
            &f.admin,
            MediaFacet::Movie,
            "Other films".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: other_root.to_string_lossy().into_owned(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create the other library");
    let other_title = f
        .app
        .create_title_without_hydration_in_library(
            &f.admin,
            NewTitle {
                name: "Cinderwake".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .expect("create the other film")
        .title;
    f.app
        .services
        .catalog
        .titles
        .set_folder_path(&other_title.id, &folder.to_string_lossy())
        .await
        .expect("record the other film's folder");
    let other_path = folder.join("Cinderwake.mkv");
    std::fs::write(&other_path, b"other film").expect("write the other film");
    let keeping = f
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: other_title.id.clone(),
            file_path: other_path.to_string_lossy().into_owned(),
            size_bytes: 10,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("catalog the other film");

    let title_ids = [f.title_id.clone(), other_title.id.clone()];
    let default_of = |title_ids: Vec<String>| {
        let (app, admin) = (&f.app, &f.admin);
        async move {
            app.stop_monitoring_default_for_titles(admin, &title_ids)
                .await
                .expect("resolve the default")
        }
    };
    assert_eq!(
        default_of(title_ids.to_vec()).await,
        StopMonitoringDefault::Stop
    );
    f.set_library_choice(&library.id, Some(AfterFileDelete::KeepMonitoring))
        .await;
    assert_eq!(
        default_of(title_ids.to_vec()).await,
        StopMonitoringDefault::Mixed
    );
    assert_eq!(
        default_of(vec![other_title.id.clone()]).await,
        StopMonitoringDefault::Keep
    );
    assert_eq!(
        f.app
            .stop_monitoring_default_for_media_file(&f.admin, &keeping)
            .await
            .expect("resolve one file's default"),
        StopMonitoringDefault::Keep
    );

    let file_ids = [stopping, keeping];
    let preview = f
        .app
        .preview_delete_media_files(&f.admin, &file_ids)
        .await
        .expect("preview both files");
    let accepted = f
        .app
        .start_delete_media_files_job(
            &f.admin,
            &file_ids,
            true,
            confirmed(preview.preview.fingerprint),
            MediaFileDisposal::Permanent,
            None,
        )
        .await
        .expect("start the delete");
    assert_eq!(accepted.accepted_file_ids.len(), 2);
    let reported = f.reported(&accepted.job_run.id).await;
    assert_eq!(reported.films, vec![f.title_id.clone()]);
    assert!(!other_path.exists());
    assert!(!f.title_is_monitored(&f.title_id).await);
    assert!(f.title_is_monitored(&other_title.id).await);
}

#[tokio::test]
async fn a_delete_that_keeps_the_file_on_disk_never_changes_monitoring() {
    for path in EPISODE_PATHS {
        let setup = scoped_lifecycle_fixture().await;
        let f = &setup.fixture;
        let episode_id = setup.episodes[2].id.clone();
        let file_id = file_of_episode(f, &episode_id).await;
        let reported = f
            .delete_through(path, &file_id, Some(&episode_id), false, Some(true))
            .await;
        assert!(!f.remaining_file_ids().await.contains(&file_id));
        assert_eq!(reported, Reported::default(), "{path:?}");
        assert!(episode_is_monitored(&f.app, &episode_id).await, "{path:?}");
    }
    for path in FILM_PATHS {
        let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
        let file_id = f.film_file("Emberfall", MediaFileRole::Primary).await;
        let reported = f
            .delete_through(path, &file_id, None, false, Some(true))
            .await;
        assert_eq!(reported, Reported::default(), "{path:?}");
        assert!(f.title_is_monitored(&f.title_id).await, "{path:?}");
        assert!(f.root.join("Emberfall (2026)/Emberfall.mkv").exists());
    }
}

/// The catalog refuses the delete: nothing is unmonitored for that file.
#[tokio::test]
async fn a_failed_delete_changes_no_monitoring() {
    let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
    let file_id = f.film_file("Emberfall", MediaFileRole::Primary).await;
    f.media_files
        .fail_delete_media_file("injected catalog delete failure")
        .await;
    let preview = f
        .app
        .preview_delete_media_file(&f.admin, &file_id)
        .await
        .expect("preview the file");
    let accepted = f
        .app
        .start_delete_media_file_job(
            &f.admin,
            &file_id,
            true,
            confirmed(preview.fingerprint),
            Some(true),
        )
        .await
        .expect("start the delete");
    let run = f.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Failed, "{run:?}");
    assert!(summary_ids(&f.run_summary(&run), "unmonitoredTitleIds").is_empty());
    assert!(f.title_is_monitored(&f.title_id).await);
}

/// The file's episode has no catalog row, so it cannot be unmonitored. The
/// delete still completes and the run reports nothing unmonitored.
#[tokio::test]
async fn a_failed_unmonitor_leaves_the_delete_done() {
    let f = seed_episode_delete_fixture().await;
    let file_id = f
        .add_episode_file(
            "Emberfall/Season 01/Emberfall - S01E01.mkv",
            "no-such-episode",
        )
        .await;
    let reported = f
        .delete_through(DeletePath::SingleJob, &file_id, None, true, None)
        .await;
    assert_eq!(reported, Reported::default());
    assert!(f.remaining_file_ids().await.is_empty());
}

/// A lifecycle rule unmonitors what it deletes, whatever the setting says.
#[tokio::test]
async fn a_lifecycle_rule_stops_monitoring_under_the_keep_setting() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    f.set_facet_choice(MediaFacet::Series, AfterFileDelete::KeepMonitoring)
        .await;
    f.set_library_choice(
        &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        Some(AfterFileDelete::KeepMonitoring),
    )
    .await;
    let target = &setup.episodes[3];
    let file_id = file_of_episode(f, &target.id).await;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?}; input.facts.monitored; input.facts.has_file }}",
                target.id
            ),
            0,
        )
        .await;
    let report = f
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("run the rule");
    assert_eq!(report.executed, 1, "{report:?}");
    assert!(!f.remaining_file_ids().await.contains(&file_id));
    assert!(!episode_is_monitored(&f.app, &target.id).await);
}

/// Deleting a whole title removes it under either setting and leaves every
/// other title's monitoring alone.
#[tokio::test]
async fn deleting_a_whole_title_does_not_read_the_setting() {
    for choice in [
        AfterFileDelete::StopMonitoring,
        AfterFileDelete::KeepMonitoring,
    ] {
        let f = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
        f.set_facet_choice(MediaFacet::Movie, choice).await;
        f.film_file("Emberfall", MediaFileRole::Primary).await;
        let other = f
            .app
            .add_title(
                &f.admin,
                NewTitle {
                    name: "Cinderwake".into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create the other film");
        let preview = f
            .app
            .preview_delete_title_files(&f.admin, &f.title_id)
            .await
            .expect("preview the title");
        f.app
            .delete_title(&f.admin, &f.title_id, true, confirmed(preview.fingerprint))
            .await
            .expect("delete the title");
        assert!(
            f.app
                .services
                .catalog
                .titles
                .get_by_id(&f.title_id)
                .await
                .expect("read the title")
                .is_none(),
            "{choice:?}"
        );
        assert!(f.title_is_monitored(&other.id).await, "{choice:?}");
    }
}
