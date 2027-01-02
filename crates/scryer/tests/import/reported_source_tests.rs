//! An import takes only files that are the download's own. In move mode the
//! source is removed, so a file the library or the recycle bin has must be
//! told apart from a download's whatever path the client reports.

use super::*;
use scryer_application::ImportReason;

struct Fixture {
    ctx: TestContext,
    app: scryer_application::AppUseCase,
    user: scryer_domain::User,
    /// Holds the library and the downloads beside each other.
    base: tempfile::TempDir,
    title: Title,
}

impl Fixture {
    /// A library in move mode with one wanted movie.
    async fn new() -> Self {
        let ctx = TestContext::new().await;
        let app = app_with_real_imports(&ctx).await;
        let user = ctx.app.find_or_create_default_user().await.unwrap();
        ctx.settings_store
            .batch_ensure_setting_definitions(vec![SettingDefinitionSeed {
                category: "media".into(),
                scope: "system".into(),
                key_name: "import.mode".into(),
                data_type: "string".into(),
                default_value_json: "\"hardlink_or_copy\"".into(),
                is_sensitive: false,
                validation_json: None,
            }])
            .await
            .unwrap();
        ctx.settings_store
            .upsert_setting_value("system", "import.mode", None, "\"move\"", "test", None)
            .await
            .unwrap();
        let base = tempfile::tempdir().unwrap();
        let library = base.path().join("library");
        std::fs::create_dir_all(&library).unwrap();
        let title = add_movie_title(
            &ctx,
            "reported-source-title",
            "Fixture Movie",
            library.to_str().unwrap(),
        )
        .await;
        Self {
            ctx,
            app,
            user,
            base,
            title,
        }
    }

    /// A video under the base folder, named as a release of the wanted movie.
    fn video(&self, folder: &str) -> PathBuf {
        let folder = self.base.path().join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        copy_import_fixture(&folder, 1080, "Fixture.Movie.2024.1080p.WEB-DL.H264.mkv")
    }

    /// Another title of the same library, with `path` as its file.
    async fn catalog_for_another_title(&self, path: &Path) {
        let other = add_movie_title(
            &self.ctx,
            "reported-source-other-title",
            "Neighbour Movie",
            self.base.path().join("library").to_str().unwrap(),
        )
        .await;
        self.ctx
            .media_files
            .insert_media_file(&scryer_application::InsertMediaFileInput {
                title_id: other.id,
                file_path: path.to_string_lossy().into_owned(),
                size_bytes: std::fs::metadata(path).unwrap().len() as i64,
                ..Default::default()
            })
            .await
            .unwrap();
    }

    async fn import(&self, client_type: &str, reported: &Path) -> scryer_domain::ImportResult {
        let mut completed = scryer_completed(
            "reported-source",
            reported.to_str().unwrap(),
            &self.title.id,
            "movie",
        );
        completed.client_type = client_type.to_string();
        import_completed_download(&self.app, &self.user, &completed)
            .await
            .unwrap()
    }

    async fn imported_files(&self) -> usize {
        self.ctx
            .media_files
            .list_media_files_for_title(&self.title.id)
            .await
            .unwrap()
            .len()
    }

    async fn assert_held(&self, result: &scryer_domain::ImportResult, code: ImportReason) {
        assert_eq!(result.decision, ImportDecision::Skipped, "{result:?}");
        assert_eq!(result.reason_code.as_deref(), Some(code.code()));
        assert_eq!(self.imported_files().await, 0);
    }
}

#[tokio::test]
async fn a_downloads_own_file_is_moved_into_the_library() {
    let fixture = Fixture::new().await;
    let source = fixture.video("downloads/job");
    let result = fixture.import("nzbget", source.parent().unwrap()).await;
    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(!source.exists(), "move mode takes the source away");
    assert_eq!(fixture.imported_files().await, 1);
}

#[tokio::test]
async fn another_titles_file_reported_as_the_download_is_held_and_kept() {
    // One the host serves itself, and one a plugin serves.
    for client_type in ["nzbget", "synthetic-client"] {
        let fixture = Fixture::new().await;
        let source = fixture.video("library/Neighbour Movie (2024)");
        let bytes = std::fs::read(&source).unwrap();
        fixture.catalog_for_another_title(&source).await;
        let result = fixture.import(client_type, source.parent().unwrap()).await;
        fixture
            .assert_held(&result, ImportReason::ReportedSourceIsLibraryFile)
            .await;
        assert_eq!(std::fs::read(&source).unwrap(), bytes);
    }
}

#[tokio::test]
async fn a_recycled_file_reported_as_the_download_is_held_and_kept() {
    let fixture = Fixture::new().await;
    let source = fixture.video("library/.scryer-recycle/entry");
    let result = fixture.import("nzbget", source.parent().unwrap()).await;
    fixture
        .assert_held(&result, ImportReason::ReportedSourceInRecycleFolder)
        .await;
    assert!(source.exists());
}

#[tokio::test]
async fn a_reported_folder_that_holds_a_library_takes_nothing_from_it() {
    let fixture = Fixture::new().await;
    let own = fixture.video("downloads/job");
    let held = fixture.video("library/Neighbour Movie (2024)");
    fixture.catalog_for_another_title(&held).await;
    let result = fixture.import("nzbget", fixture.base.path()).await;
    assert_ne!(result.decision, ImportDecision::Imported, "{result:?}");
    assert_eq!(fixture.imported_files().await, 0);
    assert!(own.exists());
    assert!(held.exists());
}

#[tokio::test]
async fn an_uncataloged_file_inside_a_library_is_imported_and_stays() {
    let fixture = Fixture::new().await;
    let source = fixture.video("library/incoming/job");
    let result = fixture.import("nzbget", source.parent().unwrap()).await;
    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert_eq!(fixture.imported_files().await, 1);
    assert!(source.exists(), "a file in a library is never moved");
}

#[cfg(unix)]
#[tokio::test]
async fn a_reported_link_into_a_library_is_judged_by_where_it_leads() {
    let fixture = Fixture::new().await;
    let held = fixture.video("library/Neighbour Movie (2024)");
    fixture.catalog_for_another_title(&held).await;
    std::fs::create_dir_all(fixture.base.path().join("downloads")).unwrap();
    let job = fixture.base.path().join("downloads/job");
    std::os::unix::fs::symlink(held.parent().unwrap(), &job).unwrap();
    let result = fixture.import("nzbget", &job).await;
    assert_ne!(result.decision, ImportDecision::Imported, "{result:?}");
    assert_eq!(fixture.imported_files().await, 0);
    assert!(held.exists());
}
