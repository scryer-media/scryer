//! Repository ports for Lists.
//!
//! Five traits, one per aggregate, so a store can implement all of them on one
//! type while a test doubles only the one it exercises. None of these ports
//! filters by viewer: privacy is enforced one layer up, in the use cases, where
//! the actor is known. A repository that silently dropped rows would make an
//! owner check look like an empty list.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_domain::{
    ExternalId, ListCounts, ListExclusion, ListMembership, ListScope, ListSubscription,
    ListSyncRun, ListSyncStatus, MediaFacet, UserListAccount, UserListPolicy,
};

use crate::AppResult;

/// Which subscriptions to read. Every field is a conjunction; `None` means "any".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListSubscriptionQuery {
    pub scope: Option<ListScope>,
    pub owner_user_id: Option<String>,
    pub provider: Option<String>,
    pub enabled: Option<bool>,
}

impl ListSubscriptionQuery {
    pub fn public() -> Self {
        Self {
            scope: Some(ListScope::Public),
            ..Self::default()
        }
    }

    pub fn personal_for(owner_user_id: impl Into<String>) -> Self {
        Self {
            scope: Some(ListScope::Personal),
            owner_user_id: Some(owner_user_id.into()),
            ..Self::default()
        }
    }
}

#[async_trait]
pub trait ListSubscriptionRepository: Send + Sync {
    async fn vocabulary_cache(&self) -> AppResult<Option<super::vocabulary::VocabularySnapshot>> {
        Ok(None)
    }
    async fn save_vocabulary_cache(
        &self,
        _snapshot: &super::vocabulary::VocabularySnapshot,
        _unchanged: bool,
    ) -> AppResult<()> {
        Err(crate::AppError::Repository(
            "vocabulary cache is not configured".into(),
        ))
    }
    /// Stores a new subscription. A public subscription whose source
    /// (provider, source type and params) another public subscription already
    /// follows is refused with a validation error; the check and the insert
    /// are one atomic step, so concurrent follows of one source cannot both
    /// succeed.
    async fn create(&self, subscription: ListSubscription) -> AppResult<ListSubscription>;

    /// Rewrites the subscription's settings and routes. The sync bookkeeping
    /// (`sync`, `counts`) is written by [`Self::record_sync`], not here, so an
    /// edit racing a sync cannot roll the sync's result back.
    async fn update(&self, subscription: ListSubscription) -> AppResult<ListSubscription>;

    async fn get_by_id(&self, id: &str) -> AppResult<Option<ListSubscription>>;

    /// The subscriptions among `ids` that exist, in no particular order.
    async fn get_by_ids(&self, ids: &[String]) -> AppResult<Vec<ListSubscription>> {
        let mut subscriptions = Vec::with_capacity(ids.len());
        for id in ids {
            subscriptions.extend(self.get_by_id(id).await?);
        }
        Ok(subscriptions)
    }

    async fn list(&self, query: ListSubscriptionQuery) -> AppResult<Vec<ListSubscription>>;

    /// Enabled subscriptions whose next sync is at or before `now` and that
    /// are not paused past it, oldest due first. `limit` bounds one tick.
    async fn list_due(&self, now: DateTime<Utc>, limit: usize) -> AppResult<Vec<ListSubscription>>;

    /// Whether [`Self::list_due`] at `now` would return any subscription.
    async fn has_due(&self, now: DateTime<Utc>) -> AppResult<bool> {
        Ok(!self.list_due(now, 1).await?.is_empty())
    }

    /// Writes the outcome of one sync: state, timestamps, fingerprint, counts.
    /// It leaves `updated_at` alone: that stamp marks the last settings edit,
    /// and a sync that moved it would make every list look edited since its
    /// last sync.
    async fn record_sync(
        &self,
        id: &str,
        sync: &ListSyncStatus,
        counts: &ListCounts,
    ) -> AppResult<()>;

    /// [`Self::record_sync`] for the outcome of a sync that read the list's
    /// status as `read`. When the stored next sync time is no longer
    /// `read.next_at`, a sync was asked for while this one ran ("sync now",
    /// turning the list back on): the stored next sync time and fingerprint
    /// are kept, so that request is not overwritten, and everything else is
    /// written as given. The check and the write are one atomic step.
    async fn record_sync_outcome(
        &self,
        id: &str,
        read: &ListSyncStatus,
        sync: &ListSyncStatus,
        counts: &ListCounts,
    ) -> AppResult<()>;

    /// Removes the subscription and, through the schema, its routes,
    /// memberships, list-scoped exclusions, and sync runs. Titles and requests
    /// are untouched.
    async fn delete(&self, id: &str) -> AppResult<()>;

    async fn record_sync_run(&self, run: ListSyncRun) -> AppResult<ListSyncRun>;

    /// Newest first.
    async fn list_sync_runs(
        &self,
        subscription_id: &str,
        limit: usize,
    ) -> AppResult<Vec<ListSyncRun>>;

    /// Removes the sync runs of every list that started before `cutoff` and
    /// returns how many went.
    async fn delete_sync_runs_older_than(&self, cutoff: DateTime<Utc>) -> AppResult<u32>;
}

/// The identity half of a membership row: what a caller needs to tell whether
/// the row names a given title, and since when.
#[derive(Clone, Debug, PartialEq)]
pub struct ListMembershipIdentity {
    pub subscription_id: String,
    pub kind: MediaFacet,
    pub external_ids: Vec<ExternalId>,
    pub smg_title_id: Option<i64>,
    pub first_seen_at: DateTime<Utc>,
}

#[async_trait]
pub trait ListMembershipRepository: Send + Sync {
    /// Insert or refresh rows keyed by (subscription, item). A refreshed row
    /// keeps its `first_seen_at` and clears `left_at`/`left_handled`: an item
    /// that left and came back is present again, not still departed.
    async fn upsert_many(&self, memberships: &[ListMembership]) -> AppResult<u64>;

    async fn list_by_subscription(&self, subscription_id: &str) -> AppResult<Vec<ListMembership>>;

    /// [`Self::list_by_subscription`] without departed rows (`left_at` set),
    /// in the same order.
    async fn list_active_by_subscription(
        &self,
        subscription_id: &str,
    ) -> AppResult<Vec<ListMembership>> {
        let mut rows = self.list_by_subscription(subscription_id).await?;
        rows.retain(|row| row.left_at.is_none());
        Ok(rows)
    }

    /// [`Self::list_active_by_subscription`] for each subscription in turn,
    /// concatenated in the order `subscription_ids` gives them.
    async fn list_active_by_subscriptions(
        &self,
        subscription_ids: &[String],
    ) -> AppResult<Vec<ListMembership>> {
        let mut rows = Vec::new();
        for subscription_id in subscription_ids {
            rows.extend(self.list_active_by_subscription(subscription_id).await?);
        }
        Ok(rows)
    }

    /// [`Self::list_active_by_subscriptions`] narrowed to the columns an
    /// identity match reads, in no particular order.
    async fn list_active_identities_by_subscriptions(
        &self,
        subscription_ids: &[String],
    ) -> AppResult<Vec<ListMembershipIdentity>> {
        Ok(self
            .list_active_by_subscriptions(subscription_ids)
            .await?
            .into_iter()
            .map(|row| ListMembershipIdentity {
                subscription_id: row.subscription_id,
                kind: row.kind,
                external_ids: row.external_ids,
                smg_title_id: row.smg_title_id,
                first_seen_at: row.first_seen_at,
            })
            .collect())
    }

    /// For each subscription, how many distinct library titles its present
    /// rows (no `left_at`) point at. A subscription with none is absent.
    async fn count_active_titles_by_subscriptions(
        &self,
        subscription_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, usize>> {
        let mut titles: std::collections::HashMap<String, std::collections::BTreeSet<String>> =
            std::collections::HashMap::new();
        for row in self.list_active_by_subscriptions(subscription_ids).await? {
            if let Some(title_id) = row.title_id {
                titles
                    .entry(row.subscription_id)
                    .or_default()
                    .insert(title_id);
            }
        }
        Ok(titles
            .into_iter()
            .map(|(subscription_id, titles)| (subscription_id, titles.len()))
            .collect())
    }

    /// For each subscription, the distinct library titles its present rows
    /// (no `left_at`) point at, in ascending order. A subscription with none
    /// is absent.
    async fn list_active_title_ids_by_subscriptions(
        &self,
        subscription_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Vec<String>>> {
        let mut titles: std::collections::HashMap<String, std::collections::BTreeSet<String>> =
            std::collections::HashMap::new();
        for row in self.list_active_by_subscriptions(subscription_ids).await? {
            if let Some(title_id) = row.title_id {
                titles
                    .entry(row.subscription_id)
                    .or_default()
                    .insert(title_id);
            }
        }
        Ok(titles
            .into_iter()
            .map(|(subscription_id, titles)| (subscription_id, titles.into_iter().collect()))
            .collect())
    }

    /// Every subscription's row for one title, across both scopes. This is the
    /// cross-list guard's read; it carries subscription ids only, so it reveals
    /// nothing a caller could not already see.
    async fn list_by_title(&self, title_id: &str) -> AppResult<Vec<ListMembership>>;

    /// [`Self::list_by_title`] for many titles in one read, for callers that
    /// build facts for a batch of titles.
    async fn list_by_titles(&self, title_ids: &[String]) -> AppResult<Vec<ListMembership>>;

    async fn list_by_request(&self, request_id: &str) -> AppResult<Vec<ListMembership>>;

    /// Marks rows the current sync did not refresh as departed: every row of
    /// the subscription with `last_seen_at` before `seen_before` and no
    /// `left_at` yet gets `left_at = left_at_value`. Returns the rows marked,
    /// so the on-leave step acts on exactly this sync's departures.
    async fn mark_left(
        &self,
        subscription_id: &str,
        seen_before: DateTime<Utc>,
        left_at: DateTime<Utc>,
    ) -> AppResult<Vec<ListMembership>>;

    async fn set_left_handled(&self, subscription_id: &str, item_keys: &[String])
    -> AppResult<u64>;
}

#[async_trait]
pub trait ListExclusionRepository: Send + Sync {
    async fn create(&self, exclusion: ListExclusion) -> AppResult<ListExclusion>;

    /// Store several exclusions as one write: all of them or none.
    async fn create_many(&self, exclusions: Vec<ListExclusion>) -> AppResult<()> {
        for exclusion in exclusions {
            self.create(exclusion).await?;
        }
        Ok(())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<ListExclusion>>;

    /// Every exclusion, all-lists first, then list-scoped, newest first within
    /// each.
    async fn list(&self) -> AppResult<Vec<ListExclusion>>;

    /// Exclusions that cover an item of `kind` carrying any of `external_ids`:
    /// all-lists exclusions, plus those scoped to `subscription_id` when given.
    async fn find_matching(
        &self,
        kind: MediaFacet,
        external_ids: &[ExternalId],
        subscription_id: Option<&str>,
    ) -> AppResult<Vec<ListExclusion>>;

    /// Whether [`Self::find_matching`] would return anything, without reading
    /// the exclusions themselves.
    async fn any_matching(
        &self,
        kind: MediaFacet,
        external_ids: &[ExternalId],
        subscription_id: Option<&str>,
    ) -> AppResult<bool> {
        Ok(!self
            .find_matching(kind, external_ids, subscription_id)
            .await?
            .is_empty())
    }

    async fn delete(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait UserListAccountRepository: Send + Sync {
    /// Stores the account with its credential encrypted. Fails on a duplicate
    /// (user, provider, provider user id).
    async fn create(&self, account: UserListAccount) -> AppResult<UserListAccount>;

    async fn update(&self, account: UserListAccount) -> AppResult<UserListAccount>;

    async fn get_by_id(&self, id: &str) -> AppResult<Option<UserListAccount>>;

    async fn list_by_user_id(&self, user_id: &str) -> AppResult<Vec<UserListAccount>>;

    /// Atomically remove an owner's account and personal subscriptions that
    /// use it. Library titles, requests and files remain untouched.
    async fn unlink(&self, _id: &str, _user_id: &str) -> AppResult<()> {
        Err(crate::AppError::Repository(
            "atomic list account unlink is unavailable".into(),
        ))
    }

    async fn delete(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait UserListPolicyRepository: Send + Sync {
    /// `None` when the member has never been assigned a policy; callers apply
    /// the default.
    async fn get(&self, user_id: &str) -> AppResult<Option<UserListPolicy>>;

    async fn set(&self, policy: UserListPolicy) -> AppResult<UserListPolicy>;

    async fn list(&self) -> AppResult<Vec<UserListPolicy>>;
}
