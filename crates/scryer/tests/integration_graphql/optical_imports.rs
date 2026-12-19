use super::*;
use scryer_application::ImportRepository;
use scryer_infrastructure_workflow::workflow::stores::ImportStore;

const IMPORT_ID: &str = "4d1c2b3a-5e6f-4a7b-8c9d-0e1f2a3b4c5d";

/// An import in the movie library, owned by `owner`, so the movie
/// library's members see it.
async fn seed_import(ctx: &TestContext, owner: &scryer_domain::User) {
    let row = scryer_domain::OpticalImport::navigating(
        IMPORT_ID.into(),
        owner.id.clone(),
        "worker-synthetic".into(),
        "drive-synthetic".into(),
        Utc::now() + Duration::days(1),
    );
    let created = ImportStore::new(ctx.db.datastore())
        .create_optical_import(&row)
        .await
        .expect("create the import");
    assert!(created, "the import is new");
    // An import takes its library when its read starts; seeded directly.
    sqlx::query("UPDATE optical_imports SET library_id = ? WHERE id = ?")
        .bind(scryer_domain::default_library_id_for_facet(
            &MediaFacet::Movie,
        ))
        .bind(IMPORT_ID)
        .execute(ctx.db.pool())
        .await
        .expect("place the import in the movie library");
}

/// A member who may resolve imports in the movie library only.
fn member(admin: &scryer_domain::User) -> scryer_domain::User {
    let mut user = admin.clone();
    user.id = "member-synthetic".into();
    user.username = "member-synthetic".into();
    user.authorization = scryer_domain::UserAuthorization {
        app: scryer_domain::AppPermissionMask::NONE,
        libraries: HashMap::from([(
            scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage(),
        )]),
        loaded: true,
        ..Default::default()
    };
    user
}

/// `viewerCanCancel` follows the rule the cancel applies: the owner or an
/// administrator may, anyone else sees false and is refused with its code.
#[tokio::test]
async fn an_optical_import_says_whether_its_viewer_may_cancel_it() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let member = member(&admin);

    let listing = r#"{ opticalImports { items { id viewerCanCancel } } }"#;
    let one = format!(r#"{{ opticalImport(id: "{IMPORT_ID}") {{ viewerCanCancel }} }}"#);
    for (viewer, expected) in [(&admin, true), (&member, false)] {
        let body = schema_exec(&ctx, listing, Some(viewer.clone())).await;
        assert_no_errors(&body);
        assert_eq!(
            body["data"]["opticalImports"]["items"],
            json!([{ "id": IMPORT_ID, "viewerCanCancel": expected }]),
            "{}",
            viewer.username
        );
        let body = schema_exec(&ctx, &one, Some(viewer.clone())).await;
        assert_no_errors(&body);
        assert_eq!(
            body["data"]["opticalImport"]["viewerCanCancel"],
            json!(expected),
            "{}",
            viewer.username
        );
    }

    let cancel = format!(r#"mutation {{ cancelOpticalImport(id: "{IMPORT_ID}") {{ state }} }}"#);
    let refused = schema_exec(&ctx, &cancel, Some(member.clone())).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        json!(scryer_application::error_reasons::authorization::ACTION_PERMISSION_DENIED),
        "{refused}"
    );
    let state = format!(r#"{{ opticalImport(id: "{IMPORT_ID}") {{ state }} }}"#);
    let body = schema_exec(&ctx, &state, Some(admin.clone())).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalImport"]["state"],
        json!("OPEN"),
        "a refused cancel leaves the import open"
    );
}
