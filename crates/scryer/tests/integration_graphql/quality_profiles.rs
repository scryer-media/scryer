//! The GraphQL surface of titles that keep files under more than one quality
//! profile: a library's added quality profiles, a title's own choices, each
//! file's and wanted item's quality profile, moving a file between them, and
//! the quality profile a search or import acts for.

use super::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use scryer_application::{
    ProfileSlotRetireScope, ProfileSlotRetirement, QualityProfileSlotReference,
    QualityProfileSlotRepository, TitleProfileSlotRows,
};
use scryer_infrastructure_library::media::libraries::profile_slot_store::QualityProfileSlotStore;

/// A movie file name template that names each quality profile's file apart.
const PROFILE_MOVIE_TEMPLATE: &str =
    "{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}";

/// The stored quality profile keys, counting the reads that list titles'
/// added quality profiles.
struct CountingSlotStore {
    inner: QualityProfileSlotStore,
    title_rows_reads: Arc<AtomicUsize>,
}

#[async_trait]
impl QualityProfileSlotRepository for CountingSlotStore {
    async fn list_library_profile_slots(
        &self,
        library_id: &str,
    ) -> scryer_application::AppResult<Vec<scryer_domain::LibraryProfileSlot>> {
        self.inner.list_library_profile_slots(library_id).await
    }

    async fn upsert_library_profile_slot(
        &self,
        slot: &scryer_domain::LibraryProfileSlot,
    ) -> scryer_application::AppResult<()> {
        self.inner.upsert_library_profile_slot(slot).await
    }

    async fn delete_library_profile_slot(
        &self,
        library_id: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> scryer_application::AppResult<bool> {
        self.inner
            .delete_library_profile_slot(library_id, profile_slot)
            .await
    }

    async fn list_title_profile_slot_overrides(
        &self,
        title_id: &str,
    ) -> scryer_application::AppResult<Vec<scryer_domain::TitleProfileSlotOverride>> {
        self.inner.list_title_profile_slot_overrides(title_id).await
    }

    async fn upsert_title_profile_slot_override(
        &self,
        choice: &scryer_domain::TitleProfileSlotOverride,
    ) -> scryer_application::AppResult<()> {
        self.inner.upsert_title_profile_slot_override(choice).await
    }

    async fn delete_title_profile_slot_override(
        &self,
        title_id: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> scryer_application::AppResult<bool> {
        self.inner
            .delete_title_profile_slot_override(title_id, profile_slot)
            .await
    }

    async fn effective_profile_slots_for_titles(
        &self,
        title_ids: &[String],
    ) -> scryer_application::AppResult<HashMap<String, Vec<scryer_domain::EffectiveProfileSlot>>>
    {
        self.inner
            .effective_profile_slots_for_titles(title_ids)
            .await
    }

    async fn title_profile_slot_rows(
        &self,
        title_ids: &[String],
    ) -> scryer_application::AppResult<HashMap<String, TitleProfileSlotRows>> {
        self.title_rows_reads.fetch_add(1, Ordering::SeqCst);
        self.inner.title_profile_slot_rows(title_ids).await
    }

    async fn list_all_library_profile_slots(
        &self,
    ) -> scryer_application::AppResult<Vec<scryer_domain::LibraryProfileSlot>> {
        self.inner.list_all_library_profile_slots().await
    }

    async fn retire_profile_slot_state(
        &self,
        scope: &ProfileSlotRetireScope,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> scryer_application::AppResult<ProfileSlotRetirement> {
        self.inner
            .retire_profile_slot_state(scope, profile_slot)
            .await
    }

    async fn quality_profile_slot_references(
        &self,
    ) -> scryer_application::AppResult<Vec<QualityProfileSlotReference>> {
        self.inner.quality_profile_slot_references().await
    }
}

struct ProfilesFixture {
    app: scryer_application::AppUseCase,
    schema: scryer_interface::ApiSchema,
    admin: User,
    title_rows_reads: Arc<AtomicUsize>,
}

impl ProfilesFixture {
    async fn new(ctx: &TestContext) -> Self {
        seed_typed_settings_definitions(ctx).await;
        let title_rows_reads = Arc::new(AtomicUsize::new(0));
        let store = Arc::new(CountingSlotStore {
            inner: QualityProfileSlotStore::new(ctx.db.datastore()),
            title_rows_reads: title_rows_reads.clone(),
        });
        let app = ctx
            .app
            .with_test_overrides(move |builder| builder.with_quality_profile_slot_store(store));
        let schema = scryer_interface::build_schema(app.clone(), ctx.auth_runtime.clone());
        let admin = app
            .find_or_create_default_user()
            .await
            .expect("default user");
        let admin = app
            .attach_user_authorization(admin)
            .await
            .expect("attach user authorization");
        Self {
            app,
            schema,
            admin,
            title_rows_reads,
        }
    }

    /// Run `query` as `actor` with the request's loaders, the way the HTTP
    /// handler runs it.
    async fn run_as(&self, actor: &User, query: &str, variables: Value) -> Value {
        let loaders = scryer_interface::RequestLoaders::new(self.app.clone(), actor.clone());
        let response = self
            .schema
            .execute(
                async_graphql::Request::new(query)
                    .variables(async_graphql::Variables::from_json(variables))
                    .data(actor.clone())
                    .data(loaders),
            )
            .await;
        serde_json::to_value(&response).expect("serialize response")
    }

    async fn run(&self, query: &str, variables: Value) -> Value {
        self.run_as(&self.admin, query, variables).await
    }

    /// The admin with only `permissions` on `library_id` and no app
    /// permissions.
    fn restricted(&self, library_id: &str, permissions: &[LibraryPermission]) -> User {
        let mut user = self.admin.clone();
        user.authorization = scryer_domain::UserAuthorization {
            app: scryer_domain::AppPermissionMask::NONE,
            libraries: HashMap::from([(
                library_id.to_string(),
                scryer_domain::LibraryPermissionMask::from_permissions(permissions.iter().copied()),
            )]),
            loaded: true,
            ..Default::default()
        };
        user
    }

    async fn set_movie_template(&self, template: &str) {
        self.app
            .update_media_settings(
                &self.admin,
                MediaFacet::Movie,
                scryer_application::UpdateMediaSettings {
                    required_audio_languages: None,
                    preferred_audio_languages: None,
                    optional_audio_languages: None,
                    optional_audio_languages_keep_searching: None,
                    folder_template: None,
                    season_folder_template: None,
                    specials_folder_template: None,
                    use_season_folders: None,
                    rename_enabled: None,
                    rename_template: Some(template.to_string()),
                    rename_collision_policy: None,
                    rename_missing_metadata_policy: None,
                    filler_policy: None,
                    recap_policy: None,
                    monitor_specials: None,
                    inter_season_movies: None,
                    monitor_filler_movies: None,
                    nfo_write_on_import: None,
                    plexmatch_write_on_import: None,
                    import_mode: None,
                    set_permissions_linux: None,
                    file_chmod: None,
                    folder_chmod: None,
                    chown_group: None,
                    movie_availability: Default::default(),
                },
            )
            .await
            .expect("save the movie file name template");
    }

    /// Add the builtin 1080p quality profile to the movie library and return
    /// its key.
    async fn add_movie_profile(&self) -> String {
        let body = self
            .run(
                SET_LIBRARY_PROFILE,
                json!({"input": {"libraryId": movie_library_id(), "qualityProfileId": "1080p"}}),
            )
            .await;
        assert_no_errors(&body);
        let added = body["data"]["setLibraryAddedQualityProfile"]
            .as_array()
            .expect("added quality profiles");
        assert_eq!(added.len(), 1, "{body}");
        added[0]["key"].as_str().expect("key").to_string()
    }
}

const SET_LIBRARY_PROFILE: &str = r#"mutation($input: SetLibraryAddedQualityProfileInput!) {
    setLibraryAddedQualityProfile(input: $input) {
        key qualityProfileId qualityProfileName placement position
    }
}"#;

const TITLE_PROFILES: &str = r#"query($id: ID!) {
    title(id: $id) {
        qualityProfiles {
            key isMain qualityProfileId qualityProfileName origin enabled hasTitleChoice
        }
    }
}"#;

const SET_TITLE_CHOICE: &str = r#"mutation($input: SetTitleQualityProfileChoiceInput!) {
    setTitleQualityProfileChoice(input: $input) { key enabled origin hasTitleChoice qualityProfileId }
}"#;

const MOVE_FILE: &str = r#"mutation($input: MoveMediaFileToQualityProfileInput!) {
    moveMediaFileToQualityProfile(input: $input) {
        previousPath previousQualityProfileKey arrivedAsPrimary leftPrimary
        file { id filePath role qualityProfile { key isMain qualityProfileName } }
    }
}"#;

fn movie_library_id() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
}

/// Asserts `body` is refused with exactly `code` and `reason`.
fn assert_refusal(body: &Value, code: &str, reason: &str) {
    let extensions = &body["errors"][0]["extensions"];
    assert_eq!(extensions["code"], code, "{body}");
    assert_eq!(extensions["reason"], reason, "{body}");
}

const VALIDATION: &str = "VALIDATION_ERROR";
const DENIED: &str = "UNAUTHORIZED";
const LIBRARY_DENIED: &str = "AUTHORIZATION_LIBRARY_ACCESS_DENIED";
const ACTION_DENIED: &str = "AUTHORIZATION_ACTION_PERMISSION_DENIED";

const TRIGGER_SEARCH: &str = r#"mutation($input: TriggerAcquisitionSearchInput!) {
    triggerAcquisitionSearch(input: $input) { id total }
}"#;

const REMOVE_LIBRARY_PROFILE: &str = r#"mutation($library: ID!, $key: String!) {
    removeLibraryAddedQualityProfile(libraryId: $library, key: $key) { key }
}"#;

const CLEAR_TITLE_CHOICE: &str = r#"mutation($title: ID!, $key: String!) {
    clearTitleQualityProfileChoice(titleId: $title, key: $key) {
        key enabled hasTitleChoice
    }
}"#;

async fn movie_title(ctx: &TestContext, name: &str) -> Title {
    create_catalog_title(ctx, name, MediaFacet::Movie, vec![], vec![], true).await
}

/// A catalog row for a file under `profile_slot`. Its path is synthetic:
/// nothing here reads the disk.
async fn seed_file(ctx: &TestContext, title: &Title, name: &str, profile_slot: &str) -> String {
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("/synthetic-quality-profiles/{}/{name}", title.id),
            size_bytes: 1_000,
            role: scryer_application::MediaFileRole::Primary,
            profile_slot: scryer_domain::ProfileSlot::parse_added(profile_slot)
                .unwrap_or_else(scryer_domain::ProfileSlot::main),
            quality_label: Some("1080P".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file")
}

#[tokio::test]
async fn a_librarys_added_quality_profiles_are_listed_changed_and_removed() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    let library_id = movie_library_id();

    // A template without the token cannot keep two files of one title apart.
    fixture
        .set_movie_template("{title} ({year}) - {quality}.{ext}")
        .await;
    let refused = fixture
        .run(
            SET_LIBRARY_PROFILE,
            json!({"input": {"libraryId": library_id, "qualityProfileId": "1080p"}}),
        )
        .await;
    assert_refusal(
        &refused,
        VALIDATION,
        "PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE",
    );

    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    assert!(key.starts_with('q'), "{key}");

    let listed = fixture
        .run(
            r#"query($id: ID!) {
                libraryAddedQualityProfiles(libraryId: $id) {
                    key qualityProfileId qualityProfileName placement position
                }
            }"#,
            json!({"id": library_id}),
        )
        .await;
    assert_no_errors(&listed);
    let profile = &listed["data"]["libraryAddedQualityProfiles"][0];
    assert_eq!(profile["key"], key.as_str());
    assert_eq!(profile["qualityProfileId"], "1080p");
    assert!(profile["qualityProfileName"].is_string(), "{listed}");
    assert_eq!(profile["placement"], "SAME_FOLDER");

    let second_root = fixture
        .run(
            SET_LIBRARY_PROFILE,
            json!({"input": {
                "libraryId": library_id, "key": key, "qualityProfileId": "1080p",
                "placement": "SECOND_ROOT",
            }}),
        )
        .await;
    assert_refusal(
        &second_root,
        VALIDATION,
        "PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE",
    );

    // Someone who cannot manage the library neither reads nor changes them.
    let viewer = fixture.restricted(&library_id, &[LibraryPermission::View]);
    let read = fixture
        .run_as(
            &viewer,
            r#"query($id: ID!) { libraryAddedQualityProfiles(libraryId: $id) { key } }"#,
            json!({"id": library_id}),
        )
        .await;
    assert_refusal(&read, DENIED, ACTION_DENIED);
    let change = fixture
        .run_as(
            &viewer,
            SET_LIBRARY_PROFILE,
            json!({"input": {"libraryId": library_id, "qualityProfileId": "1080p"}}),
        )
        .await;
    assert_refusal(&change, DENIED, ACTION_DENIED);
    let viewer_removal = fixture
        .run_as(
            &viewer,
            REMOVE_LIBRARY_PROFILE,
            json!({"library": library_id, "key": key}),
        )
        .await;
    assert_refusal(&viewer_removal, DENIED, ACTION_DENIED);

    let unknown = fixture
        .run(
            REMOVE_LIBRARY_PROFILE,
            json!({"library": library_id, "key": "not-a-key"}),
        )
        .await;
    assert_refusal(&unknown, VALIDATION, "PROFILE_SLOTS_INVALID_KEY");

    let removed = fixture
        .run(
            REMOVE_LIBRARY_PROFILE,
            json!({"library": library_id, "key": key}),
        )
        .await;
    assert_no_errors(&removed);
    assert_eq!(
        removed["data"]["removeLibraryAddedQualityProfile"],
        json!([])
    );
}

#[tokio::test]
async fn a_title_lists_its_quality_profiles_and_its_own_choices() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    let title = movie_title(&ctx, "Synthetic Two Profile Film").await;

    let listed = fixture.run(TITLE_PROFILES, json!({"id": title.id})).await;
    assert_no_errors(&listed);
    let profiles = listed["data"]["title"]["qualityProfiles"]
        .as_array()
        .expect("quality profiles")
        .clone();
    assert_eq!(profiles.len(), 2, "{listed}");
    assert_eq!(profiles[0]["isMain"], true);
    assert_eq!(profiles[0]["key"], "");
    assert_eq!(profiles[0]["origin"], "MAIN");
    assert!(profiles[0]["qualityProfileName"].is_string(), "{listed}");
    assert_eq!(profiles[1]["key"], key.as_str());
    assert_eq!(profiles[1]["origin"], "LIBRARY");
    assert_eq!(profiles[1]["enabled"], true);
    assert_eq!(profiles[1]["hasTitleChoice"], false);
    assert_ne!(
        profiles[0]["qualityProfileId"],
        profiles[1]["qualityProfileId"]
    );

    let off = fixture
        .run(
            SET_TITLE_CHOICE,
            json!({"input": {"titleId": title.id, "key": key, "enabled": false}}),
        )
        .await;
    assert_no_errors(&off);
    let added = &off["data"]["setTitleQualityProfileChoice"][1];
    assert_eq!(added["enabled"], false, "{off}");
    assert_eq!(added["hasTitleChoice"], true);
    assert_eq!(added["origin"], "LIBRARY");

    let unknown = fixture
        .run(
            SET_TITLE_CHOICE,
            json!({"input": {
                "titleId": title.id,
                "key": scryer_domain::ProfileSlot::new_added().as_str(),
                "enabled": false,
            }}),
        )
        .await;
    assert_refusal(&unknown, VALIDATION, "PROFILE_SLOTS_UNKNOWN_KEY");

    let viewer = fixture.restricted(&title.library_id, &[LibraryPermission::View]);
    let refused = fixture
        .run_as(
            &viewer,
            SET_TITLE_CHOICE,
            json!({"input": {"titleId": title.id, "key": key, "enabled": true}}),
        )
        .await;
    assert_refusal(&refused, DENIED, ACTION_DENIED);
    let viewer_clear = fixture
        .run_as(
            &viewer,
            CLEAR_TITLE_CHOICE,
            json!({"title": title.id, "key": key}),
        )
        .await;
    assert_refusal(&viewer_clear, DENIED, ACTION_DENIED);

    // Someone who cannot see the title's library does not read its profiles.
    let outsider = fixture.restricted(
        &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        &[LibraryPermission::View],
    );
    let hidden = fixture
        .run_as(&outsider, TITLE_PROFILES, json!({"id": title.id}))
        .await;
    assert_refusal(&hidden, DENIED, LIBRARY_DENIED);

    let cleared = fixture
        .run(CLEAR_TITLE_CHOICE, json!({"title": title.id, "key": key}))
        .await;
    assert_no_errors(&cleared);
    let added = &cleared["data"]["clearTitleQualityProfileChoice"][1];
    assert_eq!(added["enabled"], true, "{cleared}");
    assert_eq!(added["hasTitleChoice"], false);
}

/// Every file of every listed title gets its quality profile from one read
/// of the titles' added quality profiles, however many files there are.
#[tokio::test]
async fn files_name_their_quality_profile_from_one_read_per_request() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    let mut titles = Vec::new();
    for index in 0..3 {
        let title = movie_title(&ctx, &format!("Synthetic Profile Film {index}")).await;
        seed_file(&ctx, &title, "main.mkv", "").await;
        seed_file(&ctx, &title, "added.mkv", &key).await;
        titles.push(title);
    }

    let query = r#"query {
        titles(facet: MOVIE) {
            items {
                id
                mediaFiles {
                    filePath
                    qualityProfile {
                        key isMain qualityProfileName titleHasMultipleQualityProfiles
                    }
                }
            }
        }
    }"#;
    fixture.title_rows_reads.store(0, Ordering::SeqCst);
    let body = fixture.run(query, json!({})).await;
    assert_no_errors(&body);
    assert_eq!(
        fixture.title_rows_reads.load(Ordering::SeqCst),
        1,
        "one read for every title's files: {body}"
    );
    let items = body["data"]["titles"]["items"].as_array().expect("titles");
    let mut seen = 0;
    for item in items {
        for file in item["mediaFiles"].as_array().expect("files") {
            let profile = &file["qualityProfile"];
            let path = file["filePath"].as_str().expect("path");
            assert_eq!(profile["titleHasMultipleQualityProfiles"], true, "{file}");
            assert!(profile["qualityProfileName"].is_string(), "{file}");
            if path.ends_with("added.mkv") {
                assert_eq!(profile["key"], key.as_str());
                assert_eq!(profile["isMain"], false);
            } else {
                assert_eq!(profile["key"], "");
                assert_eq!(profile["isMain"], true);
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 6, "{body}");

    // The same query without the new fields reads nothing of the kind.
    fixture.title_rows_reads.store(0, Ordering::SeqCst);
    let plain = fixture
        .run(
            "query { titles(facet: MOVIE) { items { id mediaFiles { filePath } } } }",
            json!({}),
        )
        .await;
    assert_no_errors(&plain);
    assert_eq!(fixture.title_rows_reads.load(Ordering::SeqCst), 0);
}

/// With no added quality profile anywhere, a title shows only its main one
/// and nothing reads added quality profiles, selected or not.
#[tokio::test]
async fn a_main_only_title_reads_nothing_more() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    let title = movie_title(&ctx, "Synthetic Single Profile Film").await;
    seed_file(&ctx, &title, "main.mkv", "").await;

    fixture.title_rows_reads.store(0, Ordering::SeqCst);
    let body = fixture
        .run(
            r#"query($id: ID!) {
                title(id: $id) {
                    qualityProfiles { key isMain origin enabled qualityProfileId }
                    mediaFiles { qualityProfile { key isMain titleHasMultipleQualityProfiles } }
                }
            }"#,
            json!({"id": title.id}),
        )
        .await;
    assert_no_errors(&body);
    assert_eq!(fixture.title_rows_reads.load(Ordering::SeqCst), 0);
    assert_eq!(
        body["data"]["title"]["qualityProfiles"],
        json!([{"key": "", "isMain": true, "origin": "MAIN", "enabled": true, "qualityProfileId": null}])
    );
    assert_eq!(
        body["data"]["title"]["mediaFiles"][0]["qualityProfile"],
        json!({"key": "", "isMain": true, "titleHasMultipleQualityProfiles": false})
    );
}

#[tokio::test]
async fn moving_a_file_to_another_quality_profile_refuses_with_codes() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    let title = movie_title(&ctx, "Synthetic Move Film").await;
    let file_id = seed_file(&ctx, &title, "main.mkv", "").await;

    let same = fixture
        .run(
            MOVE_FILE,
            json!({"input": {"mediaFileId": file_id, "qualityProfileKey": ""}}),
        )
        .await;
    assert_refusal(&same, VALIDATION, "MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE");

    let not_on_title = fixture
        .run(
            MOVE_FILE,
            json!({"input": {
                "mediaFileId": file_id,
                "qualityProfileKey": scryer_domain::ProfileSlot::new_added().as_str(),
            }}),
        )
        .await;
    assert_refusal(
        &not_on_title,
        VALIDATION,
        "MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE",
    );

    let malformed = fixture
        .run(
            MOVE_FILE,
            json!({"input": {"mediaFileId": file_id, "qualityProfileKey": "slot-1"}}),
        )
        .await;
    assert_refusal(&malformed, VALIDATION, "PROFILE_SLOTS_INVALID_KEY");

    let viewer = fixture.restricted(&title.library_id, &[LibraryPermission::View]);
    let refused = fixture
        .run_as(
            &viewer,
            MOVE_FILE,
            json!({"input": {"mediaFileId": file_id, "qualityProfileKey": key}}),
        )
        .await;
    assert_refusal(&refused, DENIED, LIBRARY_DENIED);
    let files = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list files");
    assert!(files.iter().all(|file| file.profile_slot.is_main()));
}

/// A file moves to the added quality profile, and the result says what
/// changed. The renaming itself is covered by the import tests, which run the
/// filesystem renamer.
#[cfg(unix)]
#[tokio::test]
async fn a_file_moves_to_another_quality_profile() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    let base = std::fs::canonicalize(std::env::temp_dir()).expect("temp dir");
    let media_root = tempfile::tempdir_in(base).expect("media root");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let title = movie_title(&ctx, "Synthetic Moving Film").await;
    let title_dir = media_root.path().join("Synthetic Moving Film (2024)");
    std::fs::create_dir_all(&title_dir).expect("title folder");
    set_title_folder_path(&ctx, &title.id, &title_dir).await;
    let path = title_dir.join("Synthetic Moving Film (2024) - 1080P.mkv");
    std::fs::write(&path, b"synthetic film").expect("write file");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: 14,
            role: scryer_application::MediaFileRole::Primary,
            quality_label: Some("1080P".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert file");

    let moved = fixture
        .run(
            MOVE_FILE,
            json!({"input": {"mediaFileId": file_id, "qualityProfileKey": key}}),
        )
        .await;
    assert_no_errors(&moved);
    let result = &moved["data"]["moveMediaFileToQualityProfile"];
    assert_eq!(result["previousQualityProfileKey"], "", "{moved}");
    assert_eq!(result["previousPath"], path.to_string_lossy().as_ref());
    assert_eq!(result["arrivedAsPrimary"], true);
    assert_eq!(result["leftPrimary"], true);
    assert_eq!(result["file"]["qualityProfile"]["key"], key.as_str());
    assert_eq!(result["file"]["qualityProfile"]["isMain"], false);
    let new_path = result["file"]["filePath"].as_str().expect("new path");
    // Nothing is deleted: the file is on disk where the catalog says.
    assert!(std::path::Path::new(new_path).is_file(), "{moved}");
}

#[tokio::test]
async fn searches_and_imports_name_a_quality_profile_the_title_has() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    let title = movie_title(&ctx, "Synthetic Search Film").await;

    // Only an automatic search takes a quality profile.
    let wanted = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {"titleId": title.id, "qualityProfileKey": key}}),
        )
        .await;
    assert_refusal(&wanted, VALIDATION, "INTERFACE_ACQUISITION_SCOPE_INVALID");
    let unknown = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {
                "intent": "AUTOMATIC",
                "titleId": title.id,
                "qualityProfileKey": scryer_domain::ProfileSlot::new_added().as_str(),
            }}),
        )
        .await;
    assert_refusal(&unknown, VALIDATION, "PROFILE_SLOTS_UNKNOWN_KEY");

    let interactive = fixture
        .run(
            r#"mutation($input: SearchReleasesInput!) {
                startInteractiveReleaseSearch(input: $input) { id }
            }"#,
            json!({"input": {
                "titleId": title.id,
                "qualityProfileKey": scryer_domain::ProfileSlot::new_added().as_str(),
            }}),
        )
        .await;
    assert_refusal(&interactive, VALIDATION, "PROFILE_SLOTS_UNKNOWN_KEY");

    let one_shot = fixture
        .run(
            r#"query($input: SearchReleasesInput!) { searchReleases(input: $input) { title } }"#,
            json!({"input": {"titleId": title.id, "qualityProfileKey": key}}),
        )
        .await;
    assert_refusal(
        &one_shot,
        VALIDATION,
        "INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED",
    );

    let import = fixture
        .run(
            r#"mutation($input: QueueManualImportInput!) {
                queueManualImport(input: $input) { __typename }
            }"#,
            json!({"input": {
                "selectionId": "synthetic-selection",
                "files": [{"candidateId": "candidate-1", "qualityProfileKey": "slot-1"}],
            }}),
        )
        .await;
    assert_refusal(&import, VALIDATION, "PROFILE_SLOTS_INVALID_KEY");
}

/// An automatic search for a title reaches each of its quality profiles, or
/// only the one it names.
#[tokio::test]
async fn an_automatic_search_acts_on_the_quality_profile_it_names() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let key = fixture.add_movie_profile().await;
    let title = movie_title(&ctx, "Synthetic Named Search Film").await;

    // Each search runs to its end before the next starts, since a title takes
    // one search at a time.
    let total = async |body: &Value| {
        assert_no_errors(body);
        let job = &body["data"]["triggerAcquisitionSearch"];
        let id = job["id"].as_str().expect("job id").to_string();
        tokio::time::timeout(crate::common::WAIT_UNTIL_TIMEOUT, async {
            loop {
                let polled = fixture
                    .run(
                        "query($id: ID!) { acquisitionSearchJob(id: $id) { state } }",
                        json!({"id": id}),
                    )
                    .await;
                assert_no_errors(&polled);
                if polled["data"]["acquisitionSearchJob"]["state"] != "RUNNING" {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
        })
        .await
        .expect("search should finish");
        job["total"].as_i64().expect("total")
    };
    let every = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {"intent": "AUTOMATIC", "titleId": title.id}}),
        )
        .await;
    assert_eq!(total(&every).await, 2, "{every}");
    let named = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {"intent": "AUTOMATIC", "titleId": title.id, "qualityProfileKey": key}}),
        )
        .await;
    assert_eq!(total(&named).await, 1, "{named}");

    // With the added profile switched off for this title, the key no longer
    // names one of its profiles and the main one is all that is left.
    let off = fixture
        .run(
            SET_TITLE_CHOICE,
            json!({"input": {"titleId": title.id, "key": key, "enabled": false}}),
        )
        .await;
    assert_no_errors(&off);
    let switched_off = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {"intent": "AUTOMATIC", "titleId": title.id, "qualityProfileKey": key}}),
        )
        .await;
    assert_refusal(&switched_off, VALIDATION, "PROFILE_SLOTS_UNKNOWN_KEY");
    let main_only = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {"intent": "AUTOMATIC", "titleId": title.id}}),
        )
        .await;
    assert_eq!(total(&main_only).await, 1, "{main_only}");
}

/// A key belongs to the library that adds it: a title of another library
/// refuses it for a choice, a move and a search.
#[tokio::test]
async fn a_key_from_another_library_is_refused_on_a_title() {
    let ctx = TestContext::new().await;
    let fixture = ProfilesFixture::new(&ctx).await;
    fixture.set_movie_template(PROFILE_MOVIE_TEMPLATE).await;
    let movie_key = fixture.add_movie_profile().await;
    let series = create_catalog_title(
        &ctx,
        "Synthetic Other Library Series",
        MediaFacet::Series,
        vec![],
        vec![],
        true,
    )
    .await;
    let file_id = seed_file(&ctx, &series, "main.mkv", "").await;

    let choice = fixture
        .run(
            SET_TITLE_CHOICE,
            json!({"input": {"titleId": series.id, "key": movie_key, "enabled": true}}),
        )
        .await;
    assert_refusal(&choice, VALIDATION, "PROFILE_SLOTS_UNKNOWN_KEY");
    let moved = fixture
        .run(
            MOVE_FILE,
            json!({"input": {"mediaFileId": file_id, "qualityProfileKey": movie_key}}),
        )
        .await;
    assert_refusal(
        &moved,
        VALIDATION,
        "MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE",
    );
    let search = fixture
        .run(
            TRIGGER_SEARCH,
            json!({"input": {
                "intent": "AUTOMATIC",
                "titleId": series.id,
                "qualityProfileKey": movie_key,
            }}),
        )
        .await;
    assert_refusal(&search, VALIDATION, "PROFILE_SLOTS_UNKNOWN_KEY");
    let files = ctx
        .media_files
        .list_media_files_for_title(&series.id)
        .await
        .expect("list files");
    assert!(files.iter().all(|file| file.profile_slot.is_main()));
}
