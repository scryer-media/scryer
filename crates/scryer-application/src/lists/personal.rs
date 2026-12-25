//! Personal subscription policy and owner-scoped lifecycle operations.
use super::ListSubscriptionQuery;
use super::catalog::{ClassifiedSource, facet_of};
use super::privacy::ensure_subscription_visible;
use super::public::{
    ListMembershipPage, ListPreview, ListSourceDraft, PublicListInput, PublicListPatch,
    membership_page, validate_public_settings,
};
use super::refusal::{ListReason, refused};
use crate::{AppError, AppResult, AppUseCase};
use chrono::Utc;
use scryer_domain::{
    Id, LibraryPermission, ListCounts, ListMode, ListScope, ListSource, ListSourceOrigin,
    ListSubscription, ListSyncRun, ListSyncState, ListSyncStatus, User, UserListAccountStatus,
};
use std::collections::HashMap;

impl AppUseCase {
    async fn personal_subscription(&self, actor: &User, id: &str) -> AppResult<ListSubscription> {
        let row = self
            .services
            .lists
            .subscriptions
            .get_by_id(id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::lists::SUBSCRIPTION_NOT_FOUND,
                    "list subscription not found",
                )
            })?;
        ensure_subscription_visible(actor, &row)?;
        Ok(row)
    }
    async fn is_personal_list(&self, actor: &User, id: &str) -> AppResult<bool> {
        Ok(self.personal_subscription(actor, id).await?.is_personal())
    }
    async fn lock_personal_subscription(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<(tokio::sync::OwnedMutexGuard<()>, ListSubscription)> {
        let row = self.personal_subscription(actor, id).await?;
        let guard = self
            .services
            .lists
            .account_runtime
            .lock_account(row.credential_id.as_deref().unwrap_or_default())
            .await;
        let current = self.personal_subscription(actor, id).await?;
        if !current.is_personal() || current.credential_id != row.credential_id {
            return Err(AppError::not_found_reason(
                crate::error_reasons::lists::SUBSCRIPTION_CHANGED_NOT_FOUND,
                "list subscription changed",
            ));
        }
        Ok((guard, current))
    }
    pub async fn my_list_subscriptions(&self, actor: &User) -> AppResult<Vec<ListSubscription>> {
        let mut rows = self
            .services
            .lists
            .subscriptions
            .list(ListSubscriptionQuery::personal_for(&actor.id))
            .await?;
        rows.retain(|row| row.is_personal() && row.owner_user_id == actor.id);
        for row in &mut rows {
            row.sync.fetch_fingerprint = None;
        }
        Ok(rows)
    }
    pub async fn visible_list_subscription(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Option<ListSubscription>> {
        match self.personal_subscription(actor, id).await {
            Ok(mut row) if row.is_personal() => {
                row.sync.fetch_fingerprint = None;
                Ok(Some(row))
            }
            Ok(_) => self.public_list_subscription(actor, id).await,
            Err(AppError::NotFound(_) | AppError::NotFoundReason { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }
    pub(crate) async fn classify_personal_source(
        &self,
        actor: &User,
        account_id: &str,
        provider: Option<&str>,
        source_type: Option<&str>,
        params: &std::collections::BTreeMap<String, String>,
    ) -> AppResult<ClassifiedSource> {
        let account = self.owned_list_account(actor, account_id).await?;
        if account.status != UserListAccountStatus::Active {
            return Err(refused(
                ListReason::AccountReconnectRequired,
                "reconnect this list account",
            ));
        }
        if provider.is_some_and(|provider| provider != account.provider) {
            return Err(refused(
                ListReason::AccountProviderMismatch,
                "the account belongs to another provider",
            ));
        }
        let descriptor = self
            .services
            .lists
            .plugins
            .descriptors()
            .into_iter()
            .find(|descriptor| {
                descriptor
                    .list_provider()
                    .is_some_and(|list| list.provider_type == account.provider)
            })
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::lists::PROVIDER_NOT_FOUND,
                    "list provider not found",
                )
            })?;
        let list = descriptor.list_provider().ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::lists::PROVIDER_NOT_FOUND,
                "list provider not found",
            )
        })?;
        let item = list
            .groups
            .iter()
            .flat_map(|group| &group.items)
            .find(|item| item.personal && Some(item.source_type.as_str()) == source_type)
            .ok_or_else(|| {
                refused(
                    ListReason::SourceNotOffered,
                    "choose a personal list offered by this provider",
                )
            })?;
        for (key, value) in params {
            let field = item
                .params
                .iter()
                .find(|field| &field.key == key)
                .ok_or_else(|| {
                    refused(ListReason::ParamUnknown, "unknown personal list parameter")
                })?;
            if super::catalog::is_media_param(field) && value == super::catalog::INCLUDE_MEDIA_PARAM
            {
                continue;
            }
            if value.len() > 2048 || (!field.options.is_empty() && !field.options.contains(value)) {
                return Err(refused(
                    ListReason::ParamInvalid,
                    "invalid personal list parameter",
                ));
            }
        }
        if item.params.iter().any(|field| {
            field.required
                && params
                    .get(&field.key)
                    .is_none_or(|value| value.trim().is_empty())
        }) {
            return Err(refused(
                ListReason::ParamRequired,
                "a required personal list parameter is missing",
            ));
        }
        Ok(ClassifiedSource {
            source: ListSource {
                provider: account.provider,
                source_type: item.source_type.clone(),
                params: params.clone(),
                origin: ListSourceOrigin::ProviderFetch,
            },
            name: item.name.clone(),
            kinds: item.kinds.iter().copied().map(facet_of).collect(),
            interval_seconds: item.default_interval_seconds,
        })
    }
    async fn validate_personal_routes(
        &self,
        actor: &User,
        input: &PublicListInput,
    ) -> AppResult<Vec<scryer_domain::MediaFacet>> {
        let kinds = validate_public_settings(
            input.kinds.as_deref().unwrap_or_default(),
            input.kinds.as_deref(),
            ListMode::Add,
            &input.routes,
            input.max_per_sync,
        )?;
        if !matches!(input.mode, ListMode::Add | ListMode::Request) {
            return Err(refused(
                ListReason::ModeNotAllowed,
                "a personal list can add or request",
            ));
        }
        if kinds
            .iter()
            .any(|kind| !input.routes.iter().any(|route| &route.kind == kind))
        {
            return Err(refused(
                ListReason::RouteMissingForKind,
                "choose a library for every title kind",
            ));
        }
        for route in &input.routes {
            let library = self
                .services
                .catalog
                .libraries
                .get_by_id(&route.library_id)
                .await?
                .ok_or_else(|| {
                    refused(
                        ListReason::RouteLibraryNotFound,
                        "a routed library does not exist",
                    )
                })?;
            if library.facet != route.kind {
                return Err(refused(
                    ListReason::RouteLibraryKindMismatch,
                    "the routed library has another title kind",
                ));
            }
            if !self
                .has_library_permission(actor, &library.id, LibraryPermission::ManageTitles)
                .await?
            {
                self.require_library_permission(actor, &library.id, LibraryPermission::Request)
                    .await?;
                if input.mode != ListMode::Request {
                    return Err(AppError::unauthorized_reason(
                        crate::error_reasons::lists::ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION,
                        "add and search need title management permission",
                    ));
                }
                if !matches!(
                    input.on_leave,
                    scryer_domain::ListOnLeave::Keep | scryer_domain::ListOnLeave::Log
                ) {
                    return Err(AppError::unauthorized_reason(crate::error_reasons::lists::DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION, "departure changes need title management permission"));
                }
                self.request_quality_profile_snapshot_for_submission(
                    &library,
                    route.quality_profile_id.clone(),
                )
                .await?;
            }
        }
        Ok(kinds)
    }
    pub async fn subscribe_personal_list(
        &self,
        actor: &User,
        account_id: &str,
        mut input: PublicListInput,
    ) -> AppResult<ListSubscription> {
        self.require_personal_lists_allowed(actor).await?;
        let classified = self
            .classify_personal_source(
                actor,
                account_id,
                input.provider.as_deref(),
                input.source_type.as_deref(),
                &input.params,
            )
            .await?;
        let kinds = validate_public_settings(
            &classified.kinds,
            input.kinds.as_deref(),
            ListMode::Add,
            &input.routes,
            input.max_per_sync,
        )?;
        input.kinds = Some(kinds.clone());
        self.validate_personal_routes(actor, &input).await?;
        let _guard = self
            .services
            .lists
            .account_runtime
            .lock_account(account_id)
            .await;
        let account = self.owned_list_account(actor, account_id).await?;
        if account.status != UserListAccountStatus::Active {
            return Err(refused(
                ListReason::AccountReconnectRequired,
                "reconnect this list account",
            ));
        }
        let existing = self
            .services
            .lists
            .subscriptions
            .list(ListSubscriptionQuery::personal_for(&actor.id))
            .await?;
        if existing.iter().any(|row| {
            row.credential_id.as_deref() == Some(account_id) && row.source == classified.source
        }) {
            return Err(refused(
                ListReason::AlreadyFollowed,
                "this personal list is already followed",
            ));
        }
        let now = Utc::now();
        let row = ListSubscription {
            id: Id::new().0,
            scope: ListScope::Personal,
            owner_user_id: actor.id.clone(),
            source: classified.source,
            name: input
                .name
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(classified.name),
            provider_url: None,
            kinds: kinds.clone(),
            enabled: true,
            mode: input.mode,
            routes: input.routes,
            filters: self.normalize_list_filters(&input.filters, &kinds).await?,
            max_per_sync: input.max_per_sync,
            on_leave: input.on_leave,
            interval_seconds: i64::try_from(classified.interval_seconds).unwrap_or(i64::MAX),
            sync: ListSyncStatus {
                next_at: Some(now),
                ..Default::default()
            },
            counts: ListCounts::default(),
            credential_id: Some(account_id.into()),
            created_at: now,
            updated_at: now,
        };
        let created = self.services.lists.subscriptions.create(row).await?;
        self.emit_list_subscription_changed_event(
            actor,
            &created,
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        if self
            .queue_list_syncs(actor, vec![created.clone()])
            .await
            .is_err()
        {
            tracing::warn!("could not queue the committed personal list; it remains due for sync");
        }
        Ok(created)
    }
    pub async fn preview_personal_source(
        &self,
        actor: &User,
        draft: ListSourceDraft,
    ) -> AppResult<ListPreview> {
        self.require_personal_lists_allowed(actor).await?;
        let id = draft
            .credential_id
            .as_deref()
            .ok_or_else(|| refused(ListReason::AccountRequired, "choose a linked account"))?;
        let classified = self
            .classify_personal_source(
                actor,
                id,
                draft.provider.as_deref(),
                draft.source_type.as_deref(),
                &draft.params,
            )
            .await?;
        let now = Utc::now();
        let row = ListSubscription {
            id: Id::new().0,
            scope: ListScope::Personal,
            owner_user_id: actor.id.clone(),
            source: classified.source,
            name: classified.name,
            provider_url: None,
            kinds: draft
                .preview_kinds
                .clone()
                .unwrap_or_else(|| classified.kinds.clone()),
            enabled: true,
            mode: ListMode::Request,
            routes: draft
                .preview_kinds
                .unwrap_or(classified.kinds)
                .into_iter()
                .map(|kind| scryer_domain::ListRoute {
                    kind,
                    library_id: String::new(),
                    quality_profile_id: None,
                    root_folder_id: None,
                    monitor_type: String::new(),
                    min_availability: None,
                    use_season_folders: None,
                    release_numbering: None,
                    tags: Vec::new(),
                    required_audio_languages: None,
                    preferred_audio_languages: None,
                })
                .collect(),
            filters: draft.preview_filters,
            max_per_sync: draft.preview_max_per_sync,
            on_leave: Default::default(),
            interval_seconds: i64::try_from(classified.interval_seconds).unwrap_or(i64::MAX),
            sync: Default::default(),
            counts: Default::default(),
            credential_id: Some(id.into()),
            created_at: now,
            updated_at: now,
        };
        self.run_preview(actor, &row, HashMap::new()).await
    }
    pub async fn update_visible_list(
        &self,
        actor: &User,
        id: &str,
        patch: PublicListPatch,
    ) -> AppResult<ListSubscription> {
        if !self.is_personal_list(actor, id).await? {
            return self.update_public_list(actor, id, patch).await;
        }
        self.require_personal_lists_allowed(actor).await?;
        let (_guard, mut row) = self.lock_personal_subscription(actor, id).await?;
        if let Some(name) = patch.name
            && !name.trim().is_empty()
        {
            row.name = name;
        }
        if let Some(kinds) = patch.kinds {
            row.kinds = kinds;
            super::catalog::use_include_media_selection(
                &mut row.source,
                &self.services.lists.plugins.descriptors(),
            );
        }
        if let Some(mode) = patch.mode {
            row.mode = mode;
        }
        if let Some(routes) = patch.routes {
            row.routes = routes;
        }
        if let Some(filters) = patch.filters {
            row.filters = self.normalize_list_filters(&filters, &row.kinds).await?;
        }
        if let Some(cap) = patch.max_per_sync {
            row.max_per_sync = cap;
        }
        if let Some(on_leave) = patch.on_leave {
            row.on_leave = on_leave;
        }
        let classified = self
            .classify_personal_source(
                actor,
                row.credential_id.as_deref().unwrap_or_default(),
                Some(&row.source.provider),
                Some(&row.source.source_type),
                &row.source.params,
            )
            .await?;
        validate_public_settings(
            &classified.kinds,
            Some(&row.kinds),
            ListMode::Add,
            &row.routes,
            row.max_per_sync,
        )?;
        self.validate_personal_routes(
            actor,
            &PublicListInput {
                kinds: Some(row.kinds.clone()),
                mode: row.mode,
                routes: row.routes.clone(),
                max_per_sync: row.max_per_sync,
                on_leave: row.on_leave,
                ..Default::default()
            },
        )
        .await?;
        row.updated_at = Utc::now();
        let updated = self.services.lists.subscriptions.update(row).await?;
        self.emit_list_subscription_changed_event(
            actor,
            &updated,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(updated)
    }
    pub async fn set_visible_list_enabled(
        &self,
        actor: &User,
        id: &str,
        enabled: bool,
    ) -> AppResult<ListSubscription> {
        if !self.is_personal_list(actor, id).await? {
            return self.set_public_list_enabled(actor, id, enabled).await;
        }
        if enabled {
            self.require_personal_lists_allowed(actor).await?;
        }
        let (_guard, mut row) = self.lock_personal_subscription(actor, id).await?;
        if enabled {
            self.owned_list_account(actor, row.credential_id.as_deref().unwrap_or_default())
                .await?;
        }
        row.enabled = enabled;
        row.updated_at = Utc::now();
        let mut row = self.services.lists.subscriptions.update(row).await?;
        row.sync.state = if enabled {
            ListSyncState::New
        } else {
            ListSyncState::Off
        };
        if enabled {
            row.sync.next_at = Some(Utc::now());
        }
        self.services
            .lists
            .subscriptions
            .record_sync(id, &row.sync, &row.counts)
            .await?;
        self.emit_list_subscription_changed_event(
            actor,
            &row,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(row)
    }
    pub async fn unsubscribe_visible_list(&self, actor: &User, id: &str) -> AppResult<String> {
        if !self.is_personal_list(actor, id).await? {
            return self.unsubscribe_public_list(actor, id).await;
        }
        let (_guard, row) = self.lock_personal_subscription(actor, id).await?;
        self.services.lists.subscriptions.delete(id).await?;
        self.emit_list_unfollowed_event(actor, &row).await;
        self.emit_list_subscription_changed_event(
            actor,
            &row,
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(id.into())
    }
    pub async fn sync_visible_list_now(&self, actor: &User, id: &str) -> AppResult<Vec<String>> {
        if !self.is_personal_list(actor, id).await? {
            return self.sync_public_list_now(actor, id).await;
        }
        self.require_personal_lists_allowed(actor).await?;
        self.queue_list_syncs(actor, vec![self.personal_subscription(actor, id).await?])
            .await
    }
    pub async fn sync_my_lists(&self, actor: &User) -> AppResult<Vec<String>> {
        self.require_personal_lists_allowed(actor).await?;
        self.queue_list_syncs(actor, self.my_list_subscriptions(actor).await?)
            .await
    }
    pub async fn visible_list_memberships(
        &self,
        actor: &User,
        id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<ListMembershipPage> {
        if !self.is_personal_list(actor, id).await? {
            return self.public_list_memberships(actor, id, limit, offset).await;
        }
        let rows = self
            .services
            .lists
            .memberships
            .list_by_subscription(id)
            .await?
            .into_iter()
            .filter(|row| row.left_at.is_none())
            .collect::<Vec<_>>();
        let adult_titles = self.adult_titles_for(actor).await?;
        let unanswered = if adult_titles.included() {
            Vec::new()
        } else {
            rows.iter()
                .filter(|row| row.is_adult != Some(false))
                .filter_map(|row| row.title_id.clone())
                .collect::<Vec<_>>()
        };
        let in_visible_library = if unanswered.is_empty() {
            std::collections::HashSet::new()
        } else {
            self.filter_title_ids_for_permission(
                actor,
                &unanswered,
                scryer_domain::LibraryPermission::View,
            )
            .await?
            .into_iter()
            .collect::<std::collections::HashSet<_>>()
        };
        let rows = super::evaluate::rows_shown_with(adult_titles, rows, |title_id| {
            in_visible_library.contains(title_id)
        });
        let mut page = membership_page(rows, limit, offset);
        let title_ids = page
            .items
            .iter()
            .filter_map(|row| row.title_id.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if !title_ids.is_empty() {
            let title_names = self
                .services
                .catalog
                .titles
                .get_by_ids(&title_ids)
                .await?
                .into_iter()
                .map(|title| (title.id, title.name))
                .collect();
            super::public::name_by_library_title(&mut page.items, &title_names);
        }
        Ok(page)
    }
    pub async fn visible_list_sync_runs(
        &self,
        actor: &User,
        id: &str,
        limit: usize,
    ) -> AppResult<Vec<ListSyncRun>> {
        if !self.is_personal_list(actor, id).await? {
            return self.public_list_sync_runs(actor, id, limit).await;
        }
        self.services
            .lists
            .subscriptions
            .list_sync_runs(id, limit.clamp(1, super::public::LIST_SYNC_RUNS_MAX))
            .await
    }
    pub async fn preview_visible_list(&self, actor: &User, id: &str) -> AppResult<ListPreview> {
        self.preview_visible_list_with_filters(actor, id, None, None, None)
            .await
    }

    pub async fn preview_visible_list_with_filters(
        &self,
        actor: &User,
        id: &str,
        filters: Option<Vec<scryer_domain::ListFilter>>,
        kinds: Option<Vec<scryer_domain::MediaFacet>>,
        max_per_sync: Option<Option<u32>>,
    ) -> AppResult<ListPreview> {
        let mut row = self.personal_subscription(actor, id).await?;
        if row.is_personal() {
            self.require_personal_lists_allowed(actor).await?;
        } else {
            self.require_app_permission(actor, scryer_domain::AppPermission::ManageLists)
                .await?;
        }
        if let Some(cap) = max_per_sync {
            row.max_per_sync = cap;
        }
        if let Some(filters) = filters {
            row.filters = filters;
        }
        if let Some(kinds) = kinds {
            super::catalog::use_include_media_selection(
                &mut row.source,
                &self.services.lists.plugins.descriptors(),
            );
            for route in super::public::preview_routes(&kinds) {
                if !row
                    .routes
                    .iter()
                    .any(|existing| existing.kind == route.kind)
                {
                    row.routes.push(route);
                }
            }
            row.kinds = kinds;
        }
        let existing = self
            .services
            .lists
            .memberships
            .list_by_subscription(id)
            .await?
            .into_iter()
            .map(|row| (row.item_key.clone(), row))
            .collect();
        self.run_preview(actor, &row, existing).await
    }
}
