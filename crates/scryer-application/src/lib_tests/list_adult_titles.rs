//! What a list preview offers, and what a list's page shows, follows what the
//! person looking at it is shown.

use super::discovery_sync::hidden_facets::{ViewerSettings, allow_adult_content};
use super::*;
use crate::lists::gateway::ListMovieTarget;

const PLAIN: i64 = 1;
const ADULT: i64 = 2;

/// Resolves the first title of a list to [`PLAIN`] and the second to [`ADULT`].
struct TwoMovieGateway;

#[async_trait]
impl MetadataGateway for TwoMovieGateway {
    async fn resolve_titles(
        &self,
        refs: &[TitleExternalRef],
        kind: &str,
        _create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        assert_eq!(refs.len(), 2);
        Ok([PLAIN, ADULT]
            .into_iter()
            .enumerate()
            .map(|(ref_index, smg_id)| TitleResolution {
                ref_index,
                resolved: true,
                smg_id: Some(smg_id),
                kind: kind.to_string(),
                primary_source: "tmdb".to_string(),
                redirected_from: None,
                created: false,
                external_ids: Vec::new(),
                reason: TitleResolutionReason::ExternalId,
            })
            .collect())
    }

    async fn list_movie_targets(&self, ids: &[i64]) -> AppResult<Vec<ListMovieTarget>> {
        Ok(ids
            .iter()
            .map(|&movie_id| ListMovieTarget {
                movie_id,
                parents: Vec::new(),
            })
            .collect())
    }

    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        _language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        Ok(MovieTitleBulkResult {
            by_ref_index: refs
                .iter()
                .enumerate()
                .map(|(index, title)| {
                    let metadata = MovieMetadata {
                        smg_id: title.smg_id,
                        is_adult: title.smg_id == Some(ADULT),
                        ..Default::default()
                    };
                    (index, metadata)
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        unimplemented!("a preview never searches")
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        unimplemented!("a preview never searches")
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        unimplemented!("a preview never searches")
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        unimplemented!("a preview never searches")
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        unimplemented!("a preview reads titles in bulk")
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        unimplemented!("a preview reads titles by their SMG id")
    }
}

#[tokio::test]
async fn a_list_preview_offers_an_adult_title_only_to_someone_shown_them() {
    let provider = crate::lists::test_support::ScriptedLists::new();
    provider.serve("public-list-one", &["plain", "adult"]);
    let harness = bootstrap_media_request_app_with_list_plugins(Arc::new(
        crate::lists::test_support::ScriptedProvider(provider),
    ));
    *harness.lists.subscriptions.lock().unwrap() =
        vec![crate::lists::test_support::subscription("public-list-one")];
    let manager = |id: &str| {
        let mut manager = User::new_admin(id);
        manager.id = id.to_string();
        manager.authorization = scryer_domain::UserAuthorization {
            app: AppPermissionMask::MANAGE_LISTS,
            loaded: true,
            ..Default::default()
        };
        manager
    };
    let (default_viewer, opted_in) = (manager("list-default"), manager("list-opted-in"));
    let app = harness.app.with_test_overrides(|builder| {
        builder
            .with_metadata_gateway(Arc::new(TwoMovieGateway))
            .with_user_ui_settings_store(Arc::new(ViewerSettings {
                hidden_facets: Vec::new(),
                hide_watched: false,
                adult_shown_to: vec![opted_in.id.clone()],
            }))
    });

    for (allowed, viewer, offered, filtered) in [
        (true, &opted_in, vec!["plain", "adult"], 0),
        (true, &default_viewer, vec!["plain"], 1),
        (false, &opted_in, vec!["plain"], 1),
    ] {
        allow_adult_content(&app, allowed).await;
        let preview = app
            .preview_public_list(viewer, "public-list-one")
            .await
            .expect("preview");
        let keys: Vec<&str> = preview
            .would_add
            .iter()
            .map(|item| item.item_key.as_str())
            .collect();
        assert_eq!(keys, offered, "instance {allowed}, {}", viewer.id);
        assert_eq!(preview.filtered, filtered);
    }
}

#[tokio::test]
async fn a_list_page_and_its_count_leave_out_adult_and_unanswered_entries() {
    use crate::lists::test_support::{membership, subscription};
    use scryer_domain::ListMembershipState;

    let harness = bootstrap_media_request_app();
    let library = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let reader =
        |id: &str| library_permission_user(id, &library, &[scryer_domain::LibraryPermission::View]);
    let (default_viewer, opted_in) = (reader("page-default"), reader("page-opted-in"));
    let mut public = subscription("public-list-one");
    // Without a route or a title, a row is visible to every reader.
    public.routes.clear();
    let personal = |reader: &User| {
        let mut list = subscription(&format!("personal-{}", reader.id));
        list.scope = scryer_domain::ListScope::Personal;
        list.owner_user_id = reader.id.clone();
        list
    };
    let lists = vec![public, personal(&default_viewer), personal(&opted_in)];
    for list in &lists {
        let row = |key: &str, is_adult, title_id: Option<&str>| {
            let mut row = membership(&list.id, key, ListMembershipState::Pending);
            row.is_adult = is_adult;
            row.title_id = title_id.map(str::to_string);
            row
        };
        harness.lists.insert_rows(vec![
            row("adult", Some(true), None),
            row("plain", Some(false), None),
            row("unanswered", None, None),
            row("unanswered-owned", None, Some("title-owned")),
        ]);
    }
    *harness.lists.subscriptions.lock().unwrap() = lists;
    let mut owned = make_due_hydration_title("title-owned", MediaFacet::Movie, 9_071);
    owned.library_id = library;
    harness.titles.store.lock().await.push(owned);
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_user_ui_settings_store(Arc::new(ViewerSettings {
            hidden_facets: Vec::new(),
            hide_watched: false,
            adult_shown_to: vec![opted_in.id.clone()],
        }))
    });

    let everything = ["adult", "plain", "unanswered", "unanswered-owned"];
    let left = ["plain", "unanswered-owned"];
    for (allowed, viewer, expected) in [
        (true, &opted_in, &everything[..]),
        (true, &default_viewer, &left[..]),
        (false, &opted_in, &left[..]),
    ] {
        allow_adult_content(&app, allowed).await;
        for list in [
            "public-list-one".to_string(),
            format!("personal-{}", viewer.id),
        ] {
            let mut keys = Vec::new();
            // One entry a page: a page never comes up short of the count.
            for offset in 0..expected.len() {
                let page = app
                    .visible_list_memberships(viewer, &list, 1, offset)
                    .await
                    .expect("memberships load");
                assert_eq!(page.total_count, expected.len() as u64, "{list}");
                assert_eq!(page.items.len(), 1, "{list}");
                keys.extend(page.items.into_iter().map(|row| row.item_key));
            }
            assert_eq!(keys, expected, "instance {allowed}, {list}");
        }
    }
}

#[tokio::test]
async fn a_list_page_and_its_count_show_an_unmatched_entry_only_to_a_list_manager() {
    use crate::lists::test_support::{membership, subscription};
    use scryer_domain::ListMembershipState;

    let harness = bootstrap_media_request_app();
    let library = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let reader =
        |id: &str| library_permission_user(id, &library, &[scryer_domain::LibraryPermission::View]);
    let member = reader("unmatched-member");
    let mut manager = reader("unmatched-manager");
    manager.authorization.app = AppPermissionMask::MANAGE_LISTS;
    let mut public = subscription("public-list-one");
    public.routes.clear();
    let personal = |owner: &User| {
        let mut list = subscription(&format!("personal-{}", owner.id));
        list.scope = scryer_domain::ListScope::Personal;
        list.owner_user_id = owner.id.clone();
        list
    };
    let lists = vec![public, personal(&member), personal(&manager)];
    for list in &lists {
        let row = |key: &str, smg_title_id, is_adult| {
            let mut row = membership(&list.id, key, ListMembershipState::Unresolved);
            row.smg_title_id = smg_title_id;
            row.is_adult = is_adult;
            row
        };
        harness.lists.insert_rows(vec![
            row("adult", Some(ADULT), Some(true)),
            row("matched-unanswered", Some(PLAIN), None),
            row("plain", Some(PLAIN), Some(false)),
            row("unmatched", None, None),
        ]);
    }
    *harness.lists.subscriptions.lock().unwrap() = lists;

    // Neither adult switch is on.
    for (viewer, expected) in [
        (&manager, &["plain", "unmatched"][..]),
        (&member, &["plain"][..]),
    ] {
        for list in [
            "public-list-one".to_string(),
            format!("personal-{}", viewer.id),
        ] {
            let page = harness
                .app
                .visible_list_memberships(viewer, &list, 100, 0)
                .await
                .expect("memberships load");
            let keys = page
                .items
                .iter()
                .map(|row| row.item_key.as_str())
                .collect::<Vec<_>>();
            assert_eq!(keys, expected, "{}, {list}", viewer.id);
            assert_eq!(page.total_count, expected.len() as u64, "{list}");
        }
    }
}
