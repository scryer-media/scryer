//! The artwork picker: what the query reads, and how a pick refuses.

use super::*;
use crate::{TitleArtworkCatalog, TitleArtworkRecord, TitleArtworkResolution, title_artwork_id};

const TITLE_ID: &str = "title-paper-lantern";
const LISTED: &str = "https://artworks.example.invalid/posters/lantern-a.jpg";

/// A title's artworks in memory, counting what the picker reads and writes.
#[derive(Default)]
struct PickerImages {
    artworks: Vec<TitleArtworkRecord>,
    chosen: Mutex<Option<String>>,
    lists: AtomicUsize,
    choice_reads: AtomicUsize,
    marked: Mutex<Vec<String>>,
    chosen_writes: AtomicUsize,
}

impl PickerImages {
    fn with_listed() -> Self {
        Self {
            artworks: vec![TitleArtworkRecord {
                id: title_artwork_id(TITLE_ID, TitleImageKind::Poster, LISTED),
                title_id: TITLE_ID.to_string(),
                kind: TitleImageKind::Poster,
                url: LISTED.to_string(),
                thumbnail_url: None,
                source: "tvdb".to_string(),
                language: Some("eng".to_string()),
                width: Some(680),
                height: Some(1000),
                rank: 0,
                listed: true,
                unavailable: false,
            }],
            ..Self::default()
        }
    }
}

#[async_trait]
impl TitleImageRepository for PickerImages {
    async fn list_title_image_refresh_work(
        &self,
        _limit: usize,
        _skipped: &[TitleImageSyncTask],
    ) -> AppResult<Vec<TitleImageSyncTask>> {
        Ok(Vec::new())
    }

    async fn clear_title_image_cache(&self) -> AppResult<()> {
        Ok(())
    }

    async fn upsert_title_image_source_result(
        &self,
        _title_id: &str,
        _result: TitleImageSourceResult,
        _event: Option<NewDomainEvent>,
    ) -> AppResult<crate::TitleImageUpsert> {
        Ok(crate::TitleImageUpsert::stored(None))
    }

    async fn get_title_image_blob(
        &self,
        _title_id: &str,
        _kind: TitleImageKind,
        _variant_key: &str,
    ) -> AppResult<Option<TitleImageBlob>> {
        Ok(None)
    }

    async fn get_title_image_blob_for_source(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        variant_key: &str,
        _source_url: &str,
    ) -> AppResult<Option<TitleImageBlob>> {
        self.get_title_image_blob(title_id, kind, variant_key).await
    }

    async fn list_title_artworks(
        &self,
        _title_id: &str,
        _kind: TitleImageKind,
    ) -> AppResult<TitleArtworkCatalog> {
        self.lists.fetch_add(1, Ordering::SeqCst);
        Ok(TitleArtworkCatalog {
            artworks: self.artworks.clone(),
            chosen_artwork_id: self.chosen.lock().await.clone(),
        })
    }

    async fn has_title_artwork_choice(
        &self,
        _title_id: &str,
        _kind: TitleImageKind,
    ) -> AppResult<bool> {
        self.choice_reads.fetch_add(1, Ordering::SeqCst);
        Ok(self.chosen.lock().await.is_some())
    }

    async fn get_title_artwork(
        &self,
        _title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
    ) -> AppResult<Option<TitleArtworkRecord>> {
        Ok(self
            .artworks
            .iter()
            .find(|artwork| artwork.id == artwork_id && artwork.kind == kind)
            .cloned())
    }

    async fn choose_title_artwork(
        &self,
        _title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
        _chosen_by: Option<String>,
        adopted: TitleImageSourceResult,
        event: NewDomainEvent,
    ) -> AppResult<TitleArtworkResolution> {
        assert!(matches!(
            event.payload,
            DomainEventPayload::TitleArtworkChanged(_)
        ));
        self.chosen_writes.fetch_add(1, Ordering::SeqCst);
        *self.chosen.lock().await = Some(artwork_id.to_string());
        Ok(TitleArtworkResolution {
            kind,
            url: Some(adopted.source_url),
            changed: true,
        })
    }

    async fn mark_title_artwork_unavailable(
        &self,
        _title_id: &str,
        kind: TitleImageKind,
        url: &str,
    ) -> AppResult<Option<TitleArtworkResolution>> {
        self.marked.lock().await.push(url.to_string());
        Ok(Some(TitleArtworkResolution {
            kind,
            url: Some(url.to_string()),
            changed: false,
        }))
    }
}

/// Answers every fetch the same way.
struct AnsweringProcessor(fn() -> AppResult<()>);

#[async_trait]
impl TitleImageProcessor for AnsweringProcessor {
    async fn encode_cached_jpeg(&self, _: Vec<u8>, _: u32) -> AppResult<Vec<u8>> {
        Err(AppError::Repository("not used".into()))
    }

    async fn start_encoding_workers(&self) -> AppResult<()> {
        Ok(())
    }

    async fn fetch_and_process_image(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        _variants: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        (self.0)()?;
        Ok(TitleImageSourceResult {
            kind,
            requested_source_url: source_url.to_string(),
            source_url: source_url.to_string(),
            source_etag: None,
            source_last_modified: None,
            source_format: "jpeg".to_string(),
            source_width: 680,
            source_height: 1000,
            variants: Vec::new(),
        })
    }
}

fn gone() -> AppResult<()> {
    Err(AppError::RepositoryFailed {
        message: "image source answered 404".into(),
        reason: crate::error_reasons::media::IMAGE_SOURCE_GONE,
    })
}

fn unreachable_host() -> AppResult<()> {
    Err(AppError::Repository("image source answered 503".into()))
}

fn arrives() -> AppResult<()> {
    Ok(())
}

async fn picker(images: Arc<PickerImages>, fetch: fn() -> AppResult<()>) -> (AppUseCase, User) {
    let (app, admin, titles) = bootstrap_with_title_repo();
    TitleRepository::create(
        &*titles,
        make_due_hydration_title(TITLE_ID, MediaFacet::Movie, 4242),
    )
    .await
    .expect("title");
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images)
            .with_title_image_processor(Arc::new(AnsweringProcessor(fetch)))
    });
    (app, admin)
}

#[tokio::test]
async fn asking_only_whether_a_choice_exists_lists_nothing() {
    let images = Arc::new(PickerImages::with_listed());
    let (app, admin) = picker(images.clone(), arrives).await;

    let view = app
        .title_artwork(&admin, TITLE_ID, TitleImageKind::Poster, false)
        .await
        .expect("view");
    assert!(!view.has_choice);
    assert!(view.options.is_none());
    assert_eq!(images.lists.load(Ordering::SeqCst), 0);
    assert_eq!(images.choice_reads.load(Ordering::SeqCst), 1);

    let view = app
        .title_artwork(&admin, TITLE_ID, TitleImageKind::Poster, true)
        .await
        .expect("view");
    let options = view.options.expect("options");
    assert_eq!(images.lists.load(Ordering::SeqCst), 1);
    assert_eq!(
        images.choice_reads.load(Ordering::SeqCst),
        1,
        "the listing carries the choice"
    );
    assert_eq!(options.len(), 1);
    assert!(options[0].automatic && !options[0].chosen);
    assert!(!options[0].thumbnail_url.is_empty());

    let missing = app
        .title_artwork(&admin, "title-nowhere", TitleImageKind::Poster, false)
        .await
        .expect_err("no such title");
    assert_eq!(
        missing.reason().and_then(crate::CatalogReason::parse),
        Some(crate::CatalogReason::TitleNotFound)
    );
}

#[tokio::test]
async fn a_pick_is_saved_only_once_its_image_arrives() {
    let id = title_artwork_id(TITLE_ID, TitleImageKind::Poster, LISTED);

    let images = Arc::new(PickerImages::with_listed());
    let (app, admin) = picker(images.clone(), unreachable_host).await;
    let refused = app
        .set_title_artwork(&admin, TITLE_ID, TitleImageKind::Poster, &id)
        .await
        .expect_err("the host is down");
    assert_eq!(
        refused.reason().and_then(crate::CatalogReason::parse),
        Some(crate::CatalogReason::TitleArtworkFetchFailed)
    );
    assert!(
        images.marked.lock().await.is_empty(),
        "a failure is not a gone image"
    );
    assert_eq!(images.chosen_writes.load(Ordering::SeqCst), 0);

    let images = Arc::new(PickerImages::with_listed());
    let (app, admin) = picker(images.clone(), gone).await;
    let refused = app
        .set_title_artwork(&admin, TITLE_ID, TitleImageKind::Poster, &id)
        .await
        .expect_err("the image is gone");
    assert_eq!(
        refused.reason().and_then(crate::CatalogReason::parse),
        Some(crate::CatalogReason::TitleArtworkUnavailable)
    );
    assert_eq!(*images.marked.lock().await, [LISTED.to_string()]);
    assert_eq!(images.chosen_writes.load(Ordering::SeqCst), 0);

    let images = Arc::new(PickerImages::with_listed());
    let (app, admin) = picker(images.clone(), arrives).await;
    let unknown = app
        .set_title_artwork(&admin, TITLE_ID, TitleImageKind::Fanart, &id)
        .await
        .expect_err("not a background");
    assert_eq!(
        unknown.reason().and_then(crate::CatalogReason::parse),
        Some(crate::CatalogReason::TitleArtworkNotFound)
    );
    app.set_title_artwork(&admin, TITLE_ID, TitleImageKind::Poster, &id)
        .await
        .expect("picked");
    assert_eq!(images.chosen_writes.load(Ordering::SeqCst), 1);
    assert!(
        app.title_artwork(&admin, TITLE_ID, TitleImageKind::Poster, false)
            .await
            .expect("view")
            .has_choice
    );
}

#[tokio::test]
async fn a_view_only_user_is_refused_like_a_title_edit() {
    let id = title_artwork_id(TITLE_ID, TitleImageKind::Poster, LISTED);
    let images = Arc::new(PickerImages::with_listed());
    let (app, admin) = picker(images.clone(), arrives).await;
    let (_, viewer) = create_authenticated_user(
        &app,
        &admin,
        "artwork-viewer",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;

    let edit = app
        .update_title_metadata(&viewer, TITLE_ID, Some("Renamed".to_string()), None, None)
        .await
        .expect_err("a viewer cannot edit a title");
    let pick = app
        .set_title_artwork(&viewer, TITLE_ID, TitleImageKind::Poster, &id)
        .await
        .expect_err("a viewer cannot pick artwork");
    let reset = app
        .clear_title_artwork_choice(&viewer, TITLE_ID, TitleImageKind::Poster)
        .await
        .expect_err("a viewer cannot reset artwork");
    assert!(
        matches!(
            edit,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
        ),
        "{edit:?}"
    );
    for refused in [&pick, &reset] {
        assert_eq!(
            std::mem::discriminant(refused),
            std::mem::discriminant(&edit),
            "{refused:?}"
        );
        assert_eq!(refused.reason(), edit.reason());
    }
    assert_eq!(images.chosen_writes.load(Ordering::SeqCst), 0);
}
