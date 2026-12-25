use crate::types::MediaFacetValue;
use crate::types::lists::*;
use scryer_application::lists::accounts::ListAccountPollStatus;
use scryer_application::lists::catalog::{ListAuthBadge, ListNoteTone, ListSourceParamType};
use scryer_domain::{
    ListExclusionScope, ListMembershipState, ListMode, ListOnLeave, ListPolicy, ListScope,
    ListSyncRunOutcome, ListSyncState, UserListAccountStatus,
};

impl ListScopeValue {
    pub fn from_domain(value: ListScope) -> Self {
        match value {
            ListScope::Public => Self::Public,
            ListScope::Personal => Self::Personal,
        }
    }
}

impl ListModeValue {
    pub fn from_domain(value: ListMode) -> Self {
        match value {
            ListMode::Add => Self::Add,
            ListMode::Hold => Self::Hold,
            ListMode::Request => Self::Request,
            ListMode::Discover => Self::Discover,
        }
    }

    pub fn into_domain(self) -> ListMode {
        match self {
            Self::Add => ListMode::Add,
            Self::Hold => ListMode::Hold,
            Self::Request => ListMode::Request,
            Self::Discover => ListMode::Discover,
        }
    }
}

impl ListOnLeaveValue {
    pub fn from_domain(value: ListOnLeave) -> Self {
        match value {
            ListOnLeave::Keep => Self::Keep,
            ListOnLeave::Log => Self::Log,
            ListOnLeave::Unmonitor => Self::Unmonitor,
            ListOnLeave::Tag => Self::Tag,
        }
    }

    pub fn into_domain(self) -> ListOnLeave {
        match self {
            Self::Keep => ListOnLeave::Keep,
            Self::Log => ListOnLeave::Log,
            Self::Unmonitor => ListOnLeave::Unmonitor,
            Self::Tag => ListOnLeave::Tag,
        }
    }
}

impl ListSyncStateValue {
    pub fn from_domain(value: ListSyncState) -> Self {
        match value {
            ListSyncState::Ok => Self::Ok,
            ListSyncState::New => Self::New,
            ListSyncState::Fail => Self::Fail,
            ListSyncState::Off => Self::Off,
        }
    }
}

impl ListPolicyValue {
    pub fn from_domain(value: ListPolicy) -> Self {
        match value {
            ListPolicy::Auto => Self::Auto,
            ListPolicy::Approval => Self::Approval,
            ListPolicy::None => Self::None,
        }
    }

    pub fn into_domain(self) -> ListPolicy {
        match self {
            Self::Auto => ListPolicy::Auto,
            Self::Approval => ListPolicy::Approval,
            Self::None => ListPolicy::None,
        }
    }
}

impl ListExclusionScopeValue {
    pub fn from_domain(value: &ListExclusionScope) -> Self {
        match value {
            ListExclusionScope::AllLists => Self::AllLists,
            ListExclusionScope::List { .. } => Self::List,
        }
    }
}

impl ListSyncRunOutcomeValue {
    pub fn from_domain(value: ListSyncRunOutcome) -> Self {
        match value {
            ListSyncRunOutcome::Succeeded => Self::Succeeded,
            ListSyncRunOutcome::Failed => Self::Failed,
            ListSyncRunOutcome::Skipped => Self::Skipped,
        }
    }
}

impl ListMembershipStateValue {
    pub fn from_domain(value: ListMembershipState) -> Self {
        match value {
            ListMembershipState::InLibrary => Self::InLibrary,
            ListMembershipState::Added => Self::Added,
            ListMembershipState::Requested => Self::Requested,
            ListMembershipState::Held => Self::Held,
            ListMembershipState::Rejected => Self::Rejected,
            ListMembershipState::Filtered => Self::Filtered,
            ListMembershipState::Excluded => Self::Excluded,
            ListMembershipState::Unresolved => Self::Unresolved,
            ListMembershipState::BlockedPermission => Self::BlockedPermission,
            ListMembershipState::Discover => Self::Discover,
            ListMembershipState::Pending => Self::Pending,
        }
    }
}

impl ListAuthBadgeValue {
    pub fn from_domain(value: ListAuthBadge) -> Self {
        match value {
            ListAuthBadge::NoAccount => Self::NoAccount,
            ListAuthBadge::NoAccountNeedsValue => Self::NoAccountNeedsValue,
            ListAuthBadge::MemberAccount => Self::MemberAccount,
            ListAuthBadge::ServerApiKey => Self::ServerApiKey,
        }
    }
}

impl ListSourceParamTypeValue {
    pub fn from_domain(value: ListSourceParamType) -> Self {
        match value {
            ListSourceParamType::Text => Self::Text,
            ListSourceParamType::Url => Self::Url,
            ListSourceParamType::Enum => Self::Enum,
            ListSourceParamType::Season => Self::Season,
        }
    }
}

impl ListNoteToneValue {
    pub fn from_domain(value: ListNoteTone) -> Self {
        match value {
            ListNoteTone::Info => Self::Info,
            ListNoteTone::Warn => Self::Warn,
            ListNoteTone::Bad => Self::Bad,
        }
    }
}

impl UserListAccountStatusValue {
    pub fn from_domain(value: UserListAccountStatus) -> Self {
        match value {
            UserListAccountStatus::Active => Self::Active,
            UserListAccountStatus::Expired => Self::Expired,
            UserListAccountStatus::Revoked => Self::Revoked,
        }
    }
}

impl ListAccountPollStatusValue {
    pub fn from_application(value: ListAccountPollStatus) -> Self {
        match value {
            ListAccountPollStatus::Pending => Self::Pending,
            ListAccountPollStatus::Linked => Self::Linked,
            ListAccountPollStatus::Busy => Self::Busy,
            ListAccountPollStatus::Unavailable => Self::Unavailable,
            ListAccountPollStatus::RateLimited => Self::RateLimited,
        }
    }
}

/// The providers whose account lists have a shape of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccountListProvider {
    Trakt,
    Anilist,
    Tmdb,
    Mdblist,
    Plex,
    /// Any other provider; providers come from plugins.
    Other,
}

impl AccountListProvider {
    /// The provider a plugin's key names.
    fn parse(key: &str) -> Self {
        match key {
            "trakt" => Self::Trakt,
            "anilist" => Self::Anilist,
            "tmdb" => Self::Tmdb,
            "mdblist" => Self::Mdblist,
            "plex" => Self::Plex,
            _ => Self::Other,
        }
    }
}

/// How a member's own list is followed: the source type and the parameter
/// that carries the list's id, as the provider's plugin declares them.
struct OwnedListSource {
    source_type: &'static str,
    param: Option<&'static str>,
}

impl OwnedListSource {
    fn of(provider: AccountListProvider) -> Self {
        let (source_type, param) = match provider {
            AccountListProvider::Trakt => ("my_list", Some("list")),
            AccountListProvider::Anilist => ("custom_list", Some("list")),
            AccountListProvider::Tmdb => ("account_list", Some("list_id")),
            AccountListProvider::Mdblist => ("my_list", Some("list_id")),
            AccountListProvider::Plex => ("watchlist", None),
            AccountListProvider::Other => ("list", Some("list_id")),
        };
        Self { source_type, param }
    }
}

impl ListAccountPayload {
    pub fn from_view(view: scryer_application::lists::accounts::ListAccountView) -> Self {
        let account = view.account;
        let provider = AccountListProvider::parse(&account.provider);
        let owned_source = OwnedListSource::of(provider);
        let owned_lists = view
            .sources
            .owned_lists
            .into_iter()
            .map(|list| ListAccountSourcePayload {
                params: owned_source
                    .param
                    .map(|key| ListParamPayload {
                        key: key.into(),
                        value: list.id.clone(),
                    })
                    .into_iter()
                    .collect(),
                id: list.id,
                name: list.name,
                kinds: list
                    .kinds
                    .into_iter()
                    .map(|kind| {
                        MediaFacetValue::from_domain(scryer_application::lists::catalog::facet_of(
                            kind,
                        ))
                    })
                    .collect(),
                source_type: owned_source.source_type.into(),
            })
            .collect();
        let statuses = view
            .sources
            .statuses
            .into_iter()
            .map(|status| {
                let (source_type, params) = if provider == AccountListProvider::Anilist {
                    (
                        "status".into(),
                        vec![ListParamPayload {
                            key: "status".into(),
                            value: status.key.clone(),
                        }],
                    )
                } else {
                    (status.key.clone(), Vec::new())
                };
                ListAccountStatusPayload {
                    key: status.key,
                    label: status.label,
                    kinds: status
                        .kinds
                        .into_iter()
                        .map(|kind| {
                            MediaFacetValue::from_domain(
                                scryer_application::lists::catalog::facet_of(kind),
                            )
                        })
                        .collect(),
                    source_type,
                    params,
                }
            })
            .collect();
        Self {
            id: account.id.into(),
            provider: account.provider,
            external_user_id: account.external_user_id,
            username: account.username,
            display_name: account.display_name,
            status: UserListAccountStatusValue::from_domain(account.status),
            error_message: account.error_message,
            linked_at: account.linked_at,
            last_used_at: account.last_used_at,
            owned_lists,
            statuses,
        }
    }
}

impl From<scryer_application::lists::accounts::ListAccountLink> for ListAccountLinkPayload {
    fn from(link: scryer_application::lists::accounts::ListAccountLink) -> Self {
        Self {
            session_id: link.session_id.into(),
            state: link.state,
            authorize_url: link.authorize_url,
            authorization_origin: link.authorization_origin,
            expires_at: link.expires_at,
            poll_required: link.poll_required,
        }
    }
}

impl From<scryer_application::lists::provider_apps::ListProviderAppView>
    for ListProviderAppPayload
{
    fn from(app: scryer_application::lists::provider_apps::ListProviderAppView) -> Self {
        Self {
            provider: app.provider,
            client_id: app.client_id,
            redirect_uri: app.redirect_uri,
            client_secret_set: app.client_secret_set,
            enabled: app.enabled,
        }
    }
}
