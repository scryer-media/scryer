use super::*;

#[tokio::test]
async fn media_issue_graphql_permissions_and_stale_identity() {
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Bad Media Fixture", "97108").await;
    let (file_id, path) =
        seed_primary_file(&ctx, &fixture, "synthetic.mkv", &fixture.episodes[0]).await;
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store));
    let schema = scryer_interface::build_schema(app.clone(), ctx.auth_runtime.clone())
        .expect("the schema is valid");
    let admin = app.find_or_create_default_user().await.expect("operator");
    let mut requester = admin.clone();
    requester.authorization = scryer_domain::UserAuthorization {
        app: scryer_domain::AppPermissionMask::NONE,
        libraries: std::collections::HashMap::from([(
            fixture.title.library_id.clone(),
            scryer_domain::LibraryPermissionMask::from_permissions([
                LibraryPermission::View,
                LibraryPermission::Request,
            ]),
        )]),
        loaded: true,
        ..Default::default()
    };
    let execute = |query, variables, actor: User| {
        schema.execute(
            graphql_turbo::Request::new(query)
                .variables(graphql_turbo::Variables::from_json(variables))
                .data(actor),
        )
    };
    let report = execute(
        "mutation($input: SubmitMediaIssueInput!) {
            submitMediaIssue(input: $input) { id status affectedEpisodeIds authorizedRemediation }
        }",
        json!({"input": {"mediaFileId": file_id, "reasonCode": "corrupted", "remediation": "MARK_BAD"}}),
        requester.clone(),
    ).await;
    let report = serde_json::to_value(report).unwrap();
    assert_no_errors(&report);
    let issue = &report["data"]["submitMediaIssue"];
    assert_eq!(issue["status"], "PENDING");
    assert_eq!(issue["affectedEpisodeIds"], json!([fixture.episodes[0].id]));
    assert!(issue["authorizedRemediation"].is_null());

    let queue = "query($libraries: [ID!]!, $reporter: ID) {
        mediaIssueQueue(libraryIds: $libraries, status: PENDING, reporterUserId: $reporter) {
            id
        }
    }";
    let libraries = json!([
        fixture.title.library_id,
        scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
    ]);
    let queue_variables = json!({"libraries": libraries, "reporter": requester.id});
    let queued =
        serde_json::to_value(execute(queue, queue_variables.clone(), admin.clone()).await).unwrap();
    assert_no_errors(&queued);
    assert_eq!(
        queued["data"]["mediaIssueQueue"],
        json!([{"id": issue["id"]}])
    );
    let refused =
        serde_json::to_value(execute(queue, queue_variables, requester.clone()).await).unwrap();
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        scryer_application::AuthorizationReason::LibraryAccessDenied.code(),
        "{refused}"
    );

    let approve = "mutation($id: ID!) { approveMediaIssue(issueId: $id) { status } }";
    let variables = json!({"id": issue["id"]});
    assert!(
        !execute(approve, variables.clone(), requester)
            .await
            .errors
            .is_empty()
    );

    let len = std::fs::metadata(&path).unwrap().len() as usize;
    std::fs::write(&path, vec![b'x'; len]).unwrap();
    let stale = serde_json::to_value(execute(approve, variables, admin).await).unwrap();
    assert_eq!(
        stale["errors"][0]["extensions"]["reason"], "MEDIA_SOURCE_CHANGED_DURING_INSPECTION",
        "{stale}"
    );
    assert_eq!(std::fs::read(path).unwrap(), vec![b'x'; len]);
}

/// A Manage Titles operator recycles a report that asked only to mark the
/// file bad, whether it is still pending or was already marked bad and kept.
#[cfg(unix)]
#[tokio::test]
async fn a_title_manager_can_recycle_a_mark_only_report() {
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_domain::{MediaIssueRemediation, MediaIssueStatus};
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Recycle Override Fixture", "97111").await;
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store));
    let operator = app.find_or_create_default_user().await.expect("operator");
    let mut requester = operator.clone();
    requester.authorization = scryer_domain::UserAuthorization {
        app: scryer_domain::AppPermissionMask::NONE,
        libraries: std::collections::HashMap::from([(
            fixture.title.library_id.clone(),
            scryer_domain::LibraryPermissionMask::from_permissions([
                LibraryPermission::View,
                LibraryPermission::Request,
            ]),
        )]),
        loaded: true,
        ..Default::default()
    };
    for (index, mark_first) in [false, true].into_iter().enumerate() {
        let (file_id, path) = seed_primary_file(
            &ctx,
            &fixture,
            &format!("synthetic-{index}.mkv"),
            &fixture.episodes[index],
        )
        .await;
        let content = std::fs::read(&path).expect("read fixture");
        let issue = app
            .submit_media_issue(
                &requester,
                SubmitMediaIssueInput {
                    media_file_id: file_id,
                    reason: scryer_domain::MediaIssueReason::WrongContent,
                    details: None,
                    remediation: MediaIssueRemediation::MarkBad,
                },
            )
            .await
            .expect("submit report");
        assert_eq!(issue.status, MediaIssueStatus::Pending);
        if mark_first {
            let marked = app
                .approve_media_issue(&operator, &issue.id)
                .await
                .expect("mark bad");
            assert_eq!(
                marked.authorized_remediation,
                Some(MediaIssueRemediation::MarkBad)
            );
        }
        // Only Manage Titles may override the report.
        app.preview_media_issue_recycle(&requester, &issue.id)
            .await
            .expect_err("the reporter cannot preview a recycle");
        let preview = app
            .preview_media_issue_recycle(&operator, &issue.id)
            .await
            .expect("preview");
        let stale = app
            .approve_media_issue_recycle_search(&operator, &issue.id, "stale", false)
            .await
            .expect_err("a stale preview is refused");
        assert_eq!(stale.validation_reason(), Some("DELETE_PREVIEW_STALE"));
        assert_eq!(std::fs::read(&path).expect("file kept"), content);

        let recycled = app
            .approve_media_issue_recycle_search(
                &operator,
                &issue.id,
                &preview.preview.fingerprint,
                false,
            )
            .await
            .expect("confirm recycle");
        assert_eq!(recycled.status, MediaIssueStatus::Approved);
        assert_eq!(recycled.remediation, MediaIssueRemediation::MarkBad);
        assert_eq!(
            recycled.authorized_remediation,
            Some(MediaIssueRemediation::RecycleAndSearch)
        );
    }
}

/// The recycle bin setting the fixture turns on and off.
#[cfg(unix)]
async fn seed_recycle_bin_setting(ctx: &TestContext) {
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![SettingDefinitionSeed {
            category: "media".into(),
            scope: scryer_application::SETTINGS_SCOPE_MEDIA.into(),
            key_name: scryer_application::RECYCLE_BIN_ENABLED_KEY.into(),
            data_type: "boolean".into(),
            default_value_json: "true".into(),
            is_sensitive: false,
            validation_json: None,
        }])
        .await
        .expect("seed the recycle bin setting");
}

/// Turn the recycle bin on or off.
#[cfg(unix)]
async fn set_recycle_bin(app: &scryer_application::AppUseCase, operator: &User, enabled: bool) {
    app.update_recycle_bin_settings(
        operator,
        scryer_application::UpdateRecycleBinSettings {
            enabled: Some(enabled),
            path: None,
            retention_days: None,
            free_space: None,
        },
    )
    .await
    .expect("set the recycle bin");
}

/// The report once its removal is no longer running, waited for by its id.
#[cfg(unix)]
async fn settled_media_issue(
    store: &scryer_infrastructure_library::media::libraries::state_store::BlocklistStore,
    issue_id: &str,
) -> scryer_domain::MediaIssue {
    use scryer_application::BlocklistRepository;

    tokio::time::timeout(crate::common::WAIT_UNTIL_TIMEOUT, async {
        loop {
            let issue = store
                .get_media_issue(issue_id)
                .await
                .expect("read report")
                .expect("report exists");
            if issue.execution_status != scryer_domain::MediaIssueExecutionStatus::Recycling {
                return issue;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("the removal settles")
}

/// How many files under `dir` hold `content`, at any depth.
#[cfg(unix)]
fn files_holding(dir: &std::path::Path, content: &[u8]) -> usize {
    std::fs::read_dir(dir)
        .expect("read folder")
        .map(|entry| entry.expect("entry").path())
        .map(|path| {
            if path.is_dir() {
                files_holding(&path, content)
            } else {
                usize::from(std::fs::read(&path).expect("read file") == content)
            }
        })
        .sum()
}

/// With the recycle bin on, the reported file goes to the bin; with it off,
/// the file is deleted outright. Either way its neighbours stay, and a
/// preview from before the bin was turned on or off removes nothing.
#[cfg(unix)]
#[tokio::test]
async fn a_reported_file_is_recycled_or_deleted_outright_by_the_recycle_bin_setting() {
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Delete Mode Fixture", "97112").await;
    seed_recycle_bin_setting(&ctx).await;
    let root = fixture.season_dir.parent().unwrap().parent().unwrap();
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store.clone()));
    let operator = app.find_or_create_default_user().await.expect("operator");
    let neighbour = fixture.season_dir.join("synthetic-neighbour.mkv");
    std::fs::write(&neighbour, b"synthetic neighbour").expect("neighbour");

    for (index, bin_on) in [true, false].into_iter().enumerate() {
        set_recycle_bin(&app, &operator, bin_on).await;
        let (file_id, path) = seed_primary_file(
            &ctx,
            &fixture,
            &format!("synthetic-mode-{index}.mkv"),
            &fixture.episodes[index],
        )
        .await;
        let content = std::fs::read(&path).expect("read fixture");
        let issue = app
            .submit_media_issue(
                &operator,
                SubmitMediaIssueInput {
                    media_file_id: file_id.clone(),
                    reason: scryer_domain::MediaIssueReason::WrongContent,
                    details: None,
                    remediation: scryer_domain::MediaIssueRemediation::MarkBad,
                },
            )
            .await
            .expect("submit report");
        let preview = app
            .preview_media_issue_recycle(&operator, &issue.id)
            .await
            .expect("preview");
        assert_eq!(preview.permanent, !bin_on);

        set_recycle_bin(&app, &operator, !bin_on).await;
        let stale = app
            .approve_media_issue_recycle_search(
                &operator,
                &issue.id,
                &preview.preview.fingerprint,
                false,
            )
            .await
            .expect_err("the bin changed after the preview");
        assert_eq!(stale.validation_reason(), Some("DELETE_PREVIEW_STALE"));
        assert_eq!(std::fs::read(&path).expect("file kept"), content);
        set_recycle_bin(&app, &operator, bin_on).await;

        app.approve_media_issue_recycle_search(
            &operator,
            &issue.id,
            &preview.preview.fingerprint,
            false,
        )
        .await
        .expect("confirm");
        let settled = settled_media_issue(&store, &issue.id).await;
        assert_eq!(settled.execution_error_code, None, "{settled:?}");
        assert!(!path.exists());
        assert_eq!(files_holding(root, &content), usize::from(bin_on));
        assert!(
            ctx.media_files
                .get_media_file_by_id(&file_id)
                .await
                .expect("read file row")
                .is_none()
        );
        assert_eq!(
            std::fs::read(&neighbour).expect("neighbour kept"),
            b"synthetic neighbour"
        );
        // A replacement is wanted, so the setting that stops monitoring after
        // a delete, on by default, does not apply here.
        assert!(
            ctx.shows
                .get_episode_by_id(&fixture.episodes[index].id)
                .await
                .expect("read the episode")
                .expect("the episode stays")
                .monitored
        );
    }
}

/// A library file that is a link can be marked bad and removed: the link goes
/// to the bin, or is deleted with the bin off, and the file it names stays.
/// A file changed behind the link is not the one reported.
#[cfg(unix)]
#[tokio::test]
async fn a_reported_library_link_is_removed_and_the_file_it_names_stays() {
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Linked File Fixture", "97115").await;
    seed_recycle_bin_setting(&ctx).await;
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store.clone()));
    let operator = app.find_or_create_default_user().await.expect("operator");
    let mount = tempfile::tempdir().expect("a folder outside the library");

    for (index, bin_on) in [true, false].into_iter().enumerate() {
        set_recycle_bin(&app, &operator, bin_on).await;
        let name = format!("synthetic-linked-{index}.mkv");
        let (file_id, link) =
            seed_primary_file(&ctx, &fixture, &name, &fixture.episodes[index]).await;
        let target = mount.path().join(&name);
        std::fs::rename(&link, &target).expect("move the file out of the library");
        std::os::unix::fs::symlink(&target, &link).expect("link the library file");
        let content = std::fs::read(&target).expect("read fixture");

        let issue = app
            .submit_media_issue(
                &operator,
                SubmitMediaIssueInput {
                    media_file_id: file_id.clone(),
                    reason: scryer_domain::MediaIssueReason::WrongContent,
                    details: None,
                    remediation: scryer_domain::MediaIssueRemediation::MarkBad,
                },
            )
            .await
            .expect("a linked file can be marked bad");
        let preview = app
            .preview_media_issue_recycle(&operator, &issue.id)
            .await
            .expect("preview");
        assert_eq!(
            preview.preview.sample_paths,
            vec![link.display().to_string()],
            "only the link is removed"
        );

        std::fs::write(&target, vec![b'x'; content.len()]).expect("change the named file");
        let changed = app
            .approve_media_issue_recycle_search(
                &operator,
                &issue.id,
                &preview.preview.fingerprint,
                false,
            )
            .await
            .expect_err("the file behind the link changed");
        assert_eq!(
            changed.validation_reason(),
            Some("MEDIA_SOURCE_CHANGED_DURING_INSPECTION")
        );
        assert!(std::fs::symlink_metadata(&link).is_ok(), "the link stays");
        std::fs::write(&target, &content).expect("put the content back");

        app.approve_media_issue_recycle_search(
            &operator,
            &issue.id,
            &preview.preview.fingerprint,
            false,
        )
        .await
        .expect("confirm");
        let settled = settled_media_issue(&store, &issue.id).await;
        assert_eq!(settled.execution_error_code, None, "{settled:?}");
        assert!(std::fs::symlink_metadata(&link).is_err(), "the link left");
        assert_eq!(
            std::fs::read(&target).expect("the named file stays"),
            content
        );
        assert!(
            ctx.media_files
                .get_media_file_by_id(&file_id)
                .await
                .expect("read file row")
                .is_none()
        );
    }
}

/// A recycle bin that is on but whose folder sits inside the library cannot
/// be used: the preview refuses, and the file is not deleted outright instead.
#[cfg(unix)]
#[tokio::test]
async fn a_reported_file_is_kept_while_the_recycle_bin_is_on_but_unusable() {
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Unusable Bin Fixture", "97114").await;
    seed_recycle_bin_setting(&ctx).await;
    let root = fixture.season_dir.parent().unwrap().parent().unwrap();
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![SettingDefinitionSeed {
            category: "media".into(),
            scope: scryer_application::SETTINGS_SCOPE_MEDIA.into(),
            key_name: scryer_application::RECYCLE_BIN_PATH_KEY.into(),
            data_type: "string".into(),
            default_value_json: json!(root.join("bin").to_string_lossy()).to_string(),
            is_sensitive: false,
            validation_json: None,
        }])
        .await
        .expect("seed an unusable recycle bin path");
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store));
    let operator = app.find_or_create_default_user().await.expect("operator");
    let (file_id, path) = seed_primary_file(
        &ctx,
        &fixture,
        "synthetic-unusable-bin.mkv",
        &fixture.episodes[0],
    )
    .await;
    let content = std::fs::read(&path).expect("read fixture");
    let issue = app
        .submit_media_issue(
            &operator,
            SubmitMediaIssueInput {
                media_file_id: file_id,
                reason: scryer_domain::MediaIssueReason::WrongContent,
                details: None,
                remediation: scryer_domain::MediaIssueRemediation::MarkBad,
            },
        )
        .await
        .expect("submit report");

    let refused = app
        .preview_media_issue_recycle(&operator, &issue.id)
        .await
        .expect_err("the bin cannot be used");
    assert_eq!(
        refused.validation_reason(),
        Some("LIBRARY_RECYCLE_BIN_PATH_UNSAFE")
    );
    assert_eq!(std::fs::read(&path).expect("file kept"), content);
}

/// A permanent delete a restart interrupted keeps the file when the recycle
/// bin was turned on meanwhile, can be confirmed again as a recycle, and
/// finishes from its receipt when the file was already deleted.
#[cfg(unix)]
#[tokio::test]
async fn an_interrupted_permanent_delete_follows_its_receipt_and_the_bin_setting() {
    use scryer_application::BlocklistRepository;
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_domain::{MediaIssueExecutionStatus, MediaIssueRemediation};
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Interrupted Delete Fixture", "97113").await;
    seed_recycle_bin_setting(&ctx).await;
    let root = fixture.season_dir.parent().unwrap().parent().unwrap();
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store.clone()));
    let operator = app.find_or_create_default_user().await.expect("operator");

    #[derive(PartialEq)]
    enum After {
        BinTurnedOn,
        AlreadyDeleted,
        ConfirmedAgain,
    }
    for (index, after) in [
        After::BinTurnedOn,
        After::AlreadyDeleted,
        After::ConfirmedAgain,
    ]
    .into_iter()
    .enumerate()
    {
        set_recycle_bin(&app, &operator, false).await;
        let (file_id, path) = seed_primary_file(
            &ctx,
            &fixture,
            &format!("synthetic-interrupted-{index}.mkv"),
            &fixture.episodes[index],
        )
        .await;
        let content = std::fs::read(&path).expect("read fixture");
        let issue = app
            .submit_media_issue(
                &operator,
                SubmitMediaIssueInput {
                    media_file_id: file_id.clone(),
                    reason: scryer_domain::MediaIssueReason::WrongContent,
                    details: None,
                    remediation: MediaIssueRemediation::MarkBad,
                },
            )
            .await
            .expect("submit report");
        let preview = app
            .preview_media_issue_recycle(&operator, &issue.id)
            .await
            .expect("preview");
        assert!(preview.permanent);
        // The state a restart finds: confirmed, its receipt saved, and the
        // file deleted or not yet.
        assert!(
            store
                .confirm_media_issue(scryer_application::ConfirmMediaIssue {
                    issue_id: &issue.id,
                    reviewer_user_id: Some(&operator.id),
                    reviewer_limit: None,
                    remediation: MediaIssueRemediation::RecycleAndSearch,
                    title_id: &issue.title_id,
                    content: &issue.content,
                    release: None,
                    reason: issue.reason.as_str(),
                    blocks_imports: false,
                    recycle_fingerprint: Some(&preview.preview.fingerprint),
                    matching_media_file_ids: std::slice::from_ref(&file_id),
                })
                .await
                .expect("confirm")
        );
        store
            .save_media_issue_recycle_receipt(
                &issue.id,
                &json!({
                    "deleted_path": issue.file_path_snapshot,
                    "source_operation_id": issue.id,
                })
                .to_string(),
            )
            .await
            .expect("save receipt");
        match after {
            After::BinTurnedOn => {
                set_recycle_bin(&app, &operator, true).await;
                app.resume_interrupted_media_issue_recycles()
                    .await
                    .expect("resume");
                let settled = settled_media_issue(&store, &issue.id).await;
                assert_eq!(
                    settled.execution_status,
                    MediaIssueExecutionStatus::RecycleFailed
                );
                assert_eq!(
                    settled.execution_error_code.as_deref(),
                    Some("DELETE_PREVIEW_STALE")
                );
                assert_eq!(std::fs::read(&path).expect("file kept"), content);
                continue;
            }
            After::AlreadyDeleted => {
                std::fs::remove_file(&path).expect("delete before the restart");
                app.resume_interrupted_media_issue_recycles()
                    .await
                    .expect("resume");
            }
            After::ConfirmedAgain => {
                store
                    .set_media_issue_execution_status(
                        &issue.id,
                        MediaIssueExecutionStatus::RecycleFailed,
                        None,
                    )
                    .await
                    .expect("failed removal");
                set_recycle_bin(&app, &operator, true).await;
                let preview = app
                    .preview_media_issue_recycle(&operator, &issue.id)
                    .await
                    .expect("preview again");
                assert!(!preview.permanent);
                app.approve_media_issue_recycle_search(
                    &operator,
                    &issue.id,
                    &preview.preview.fingerprint,
                    false,
                )
                .await
                .expect("confirm as a recycle");
            }
        }
        let settled = settled_media_issue(&store, &issue.id).await;
        assert_eq!(settled.execution_error_code, None, "{settled:?}");
        assert!(!path.exists());
        assert_eq!(
            files_holding(root, &content),
            usize::from(after == After::ConfirmedAgain)
        );
        assert!(
            ctx.media_files
                .get_media_file_by_id(&file_id)
                .await
                .expect("read file row")
                .is_none()
        );
    }
}

/// A member with Manage Titles reports a file wherever a member with Request
/// can; a member who can only view the library still cannot. A manager's own
/// report skips review: mark-bad applies at once, and a delete waits only for
/// the manager to confirm its recycle preview.
#[tokio::test]
async fn a_title_manager_can_report_a_file_and_a_viewer_cannot() {
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Manager Report Fixture", "97110").await;
    let (file_id, _path) =
        seed_primary_file(&ctx, &fixture, "synthetic.mkv", &fixture.episodes[0]).await;
    let (recycle_file_id, recycle_path) = seed_primary_file(
        &ctx,
        &fixture,
        "synthetic-recycle.mkv",
        &fixture.episodes[1],
    )
    .await;
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_blocklist_repo(store));
    let schema = scryer_interface::build_schema(app.clone(), ctx.auth_runtime.clone())
        .expect("the schema is valid");
    let operator = app.find_or_create_default_user().await.expect("operator");
    let member = |permissions: &[LibraryPermission]| {
        let mut actor = operator.clone();
        actor.authorization = scryer_domain::UserAuthorization {
            app: scryer_domain::AppPermissionMask::NONE,
            libraries: std::collections::HashMap::from([(
                fixture.title.library_id.clone(),
                scryer_domain::LibraryPermissionMask::from_permissions(permissions.iter().copied()),
            )]),
            loaded: true,
            ..Default::default()
        };
        actor
    };
    let submit_as = |actor: User, file_id: &str, remediation: &str| {
        schema.execute(
            graphql_turbo::Request::new(
                "mutation($input: SubmitMediaIssueInput!) {
                    submitMediaIssue(input: $input) { id status authorizedRemediation }
                }",
            )
            .variables(graphql_turbo::Variables::from_json(json!({
                "input": {"mediaFileId": file_id, "reasonCode": "corrupted", "remediation": remediation}
            })))
            .data(actor),
        )
    };
    let submit = |actor: User| submit_as(actor, &file_id, "MARK_BAD");

    let viewer = serde_json::to_value(submit(member(&[LibraryPermission::View])).await).unwrap();
    assert_eq!(
        viewer["errors"][0]["extensions"]["reason"], "AUTHORIZATION_LIBRARY_ACCESS_DENIED",
        "{viewer}"
    );

    let manager_actor = member(&[LibraryPermission::View, LibraryPermission::ManageTitles]);
    let manager = serde_json::to_value(submit(manager_actor.clone()).await).unwrap();
    assert_no_errors(&manager);
    let marked = &manager["data"]["submitMediaIssue"];
    assert_eq!(marked["status"], "APPROVED", "{manager}");
    assert_eq!(marked["authorizedRemediation"], "MARK_BAD");

    // A delete is never recorded unconfirmed: without the preview's
    // fingerprint it is refused, and the file stays put.
    let content = std::fs::read(&recycle_path).expect("read fixture");
    let unconfirmed = serde_json::to_value(
        submit_as(
            manager_actor.clone(),
            &recycle_file_id,
            "RECYCLE_AND_SEARCH",
        )
        .await,
    )
    .unwrap();
    assert_eq!(
        unconfirmed["errors"][0]["extensions"]["reason"], "MEDIA_RECYCLE_CONFIRMATION_REQUIRED",
        "{unconfirmed}"
    );
    assert_eq!(
        std::fs::read(&recycle_path).expect("the file waits for the confirm"),
        content
    );

    let preview = serde_json::to_value(
        schema
            .execute(
                graphql_turbo::Request::new(
                    "query($id: ID!) {
                        mediaFileBadRecyclePreview(mediaFileId: $id) {
                            preview { fingerprint }
                        }
                    }",
                )
                .variables(graphql_turbo::Variables::from_json(
                    json!({"id": recycle_file_id}),
                ))
                .data(manager_actor.clone()),
            )
            .await,
    )
    .unwrap();
    assert_no_errors(&preview);
    let fingerprint = preview["data"]["mediaFileBadRecyclePreview"]["preview"]["fingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();
    let confirmed = serde_json::to_value(
        schema
            .execute(
                graphql_turbo::Request::new(
                    "mutation($input: SubmitMediaIssueInput!) {
                        submitMediaIssue(input: $input) { id status authorizedRemediation }
                    }",
                )
                .variables(graphql_turbo::Variables::from_json(json!({
                    "input": {
                        "mediaFileId": recycle_file_id,
                        "reasonCode": "corrupted",
                        "remediation": "RECYCLE_AND_SEARCH",
                        "previewFingerprint": fingerprint,
                    }
                })))
                .data(manager_actor.clone()),
            )
            .await,
    )
    .unwrap();
    assert_no_errors(&confirmed);
    let applied = &confirmed["data"]["submitMediaIssue"];
    assert_eq!(applied["status"], "APPROVED", "{confirmed}");
    assert_eq!(applied["authorizedRemediation"], "RECYCLE_AND_SEARCH");

    // A manager's own marks are decisions, not requests: no review list
    // shows them.
    let listed = serde_json::to_value(
        schema
            .execute(
                graphql_turbo::Request::new(
                    "query($library: ID!) { mediaIssues(libraryId: $library) { id } }",
                )
                .variables(graphql_turbo::Variables::from_json(
                    json!({"library": fixture.title.library_id}),
                ))
                .data(manager_actor),
            )
            .await,
    )
    .unwrap();
    assert_no_errors(&listed);
    assert_eq!(listed["data"]["mediaIssues"], json!([]), "{listed}");
}

/// A caller who cannot report a file gets the same answer whether or not it
/// exists: refused access when they can report nowhere, not found when they
/// can report only in another library.
#[tokio::test]
async fn reporting_a_file_never_tells_an_existing_file_from_a_missing_one() {
    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Report Probe Fixture", "97111").await;
    let (file_id, _path) =
        seed_primary_file(&ctx, &fixture, "synthetic.mkv", &fixture.episodes[0]).await;
    let schema = scryer_interface::build_schema(ctx.app.clone(), ctx.auth_runtime.clone())
        .expect("the schema is valid");
    let operator = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("operator");
    let member = |library_id: &str, permissions: &[LibraryPermission]| {
        let mut actor = operator.clone();
        actor.authorization = scryer_domain::UserAuthorization {
            app: scryer_domain::AppPermissionMask::NONE,
            libraries: std::collections::HashMap::from([(
                library_id.to_string(),
                scryer_domain::LibraryPermissionMask::from_permissions(permissions.iter().copied()),
            )]),
            loaded: true,
            ..Default::default()
        };
        actor
    };
    let reason = |actor: User, media_file_id: String| {
        let schema = schema.clone();
        async move {
            let response = serde_json::to_value(
                schema
                    .execute(
                        graphql_turbo::Request::new(
                            "mutation($input: SubmitMediaIssueInput!) {
                                submitMediaIssue(input: $input) { id }
                            }",
                        )
                        .variables(graphql_turbo::Variables::from_json(json!({
                            "input": {
                                "mediaFileId": media_file_id,
                                "reasonCode": "corrupted",
                                "remediation": "MARK_BAD"
                            }
                        })))
                        .data(actor),
                    )
                    .await,
            )
            .unwrap();
            response["errors"][0]["extensions"]["reason"]
                .as_str()
                .unwrap_or_else(|| panic!("refused: {response}"))
                .to_string()
        }
    };

    let viewer = member(&fixture.title.library_id, &[LibraryPermission::View]);
    let elsewhere = member(
        "synthetic-other-library",
        &[LibraryPermission::View, LibraryPermission::ManageTitles],
    );
    for (actor, expected) in [
        (viewer, "AUTHORIZATION_LIBRARY_ACCESS_DENIED"),
        (elsewhere, "MEDIA_FILE_NOT_FOUND"),
    ] {
        assert_eq!(reason(actor.clone(), file_id.clone()).await, expected);
        assert_eq!(
            reason(actor, "synthetic-missing-file".to_string()).await,
            expected
        );
    }

    // A file whose title row is gone answers as a missing file does.
    let mut conn = ctx.db.pool().acquire().await.expect("connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("suspend foreign keys");
    sqlx::query("UPDATE media_files SET title_id = 'synthetic-gone-title' WHERE id = ?")
        .bind(&file_id)
        .execute(&mut *conn)
        .await
        .expect("orphan the file");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .expect("restore foreign keys");
    drop(conn);
    let manager = member(
        &fixture.title.library_id,
        &[LibraryPermission::View, LibraryPermission::ManageTitles],
    );
    assert_eq!(
        reason(manager.clone(), file_id.clone()).await,
        "MEDIA_FILE_NOT_FOUND"
    );
    assert_eq!(
        reason(manager, "synthetic-missing-file".to_string()).await,
        "MEDIA_FILE_NOT_FOUND"
    );
}

/// A file marked bad stays the scope's file: the wanted pass does not count
/// the scope as missing, and an upgrade import for the scope is held rather
/// than recycling the marked file.
#[tokio::test]
async fn a_file_marked_bad_survives_the_wanted_pass_and_an_upgrade_import() {
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_application::testing::{UpgradeForTestInput, execute_upgrade_for_test};
    use scryer_application::upgrade::UpgradeResult;
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Marked Bad Fixture", "97109").await;
    let episode = &fixture.episodes[0];
    let (file_id, path) = seed_primary_file(&ctx, &fixture, "synthetic.mkv", episode).await;
    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_blocklist_repo(store.clone())
            .with_media_files(std::sync::Arc::new(ctx.media_files.clone()))
            .with_file_importer(std::sync::Arc::new(
                scryer_infrastructure_workflow::workflow::file_importer::FsFileImporter::new(),
            ))
    });
    let operator = app.find_or_create_default_user().await.expect("operator");
    let with_library_permissions = |permissions: &[LibraryPermission]| {
        let mut actor = operator.clone();
        actor.authorization = scryer_domain::UserAuthorization {
            libraries: std::collections::HashMap::from([(
                fixture.title.library_id.clone(),
                scryer_domain::LibraryPermissionMask::from_permissions(permissions.iter().copied()),
            )]),
            loaded: true,
            ..Default::default()
        };
        actor
    };
    let requester =
        with_library_permissions(&[LibraryPermission::View, LibraryPermission::Request]);
    let admin =
        with_library_permissions(&[LibraryPermission::View, LibraryPermission::ManageTitles]);
    let issue = app
        .submit_media_issue(
            &requester,
            SubmitMediaIssueInput {
                media_file_id: file_id.clone(),
                reason: scryer_domain::MediaIssueReason::Corrupted,
                details: None,
                remediation: scryer_domain::MediaIssueRemediation::MarkBad,
            },
        )
        .await
        .expect("submit report");
    if issue.status == scryer_domain::MediaIssueStatus::Pending {
        app.approve_media_issue(&admin, &issue.id)
            .await
            .expect("approve report");
    }
    let marked = scryer_application::BlocklistRepository::marked_bad_file_ids(
        store.as_ref(),
        std::slice::from_ref(&file_id),
    )
    .await
    .expect("read marked files");
    assert!(marked.contains(&file_id), "the file is marked bad");

    let missing = ctx
        .media_files
        .list_missing_scope_candidates_for_title(Some(&fixture.title.id))
        .await
        .expect("wanted pass candidates");
    let missing_episodes: Vec<&str> = missing
        .episodes
        .iter()
        .map(|candidate| candidate.episode_id.as_str())
        .collect();
    assert!(
        missing_episodes.contains(&fixture.episodes[1].id.as_str()),
        "an episode without a file is missing: {missing_episodes:?}"
    );
    assert!(
        !missing_episodes.contains(&episode.id.as_str()),
        "the marked file still covers its episode"
    );

    let existing = ctx
        .media_files
        .list_media_files_for_title(&fixture.title.id)
        .await
        .expect("list files")
        .into_iter()
        .find(|file| file.id == file_id)
        .expect("marked file row");
    let source_dir = tempfile::tempdir().expect("source dir");
    let source = source_dir.path().join("synthetic.upgrade.mkv");
    std::fs::write(&source, b"synthetic upgrade content").expect("write source");
    let recycle_dir = tempfile::tempdir().expect("recycle dir");
    let media_root = fixture._media_root.path().to_string_lossy().into_owned();
    let recycle_config = scryer_application::recycle_bin::RecycleBinConfig {
        enabled: true,
        base_path: recycle_dir.path().to_path_buf(),
        retention_days: 7,
        cleanup_enabled: true,
        validation_error: None,
        source_roots: vec![fixture._media_root.path().to_path_buf()],
    };
    let result = execute_upgrade_for_test(
        &app,
        UpgradeForTestInput {
            actor: &admin,
            title: &fixture.title,
            existing_file: &existing,
            source_path: &source,
            dest_path: &fixture.season_dir.join("synthetic.upgrade.mkv"),
            parsed: scryer_application::parse_release_metadata("Synthetic.S01E01.2160p.WEB-DL"),
            final_score: 900,
            target_episode_ids: std::slice::from_ref(&episode.id),
            media_root: Some(&media_root),
            recycle_config: &recycle_config,
        },
    )
    .await
    .expect("upgrade attempt");
    let UpgradeResult::Rejected(rejection) = result else {
        panic!("an upgrade over a marked file is held");
    };
    assert_eq!(
        rejection.recycle_reason.code(),
        "MEDIA_UPGRADE_REPLACES_BAD_FILE"
    );
    assert!(path.exists(), "the marked file stays on disk");
    assert!(source.exists(), "the upgrade source is left in place");
    assert!(
        ctx.media_files
            .list_media_files_for_title(&fixture.title.id)
            .await
            .expect("list files")
            .iter()
            .any(|file| file.id == file_id),
        "the marked file stays in the catalog"
    );
}

/// A wrong-content report marks only the reported file and blocks only its
/// release. The same content in a sibling file stays unmarked, and the import
/// gate lets it through, so it can import for the episode it belongs to. A
/// corrupted report on that content then marks it and gates it title-wide.
#[tokio::test]
async fn a_wrong_content_report_marks_only_its_file_and_blocks_only_its_release() {
    use scryer_application::BlocklistRepository;
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_application::testing::{
        bad_file_gate_refuses_for_test, bad_file_upgrade_refused_for_test,
    };
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Wrong Content Fixture", "97110").await;
    let bytes = b"synthetic shared episode content".to_vec();
    let seed = |name: &str, release: &str, episode: usize| {
        let path = fixture.season_dir.join(name);
        std::fs::write(&path, &bytes).expect("write synthetic file");
        let input = InsertMediaFileInput {
            title_id: fixture.title.id.clone(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: bytes.len() as i64,
            quality_label: Some("1080p".to_string()),
            indexer_source: Some("synthetic-indexer".to_string()),
            grabbed_release_title: Some(release.to_string()),
            release_listing_json: Some(
                r#"{"v":1,"captured_at":"2024-02-01T12:00:00Z"}"#.to_string(),
            ),
            ..Default::default()
        };
        (input, path, fixture.episodes[episode].id.clone())
    };
    let mut files = Vec::new();
    for (name, release, episode) in [
        ("synthetic.e01.mkv", "Synthetic.S01E01.1080p.WEB-DL-GRP", 0),
        ("synthetic.e02.mkv", "Synthetic.S01E02.1080p.WEB-DL-GRP", 1),
    ] {
        let (input, path, episode_id) = seed(name, release, episode);
        let file_id = ctx
            .media_files
            .insert_media_file(&input)
            .await
            .expect("insert media file");
        ctx.link_primary_file_to_episode(&fixture.title.id, &file_id, &episode_id)
            .await
            .expect("link primary file");
        files.push((file_id, path));
    }
    let (reported_id, reported_path) = files[0].clone();
    let (sibling_id, _) = files[1].clone();

    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_blocklist_repo(store.clone())
            .with_media_files(std::sync::Arc::new(ctx.media_files.clone()))
    });
    let operator = app.find_or_create_default_user().await.expect("operator");
    let with_library_permissions = |permissions: &[LibraryPermission]| {
        let mut actor = operator.clone();
        actor.authorization = scryer_domain::UserAuthorization {
            libraries: std::collections::HashMap::from([(
                fixture.title.library_id.clone(),
                scryer_domain::LibraryPermissionMask::from_permissions(permissions.iter().copied()),
            )]),
            loaded: true,
            ..Default::default()
        };
        actor
    };
    let requester =
        with_library_permissions(&[LibraryPermission::View, LibraryPermission::Request]);
    let admin =
        with_library_permissions(&[LibraryPermission::View, LibraryPermission::ManageTitles]);
    let report = |file_id: String, reason: scryer_domain::MediaIssueReason| {
        let app = &app;
        let requester = &requester;
        let admin = &admin;
        async move {
            let issue = app
                .submit_media_issue(
                    requester,
                    SubmitMediaIssueInput {
                        media_file_id: file_id,
                        reason,
                        details: None,
                        remediation: scryer_domain::MediaIssueRemediation::MarkBad,
                    },
                )
                .await
                .expect("submit report");
            if issue.status == scryer_domain::MediaIssueStatus::Pending {
                app.approve_media_issue(admin, &issue.id)
                    .await
                    .expect("approve report");
            }
        }
    };
    let both = vec![reported_id.clone(), sibling_id.clone()];

    report(
        reported_id.clone(),
        scryer_domain::MediaIssueReason::WrongContent,
    )
    .await;
    let marked = store
        .marked_bad_file_ids(&both)
        .await
        .expect("marked files");
    assert!(marked.contains(&reported_id), "the reported file is marked");
    assert!(
        !marked.contains(&sibling_id),
        "a sibling holding the same content is not marked"
    );
    assert!(
        !bad_file_gate_refuses_for_test(&app, &fixture.title.id, &reported_path)
            .await
            .expect("gate check"),
        "the same content still imports for another episode"
    );
    // The mark holds an upgrade even though its report blocks no content.
    let stored = ctx
        .media_files
        .list_media_files_for_title(&fixture.title.id)
        .await
        .expect("title files");
    let stored_file = |id: &str| {
        stored
            .iter()
            .find(|file| file.id == id)
            .expect("stored file")
    };
    assert!(
        bad_file_upgrade_refused_for_test(&app, stored_file(&reported_id)).await,
        "an upgrade must not retire the file marked wrong content"
    );
    assert!(
        !bad_file_upgrade_refused_for_test(&app, stored_file(&sibling_id)).await,
        "an upgrade of the unmarked sibling goes ahead"
    );
    assert!(
        store
            .is_blocked(
                &fixture.title.id,
                "synthetic-indexer",
                "Synthetic.S01E01.1080p.WEB-DL-GRP",
                None,
            )
            .await
            .expect("reported release"),
        "the reported release is blocked"
    );
    assert!(
        !store
            .is_blocked(
                &fixture.title.id,
                "synthetic-indexer",
                "Synthetic.S01E02.1080p.WEB-DL-GRP",
                None,
            )
            .await
            .expect("other release"),
        "a different release of the title is not blocked"
    );

    report(
        sibling_id.clone(),
        scryer_domain::MediaIssueReason::Corrupted,
    )
    .await;
    let marked = store
        .marked_bad_file_ids(&both)
        .await
        .expect("marked files");
    assert!(marked.contains(&sibling_id), "the corrupted file is marked");
    assert!(
        bad_file_gate_refuses_for_test(&app, &fixture.title.id, &reported_path)
            .await
            .expect("gate check"),
        "corrupted content is refused anywhere in the title"
    );
}

/// A series movie and a movie title that share one film file through a hard
/// link each keep their own bad-file marks. A title-wide report on the series
/// movie's name marks and gates only the series title, and a wrong-content
/// report on the movie's name marks only that row. The pair stays as it was.
#[tokio::test]
async fn a_bad_file_mark_on_one_name_of_a_shared_film_leaves_the_paired_title_alone() {
    use scryer_application::media_issues::SubmitMediaIssueInput;
    use scryer_application::testing::bad_file_gate_refuses_for_test;
    use scryer_application::{
        BlocklistRepository, FilmFileLink, FilmFileLinkState, MediaFileRepository, ShowRepository,
    };
    use scryer_infrastructure_library::media::libraries::state_store::BlocklistStore;

    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Shared Film Fixture", "97111").await;
    let movie_root = tempfile::tempdir().expect("movie root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, movie_root.path()).await;
    let movie = create_catalog_title(
        &ctx,
        "Shared Film Movie",
        MediaFacet::Movie,
        vec![ExternalId::new("tmdb".to_string(), "97111".to_string())],
        vec![],
        true,
    )
    .await;
    let movie_dir = movie_root.path().join("Shared Film Movie (2024)");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &movie.id, &movie_dir).await;
    let link = create_test_series_movie_link(
        &ctx,
        &fixture.title,
        "Shared Film Movie",
        "97111",
        None,
        None,
    )
    .await;

    let bytes = b"synthetic shared film content".to_vec();
    let series_path = fixture.season_dir.join("synthetic.film.mkv");
    std::fs::write(&series_path, &bytes).expect("write the film");
    let movie_path = movie_dir.join("synthetic.film.mkv");
    std::fs::hard_link(&series_path, &movie_path).expect("hard link the film");
    let catalog = |title_id: &str, path: &std::path::Path| InsertMediaFileInput {
        title_id: title_id.to_string(),
        file_path: path.to_string_lossy().into_owned(),
        size_bytes: bytes.len() as i64,
        quality_label: Some("1080p".to_string()),
        ..Default::default()
    };
    let series_file = ctx
        .media_files
        .insert_media_file(&catalog(&fixture.title.id, &series_path))
        .await
        .expect("catalog the series movie's film");
    MediaFileRepository::link_file_to_series_movie(&ctx.media_files, &series_file, &link.id)
        .await
        .expect("attach the film to the series movie");
    let movie_file = ctx
        .media_files
        .insert_media_file(&catalog(&movie.id, &movie_path))
        .await
        .expect("catalog the movie's film");
    let pair = FilmFileLink {
        series_movie_link_id: link.id.clone(),
        series_title_id: fixture.title.id.clone(),
        movie_title_id: movie.id.clone(),
        state: FilmFileLinkState::Linked,
        reason: None,
        linked_at: Some(chrono::Utc::now().to_rfc3339()),
    };
    ShowRepository::set_film_file_link(&ctx.shows, &pair)
        .await
        .expect("record the pair");

    let store = std::sync::Arc::new(BlocklistStore::new(ctx.db.datastore()));
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_blocklist_repo(store.clone())
            .with_media_files(std::sync::Arc::new(ctx.media_files.clone()))
    });
    let operator = app.find_or_create_default_user().await.expect("operator");
    let report = |file_id: String, reason: scryer_domain::MediaIssueReason| {
        let app = &app;
        let operator = &operator;
        async move {
            let issue = app
                .submit_media_issue(
                    operator,
                    SubmitMediaIssueInput {
                        media_file_id: file_id,
                        reason,
                        details: None,
                        remediation: scryer_domain::MediaIssueRemediation::MarkBad,
                    },
                )
                .await
                .expect("submit report");
            if issue.status == scryer_domain::MediaIssueStatus::Pending {
                app.approve_media_issue(operator, &issue.id)
                    .await
                    .expect("approve report");
            }
        }
    };
    let both = vec![series_file.clone(), movie_file.clone()];

    report(
        series_file.clone(),
        scryer_domain::MediaIssueReason::Corrupted,
    )
    .await;
    let marked = store
        .marked_bad_file_ids(&both)
        .await
        .expect("marked files");
    assert!(marked.contains(&series_file), "the reported name is marked");
    assert!(
        !marked.contains(&movie_file),
        "the paired title's name for the same bytes is not marked"
    );
    assert!(
        bad_file_gate_refuses_for_test(&app, &fixture.title.id, &series_path)
            .await
            .expect("series gate"),
        "the series title refuses the content"
    );
    assert!(
        !bad_file_gate_refuses_for_test(&app, &movie.id, &movie_path)
            .await
            .expect("movie gate"),
        "the movie title's import gate is untouched"
    );

    report(
        movie_file.clone(),
        scryer_domain::MediaIssueReason::WrongContent,
    )
    .await;
    let marked = store
        .marked_bad_file_ids(&both)
        .await
        .expect("marked files");
    assert!(marked.contains(&movie_file), "the movie's name is marked");
    assert!(
        !bad_file_gate_refuses_for_test(&app, &movie.id, &movie_path)
            .await
            .expect("movie gate"),
        "a wrong-content mark gates nothing"
    );
    let records = ShowRepository::list_film_file_links_for_titles(
        &ctx.shows,
        &[fixture.title.id.clone(), movie.id.clone()],
    )
    .await
    .expect("read the pair");
    assert_eq!(records.len(), 1, "the pair is kept");
    assert_eq!(records[0].state, FilmFileLinkState::Linked);
    assert_eq!(records[0].movie_title_id, movie.id);
}

/// One synthetic series with three episodes in season one, a recorded title
/// folder under a temp library root, and the season folder that holds files.
struct ReassignFixture {
    _media_root: tempfile::TempDir,
    title: Title,
    episodes: Vec<Episode>,
    season_dir: std::path::PathBuf,
}

/// A synthetic series title with three season-one episodes, in the default
/// series library.
async fn series_with_three_episodes(
    ctx: &TestContext,
    name: &str,
    tvdb_id: &str,
) -> (Title, Vec<Episode>) {
    let title = create_catalog_title(
        ctx,
        name,
        MediaFacet::Series,
        vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
        vec![],
        true,
    )
    .await;
    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");
    let mut episodes = Vec::new();
    for number in 1..=3 {
        episodes.push(
            create_series_scan_episode(
                ctx,
                &title,
                &collection,
                "1",
                &number.to_string(),
                &format!("S01E{number:02}"),
            )
            .await,
        );
    }
    (title, episodes)
}

async fn reassign_fixture(ctx: &TestContext, name: &str, tvdb_id: &str) -> ReassignFixture {
    seed_typed_settings_definitions(ctx).await;
    // Removing a reported file refuses symlinked ancestors, and macOS links
    // its temp folder.
    let base = std::fs::canonicalize(std::env::temp_dir()).expect("temp dir");
    let media_root = tempfile::tempdir_in(base).expect("media root tempdir");
    configure_default_library_root(ctx, MediaFacet::Series, media_root.path()).await;
    let (title, episodes) = series_with_three_episodes(ctx, name, tvdb_id).await;
    let title_dir = media_root.path().join(format!("{name} (2024)"));
    let season_dir = title_dir.join("Season 1");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(ctx, &title.id, &title_dir).await;
    ReassignFixture {
        _media_root: media_root,
        title,
        episodes,
        season_dir,
    }
}

/// Write a synthetic file into the season folder and link it as the primary
/// file of `episode`.
async fn seed_primary_file(
    ctx: &TestContext,
    fixture: &ReassignFixture,
    file_name: &str,
    episode: &Episode,
) -> (String, std::path::PathBuf) {
    let path = fixture.season_dir.join(file_name);
    let bytes = format!("synthetic {file_name}").into_bytes();
    std::fs::write(&path, &bytes).expect("write synthetic file");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: fixture.title.id.clone(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: bytes.len() as i64,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    ctx.link_primary_file_to_episode(&fixture.title.id, &file_id, &episode.id)
        .await
        .expect("link primary file");
    (file_id, path)
}

/// Every (episode, role) link row of one file, sorted.
async fn file_links(ctx: &TestContext, title_id: &str, file_id: &str) -> Vec<(String, String)> {
    let mut links = ctx
        .media_files
        .list_media_files_for_title(title_id)
        .await
        .expect("list title media files")
        .into_iter()
        .filter(|file| file.id == file_id)
        .filter_map(|file| {
            file.episode_id
                .map(|episode_id| (episode_id, file.role.as_str().to_string()))
        })
        .collect::<Vec<_>>();
    links.sort();
    links
}

fn app_with_filesystem_renamer(ctx: &TestContext) -> scryer_application::AppUseCase {
    ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    })
}

const REASSIGN_MUTATION: &str = r#"
    mutation Reassign($input: ReassignEpisodeFileInput!) {
      reassignEpisodeFile(input: $input) {
        previousPath
        episodeIds
        file { id filePath }
      }
    }
"#;

struct GatedReassignRenamer {
    title_id: String,
    entered: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl scryer_application::LibraryRenamer for GatedReassignRenamer {
    async fn validate_targets(
        &self,
        plan: &scryer_application::RenamePlan,
    ) -> scryer_application::AppResult<()> {
        if plan.title_id.as_deref() == Some(self.title_id.as_str()) {
            self.entered.notify_one();
            tokio::time::timeout(std::time::Duration::from_secs(60), self.release.notified())
                .await
                .expect("test releases the exact blocked title");
        }
        Err(scryer_application::AppError::Repository(
            "synthetic rename refusal".into(),
        ))
    }

    async fn apply_plan(
        &self,
        _: &scryer_application::RenamePlan,
        _: &scryer_application::ImportFilePermissions,
    ) -> scryer_application::AppResult<Vec<scryer_application::RenameApplyItemResult>> {
        panic!("validation refuses before any file is moved")
    }

    async fn rollback(
        &self,
        _: &[scryer_application::RenameApplyItemResult],
    ) -> scryer_application::AppResult<Vec<scryer_application::RenameApplyItemResult>> {
        Ok(vec![])
    }
}

// Sonarr 465b5192, EpisodeImport/Manual/ManualImportService.cs preserves the
// operator's chosen episode assignment. A failed rename cannot undo a peer's
// successful assignment: serialize the title through compensation.
#[tokio::test]
async fn reassign_episode_file_serializes_different_files_through_compensation() {
    tokio::time::timeout(std::time::Duration::from_secs(120), async {
        let ctx = TestContext::new().await;
        let fixture = reassign_fixture(&ctx, "Concurrent Fixture", "97107").await;
        let (first, first_path) = seed_primary_file(
            &ctx,
            &fixture,
            "Concurrent.Fixture.S01E01.1080p.WEB-DL.mkv",
            &fixture.episodes[0],
        )
        .await;
        let (second, second_path) = seed_primary_file(
            &ctx,
            &fixture,
            "Concurrent.Fixture.S01E02.1080p.WEB-DL.mkv",
            &fixture.episodes[1],
        )
        .await;
        let (other_title, other_episodes) =
            series_with_three_episodes(&ctx, "Independent Fixture", "97108").await;
        let other_root = tempfile::tempdir_in(fixture._media_root.path()).unwrap();
        let other_season = other_root.path().join("Season 1");
        std::fs::create_dir_all(&other_season).unwrap();
        set_title_folder_path(&ctx, &other_title.id, other_root.path()).await;
        let other = ReassignFixture {
            _media_root: other_root,
            title: other_title,
            episodes: other_episodes,
            season_dir: other_season,
        };
        let (other_file, other_path) = seed_primary_file(
            &ctx,
            &other,
            "Independent.Fixture.S01E01.1080p.WEB-DL.mkv",
            &other.episodes[0],
        )
        .await;
        let renamer = std::sync::Arc::new(GatedReassignRenamer {
            title_id: fixture.title.id.clone(),
            entered: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        let app = ctx
            .app
            .with_test_overrides(|builder| builder.with_library_renamer(renamer.clone()));
        let actor = app.find_or_create_default_user().await.unwrap();
        let target = vec![fixture.episodes[1].id.clone()];
        let first_request = app.reassign_episode_file(&actor, &first, &target, true);
        tokio::pin!(first_request);
        tokio::select! {
            result = &mut first_request => panic!("rename was not gated: {result:?}"),
            () = renamer.entered.notified() => {}
        }
        let error = app
            .reassign_episode_file(
                &actor,
                &second,
                std::slice::from_ref(&fixture.episodes[2].id),
                false,
            )
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            scryer_application::AppError::LocationOperationBusy(_)
        ));
        let independent = app
            .reassign_episode_file(
                &actor,
                &other_file,
                std::slice::from_ref(&other.episodes[1].id),
                false,
            )
            .await
            .unwrap_err();
        assert_eq!(
            independent.validation_reason(),
            Some("EPISODE_FILE_REASSIGN_RENAME_FAILED"),
            "another title reaches rename validation while the first is guarded"
        );
        assert!(other_path.exists());
        assert_eq!(
            file_links(&ctx, &other.title.id, &other_file).await,
            vec![(other.episodes[0].id.clone(), "primary".into())]
        );
        renamer.release.notify_one();
        let error = first_request.await.unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some("EPISODE_FILE_REASSIGN_RENAME_FAILED")
        );
        assert_eq!(
            file_links(&ctx, &fixture.title.id, &first).await,
            vec![(fixture.episodes[0].id.clone(), "primary".into())]
        );
        assert_eq!(
            file_links(&ctx, &fixture.title.id, &second).await,
            vec![(fixture.episodes[1].id.clone(), "primary".into())]
        );
        assert!(first_path.exists() && second_path.exists());
    })
    .await
    .expect("reassignment and compensation finish");
}

#[tokio::test]
async fn reassign_episode_file_renames_the_file_on_disk_and_records_history() {
    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Reassign Fixture", "97101").await;
    let (file_id, old_path) = seed_primary_file(
        &ctx,
        &fixture,
        "Reassign.Fixture.S01E01.1080p.WEB-DL.mkv",
        &fixture.episodes[0],
    )
    .await;
    let bytes = std::fs::read(&old_path).expect("read seeded file");
    let app = app_with_filesystem_renamer(&ctx);
    let actor = app.find_or_create_default_user().await.expect("actor");

    let result = app
        .reassign_episode_file(
            &actor,
            &file_id,
            std::slice::from_ref(&fixture.episodes[1].id),
            false,
        )
        .await
        .expect("reassign file");

    let new_path = std::path::PathBuf::from(&result.file.file_path);
    assert_eq!(result.previous_path, old_path.to_string_lossy());
    assert_ne!(new_path, old_path);
    assert!(!old_path.exists(), "the old path no longer exists");
    assert_eq!(std::fs::read(&new_path).expect("read renamed file"), bytes);
    let file_name = new_path
        .file_name()
        .and_then(|name| name.to_str())
        .expect("file name");
    assert!(
        file_name.contains("S01E02"),
        "renamed for the new episode: {file_name}"
    );
    assert!(
        !file_name.contains("S01E01"),
        "old episode gone from the name: {file_name}"
    );
    assert!(new_path.starts_with(fixture.season_dir.parent().expect("title folder")));
    assert_eq!(
        result.previous_episode_ids,
        vec![fixture.episodes[0].id.clone()]
    );
    assert_eq!(result.episode_ids, vec![fixture.episodes[1].id.clone()]);

    // The stored path is the one a fresh rename of the new episode renders.
    let plan = app
        .preview_rename_for_title(&actor, &fixture.title.id, MediaFacet::Series)
        .await
        .expect("rename preview");
    let item = plan
        .items
        .iter()
        .find(|item| item.media_file_id.as_deref() == Some(file_id.as_str()))
        .expect("plan item for the file");
    assert_eq!(item.current_path, result.file.file_path);
    assert_eq!(
        item.write_action,
        scryer_application::RenameWriteAction::Noop,
        "the file already sits at its rendered name: {:?}",
        item.proposed_path
    );

    let stored = ctx
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("read file")
        .expect("file row");
    assert_eq!(stored.file_path, result.file.file_path);
    assert_eq!(stored.size_bytes, bytes.len() as i64);
    assert_eq!(
        file_links(&ctx, &fixture.title.id, &file_id).await,
        vec![(fixture.episodes[1].id.clone(), "primary".to_string())]
    );

    let history = gql(
        &ctx,
        r#"
        query TitleHistory($titleId: ID!) {
          titleHistory(filter: { titleIds: [$titleId], limit: 10 }) {
            items { eventType destPath }
          }
        }
        "#,
        json!({ "titleId": fixture.title.id }),
    )
    .await;
    assert_no_errors(&history);
    let items = history["data"]["titleHistory"]["items"]
        .as_array()
        .expect("history items");
    assert!(
        items.iter().any(|item| item["eventType"] == "rematched"
            && item["destPath"] == json!(result.file.file_path)),
        "reassignment recorded in title history: {items:?}"
    );

    let files = gql(
        &ctx,
        r#"
        query Title($id: ID!) {
          title(id: $id) { mediaFiles { id episodeId } }
        }
        "#,
        json!({ "id": fixture.title.id }),
    )
    .await;
    assert_no_errors(&files);
    let media_files = files["data"]["title"]["mediaFiles"]
        .as_array()
        .expect("media files");
    assert!(
        media_files.iter().any(|file| file["id"] == json!(file_id)
            && file["episodeId"] == json!(fixture.episodes[1].id))
    );

    // The reassignment leaves nothing behind that holds the links: a later
    // re-link pass may still re-derive them.
    let replaced = ctx
        .media_files
        .replace_file_episode_links(
            &file_id,
            std::slice::from_ref(&fixture.episodes[1].id),
            std::slice::from_ref(&fixture.episodes[0].id),
        )
        .await
        .expect("replace links");
    assert_eq!(
        replaced,
        scryer_application::EpisodeLinkReplacement::Replaced
    );
}

#[tokio::test]
async fn reassign_episode_file_with_replace_demotes_the_existing_primary() {
    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Replace Fixture", "97102").await;
    let (moving_id, moving_path) = seed_primary_file(
        &ctx,
        &fixture,
        "Replace.Fixture.S01E01.1080p.WEB-DL.mkv",
        &fixture.episodes[0],
    )
    .await;
    let (holder_id, holder_path) = seed_primary_file(
        &ctx,
        &fixture,
        "Replace.Fixture.S01E02.720p.HDTV.mkv",
        &fixture.episodes[1],
    )
    .await;
    let app = app_with_filesystem_renamer(&ctx);
    let actor = app.find_or_create_default_user().await.expect("actor");

    let result = app
        .reassign_episode_file(
            &actor,
            &moving_id,
            std::slice::from_ref(&fixture.episodes[1].id),
            true,
        )
        .await
        .expect("reassign with replace");

    assert_eq!(result.demoted_file_ids, vec![holder_id.clone()]);
    assert!(!moving_path.exists());
    assert!(std::path::Path::new(&result.file.file_path).exists());
    assert!(holder_path.exists(), "the demoted file is never deleted");
    assert_eq!(
        file_links(&ctx, &fixture.title.id, &moving_id).await,
        vec![(fixture.episodes[1].id.clone(), "primary".to_string())]
    );
    assert_eq!(
        file_links(&ctx, &fixture.title.id, &holder_id).await,
        vec![(fixture.episodes[1].id.clone(), "additional".to_string())]
    );
    let first_episode_files = ctx
        .media_files
        .list_media_files_for_title(&fixture.title.id)
        .await
        .expect("list files")
        .into_iter()
        .filter(|file| file.episode_id.as_deref() == Some(fixture.episodes[0].id.as_str()))
        .count();
    assert_eq!(
        first_episode_files, 0,
        "the episode the file left is now missing"
    );
}

#[tokio::test]
async fn graphql_reassign_episode_file_refuses_a_primary_conflict_with_typed_facts() {
    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Conflict Fixture", "97103").await;
    let (moving_id, moving_path) = seed_primary_file(
        &ctx,
        &fixture,
        "Conflict.Fixture.S01E01.1080p.WEB-DL.mkv",
        &fixture.episodes[0],
    )
    .await;
    let (holder_id, _) = seed_primary_file(
        &ctx,
        &fixture,
        "Conflict.Fixture.S01E02.1080p.WEB-DL.mkv",
        &fixture.episodes[1],
    )
    .await;

    let body = gql(
        &ctx,
        REASSIGN_MUTATION,
        json!({ "input": { "fileId": moving_id, "episodeIds": [fixture.episodes[1].id] } }),
    )
    .await;
    let extensions = &body["errors"][0]["extensions"];
    assert_eq!(extensions["code"], "VALIDATION_ERROR", "{body}");
    assert_eq!(
        extensions["reason"],
        "EPISODE_FILE_REASSIGN_PRIMARY_CONFLICT"
    );
    assert_eq!(extensions["conflictingFileId"], json!(holder_id));
    assert_eq!(extensions["episodeId"], json!(fixture.episodes[1].id));
    assert!(moving_path.exists());
    assert_eq!(
        file_links(&ctx, &fixture.title.id, &moving_id).await,
        vec![(fixture.episodes[0].id.clone(), "primary".to_string())]
    );
}

#[tokio::test]
async fn graphql_reassign_episode_file_refuses_an_episode_of_another_title() {
    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Owner Fixture", "97104").await;
    let (_, other_episodes) = series_with_three_episodes(&ctx, "Other Fixture", "97105").await;
    let (file_id, file_path) = seed_primary_file(
        &ctx,
        &fixture,
        "Owner.Fixture.S01E01.1080p.WEB-DL.mkv",
        &fixture.episodes[0],
    )
    .await;

    let body = gql(
        &ctx,
        REASSIGN_MUTATION,
        json!({ "input": { "fileId": file_id, "episodeIds": [other_episodes[1].id] } }),
    )
    .await;
    let extensions = &body["errors"][0]["extensions"];
    assert_eq!(
        extensions["reason"], "EPISODE_FILE_REASSIGN_EPISODE_OUTSIDE_TITLE",
        "{body}"
    );
    assert_eq!(extensions["episodeId"], json!(other_episodes[1].id));
    assert!(file_path.exists());
    assert_eq!(
        file_links(&ctx, &fixture.title.id, &file_id).await,
        vec![(fixture.episodes[0].id.clone(), "primary".to_string())]
    );
}

#[tokio::test]
async fn graphql_reassign_episode_file_puts_the_links_back_when_the_rename_fails() {
    // The served app has no library renamer configured, so the move fails
    // after the links have moved; the links must return to the old episode.
    let ctx = TestContext::new().await;
    let fixture = reassign_fixture(&ctx, "Rollback Fixture", "97106").await;
    let (file_id, file_path) = seed_primary_file(
        &ctx,
        &fixture,
        "Rollback.Fixture.S01E01.1080p.WEB-DL.mkv",
        &fixture.episodes[0],
    )
    .await;

    let body = gql(
        &ctx,
        REASSIGN_MUTATION,
        json!({ "input": { "fileId": file_id, "episodeIds": [fixture.episodes[2].id] } }),
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "EPISODE_FILE_REASSIGN_RENAME_FAILED",
        "{body}"
    );
    assert!(file_path.exists(), "the file stays where it was");
    let stored = ctx
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("read file")
        .expect("file row");
    assert_eq!(stored.file_path, file_path.to_string_lossy());
    assert_eq!(
        file_links(&ctx, &fixture.title.id, &file_id).await,
        vec![(fixture.episodes[0].id.clone(), "primary".to_string())]
    );
}
