//! The checks an upgrade makes before it disposes of the original accept and
//! refuse exactly the same files, and word each refusal as before.

use super::*;
use crate::import::upgrade::{
    UpgradeValidationFailure, validate_original_inactive_for_delete,
    validate_replacement_media_file,
};

const ORIGINAL_ID: &str = "synthetic-original";
const REPLACEMENT_ID: &str = "synthetic-replacement";
const OTHER_ID: &str = "synthetic-other";

struct ValidationFixture {
    temp: tempfile::TempDir,
    app: AppUseCase,
    media_files: Arc<MockMediaFileRepo>,
    title: Title,
}

impl ValidationFixture {
    async fn new() -> Self {
        let temp = tempfile::tempdir().expect("fixture tempdir");
        let root = temp.path().join("library-a");
        std::fs::create_dir_all(&root).expect("create library root");
        let (app, user, _) =
            bootstrap_movie_scan_app(&root, Vec::new(), Arc::new(EmptySearchMetadataGateway)).await;
        let media_files = Arc::new(MockMediaFileRepo::default());
        let app = app.with_test_overrides(|services| {
            services
                .with_settings(Arc::new(StoredSettingsRepo::default()))
                .with_media_files(media_files.clone())
        });
        let folder = root.join("Quillmoor (1999)");
        std::fs::create_dir_all(&folder).expect("create title folder");
        let title = create_movie_title_with_folder(&app, &user, "Quillmoor", &folder).await;
        Self {
            temp,
            app,
            media_files,
            title,
        }
    }

    fn root(&self) -> PathBuf {
        self.temp.path().join("library-a")
    }

    fn root_string(&self) -> String {
        self.root().to_string_lossy().to_string()
    }

    fn library_path(&self, name: &str) -> PathBuf {
        self.root().join("Quillmoor (1999)").join(name)
    }

    async fn row(&self, id: &str, title_id: &str, path: &Path) {
        self.media_files.store.lock().await.push(TitleMediaFile {
            id: id.to_string(),
            title_id: title_id.to_string(),
            file_path: path.to_string_lossy().to_string(),
            role: crate::MediaFileRole::Primary,
            ..Default::default()
        });
    }

    /// A replacement written in the library with its row.
    async fn replacement(&self) -> String {
        let path = self.library_path("Quillmoor (1999) new.mkv");
        std::fs::write(&path, b"replacement bytes").expect("write replacement");
        self.row(REPLACEMENT_ID, &self.title.id, &path).await;
        path.to_string_lossy().to_string()
    }

    async fn check_replacement(
        &self,
        path: &str,
        title_id: &str,
        media_root: Option<&str>,
    ) -> Result<TitleMediaFile, UpgradeValidationFailure> {
        validate_replacement_media_file(&self.app, REPLACEMENT_ID, path, title_id, media_root).await
    }

    async fn check_original(&self, original_path: &str) -> Result<(), UpgradeValidationFailure> {
        validate_original_inactive_for_delete(&self.app, ORIGINAL_ID, original_path, REPLACEMENT_ID)
            .await
    }
}

#[tokio::test]
async fn a_sound_replacement_passes() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.replacement().await;
    let root = fixture.root_string();

    let replacement = fixture
        .check_replacement(&path, &fixture.title.id, Some(&root))
        .await
        .expect("a sound replacement passes");

    assert_eq!(replacement.id, REPLACEMENT_ID);
    assert_eq!(replacement.file_path, path);
}

#[tokio::test]
async fn a_replacement_without_a_row_is_refused() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.library_path("Quillmoor (1999) new.mkv");
    std::fs::write(&path, b"replacement bytes").expect("write replacement");

    let failure = fixture
        .check_replacement(&path.to_string_lossy(), &fixture.title.id, None)
        .await
        .expect_err("no row");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::ReplacementRowMissing
    ));
    assert_eq!(failure.to_string(), "replacement media file row is missing");
    assert!(path.exists(), "the replacement is kept");
}

#[tokio::test]
async fn a_replacement_row_at_another_path_is_refused() {
    let fixture = ValidationFixture::new().await;
    let stored = fixture.replacement().await;
    let expected = fixture
        .library_path("Quillmoor (1999) elsewhere.mkv")
        .to_string_lossy()
        .to_string();

    let failure = fixture
        .check_replacement(&expected, &fixture.title.id, None)
        .await
        .expect_err("path mismatch");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::ReplacementPathMismatch { .. }
    ));
    assert_eq!(
        failure.to_string(),
        format!("replacement media file path mismatch: expected={expected} db={stored}")
    );
}

#[tokio::test]
async fn a_replacement_missing_on_disk_is_refused() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.library_path("Quillmoor (1999) gone.mkv");
    fixture.row(REPLACEMENT_ID, &fixture.title.id, &path).await;
    let path = path.to_string_lossy().to_string();

    let failure = fixture
        .check_replacement(&path, &fixture.title.id, None)
        .await
        .expect_err("not on disk");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::ReplacementNotOnDisk { .. }
    ));
    assert_eq!(
        failure.to_string(),
        format!("replacement media file does not exist on disk: {path}")
    );
}

#[tokio::test]
async fn a_replacement_of_another_title_is_refused() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.replacement().await;

    let failure = fixture
        .check_replacement(&path, "synthetic-other-title", None)
        .await
        .expect_err("title mismatch");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::ReplacementTitleMismatch { .. }
    ));
    assert_eq!(
        failure.to_string(),
        format!(
            "replacement title mismatch: expected=synthetic-other-title db={}",
            fixture.title.id
        )
    );
}

#[tokio::test]
async fn a_replacement_outside_the_media_root_is_refused() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.replacement().await;
    let other_root = fixture.temp.path().join("library-b");
    std::fs::create_dir_all(&other_root).expect("create other root");
    let other_root = other_root.to_string_lossy().to_string();

    let failure = fixture
        .check_replacement(&path, &fixture.title.id, Some(&other_root))
        .await
        .expect_err("outside root");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::ReplacementOutsideRoot { .. }
    ));
    assert_eq!(
        failure.to_string(),
        format!("replacement path is outside media root: replacement={path} root={other_root}")
    );
}

#[tokio::test]
async fn a_blank_media_root_is_no_bound() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.replacement().await;

    fixture
        .check_replacement(&path, &fixture.title.id, Some("   "))
        .await
        .expect("a blank root bounds nothing");
}

#[tokio::test]
async fn an_original_whose_row_is_gone_may_be_disposed_of() {
    let fixture = ValidationFixture::new().await;
    let original = fixture.library_path("Quillmoor (1999).mkv");
    std::fs::write(&original, b"original bytes").expect("write original");

    fixture
        .check_original(&original.to_string_lossy())
        .await
        .expect("nothing holds the original");
}

#[tokio::test]
async fn an_original_path_now_held_by_the_replacement_may_be_disposed_of() {
    let fixture = ValidationFixture::new().await;
    let path = fixture.replacement().await;

    fixture
        .check_original(&path)
        .await
        .expect("the replacement holds the path");
}

#[tokio::test]
async fn an_original_whose_row_is_still_live_is_kept() {
    let fixture = ValidationFixture::new().await;
    let original = fixture.library_path("Quillmoor (1999).mkv");
    std::fs::write(&original, b"original bytes").expect("write original");
    fixture.row(ORIGINAL_ID, &fixture.title.id, &original).await;

    let failure = fixture
        .check_original(&original.to_string_lossy())
        .await
        .expect_err("row still live");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::OriginalRowStillActive
    ));
    assert_eq!(
        failure.to_string(),
        "original media file row is still active"
    );
    assert!(original.exists(), "the original is kept");
}

#[tokio::test]
async fn an_original_path_held_by_another_row_is_kept() {
    let fixture = ValidationFixture::new().await;
    let original = fixture.library_path("Quillmoor (1999).mkv");
    std::fs::write(&original, b"original bytes").expect("write original");
    fixture.row(OTHER_ID, &fixture.title.id, &original).await;

    let failure = fixture
        .check_original(&original.to_string_lossy())
        .await
        .expect_err("held by another row");

    assert!(matches!(
        failure,
        UpgradeValidationFailure::OriginalPathHeldByOther { .. }
    ));
    assert_eq!(
        failure.to_string(),
        format!("original path is active for a different media file: {OTHER_ID}")
    );
    assert!(original.exists(), "the original is kept");
}

#[tokio::test]
async fn a_catalog_read_failure_refuses_with_the_reads_words() {
    let fixture = ValidationFixture::new().await;
    *fixture
        .media_files
        .get_media_file_by_path_error
        .lock()
        .await = Some("synthetic read failure".to_string());

    let failure = fixture
        .check_original(
            &fixture
                .library_path("Quillmoor (1999).mkv")
                .to_string_lossy(),
        )
        .await
        .expect_err("the read failed");

    assert!(matches!(failure, UpgradeValidationFailure::Lookup(_)));
    assert_eq!(failure.to_string(), "repository: synthetic read failure");
}
