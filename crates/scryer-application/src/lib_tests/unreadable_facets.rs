//! A library whose stored facet cannot be read runs no workflow, but its roots
//! still hold the operator's files, so every check that protects a root keeps
//! seeing them.

use super::*;

async fn app_with_unreadable_library(root: &Path) -> (AppUseCase, User) {
    let (app, user) = bootstrap();
    let libraries = MockLibraryRepo::default();
    libraries
        .unreadable
        .lock()
        .await
        .push(crate::UnreadableLibrary {
            id: "ashen-library".to_string(),
            name: "Ashen Library".to_string(),
            root_paths: vec![root.to_string_lossy().to_string()],
        });
    let app = app.with_test_overrides(|services| services.with_libraries(Arc::new(libraries)));
    (app, user)
}

#[tokio::test]
async fn an_unreadable_librarys_root_is_protected_but_not_worked_on() {
    let root = Path::new("/srv/ashen/media");
    let (app, _) = app_with_unreadable_library(root).await;
    let path = root.to_string_lossy().to_string();

    assert!(
        app.all_library_root_folders()
            .await
            .unwrap()
            .iter()
            .all(|folder| folder.path != path)
    );
    assert!(app.all_library_root_paths().await.unwrap().contains(&path));
    for folder in ["/srv/ashen/media", "/srv/ashen"] {
        assert!(
            crate::folder_ownership::folder_spans_a_library_root(&app, folder)
                .await
                .unwrap(),
            "{folder} may not become a title's folder"
        );
    }
}

#[tokio::test]
async fn a_root_of_an_unreadable_library_cannot_be_given_to_another() {
    let (app, _) = app_with_unreadable_library(Path::new("/srv/ashen/media")).await;
    let root = |path: &str| {
        vec![LibraryRootDraft {
            id: None,
            path: path.to_string(),
            is_default: true,
        }]
    };
    let error = app
        .validate_library_root_conflicts(None, &root("/srv/ashen/media/"))
        .await
        .expect_err("the root is taken");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::RootAlreadyAssigned)
    );
    app.validate_library_root_conflicts(None, &root("/srv/cinder/media"))
        .await
        .expect("a free root is accepted");
}

#[tokio::test]
async fn the_health_check_counts_unreadable_libraries() {
    let (app, _) = app_with_unreadable_library(Path::new("/srv/ashen/media")).await;
    let result = app
        .run_health_checks()
        .await
        .into_iter()
        .find(|result| result.source == crate::HealthCheckSource::UnreadableFacets)
        .expect("a warning");
    assert_eq!(result.facts, vec![("titles", 0), ("libraries", 1)]);

    let (healthy, _) = bootstrap();
    assert!(
        healthy
            .run_health_checks()
            .await
            .iter()
            .all(|result| result.source != crate::HealthCheckSource::UnreadableFacets)
    );
}

/// The leftover cleanup asks which titles and roots exist, so it removes
/// nothing while a stored one cannot be read.
#[tokio::test]
async fn the_leftover_cleanup_removes_nothing_while_a_library_cannot_be_read() {
    let base = std::fs::canonicalize(std::env::temp_dir()).expect("temp dir");
    let temp = tempfile::tempdir_in(base).expect("fixture tempdir");
    let (app, user, _) = bootstrap_movie_scan_app(
        temp.path(),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let own = temp.path().join("Emberfall (2001) 93001");
    let leftover = temp.path().join("Emberfall (2001)");
    let neighbour = temp.path().join("Cinderwake (2002)");
    for folder in [&own, &leftover, &neighbour] {
        std::fs::create_dir_all(folder).expect("fixture folder");
    }
    std::fs::write(own.join("Emberfall.mkv"), b"synthetic").expect("fixture file");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Emberfall".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2001),
                external_ids: vec![ExternalId::new("tvdb".to_string(), "93001".to_string())],
                ..Default::default()
            },
        )
        .await
        .expect("title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, own.to_string_lossy().as_ref())
        .await
        .expect("folder");

    let readable = app.services.catalog.libraries.list(None).await.unwrap();
    let libraries = MockLibraryRepo::with_libraries(readable);
    let unreadable = libraries.unreadable.clone();
    unreadable.lock().await.push(crate::UnreadableLibrary {
        id: "ashen-library".to_string(),
        name: "Ashen Library".to_string(),
        root_paths: vec!["/srv/ashen/media".to_string()],
    });
    let app = app.with_test_overrides(|services| services.with_libraries(Arc::new(libraries)));

    let report = app.remove_empty_duplicate_title_folders().await.unwrap();
    assert!(report.removed.is_empty(), "{report:?}");
    assert!(leftover.is_dir() && own.is_dir() && neighbour.is_dir());

    // With every library readable the same folder is the leftover it was
    // approved to remove, which shows the check above decided it.
    unreadable.lock().await.clear();
    let report = app.remove_empty_duplicate_title_folders().await.unwrap();
    assert_eq!(report.removed, vec![leftover.to_string_lossy().to_string()]);
    assert!(own.is_dir() && neighbour.is_dir());
}

/// Every title recorded at a library root overlaps a folder in that library,
/// and each is let through by the roots the check already holds.
#[tokio::test]
async fn a_folder_check_reads_the_library_roots_once() {
    let libraries = Arc::new(MockLibraryRepo::default());
    let (app, user) = bootstrap();
    let app = app.with_test_overrides(|services| services.with_libraries(libraries.clone()));
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut titles = Vec::new();
    for name in ["Alder Vale", "Birch Hollow", "Cedar Reach", "Dune Field"] {
        let title = app
            .create_title_without_hydration_in_library(
                &user,
                NewTitle {
                    name: name.to_string(),
                    facet: MediaFacet::Movie,
                    ..Default::default()
                },
                library_id.clone(),
            )
            .await
            .unwrap()
            .title;
        app.services
            .catalog
            .titles
            .set_folder_path(&title.id, "/data/movies")
            .await
            .unwrap();
        titles.push(title);
    }
    libraries.list_reads.store(0, Ordering::SeqCst);
    crate::folder_ownership::ensure_folder_move_available_to_title(
        &app,
        &titles[0],
        Path::new("/data/movies/Alder Vale"),
    )
    .await
    .expect("a record at the root owns no folder");
    assert_eq!(libraries.list_reads.load(Ordering::SeqCst), 1);
}

/// A release that a title of an unreadable facet could be is not settled on
/// the one readable title that shares its name.
#[tokio::test]
async fn a_release_an_unreadable_title_shares_a_name_with_stays_ambiguous() {
    let (app, user, titles) = bootstrap_with_title_repo();
    let known = app
        .add_title(
            &user,
            NewTitle {
                name: "Emberfall".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2031),
                ..Default::default()
            },
        )
        .await
        .unwrap()
        .id;
    let release =
        crate::release_parser::parse_release_metadata("Emberfall.2031.1080p.WEB-DL.H264-Group");
    // The year of the title of an unreadable facet, and the match left.
    for (unreadable_year, expected) in [
        (None, Some(known.as_str())),
        (Some(Some(1994)), Some(known.as_str())),
        (Some(Some(2031)), None),
    ] {
        let mut years = titles.unreadable_title_years.lock().await;
        years.clear();
        if let Some(year) = unreadable_year {
            years.insert("emberfall".to_string(), year);
        }
        drop(years);
        let resolved = app
            .monitored_title_matcher()
            .await
            .unwrap()
            .resolve_movie(&release)
            .await
            .unwrap()
            .map(|resolved| resolved.title.id);
        assert_eq!(resolved.as_deref(), expected, "{unreadable_year:?}");
    }
}

/// One pass over many releases asks once whether the catalog holds a title of
/// an unreadable facet, and looks each name up only when it does.
#[tokio::test]
async fn a_pass_checks_for_unreadable_titles_once() {
    let (app, user, titles) = bootstrap_with_title_repo();
    app.add_title(
        &user,
        NewTitle {
            name: "Emberfall".to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            year: Some(2031),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let release =
        crate::release_parser::parse_release_metadata("Emberfall.2031.1080p.WEB-DL.H264-Group");
    for (unreadable, expected_year_reads) in [(None, 0), (Some("cinderwake"), 3)] {
        if let Some(name) = unreadable {
            titles
                .unreadable_title_years
                .lock()
                .await
                .insert(name.to_string(), None);
        }
        titles.unreadable_title_checks.store(0, Ordering::SeqCst);
        titles
            .unreadable_title_year_reads
            .store(0, Ordering::SeqCst);
        let matcher = app.monitored_title_matcher().await.unwrap();
        for _ in 0..3 {
            assert!(matcher.resolve_movie(&release).await.unwrap().is_some());
        }
        assert_eq!(
            titles.unreadable_title_checks.load(Ordering::SeqCst),
            1,
            "{unreadable:?}"
        );
        assert_eq!(
            titles.unreadable_title_year_reads.load(Ordering::SeqCst),
            expected_year_reads,
            "{unreadable:?}"
        );
    }
}
