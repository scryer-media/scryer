use super::*;

async fn verify_import(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
) -> bool {
    super::verify_import(app, td, files_imported_this_pass)
        .await
        .expect("verification")
}

async fn verify_manual_import(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    expected_mapping_count: Option<usize>,
) -> bool {
    super::verify_manual_import(app, td, files_imported_this_pass, expected_mapping_count)
        .await
        .expect("verification")
}

async fn verify_import_inner(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
) -> bool {
    super::verify_import_inner(app, td, files_imported_this_pass, completed)
        .await
        .expect("verification")
}

async fn verify_import_with_release_evidence(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    release_evidence: &crate::import_workflow::ReleaseEvidence,
) -> bool {
    super::verify_import_inner_with_release_evidence(
        app,
        td,
        files_imported_this_pass,
        None,
        Some(release_evidence),
    )
    .await
    .expect("verification")
}

#[tokio::test]
async fn visible_file_count_reuses_resolved_completed_download() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        temp_dir.path().join("Paper.Lantern.2012.1080p.mkv"),
        b"video",
    )
    .expect("write video");
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("movie"),
    );
    let download_client = test_download_client_with_completed(completed.clone());
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");

    let count = current_visible_video_file_count(&app, &td, Some(&completed)).await;

    assert_eq!(count, 1);
    assert_eq!(
        download_client
            .completed_download_calls
            .load(Ordering::SeqCst),
        0
    );
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        0
    );
}

#[tokio::test]
async fn verify_import_terminalizes_movie_after_one_successful_file() {
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let artifacts = vec![build_artifact(
        "dl-1",
        "movie-file",
        "Paper.Lantern.2012.1080p.mkv",
    )];
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");

    assert!(verify_import(&app, &td, 1).await);
}

/// A scene movie folder ships a `Sample` video beside the feature. The movie
/// path imports only the largest video and records no disposition for the
/// sample, so verification must not demand one for it.
#[tokio::test]
async fn verify_import_terminalizes_movie_when_sample_video_has_no_artifact() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::create_dir_all(temp_dir.path().join("Sample")).expect("create sample dir");
    std::fs::File::create(temp_dir.path().join("Paper.Lantern.2012.1080p.mkv"))
        .expect("create feature")
        .set_len(60 * 1024 * 1024)
        .expect("size feature");
    std::fs::File::create(
        temp_dir
            .path()
            .join("Sample")
            .join("sample-paper.lantern.2012.1080p.mkv"),
    )
    .expect("create sample")
    .set_len(1024 * 1024)
    .expect("size sample");
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let artifacts = vec![build_artifact(
        "dl-1",
        "movie-file",
        "Paper.Lantern.2012.1080p.mkv",
    )];
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("movie"),
    );

    assert!(verify_import_inner(&app, &td, 1, Some(&completed)).await);
}

/// The relaxation is scoped to what the movie path could have imported: the
/// largest visible video still needs its own successful disposition.
#[tokio::test]
async fn verify_import_does_not_terminalize_movie_when_largest_video_has_no_artifact() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::File::create(temp_dir.path().join("Paper.Lantern.2012.1080p.mkv"))
        .expect("create feature")
        .set_len(60 * 1024 * 1024)
        .expect("size feature");
    std::fs::File::create(temp_dir.path().join("Paper.Lantern.2012.Featurette.mkv"))
        .expect("create featurette")
        .set_len(5 * 1024 * 1024)
        .expect("size featurette");
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let artifacts = vec![build_artifact(
        "dl-1",
        "movie-file",
        "Paper.Lantern.2012.Featurette.mkv",
    )];
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("movie"),
    );

    assert!(!verify_import_inner(&app, &td, 1, Some(&completed)).await);
}

fn lantern_cove_release_evidence(
    scope: crate::SubmissionScope,
) -> crate::import_workflow::ReleaseEvidence {
    crate::import_workflow::ReleaseEvidence::ScryerSubmission {
        title_id: "title-1".to_string(),
        facet: "series".to_string(),
        source_title: Some("Lantern.Cove.The.Movie.2019.1080p.WEB-DL".to_string()),
        observed_release_name: None,
        release_size_bytes: None,
        release_listing_json: None,
        purpose: crate::DownloadSubmissionPurpose::Standard,
        scope,
        profile_slot: scryer_domain::ProfileSlot::main(),
    }
}

/// A film linked to a series special, with a smaller bonus video beside it.
fn lantern_cove_series_movie_fixture(
    film_result: &str,
    film_episode_id: Option<&str>,
) -> (
    tempfile::TempDir,
    AppUseCase,
    TrackedDownload,
    CompletedDownload,
) {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::File::create(
        temp_dir
            .path()
            .join("Lantern.Cove.The.Movie.2019.1080p.mkv"),
    )
    .expect("create film")
    .set_len(60 * 1024 * 1024)
    .expect("size film");
    std::fs::File::create(temp_dir.path().join("Lantern.Cove.Creditless.Opening.mkv"))
        .expect("create bonus video")
        .set_len(5 * 1024 * 1024)
        .expect("size bonus video");
    let title = build_title("title-1", "Lantern Cove", MediaFacet::Series);
    let mut film = build_artifact_with_result(
        "dl-1",
        film_episode_id,
        "Lantern.Cove.The.Movie.2019.1080p.mkv",
        film_result,
    );
    film.media_kind = "movie".to_string();
    let app = build_app(vec![title], vec![], vec![], vec![film]);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Cove.The.Movie.2019.1080p.WEB-DL",
    );
    let completed = build_completed_download(
        "Lantern.Cove.The.Movie.2019.1080p.WEB-DL",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );
    (temp_dir, app, td, completed)
}

/// The series-movie import places only the largest video, so a bonus video
/// beside the film must not keep the download from verifying.
#[tokio::test]
async fn verify_import_terminalizes_series_movie_with_unrecorded_bonus_video() {
    let (_temp_dir, app, td, completed) = lantern_cove_series_movie_fixture("imported", None);
    let evidence = lantern_cove_release_evidence(crate::SubmissionScope::SeriesMovie {
        series_movie_link_id: "link-1".to_string(),
    });

    assert!(
        super::verify_import_inner_with_release_evidence(
            &app,
            &td,
            1,
            Some(&completed),
            Some(&evidence),
        )
        .await
        .expect("verification")
    );
    // Without the series-movie scope the bonus video still needs a row.
    assert!(!verify_import_inner(&app, &td, 1, Some(&completed)).await);
}

/// An identical film already in the library is recorded as already present
/// with its linked episode; that settles the download on a later pass too.
#[tokio::test]
async fn verify_import_terminalizes_series_movie_already_present_with_bonus_video() {
    let (_temp_dir, app, td, completed) =
        lantern_cove_series_movie_fixture("already_present", Some("ep-special-1"));
    let evidence = lantern_cove_release_evidence(crate::SubmissionScope::SeriesMovie {
        series_movie_link_id: "link-1".to_string(),
    });

    assert!(
        super::verify_import_inner_with_release_evidence(
            &app,
            &td,
            0,
            Some(&completed),
            Some(&evidence),
        )
        .await
        .expect("verification")
    );
    assert!(
        super::verify_retry_import_with_release_evidence(&app, &td, 0, &completed, &evidence)
            .await
            .expect("verification")
    );
}

const LANTERN_COVE_EXTRACTED_FILM: &str =
    ".scryer-ax-0123456789abcdef/out/Lantern.Cove.The.Movie.2019.1080p.mkv";

/// A film imported out of its download's archives, so it is not in the
/// download folder, with loose extras left there. `film` is the film's row
/// and `extra_rows` any rows the loose extras have.
fn lantern_cove_extracted_film_fixture(
    facet: MediaFacet,
    film: ImportArtifact,
    extra_rows: Vec<ImportArtifact>,
) -> (
    tempfile::TempDir,
    AppUseCase,
    TrackedDownload,
    CompletedDownload,
) {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    for (name, len) in [
        ("Lantern.Cove.Trailer.mkv", 5 * 1024 * 1024),
        ("Lantern.Cove.Creditless.Opening.mkv", 3 * 1024 * 1024),
    ] {
        std::fs::File::create(temp_dir.path().join(name))
            .expect("create extra")
            .set_len(len)
            .expect("size extra");
    }
    let facet_name = if facet == MediaFacet::Movie {
        "movie"
    } else {
        "series"
    };
    let title = build_title("title-1", "Lantern Cove", facet);
    let mut artifacts = vec![film];
    artifacts.extend(extra_rows);
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download(
        "title-1",
        facet_name,
        "Lantern.Cove.The.Movie.2019.1080p.WEB-DL",
    );
    let completed = build_completed_download(
        "Lantern.Cove.The.Movie.2019.1080p.WEB-DL",
        temp_dir.path().to_string_lossy().as_ref(),
        Some(facet_name),
    );
    (temp_dir, app, td, completed)
}

/// The film's row as the import records it: taken from the extraction
/// workspace when `workspace_relative_path` is set.
fn lantern_cove_film_row(result: &str, workspace_relative_path: Option<&str>) -> ImportArtifact {
    let mut film = build_artifact_with_result(
        "dl-1",
        None,
        "lantern.cove.the.movie.2019.1080p.mkv",
        result,
    );
    film.media_kind = "movie".to_string();
    film.workspace_relative_path = workspace_relative_path.map(str::to_string);
    film
}

async fn verifies_automatic_and_retry(
    app: &AppUseCase,
    td: &TrackedDownload,
    completed: &CompletedDownload,
    evidence: &crate::import_workflow::ReleaseEvidence,
) -> (bool, bool) {
    let automatic = super::verify_import_inner_with_release_evidence(
        app,
        td,
        1,
        Some(completed),
        Some(evidence),
    )
    .await
    .expect("verification");
    let retry = super::verify_retry_import_with_release_evidence(app, td, 0, completed, evidence)
        .await
        .expect("verification");
    (automatic, retry)
}

fn lantern_cove_series_movie_scope() -> crate::import_workflow::ReleaseEvidence {
    lantern_cove_release_evidence(crate::SubmissionScope::SeriesMovie {
        series_movie_link_id: "link-1".to_string(),
    })
}

/// A series movie imported out of its archives settles although the
/// trailer and opening left loose in the download folder have no rows.
#[tokio::test]
async fn verify_import_terminalizes_extracted_series_movie_with_loose_extras() {
    let (_temp_dir, app, td, completed) = lantern_cove_extracted_film_fixture(
        MediaFacet::Series,
        lantern_cove_film_row("imported", Some(LANTERN_COVE_EXTRACTED_FILM)),
        vec![],
    );

    assert_eq!(
        verifies_automatic_and_retry(&app, &td, &completed, &lantern_cove_series_movie_scope())
            .await,
        (true, true)
    );
}

#[tokio::test]
async fn verify_import_terminalizes_extracted_movie_with_loose_extras() {
    let (_temp_dir, app, td, completed) = lantern_cove_extracted_film_fixture(
        MediaFacet::Movie,
        lantern_cove_film_row("already_present", Some(LANTERN_COVE_EXTRACTED_FILM)),
        vec![],
    );
    let evidence = lantern_cove_release_evidence(crate::SubmissionScope::Title);

    assert_eq!(
        verifies_automatic_and_retry(&app, &td, &completed, &evidence).await,
        (true, true)
    );
}

/// Loose extras are excused only by a success taken from the workspace: a
/// success for a loose file no longer there, a rejected workspace film, or a
/// rejected loose extra all leave the download unverified.
#[tokio::test]
async fn verify_import_keeps_loose_extras_blocking_without_a_workspace_success() {
    let rejected_trailer = || {
        let mut row =
            build_artifact_with_result("dl-1", None, "lantern.cove.trailer.mkv", "rejected");
        row.media_kind = "movie".to_string();
        row.relative_path = Some("Lantern.Cove.Trailer.mkv".to_string());
        row
    };
    for facet in [MediaFacet::Series, MediaFacet::Movie] {
        let evidence = if facet == MediaFacet::Movie {
            lantern_cove_release_evidence(crate::SubmissionScope::Title)
        } else {
            lantern_cove_series_movie_scope()
        };
        let mut loose_film = lantern_cove_film_row("imported", None);
        loose_film.relative_path = Some("Lantern.Cove.The.Movie.2019.1080p.mkv".to_string());
        for (case, film, extra_rows) in [
            ("loose success, file gone", loose_film, vec![]),
            (
                "rejected workspace film",
                lantern_cove_film_row("rejected", Some(LANTERN_COVE_EXTRACTED_FILM)),
                vec![],
            ),
            (
                "rejected loose extra",
                lantern_cove_film_row("imported", Some(LANTERN_COVE_EXTRACTED_FILM)),
                vec![rejected_trailer()],
            ),
        ] {
            let (_temp_dir, app, td, completed) =
                lantern_cove_extracted_film_fixture(facet.clone(), film, extra_rows);

            assert_eq!(
                verifies_automatic_and_retry(&app, &td, &completed, &evidence).await,
                (false, false),
                "{facet:?}: {case}"
            );
        }
    }
}

fn lantern_cove_series_movie_link(legacy_collection_id: &str) -> scryer_domain::SeriesMovieLink {
    let now = Utc::now();
    scryer_domain::SeriesMovieLink {
        id: "link-1".into(),
        series_title_id: "title-1".into(),
        movie: scryer_domain::MovieEntity {
            id: "movie-lantern-cove".into(),
            title: "Lantern Cove The Movie".into(),
            sort_title: None,
            slug: None,
            year: Some(2019),
            overview: None,
            poster_url: None,
            background_url: None,
            language: None,
            runtime_minutes: None,
            content_status: None,
            studio: None,
            digital_release_date: None,
            imdb_id: None,
            tvdb_id: None,
            tmdb_id: None,
            mal_id: None,
            anidb_id: None,
            ratings: None,
            credits: None,
            created_at: now,
            updated_at: now,
        },
        placement: None,
        narrative_order: None,
        after_season: None,
        before_season: None,
        linked_episode_id: None,
        association_confidence: None,
        continuity_status: None,
        movie_form: Some("movie".into()),
        confidence: None,
        signal_summary: None,
        source: None,
        monitoring_override: None,
        metadata_active: true,
        monitored: true,
        legacy_collection_id: Some(legacy_collection_id.into()),
        tags: Vec::new(),
        created_at: now,
        updated_at: now,
    }
}

/// A grab recorded before series-movie links names the film by a legacy
/// collection id. Only one that resolves to a link gets the largest-video
/// allowance.
#[tokio::test]
async fn verify_import_resolves_a_legacy_collection_scope_to_its_series_movie() {
    let evidence = lantern_cove_release_evidence(crate::SubmissionScope::Collection {
        collection_id: "legacy-lantern-cove-movie".to_string(),
    });
    let (_temp_dir, app, td, completed) = lantern_cove_extracted_film_fixture(
        MediaFacet::Series,
        lantern_cove_film_row("imported", Some(LANTERN_COVE_EXTRACTED_FILM)),
        vec![],
    );

    assert_eq!(
        verifies_automatic_and_retry(&app, &td, &completed, &evidence).await,
        (false, false),
        "no link: every loose video needs a row"
    );

    app.services
        .catalog
        .shows
        .upsert_series_movie_link(lantern_cove_series_movie_link("legacy-lantern-cove-movie"))
        .await
        .expect("link");

    assert_eq!(
        verifies_automatic_and_retry(&app, &td, &completed, &evidence).await,
        (true, true)
    );
}

/// A series movie whose release name names an episode the catalog does not
/// hold leaves the expected episodes unresolved. One success then covers the
/// one video the import could place, so loose extras beside it, or the film
/// itself loose, still settle an automatic pass.
#[tokio::test]
async fn verify_import_settles_an_unresolved_series_movie_with_extras_automatically() {
    let unresolved = |td: &mut TrackedDownload| {
        td.source_title = Some("Lantern.Cove.S00E05.1080p.WEB-DL".to_string());
    };
    let evidence = lantern_cove_series_movie_scope();

    let (_temp_dir, app, mut td, completed) = lantern_cove_extracted_film_fixture(
        MediaFacet::Series,
        lantern_cove_film_row("imported", Some(LANTERN_COVE_EXTRACTED_FILM)),
        vec![],
    );
    unresolved(&mut td);
    assert!(matches!(
        expected_episode_units(&app, &td).await,
        ExpectedEpisodeResolution::Unresolved
    ));
    assert!(
        super::verify_import_inner_with_release_evidence(
            &app,
            &td,
            1,
            Some(&completed),
            Some(&evidence)
        )
        .await
        .expect("verification")
    );

    let (_temp_dir, app, mut td, completed) = lantern_cove_series_movie_fixture("imported", None);
    unresolved(&mut td);
    assert!(
        super::verify_import_inner_with_release_evidence(
            &app,
            &td,
            1,
            Some(&completed),
            Some(&evidence)
        )
        .await
        .expect("verification")
    );
}

/// Episode downloads keep demanding a disposition for every visible video:
/// the automatic importer skips unparseable files without a row.
#[tokio::test]
async fn verify_import_keeps_unrecorded_smaller_video_blocking_for_episode_scope() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::File::create(temp_dir.path().join("Harbor.Lights.S01E01.1080p.mkv"))
        .expect("create episode")
        .set_len(60 * 1024 * 1024)
        .expect("size episode");
    std::fs::File::create(temp_dir.path().join("Harbor.Lights.S01E02.1080p.mkv"))
        .expect("create second episode")
        .set_len(5 * 1024 * 1024)
        .expect("size second episode");
    let title = build_title("title-1", "Harbor Lights", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![build_episode("ep-1", "title-1", "season-1", "1", "1", None)];
    let artifacts = vec![build_artifact(
        "dl-1",
        "ep-1",
        "Harbor.Lights.S01E01.1080p.mkv",
    )];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download("title-1", "series", "Harbor.Lights.S01E01.1080p.WEB-DL");
    let completed = build_completed_download(
        "Harbor.Lights.S01E01.1080p.WEB-DL",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );
    let evidence = crate::import_workflow::ReleaseEvidence::ScryerSubmission {
        title_id: "title-1".to_string(),
        facet: "series".to_string(),
        source_title: Some("Harbor.Lights.S01E01.1080p.WEB-DL".to_string()),
        observed_release_name: None,
        release_size_bytes: None,
        release_listing_json: None,
        purpose: crate::DownloadSubmissionPurpose::Standard,
        scope: crate::SubmissionScope::Episode {
            episode_id: "ep-1".to_string(),
        },
        profile_slot: scryer_domain::ProfileSlot::main(),
    };

    assert!(
        !super::verify_import_inner_with_release_evidence(
            &app,
            &td,
            1,
            Some(&completed),
            Some(&evidence),
        )
        .await
        .expect("verification")
    );
}

#[tokio::test]
async fn verify_import_uses_completed_identity_alias_with_normalized_client_fields() {
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let mut artifact = build_artifact(
        " history-item ",
        "movie-file",
        "Paper.Lantern.2012.1080p.mkv",
    );
    artifact.source_client_id = Some(" Client-A ".to_string());
    artifact.source_system = " NZBGET ".to_string();
    let app = build_app(vec![title], vec![], vec![], vec![artifact]);

    let mut td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    td.client_id = "client-a".to_string();
    td.client_type = "nzbget".to_string();
    td.client_item.download_client_item_id = "queue-item".to_string();
    let mut completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        "/downloads/Paper.Lantern.2012.1080p",
        Some("movie"),
    );
    completed.client_id = "CLIENT-A".to_string();
    completed.download_client_item_id = "history-item".to_string();

    assert!(verify_import_inner(&app, &td, 1, Some(&completed)).await);
}

#[tokio::test]
async fn verify_manual_import_keeps_partial_unresolved_series_blocked() {
    let title = build_title("title-1", "Unparsed Series", MediaFacet::Series);
    let artifacts = vec![build_artifact("dl-1", "file-1", "Part.One.mkv")];
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download("title-1", "series", "Unparsed.Release");

    assert!(!verify_manual_import(&app, &td, 1, Some(2)).await);
}

#[tokio::test]
async fn verify_manual_import_terminalizes_after_successful_retry_for_any_client_type() {
    for client_type in ["nzbget", "qbittorrent"] {
        let title = build_title("title-1", "Upgrade Show", MediaFacet::Series);
        let mut rejected =
            build_artifact_with_result("dl-1", Some("ep-1"), "Upgrade.Show.S01E01.mkv", "rejected");
        rejected.source_system = client_type.to_string();
        let mut td = build_tracked_download("title-1", "series", "Upgrade.Show.S01E01");
        td.client_type = client_type.to_string();
        let rejected_only = build_app(vec![title.clone()], vec![], vec![], vec![rejected.clone()]);
        assert!(!verify_import(&rejected_only, &td, 1).await);

        let mut imported = build_artifact("dl-1", "ep-1", "Upgrade.Show.S01E01.mkv");
        imported.source_system = client_type.to_string();
        let app = build_app(vec![title], vec![], vec![], vec![rejected, imported]);

        assert!(verify_manual_import(&app, &td, 1, Some(1)).await);
    }
}

#[tokio::test]
async fn verify_manual_import_terminalizes_complete_series_movie_source() {
    let title = build_title("title-1", "HarborTales", MediaFacet::Series);
    let artifacts = vec![build_artifact(
        "dl-1",
        "movie-file",
        "HarborTales.The.Movie.mkv",
    )];
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download("title-1", "series", "HarborTales.The.Movie.1990");

    assert!(verify_manual_import(&app, &td, 1, Some(1)).await);
}

#[tokio::test]
async fn verify_import_terminalizes_when_every_artifact_source_is_intentionally_ignored() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let mut episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    episode.monitored = false;
    let artifacts = vec![build_artifact_with_result(
        "dl-1",
        Some("ep-1"),
        "Show.S01E01.mkv",
        "ignored",
    )];
    let app = build_app(vec![title], vec![collection], vec![episode], artifacts);
    let td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_does_not_terminalize_an_ignored_but_monitored_episode() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let artifacts = vec![build_artifact_with_result(
        "dl-1",
        Some("ep-1"),
        "Show.S01E01.mkv",
        "ignored",
    )];
    let app = build_app(vec![title], vec![collection], vec![episode], artifacts);
    let td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");

    assert!(!verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_manual_import_does_not_terminalize_all_ignored_artifacts() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let artifacts = vec![build_artifact_with_result(
        "dl-1",
        Some("ep-1"),
        "Show.S01E01.mkv",
        "ignored",
    )];
    let app = build_app(vec![title], vec![collection], vec![episode], artifacts);
    let td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");

    assert!(!verify_manual_import(&app, &td, 0, Some(1)).await);
}

#[tokio::test]
async fn verify_import_does_not_terminalize_ignored_artifacts_for_a_stale_title() {
    let title = build_title("title-2", "Replacement Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-2", "1");
    let episode = build_episode("ep-2", "title-2", "season-1", "1", "1", None);
    let artifacts = vec![build_artifact_with_result(
        "dl-1",
        Some("ep-1"),
        "Show.S01E01.mkv",
        "ignored",
    )];
    let app = build_app(vec![title], vec![collection], vec![episode], artifacts);
    let td = build_tracked_download("title-2", "series", "Replacement.Show.S01E01.1080p.WEB-DL");

    assert!(!verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_manual_import_does_not_credit_an_ignored_source_as_successful_coverage() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode("ep-1", "title-1", "season-1", "1", "1", None),
        build_episode("ep-2", "title-1", "season-1", "1", "2", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-1", "Show.S01E01.mkv"),
        build_artifact_with_result("dl-1", Some("ep-2"), "Show.S01E02.mkv", "ignored"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download("title-1", "series", "Show.S01.Complete.1080p.WEB-DL");

    assert!(!verify_manual_import(&app, &td, 1, Some(2)).await);
}

/// Writes full-size (sparse) videos so the series sample filter keeps them visible.
fn write_fixture_videos(dir: &std::path::Path, file_names: &[&str]) {
    for file_name in file_names {
        std::fs::File::create(dir.join(file_name))
            .expect("create fixture video")
            .set_len(60 * 1024 * 1024)
            .expect("size fixture video");
    }
}

fn fixture_show_manual_app(
    dest_dir: &std::path::Path,
    release_title: &str,
    artifacts: Vec<ImportArtifact>,
) -> (AppUseCase, CompletedDownload) {
    let title = build_title("title-1", "Fixture Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode("ep-1", "title-1", "season-1", "1", "1", None),
        build_episode("ep-2", "title-1", "season-1", "1", "2", None),
    ];
    let completed = build_completed_download(
        release_title,
        dest_dir.to_string_lossy().as_ref(),
        Some("series"),
    );
    let download_client = test_download_client_with_completed(completed.clone());
    let app = build_app_with_download_client(
        vec![title],
        vec![collection],
        episodes,
        artifacts,
        download_client,
    );
    (app, completed)
}

/// Manual import records rows only for the files the operator mapped. A
/// featurette left in the job folder has no row and must not keep the
/// download from verifying once every mapping landed.
#[tokio::test]
async fn verify_manual_import_ignores_unrecorded_leftover_series_video() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    write_fixture_videos(
        temp_dir.path(),
        &[
            "Fixture.Show.S01E01.mkv",
            "Fixture.Show.S01E02.mkv",
            "Fixture.Show.S01.Featurette.mkv",
        ],
    );
    let artifacts = vec![
        build_artifact("dl-1", "ep-1", "Fixture.Show.S01E01.mkv"),
        build_artifact("dl-1", "ep-2", "Fixture.Show.S01E02.mkv"),
    ];
    let release_title = "Fixture.Show.S01.1080p.WEB-DL";
    let (app, completed) = fixture_show_manual_app(temp_dir.path(), release_title, artifacts);
    let td = build_tracked_download("title-1", "series", release_title);

    assert!(verify_manual_import(&app, &td, 2, Some(2)).await);

    // Automatic verification is unchanged: the importer skips unparseable
    // files without a row, so an unrecorded video still blocks there.
    let loaded = import_artifacts_for_completed_download(&app, &td, Some(&completed))
        .await
        .expect("load import artifacts");
    assert_eq!(
        visible_source_files_have_terminal_dispositions(
            &app,
            &td,
            &loaded,
            Some(&completed),
            false,
        )
        .await,
        Some(false)
    );
    assert!(!verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

/// A visible source that does carry rows still needs a terminal disposition:
/// a rejected mapping keeps the manual import blocked.
#[tokio::test]
async fn verify_manual_import_keeps_rejected_mapping_blocked() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    write_fixture_videos(
        temp_dir.path(),
        &["Fixture.Show.S01E01.mkv", "Fixture.Show.S01E02.mkv"],
    );
    let artifacts = vec![
        build_artifact("dl-1", "ep-1", "Fixture.Show.S01E01.mkv"),
        build_artifact_with_result("dl-1", Some("ep-2"), "Fixture.Show.S01E02.mkv", "rejected"),
    ];
    let release_title = "Fixture.Show.S01.1080p.WEB-DL";
    let (app, completed) = fixture_show_manual_app(temp_dir.path(), release_title, artifacts);
    let td = build_tracked_download("title-1", "series", release_title);

    let loaded = import_artifacts_for_completed_download(&app, &td, Some(&completed))
        .await
        .expect("load import artifacts");
    assert_eq!(
        visible_source_files_have_terminal_dispositions(
            &app,
            &td,
            &loaded,
            Some(&completed),
            true,
        )
        .await,
        Some(false)
    );
    assert!(!verify_manual_import(&app, &td, 1, Some(2)).await);
}

/// An alternate cut that parses to an episode another file already imported
/// adds no uncovered episode, so it must not block the manual import.
#[tokio::test]
async fn verify_manual_import_ignores_leftover_for_already_imported_episode() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    write_fixture_videos(
        temp_dir.path(),
        &["Fixture.Show.S01E01.mkv", "Fixture.Show.S01E01.Alt.mkv"],
    );
    let artifacts = vec![build_artifact("dl-1", "ep-1", "Fixture.Show.S01E01.mkv")];
    let release_title = "Fixture.Show.S01E01.1080p.WEB-DL";
    let (app, completed) = fixture_show_manual_app(temp_dir.path(), release_title, artifacts);
    let td = build_tracked_download("title-1", "series", release_title);

    let loaded = import_artifacts_for_completed_download(&app, &td, Some(&completed))
        .await
        .expect("load import artifacts");
    assert!(
        matches!(visible_source_episode_units(&app, &td, &loaded, Some(&completed)).await, SourceVideoEpisodeResolution::Resolved(ref units)
            if *units == HashSet::from(["ep-1".to_string()]))
    );
    assert!(verify_manual_import(&app, &td, 1, Some(1)).await);
}

/// The leftover relaxation is series-only: a manual movie import still needs
/// its largest visible video to carry a successful disposition.
#[tokio::test]
async fn verify_manual_import_keeps_movie_largest_video_rule() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::File::create(temp_dir.path().join("Fixture.Film.2012.1080p.mkv"))
        .expect("create feature")
        .set_len(60 * 1024 * 1024)
        .expect("size feature");
    std::fs::File::create(temp_dir.path().join("Fixture.Film.2012.Featurette.mkv"))
        .expect("create featurette")
        .set_len(5 * 1024 * 1024)
        .expect("size featurette");
    let title = build_title("title-1", "Fixture Film", MediaFacet::Movie);
    let artifacts = vec![build_artifact(
        "dl-1",
        "movie-file",
        "Fixture.Film.2012.Featurette.mkv",
    )];
    let completed = build_completed_download(
        "Fixture.Film.2012.1080p",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("movie"),
    );
    let download_client = test_download_client_with_completed(completed);
    let app =
        build_app_with_download_client(vec![title], vec![], vec![], artifacts, download_client);
    let td = build_tracked_download("title-1", "movie", "Fixture.Film.2012.1080p");

    assert!(!verify_manual_import(&app, &td, 1, Some(1)).await);
}

const SEEDING_PACK_RELEASE: &str = "Fixture.Show.S01.1080p.WEB-DL";

/// A season pack still seeding: every episode video stays in the folder after
/// the operator imports the ones they mapped.
fn seeding_pack_manual_app(
    dest_dir: &std::path::Path,
    artifacts: Vec<ImportArtifact>,
) -> (AppUseCase, CompletedDownload) {
    write_fixture_videos(
        dest_dir,
        &[
            "Fixture.Show.S01E01.mkv",
            "Fixture.Show.S01E02.mkv",
            "Fixture.Show.S01E03.mkv",
            "Fixture.Show.S01E04.mkv",
        ],
    );
    let title = build_title("title-1", "Fixture Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = (1..=4)
        .map(|number| {
            build_episode(
                &format!("ep-{number}"),
                "title-1",
                "season-1",
                "1",
                &number.to_string(),
                None,
            )
        })
        .collect();
    let completed = build_completed_download(
        SEEDING_PACK_RELEASE,
        dest_dir.to_string_lossy().as_ref(),
        Some("series"),
    );
    let download_client = test_download_client_with_completed(completed.clone());
    let app = build_app_with_download_client(
        vec![title],
        vec![collection],
        episodes,
        artifacts,
        download_client,
    );
    (app, completed)
}

fn mapped_subset_artifacts() -> Vec<ImportArtifact> {
    vec![
        build_artifact("dl-1", "ep-1", "Fixture.Show.S01E01.mkv"),
        build_artifact("dl-1", "ep-2", "Fixture.Show.S01E02.mkv"),
    ]
}

async fn reconcile_manual_import(
    app: &AppUseCase,
    td: TrackedDownload,
    files_imported_this_pass: usize,
    expected_mapping_count: Option<usize>,
) -> (bool, TrackedDownload) {
    let actor = scryer_domain::User::new_admin("synthetic-operator");
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    let id = td.id.clone();
    let download_id = tracker.insert_for_tests(td);
    let (reply, response) = tokio::sync::oneshot::channel();
    crate::integration::workflow::run_tracked_download_command_for_tests(
        app,
        &actor,
        &mut tracker,
        crate::tracked_downloads::TrackedDownloadCommand::ReconcileManualImport {
            id,
            canonical_download_id: Some(download_id),
            files_imported_this_pass,
            expected_mapping_count,
            reply,
        },
    )
    .await;
    let terminalized = response
        .await
        .expect("reconcile reply")
        .expect("reconcile manual import");
    let td = tracker
        .get_by_download_id(download_id)
        .expect("tracked download stays cached")
        .clone();
    (terminalized, td)
}

fn blocked_seeding_pack_download() -> TrackedDownload {
    let mut td = build_tracked_download("title-1", "series", SEEDING_PACK_RELEASE);
    td.state = TrackedDownloadState::ImportBlocked;
    td.status = TrackedDownloadStatus::Warning;
    td
}

/// The operator mapped two episodes of a pack that is still seeding. Both
/// landed, so the mapping is complete even though the other episode videos
/// stay in the folder unmapped. It is not proof of the whole pack.
#[tokio::test]
async fn verify_manual_import_accepts_a_fully_landed_subset_of_a_seeding_pack() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (app, completed) = seeding_pack_manual_app(temp_dir.path(), mapped_subset_artifacts());
    let td = blocked_seeding_pack_download();

    assert!(verify_manual_import(&app, &td, 2, Some(2)).await);
    assert_eq!(
        verify_released_hold_outcome(&app, &td, &completed, None, Some(2))
            .await
            .expect("released hold verification"),
        VerificationOutcome::Fallback
    );

    let (terminalized, td) = reconcile_manual_import(&app, td, 2, Some(2)).await;
    assert!(terminalized);
    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert_eq!(td.status, TrackedDownloadStatus::Ok);
}

/// Earlier imports cannot stand in for a mapping of this pass that did not
/// land: the pass must report every mapped file imported.
#[tokio::test]
async fn verify_manual_import_subset_needs_every_mapping_of_the_pass_imported() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (app, _) = seeding_pack_manual_app(temp_dir.path(), mapped_subset_artifacts());
    let td = blocked_seeding_pack_download();

    assert!(!verify_manual_import(&app, &td, 1, Some(2)).await);
}

#[tokio::test]
async fn verify_manual_import_subset_with_a_rejected_mapping_stays_blocked() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let mut artifacts = mapped_subset_artifacts();
    artifacts.push(build_artifact_with_result(
        "dl-1",
        Some("ep-3"),
        "Fixture.Show.S01E03.mkv",
        "rejected",
    ));
    let (app, _) = seeding_pack_manual_app(temp_dir.path(), artifacts);
    let td = blocked_seeding_pack_download();

    assert!(!verify_manual_import(&app, &td, 2, Some(3)).await);
    let (terminalized, td) = reconcile_manual_import(&app, td, 2, Some(3)).await;
    assert!(!terminalized);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
}

/// A rejection recorded for a source that is no longer in the folder was not
/// part of a pass whose every mapping landed, so it does not hold the block.
/// A released hold has no pass to scope it and keeps it blocking.
#[tokio::test]
async fn verify_manual_import_subset_ignores_a_departed_rejection_only_for_a_landed_pass() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let mut artifacts = mapped_subset_artifacts();
    artifacts.push(build_artifact_with_result(
        "dl-1",
        Some("ep-3"),
        "Fixture.Show.S01E03.Repack.mkv",
        "rejected",
    ));
    let (app, completed) = seeding_pack_manual_app(temp_dir.path(), artifacts);
    let td = blocked_seeding_pack_download();

    assert!(verify_manual_import(&app, &td, 2, Some(2)).await);
    assert_eq!(
        verify_released_hold_outcome(&app, &td, &completed, None, Some(2))
            .await
            .expect("released hold verification"),
        VerificationOutcome::NotProven
    );
}

/// The automatic pass imported two episodes and rejected a third that stays
/// in the seeding folder. The operator then mapped only the fourth. Once that
/// mapping landed, the earlier rejection of a file the operator left alone no
/// longer keeps the download blocked, so it finalizes as imported and reaches
/// cleanup.
#[tokio::test]
async fn manual_import_after_a_partial_automatic_pass_finalizes_past_its_rejections() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let mut artifacts = mapped_subset_artifacts();
    artifacts.push(build_artifact_with_result(
        "dl-1",
        Some("ep-3"),
        "Fixture.Show.S01E03.mkv",
        "rejected",
    ));
    artifacts.push(build_artifact("dl-1", "ep-4", "Fixture.Show.S01E04.mkv"));
    let (app, completed) = seeding_pack_manual_app(temp_dir.path(), artifacts);
    let td = blocked_seeding_pack_download();

    assert!(verify_manual_import(&app, &td, 1, Some(1)).await);
    // Without a pass of its own the earlier rejection still blocks.
    assert_eq!(
        verify_released_hold_outcome(&app, &td, &completed, None, Some(1))
            .await
            .expect("released hold verification"),
        VerificationOutcome::NotProven
    );

    let (terminalized, td) = reconcile_manual_import(&app, td, 1, Some(1)).await;
    assert!(terminalized);
    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert_eq!(td.status, TrackedDownloadStatus::Ok);
}

/// An earlier rejection is left out only when the pass landed in full: a
/// mapping of this pass that did not land keeps it blocking.
#[tokio::test]
async fn manual_import_short_of_its_mappings_keeps_earlier_rejections_blocking() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let mut artifacts = mapped_subset_artifacts();
    artifacts.push(build_artifact_with_result(
        "dl-1",
        Some("ep-3"),
        "Fixture.Show.S01E03.mkv",
        "rejected",
    ));
    artifacts.push(build_artifact("dl-1", "ep-4", "Fixture.Show.S01E04.mkv"));
    let (app, _) = seeding_pack_manual_app(temp_dir.path(), artifacts);
    let td = blocked_seeding_pack_download();

    assert!(!verify_manual_import(&app, &td, 1, Some(2)).await);
    let (terminalized, td) = reconcile_manual_import(&app, td, 1, Some(2)).await;
    assert!(!terminalized);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
}

/// The operator's scope applies only to manual mappings: automatic
/// verification of the same folder still needs every visible episode.
#[tokio::test]
async fn verify_import_of_a_seeding_pack_subset_stays_unproven_outside_manual_mode() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (app, completed) = seeding_pack_manual_app(temp_dir.path(), mapped_subset_artifacts());
    let td = blocked_seeding_pack_download();

    assert!(!verify_import_inner(&app, &td, 2, Some(&completed)).await);
    assert_eq!(
        verify_released_hold_outcome(&app, &td, &completed, None, None)
            .await
            .expect("released hold verification"),
        VerificationOutcome::NotProven
    );
}

/// With no mapping count there is no statement of scope, so the unmapped
/// episode videos keep the manual import blocked as before.
#[tokio::test]
async fn verify_manual_import_subset_without_a_mapping_count_stays_blocked() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (app, _) = seeding_pack_manual_app(temp_dir.path(), mapped_subset_artifacts());
    let td = blocked_seeding_pack_download();

    assert!(!verify_manual_import(&app, &td, 2, None).await);
}

/// Mapping every episode of the pack is still proof of the whole.
#[tokio::test]
async fn verify_manual_import_of_a_whole_seeding_pack_is_proven() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let artifacts = (1..=4)
        .map(|number| {
            build_artifact(
                "dl-1",
                &format!("ep-{number}"),
                &format!("Fixture.Show.S01E0{number}.mkv"),
            )
        })
        .collect();
    let (app, completed) = seeding_pack_manual_app(temp_dir.path(), artifacts);
    let td = blocked_seeding_pack_download();

    assert_eq!(
        verify_released_hold_outcome(&app, &td, &completed, None, Some(4))
            .await
            .expect("released hold verification"),
        VerificationOutcome::Proven
    );
}

#[tokio::test]
async fn verify_import_excludes_only_currently_unmonitored_ignored_episodes_from_wanted_coverage() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let imported_episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let mut ignored_episode = build_episode("ep-2", "title-1", "season-1", "1", "2", None);
    ignored_episode.monitored = false;
    let artifacts = vec![
        build_artifact("dl-1", "ep-1", "Show.S01E01.mkv"),
        build_artifact_with_result("dl-1", Some("ep-2"), "Show.S01E02.mkv", "ignored"),
    ];
    let app = build_app(
        vec![title],
        vec![collection],
        vec![imported_episode, ignored_episode],
        artifacts,
    );
    let td = build_tracked_download("title-1", "series", "Show.S01.Complete.1080p.WEB-DL");
    let evidence = crate::import_workflow::ReleaseEvidence::ScryerSubmission {
        title_id: "title-1".to_string(),
        facet: "series".to_string(),
        source_title: Some("Show.S01.Complete.1080p.WEB-DL".to_string()),
        observed_release_name: None,
        release_size_bytes: None,
        release_listing_json: None,
        purpose: crate::DownloadSubmissionPurpose::Standard,
        scope: crate::SubmissionScope::EpisodeSet {
            episode_ids: vec!["ep-1".to_string(), "ep-2".to_string()],
        },
        profile_slot: scryer_domain::ProfileSlot::main(),
    };

    assert!(verify_import_with_release_evidence(&app, &td, 1, &evidence).await);
}

#[tokio::test]
async fn verify_import_keeps_monitored_ignored_episode_in_wanted_coverage() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode("ep-1", "title-1", "season-1", "1", "1", None),
        build_episode("ep-2", "title-1", "season-1", "1", "2", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-1", "Show.S01E01.mkv"),
        build_artifact_with_result("dl-1", Some("ep-2"), "Show.S01E02.mkv", "ignored"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download("title-1", "series", "Show.S01.Complete.1080p.WEB-DL");
    let evidence = crate::import_workflow::ReleaseEvidence::ScryerSubmission {
        title_id: "title-1".to_string(),
        facet: "series".to_string(),
        source_title: Some("Show.S01.Complete.1080p.WEB-DL".to_string()),
        observed_release_name: None,
        release_size_bytes: None,
        release_listing_json: None,
        purpose: crate::DownloadSubmissionPurpose::Standard,
        scope: crate::SubmissionScope::EpisodeSet {
            episode_ids: vec!["ep-1".to_string(), "ep-2".to_string()],
        },
        profile_slot: scryer_domain::ProfileSlot::main(),
    };

    assert!(!verify_import_with_release_evidence(&app, &td, 1, &evidence).await);
}

#[tokio::test]
async fn verify_import_requires_full_season_pack_coverage() {
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-201", "Lantern.Watch.Legacy.S02E01.mkv"),
        build_artifact("dl-1", "ep-202", "Lantern.Watch.Legacy.S02E02.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );

    let parsed = crate::parse_release_metadata(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    assert_eq!(
        parsed.episode.as_ref().and_then(|episode| episode.season),
        Some(2)
    );

    match expected_episode_units(&app, &td).await {
        ExpectedEpisodeResolution::Resolved(expected) => assert_eq!(expected.len(), 3),
        _ => panic!("expected a resolved season-pack episode set"),
    }

    assert!(!verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_accepts_resolved_season_pack_when_visible_source_units_are_imported() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let first_video =
        std::fs::File::create(temp_dir.path().join("Lantern.Watch.Legacy.S02E01.mkv"))
            .expect("create first video");
    first_video
        .set_len(60 * 1024 * 1024)
        .expect("size first video");
    let second_video =
        std::fs::File::create(temp_dir.path().join("Lantern.Watch.Legacy.S02E02.mkv"))
            .expect("create second video");
    second_video
        .set_len(60 * 1024 * 1024)
        .expect("size second video");
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-201", "Lantern.Watch.Legacy.S02E01.mkv"),
        build_artifact("dl-1", "ep-202", "Lantern.Watch.Legacy.S02E02.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(!verify_import(&app, &td, 0).await);
    let artifacts = import_artifacts_for_completed_download(&app, &td, Some(&completed))
        .await
        .expect("load import artifacts");
    assert_eq!(
        visible_source_files_have_terminal_dispositions(
            &app,
            &td,
            &artifacts,
            Some(&completed),
            false,
        )
        .await,
        Some(true)
    );
    assert!(
        matches!(visible_source_episode_units(&app, &td, &artifacts, Some(&completed)).await, SourceVideoEpisodeResolution::Resolved(ref units) if units.len() == 2)
    );
    assert!(verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

#[tokio::test]
async fn verify_import_accepts_resolved_pack_when_move_removed_source_but_artifacts_cover_source_units()
 {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let mut first = build_artifact("dl-1", "ep-201", "Lantern.Watch.Legacy.S02E01.mkv");
    first.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E01.mkv".to_string());
    let mut second = build_artifact("dl-1", "ep-202", "Lantern.Watch.Legacy.S02E02.mkv");
    second.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E02.mkv".to_string());
    let app = build_app(vec![title], vec![collection], episodes, vec![first, second]);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

/// A season pack that holds two of the season's three episodes, both imported
/// by an earlier pass. The automatic import accepts it (every visible source
/// unit is imported: a fallback), and the operator's Retry import, and the
/// restart recovery of an interrupted Retry, accept the very same evidence.
#[tokio::test]
async fn retry_accepts_a_pack_the_automatic_import_accepts() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    for name in ["Lantern.Cove.S01E01.mkv", "Lantern.Cove.S01E02.mkv"] {
        std::fs::File::create(temp_dir.path().join(name))
            .expect("create video")
            .set_len(60 * 1024 * 1024)
            .expect("size video");
    }
    let title = build_title("title-1", "Lantern Cove", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode("ep-1", "title-1", "season-1", "1", "1", None),
        build_episode("ep-2", "title-1", "season-1", "1", "2", None),
        build_episode("ep-3", "title-1", "season-1", "1", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-1", "Lantern.Cove.S01E01.mkv"),
        build_artifact("dl-1", "ep-2", "Lantern.Cove.S01E02.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let release = "Lantern.Cove.S01.1080p.WEB-DL";
    let td = build_tracked_download("title-1", "series", release);
    let completed = build_completed_download(
        release,
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );
    let evidence = crate::import_workflow::ReleaseEvidence::ScryerSubmission {
        title_id: "title-1".to_string(),
        facet: "series".to_string(),
        source_title: Some(release.to_string()),
        observed_release_name: None,
        release_size_bytes: None,
        release_listing_json: None,
        purpose: crate::DownloadSubmissionPurpose::Standard,
        scope: crate::SubmissionScope::Collection {
            collection_id: "season-1".to_string(),
        },
        profile_slot: scryer_domain::ProfileSlot::main(),
    };

    let (automatic, retry) = verifies_automatic_and_retry(&app, &td, &completed, &evidence).await;
    assert!(automatic, "the automatic import accepts the pack");
    assert!(retry, "Retry accepts the same evidence");
}

#[tokio::test]
async fn verify_import_rejects_artifact_manifest_when_source_episode_lacks_successful_coverage() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let mut first = build_artifact("dl-1", "ep-201", "Lantern.Watch.Legacy.S02E01.mkv");
    first.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E01.mkv".to_string());
    let mut second = build_artifact("dl-1", "ep-202", "Lantern.Watch.Legacy.S02E02.mkv");
    second.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E02.mkv".to_string());
    let mut third = build_artifact_with_result(
        "dl-1",
        Some("ep-203"),
        "Lantern.Watch.Legacy.S02E03.mkv",
        "rejected",
    );
    third.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E03.mkv".to_string());
    let app = build_app(
        vec![title],
        vec![collection],
        episodes,
        vec![first, second, third],
    );
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(!verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

#[tokio::test]
async fn verify_import_rejects_artifact_manifest_with_unmapped_source_group() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let mut first = build_artifact("dl-1", "ep-201", "Lantern.Watch.Legacy.S02E01.mkv");
    first.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E01.mkv".to_string());
    let mut second = build_artifact("dl-1", "ep-202", "Lantern.Watch.Legacy.S02E02.mkv");
    second.relative_path = Some("Season 02/Lantern.Watch.Legacy.S02E02.mkv".to_string());
    let mut unmapped = build_artifact_with_result(
        "dl-1",
        None,
        "Lantern.Watch.Legacy.Special.Featurette.mkv",
        "rejected",
    );
    unmapped.relative_path =
        Some("Season 02/Lantern.Watch.Legacy.Special.Featurette.mkv".to_string());
    let app = build_app(
        vec![title],
        vec![collection],
        episodes,
        vec![first, second, unmapped],
    );
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(!verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

#[tokio::test]
async fn verify_import_does_not_over_credit_duplicate_visible_basenames_from_filename_artifacts() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    std::fs::create_dir_all(temp_dir.path().join("disc-a")).expect("create first dir");
    std::fs::create_dir_all(temp_dir.path().join("disc-b")).expect("create second dir");
    for path in [
        temp_dir.path().join("disc-a").join("video.mkv"),
        temp_dir.path().join("disc-b").join("video.mkv"),
    ] {
        let video = std::fs::File::create(path).expect("create source video");
        video.set_len(60 * 1024 * 1024).expect("size source video");
    }
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
    ];
    let artifacts = vec![build_artifact("dl-1", "ep-201", "video.mkv")];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(!verify_import_inner(&app, &td, 1, Some(&completed)).await);
}

#[tokio::test]
async fn verify_import_rejects_resolved_pack_when_visible_source_episode_is_not_imported() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    for file_name in [
        "Lantern.Watch.Legacy.S02E01.mkv",
        "Lantern.Watch.Legacy.S02E02.mkv",
        "Lantern.Watch.Legacy.S02E03.mkv",
    ] {
        let video =
            std::fs::File::create(temp_dir.path().join(file_name)).expect("create source video");
        video.set_len(60 * 1024 * 1024).expect("size source video");
    }
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-201", "S02E01.mkv"),
        build_artifact("dl-1", "ep-202", "S02E02.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(!verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

#[tokio::test]
async fn verify_import_rejects_resolved_pack_with_unmapped_visible_source_video() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    for file_name in [
        "Lantern.Watch.Legacy.S02E01.mkv",
        "Lantern.Watch.Legacy.S02E02.mkv",
        "Behind.The.Scenes.mkv",
    ] {
        let video =
            std::fs::File::create(temp_dir.path().join(file_name)).expect("create source video");
        video.set_len(60 * 1024 * 1024).expect("size source video");
    }
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-201", "S02E01.mkv"),
        build_artifact("dl-1", "ep-202", "S02E02.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );
    let completed = build_completed_download(
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
        temp_dir.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    assert!(!verify_import_inner(&app, &td, 2, Some(&completed)).await);
}

#[tokio::test]
async fn verify_import_accepts_full_season_pack_coverage() {
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-201", "S02E01.mkv"),
        build_artifact("dl-1", "ep-202", "S02E02.mkv"),
        build_artifact("dl-1", "ep-203", "S02E03.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_ignores_rejected_extras_when_expected_units_are_satisfied() {
    let title = build_title("title-1", "Lantern Watch Legacy", MediaFacet::Series);
    let collection = build_collection("season-2", "title-1", "2");
    let episodes = vec![
        build_episode("ep-201", "title-1", "season-2", "2", "1", None),
        build_episode("ep-202", "title-1", "season-2", "2", "2", None),
        build_episode("ep-203", "title-1", "season-2", "2", "3", None),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-201", "S02E01.mkv"),
        build_artifact("dl-1", "ep-202", "S02E02.mkv"),
        build_artifact("dl-1", "ep-203", "S02E03.mkv"),
        build_artifact_with_result("dl-1", None, "sample.mkv", "rejected"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Lantern.Watch.Legacy.S02.2022.Complete.1080p.Amazon.WEB-DL.AVC.DDP.5.1-DBTV",
    );

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_resolves_absolute_episode_ranges() {
    let title = build_title("title-1", "Tidebreaker", MediaFacet::Anime);
    let collection = build_collection("season-22", "title-1", "22");
    let episodes = vec![
        build_episode("ep-1122", "title-1", "season-22", "22", "1", Some("1122")),
        build_episode("ep-1123", "title-1", "season-22", "22", "2", Some("1123")),
        build_episode("ep-1124", "title-1", "season-22", "22", "3", Some("1124")),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-1122", "1122.mkv"),
        build_artifact("dl-1", "ep-1123", "1123.mkv"),
        build_artifact("dl-1", "ep-1124", "1124.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "anime",
        "[HatSubs] Tidebreaker 1122-1124 (WEB 1080p)",
    );

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_absolute_range_requires_all_monitored_episodes_only() {
    let title = build_title("title-1", "Tidebreaker", MediaFacet::Anime);
    let collection = build_collection("season-22", "title-1", "22");
    let mut unmonitored = build_episode("ep-1123", "title-1", "season-22", "22", "2", Some("1123"));
    unmonitored.monitored = false;
    let episodes = vec![
        build_episode("ep-1122", "title-1", "season-22", "22", "1", Some("1122")),
        unmonitored,
        build_episode("ep-1124", "title-1", "season-22", "22", "3", Some("1124")),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-1122", "1122.mkv"),
        build_artifact("dl-1", "ep-1124", "1124.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "anime",
        "[HatSubs] Tidebreaker 1122-1124 (WEB 1080p)",
    );

    match expected_episode_units(&app, &td).await {
        ExpectedEpisodeResolution::Resolved(expected) => {
            assert_eq!(
                expected,
                HashSet::from(["ep-1122".to_string(), "ep-1124".to_string()])
            );
        }
        _ => panic!("expected monitored range episode set"),
    }

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_accepts_release_when_title_has_no_monitored_episodes() {
    let title = build_title("title-1", "Harbor Pals", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let mut first_episode = build_episode("ep-101", "title-1", "season-1", "1", "1", None);
    first_episode.monitored = false;
    let episodes = vec![first_episode];
    let artifacts = vec![build_artifact("dl-1", "ep-101", "S01E01.mkv")];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download("title-1", "series", "Harbor.Pals.S01E01.720p.WEB-DL-NTb");

    match expected_episode_units(&app, &td).await {
        ExpectedEpisodeResolution::Resolved(expected) => {
            assert_eq!(expected, HashSet::from(["ep-101".to_string()]));
        }
        _ => panic!("expected resolved episodes for an explicitly queued release"),
    }

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_absolute_range_blocks_when_monitored_episode_missing() {
    let title = build_title("title-1", "Tidebreaker", MediaFacet::Anime);
    let collection = build_collection("season-22", "title-1", "22");
    let episodes = vec![
        build_episode("ep-1122", "title-1", "season-22", "22", "1", Some("1122")),
        build_episode("ep-1123", "title-1", "season-22", "22", "2", Some("1123")),
        build_episode("ep-1124", "title-1", "season-22", "22", "3", Some("1124")),
    ];
    let artifacts = vec![
        build_artifact("dl-1", "ep-1122", "1122.mkv"),
        build_artifact("dl-1", "ep-1123", "1123.mkv"),
    ];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "anime",
        "[HatSubs] Tidebreaker 1122-1124 (WEB 1080p)",
    );

    assert!(!verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_partial_pack_accepts_one_monitored_episode() {
    let title = build_title(
        "title-1",
        "Nightfall!! Heavy Chorus, Dark Lantern",
        MediaFacet::Anime,
    );
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode("ep-14", "title-1", "season-1", "1", "14", Some("14")),
        build_episode("ep-15", "title-1", "season-1", "1", "15", Some("15")),
    ];
    let artifacts = vec![build_artifact("dl-1", "ep-14", "S01E14.mkv")];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "anime",
        "[EMBER] NIGHTFALL‼ Heavy Chorus, Dark Lantern (2022) (Season 1 | Part 02) [1080p] [Dual Audio HEVC 10 bits WEBRip AAC] (Batch)",
    );
    match expected_episode_units(&app, &td).await {
        ExpectedEpisodeResolution::AtLeastOne(expected) => {
            assert!(expected.contains("ep-14"));
            assert!(expected.contains("ep-15"));
        }
        _ => panic!("expected partial pack monitored episode set"),
    }

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_resolves_daily_episode_by_air_date() {
    let title = build_title("title-1", "Series Title", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode_with_details(
            "ep-101",
            "title-1",
            "season-1",
            EpisodeType::Standard,
            "1",
            "1",
            Some("2015-09-07"),
            None,
        ),
        build_episode_with_details(
            "ep-102",
            "title-1",
            "season-1",
            EpisodeType::Standard,
            "1",
            "2",
            Some("2015-09-08"),
            None,
        ),
    ];
    let artifacts = vec![build_artifact(
        "dl-1",
        "ep-101",
        "Series.Title.2015.09.07.mkv",
    )];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "series",
        "Series.Title.2015.09.07.Part.1.720p.HULU.WEBRip.AAC2.0.H.264-Sonarr",
    );

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_resolves_special_by_season_zero_number() {
    let title = build_title("title-1", "Another Anime Show", MediaFacet::Anime);
    let collection = build_collection("season-0", "title-1", "0");
    let episodes = vec![build_episode_with_details(
        "ep-special-1",
        "title-1",
        "season-0",
        EpisodeType::Ova,
        "0",
        "1",
        None,
        None,
    )];
    let artifacts = vec![build_artifact(
        "dl-1",
        "ep-special-1",
        "Another.Anime.Show.S00E01.ova.mkv",
    )];
    let app = build_app(vec![title], vec![collection], episodes, artifacts);
    let td = build_tracked_download(
        "title-1",
        "anime",
        "[DeadFish] Another Anime Show - 01 - OVA [BD][720p][AAC]",
    );

    assert!(verify_import(&app, &td, 0).await);
}

#[tokio::test]
async fn verify_import_unresolved_episode_resolution_falls_back_to_successful_pass() {
    let title = build_title("title-1", "Mystery Show", MediaFacet::Series);
    let artifacts = vec![build_artifact_with_result(
        "dl-1",
        None,
        "Mystery.Show.S01E01.mkv",
        "imported",
    )];
    let app = build_app(vec![title], vec![], vec![], artifacts);
    let td = build_tracked_download("title-1", "series", "Mystery.Show.S01E01.1080p.WEB-DL");

    match expected_episode_units(&app, &td).await {
        ExpectedEpisodeResolution::Unresolved => {}
        _ => panic!("expected unresolved episodic resolution"),
    }

    assert!(verify_import(&app, &td, 1).await);
}

/// Every facet a download can be recorded with, and whether it is read as a
/// movie: a missing facet and one that cannot be read are not.
const RECORDED_FACETS: [(Option<&str>, bool); 6] = [
    (Some("movie"), true),
    (Some("series"), false),
    (Some("anime"), false),
    (None, false),
    (Some("audiobook"), false),
    (Some("Movie"), false),
];

fn tracked_with_facet(facet: Option<&str>, release: &str) -> TrackedDownload {
    let mut td = build_tracked_download("title-1", "movie", release);
    td.facet = crate::RecordedFacet::from_stored(facet.map(str::to_string));
    td
}

fn write_sized_video(dir: &std::path::Path, name: &str, mebibytes: u64) {
    std::fs::File::create(dir.join(name))
        .expect("create video")
        .set_len(mebibytes * 1024 * 1024)
        .expect("size video");
}

#[tokio::test]
async fn samples_are_counted_and_resolved_only_for_a_movie() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let sample = "sample-paper.lantern.2012.1080p.mkv";
    write_sized_video(temp_dir.path(), sample, 1);
    let release = "Paper.Lantern.2012.1080p";
    let completed =
        build_completed_download(release, temp_dir.path().to_string_lossy().as_ref(), None);
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let app = build_app(vec![title], vec![], vec![], vec![]);
    for (facet, is_movie) in RECORDED_FACETS {
        let td = tracked_with_facet(facet, release);
        assert_eq!(
            current_visible_video_file_count(&app, &td, Some(&completed)).await,
            usize::from(is_movie),
            "{facet:?}"
        );
        let units = visible_source_episode_units(&app, &td, &[], Some(&completed)).await;
        assert_eq!(
            matches!(units, SourceVideoEpisodeResolution::Unmapped),
            is_movie,
            "{facet:?}"
        );
        assert_eq!(
            matches!(units, SourceVideoEpisodeResolution::NoVisibleVideos),
            !is_movie,
            "{facet:?}"
        );
    }
}

#[tokio::test]
async fn only_a_movie_is_judged_by_its_largest_video() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    write_sized_video(temp_dir.path(), "Paper.Lantern.2012.1080p.mkv", 60);
    write_sized_video(temp_dir.path(), "Paper.Lantern.2012.Featurette.mkv", 5);
    let release = "Paper.Lantern.2012.1080p";
    let completed =
        build_completed_download(release, temp_dir.path().to_string_lossy().as_ref(), None);
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let artifacts = vec![build_artifact(
        "dl-1",
        "movie-file",
        "Paper.Lantern.2012.1080p.mkv",
    )];
    let app = build_app(vec![title], vec![], vec![], artifacts.clone());
    for (facet, is_movie) in RECORDED_FACETS {
        let td = tracked_with_facet(facet, release);
        assert_eq!(
            visible_source_files_have_terminal_dispositions(
                &app,
                &td,
                &artifacts,
                Some(&completed),
                false,
            )
            .await,
            Some(is_movie),
            "{facet:?}"
        );
        assert_eq!(
            verify_import_inner(&app, &td, 1, Some(&completed)).await,
            is_movie,
            "{facet:?}"
        );
        // A video left without a row is let through for anything but a movie.
        assert_eq!(
            visible_source_files_have_terminal_dispositions(
                &app,
                &td,
                &[],
                Some(&completed),
                true,
            )
            .await,
            Some(!is_movie),
            "{facet:?}"
        );
    }
}

/// One landed file proves a movie. Anything else is held to the episodes its
/// release names.
#[tokio::test]
async fn one_landed_file_proves_only_a_movie() {
    let release = "Harbor.Pals.S01E01.1080p.WEB-DL";
    let title = build_title("title-1", "Harbor Pals", MediaFacet::Series);
    let season = build_collection("season-1", "title-1", "1");
    let episodes = vec![
        build_episode("episode-1", "title-1", "season-1", "1", "1", None),
        build_episode("episode-2", "title-1", "season-1", "1", "2", None),
    ];
    let artifacts = vec![build_artifact(
        "dl-1",
        "episode-2",
        "Harbor.Pals.S01E02.1080p.WEB-DL.mkv",
    )];
    let app = build_app(vec![title], vec![season], episodes, artifacts);
    for (facet, is_movie) in RECORDED_FACETS {
        let td = tracked_with_facet(facet, release);
        assert_eq!(verify_import(&app, &td, 1).await, is_movie, "{facet:?}");
    }
}
