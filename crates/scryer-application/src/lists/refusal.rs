//! Stable names for the conditions a lists request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, on a
//! `VALIDATION_ERROR` or on the not-found or unauthorized error it names, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.
//!
//! An account authentication failure names one too: each code in
//! `account_transport::AuthFailureCode` has an `AccountAuth*` reason
//! here. The rate-limited one is a `TEMPORARY_UNAVAILABLE` rather than a
//! `VALIDATION_ERROR`, and carries its reason the same way.
//!
//! Some lists failures carry no reason. A sentence that only relays what a
//! provider answered (a failed preview fetch) has nothing stable to name. The
//! malformed-filter guards in the GraphQL mappers reject shapes no client
//! builds on purpose. And the refusal while lists are switched off is raised
//! before any lists request is looked at.

use crate::AppError;

crate::reason_codes! {
    /// Every reason a lists refusal can name. Clients key translations on the
    /// codes, so adding, renaming, or removing one must be deliberate.
    pub enum ListReason {
        /// The list is already followed: for everyone, or by this member's account.
        AlreadyFollowed => "LIST_ALREADY_FOLLOWED",
        /// Neither a provider and list nor a link was given.
        SourceRequired => "LIST_SOURCE_REQUIRED",
        /// The link is not one any installed provider recognises.
        LinkNotRecognized => "LIST_LINK_NOT_RECOGNIZED",
        /// No installed plugin serves the named provider.
        ProviderNotInstalled => "LIST_PROVIDER_NOT_INSTALLED",
        /// The provider's plugin is installed but cannot be used right now.
        ProviderUnavailable => "LIST_PROVIDER_UNAVAILABLE",
        /// The provider does not offer the named list.
        SourceNotOffered => "LIST_SOURCE_NOT_OFFERED",
        /// The named chart is not in the chart catalog.
        ChartUnavailable => "LIST_CHART_UNAVAILABLE",
        /// The list needs a member's own account and cannot be followed for everyone.
        MemberAccountOnly => "LIST_MEMBER_ACCOUNT_ONLY",
        /// A parameter the list requires is missing or blank.
        ParamRequired => "LIST_PARAM_REQUIRED",
        /// A parameter the list does not have was sent.
        ParamUnknown => "LIST_PARAM_UNKNOWN",
        /// A parameter's value is not one the list accepts.
        ParamInvalid => "LIST_PARAM_INVALID",
        /// The chosen mode is not available for this kind of list.
        ModeNotAllowed => "LIST_MODE_NOT_ALLOWED",
        /// A chosen title kind is one the list does not contain.
        KindNotInList => "LIST_KIND_NOT_IN_LIST",
        /// No title kind is chosen.
        KindsRequired => "LIST_KINDS_REQUIRED",
        /// A route targets a title kind the list does not keep.
        RouteKindNotKept => "LIST_ROUTE_KIND_NOT_KEPT",
        /// Two routes target the same title kind.
        RouteKindDuplicated => "LIST_ROUTE_KIND_DUPLICATED",
        /// A kept title kind has no route.
        RouteMissingForKind => "LIST_ROUTE_MISSING_FOR_KIND",
        /// A route names no library.
        RouteLibraryRequired => "LIST_ROUTE_LIBRARY_REQUIRED",
        /// A route names a library that does not exist.
        RouteLibraryNotFound => "LIST_ROUTE_LIBRARY_NOT_FOUND",
        /// A route sends a title kind to a library of another kind.
        RouteLibraryKindMismatch => "LIST_ROUTE_LIBRARY_KIND_MISMATCH",
        /// A route names an audio language Scryer does not know.
        RouteAudioLanguageUnknown => "LIST_ROUTE_AUDIO_LANGUAGE_UNKNOWN",
        /// The per-sync cap is below one.
        SyncCapInvalid => "LIST_SYNC_CAP_INVALID",
        /// The list is turned off, so it cannot be synced on request.
        Disabled => "LIST_DISABLED",
        /// An exclusion names no external id.
        ExclusionIdsRequired => "LIST_EXCLUSION_IDS_REQUIRED",
        /// An exclusion has no title to show.
        ExclusionTitleRequired => "LIST_EXCLUSION_TITLE_REQUIRED",
        /// A personal list was requested without a linked account.
        AccountRequired => "LIST_ACCOUNT_REQUIRED",
        /// The linked account's grant is no longer usable; it must be linked again.
        AccountReconnectRequired => "LIST_ACCOUNT_RECONNECT_REQUIRED",
        /// The linked account belongs to a different provider than the list.
        AccountProviderMismatch => "LIST_ACCOUNT_PROVIDER_MISMATCH",
        /// The provider signed the member in but returned no account identity.
        AccountIdentityMissing => "LIST_ACCOUNT_IDENTITY_MISSING",
        /// The provider would not confirm whose account the grant belongs to.
        AccountIdentityUnverified => "LIST_ACCOUNT_IDENTITY_UNVERIFIED",
        /// The provider has no member accounts to link.
        AccountLinkingUnsupported => "LIST_ACCOUNT_LINKING_UNSUPPORTED",
        /// The provider's accounts are not linked with a key the member supplies.
        AccountKeyUnsupported => "LIST_ACCOUNT_KEY_UNSUPPORTED",
        /// The provider's accounts are linked with the member's own key, and the
        /// link was started without one.
        AccountKeyRequired => "LIST_ACCOUNT_KEY_REQUIRED",
        /// The key the member supplied is empty, oversized, or not a single line.
        AccountKeyInvalid => "LIST_ACCOUNT_KEY_INVALID",
        /// The provider refused the key the member supplied.
        AccountKeyRejected => "LIST_ACCOUNT_KEY_REJECTED",
        /// The address the link was started from is not a usable origin.
        AccountLinkOriginInvalid => "LIST_ACCOUNT_LINK_ORIGIN_INVALID",
        /// Too many account links are waiting to be finished.
        AccountLinksTooMany => "LIST_ACCOUNT_LINKS_TOO_MANY",
        /// The provider's answer to an account link is empty or oversized.
        AccountLinkResultInvalid => "LIST_ACCOUNT_LINK_RESULT_INVALID",
        /// An account link's answer came from a different issuer than the provider.
        AccountLinkIssuerInvalid => "LIST_ACCOUNT_LINK_ISSUER_INVALID",
        /// A link that finishes by redirect was asked to poll.
        AccountLinkNotPolled => "LIST_ACCOUNT_LINK_NOT_POLLED",
        /// This instance has no way to authenticate list accounts.
        AccountAuthUnavailable => "LIST_ACCOUNT_AUTH_UNAVAILABLE",
        /// The member or the provider declined the sign-in.
        AccountAuthAccessDenied => "LIST_ACCOUNT_AUTH_ACCESS_DENIED",
        /// The provider did not accept the approval or code the sign-in ended with.
        AccountAuthAuthorizationFailed => "LIST_ACCOUNT_AUTH_AUTHORIZATION_FAILED",
        /// This instance is already handling as many account sign-ins as it allows.
        AccountAuthBusy => "LIST_ACCOUNT_AUTH_BUSY",
        /// The sign-in relay did not recognise this instance.
        AccountAuthInstanceAuthRequired => "LIST_ACCOUNT_AUTH_INSTANCE_AUTH_REQUIRED",
        /// This instance could not prove its identity to the sign-in relay.
        AccountAuthInstanceAuthUnavailable => "LIST_ACCOUNT_AUTH_INSTANCE_AUTH_UNAVAILABLE",
        /// The instance's own provider app has an unusable callback address.
        AccountAuthInvalidProviderApp => "LIST_ACCOUNT_AUTH_INVALID_PROVIDER_APP",
        /// The provider's answer to a sign-in was malformed or out of bounds.
        AccountAuthInvalidProviderResponse => "LIST_ACCOUNT_AUTH_INVALID_PROVIDER_RESPONSE",
        /// A value in the sign-in request was empty, oversized or malformed.
        AccountAuthInvalidRequest => "LIST_ACCOUNT_AUTH_INVALID_REQUEST",
        /// The provider's sign-in is not set up, or its app credentials were refused.
        AccountAuthProviderNotConfigured => "LIST_ACCOUNT_AUTH_PROVIDER_NOT_CONFIGURED",
        /// The provider refused the sign-in without saying why.
        AccountAuthProviderRejected => "LIST_ACCOUNT_AUTH_PROVIDER_REJECTED",
        /// The provider could not answer the sign-in.
        AccountAuthProviderUnavailable => "LIST_ACCOUNT_AUTH_PROVIDER_UNAVAILABLE",
        /// The provider or the relay asked for fewer sign-in requests.
        AccountAuthRateLimited => "LIST_ACCOUNT_AUTH_RATE_LIMITED",
        /// The provider no longer accepts the grant or code the sign-in presented.
        AccountAuthReconnectRequired => "LIST_ACCOUNT_AUTH_RECONNECT_REQUIRED",
        /// The sign-in relay could not answer.
        AccountAuthRelayUnavailable => "LIST_ACCOUNT_AUTH_RELAY_UNAVAILABLE",
        /// This instance could not reach the provider or the relay.
        AccountAuthTransportUnavailable => "LIST_ACCOUNT_AUTH_TRANSPORT_UNAVAILABLE",
        /// The provider's sign-in does not finish by exchanging a code.
        AccountAuthUnsupportedExchange => "LIST_ACCOUNT_AUTH_UNSUPPORTED_EXCHANGE",
        /// The provider's sign-in does not finish by polling.
        AccountAuthUnsupportedPoll => "LIST_ACCOUNT_AUTH_UNSUPPORTED_POLL",
        /// This instance has no sign-in for the provider.
        AccountAuthUnsupportedProvider => "LIST_ACCOUNT_AUTH_UNSUPPORTED_PROVIDER",
        /// The provider's sign-in does not take an instance-owned app.
        AccountAuthUnsupportedProviderApp => "LIST_ACCOUNT_AUTH_UNSUPPORTED_PROVIDER_APP",
        /// The provider does not take an instance-owned app.
        ProviderAppUnsupported => "LIST_PROVIDER_APP_UNSUPPORTED",
        /// A provider app's redirect URI is not a URL.
        ProviderAppRedirectInvalid => "LIST_PROVIDER_APP_REDIRECT_INVALID",
        /// A provider app is missing its client ID, a required secret, or a usable
        /// account callback URI.
        ProviderAppIncomplete => "LIST_PROVIDER_APP_INCOMPLETE",
        /// The key is not a server-wide setting of the list provider.
        ProviderSettingUnknown => "LIST_PROVIDER_SETTING_UNKNOWN",
        /// List owner was not found.
        OwnerNotFound => "LIST_OWNER_NOT_FOUND",
        /// List owner is disabled.
        OwnerDisabled => "LIST_OWNER_DISABLED",
        /// Title was not found.
        TitleNotFound => "LIST_TITLE_NOT_FOUND",
        /// List provider was not found.
        ProviderNotFound => "LIST_PROVIDER_NOT_FOUND",
        /// List subscription was not found.
        SubscriptionNotFound => "LIST_SUBSCRIPTION_NOT_FOUND",
        /// List exclusion was not found.
        ExclusionNotFound => "LIST_EXCLUSION_NOT_FOUND",
        /// User was not found.
        UserNotFound => "LIST_USER_NOT_FOUND",
        /// List subscription changed was not found.
        SubscriptionChangedNotFound => "LIST_SUBSCRIPTION_CHANGED_NOT_FOUND",
        /// Add and search need title management permission.
        AddSearchNeedTitleManagementPermission => "LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION",
        /// Departure changes need title management permission.
        DepartureChangesNeedTitleManagementPermission => "LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION",
        /// List account was not found.
        AccountNotFound => "LIST_ACCOUNT_NOT_FOUND",
        /// List account link was not found.
        AccountLinkNotFound => "LIST_ACCOUNT_LINK_NOT_FOUND",
        /// Could not start account link.
        CouldNotStartAccountLink => "LIST_COULD_NOT_START_ACCOUNT_LINK",
        /// Account is disabled.
        AccountDisabled => "LIST_ACCOUNT_DISABLED",
        /// Personal lists are not allowed for this member.
        PersonalListsNotAllowedMember => "LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER",
        /// The list provider asked for fewer requests.
        SourceRateLimited => "LIST_SOURCE_RATE_LIMITED",
        /// The list provider could not be reached.
        SourceUnavailable => "LIST_SOURCE_UNAVAILABLE",
        /// The provider did not return a readable list.
        SourceFailed => "LIST_SOURCE_FAILED",
    }
}

/// A lists validation failure naming `reason`. `message` stays the sentence
/// shown where no translation is known and written to logs.
pub fn refused(reason: ListReason, message: impl Into<String>) -> AppError {
    AppError::validation_refused(reason, message)
}

/// [`refused`] carrying the values a client needs, each as its own extension.
pub fn refused_with_facts(
    reason: ListReason,
    message: impl Into<String>,
    facts: Vec<crate::RefusalFact>,
) -> AppError {
    AppError::validation_refused_with_facts(reason, message, facts)
}

#[cfg(all(test, unit_test_group = "3"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_is_a_distinct_lists_name_in_screaming_snake() {
        let distinct = ListReason::CODES.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            ListReason::ALL.len(),
            "a reason is listed twice"
        );
        for (reason, listed) in ListReason::CODES.iter().zip(ListReason::ALL) {
            assert_eq!(ListReason::parse(reason), Some(*listed));
            assert!(reason.starts_with("LIST_"), "{reason}");
            assert!(
                reason
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{reason}"
            );
            assert!(!reason.ends_with('_') && !reason.contains("__"), "{reason}");
        }
    }

    #[test]
    fn a_refusal_reads_as_the_validation_failure_it_is() {
        let error = refused(ListReason::AlreadyFollowed, "this list is already followed");
        assert_eq!(
            error.to_string(),
            "validation: this list is already followed"
        );
        assert_eq!(error.validation_reason(), Some("LIST_ALREADY_FOLLOWED"));
        assert_eq!(
            AppError::Validation("this list is already followed".into()).validation_reason(),
            None
        );
    }

    #[test]
    fn a_code_of_no_lists_condition_reads_as_none() {
        assert_eq!(ListReason::parse("LIST_NOT_A_REASON"), None);
        let other = AppError::validation_refused(crate::LibraryReason::RootDuplicated, "no");
        assert_eq!(ListReason::of(&other), None);
    }
}
