use scryer_media_auth::{Error as OAuthError, ProviderErrorCode, Reason};

use super::WeaverLinkBreak;

/// Why linking to a Weaver, or using the link, did not work. The code of each
/// is API once released.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeaverLinkReason {
    /// This Weaver has no usable authorization server document: it is too old
    /// to be linked, or something else answers at its address.
    NotAvailable,
    /// Weaver could not be reached, or could not answer right now.
    Unreachable,
    /// The download client is not a Weaver.
    ClientNotWeaver,
    /// The download client's own address is missing or not an http(s) address.
    ClientAddressInvalid,
    /// The Weaver address for the browser is not an http(s) address.
    BrowserAddressInvalid,
    /// Scryer does not know the address Weaver should send the browser back
    /// to, or was opened at another address than its public one.
    PublicAddressRequired,
    /// The connection was not started in this browser, was already used, or
    /// took too long.
    FlowExpired,
    /// Too many connections are waiting for an answer; try again shortly.
    Busy,
    /// The person at Weaver declined.
    Denied,
    /// Weaver refused the request to connect before anyone could decide.
    AuthorizationRefused,
    /// The person who started it may no longer change download clients.
    PermissionLost,
    /// Weaver would not register Scryer as an app.
    RegistrationRefused,
    /// Weaver answered, but not with something Scryer can use.
    AnswerInvalid,
    /// Weaver ended the link: it was removed there, left unused too long, or
    /// its token was used twice.
    Ended,
    /// Weaver no longer knows Scryer as a registered app.
    ClientRejected,
    /// The download client now points at another address than the Weaver that
    /// issued the link.
    AddressChanged,
    /// Weaver does not let a linked app do this: an older one lists its
    /// categories only for an administrator.
    AccessInsufficient,
    /// Scryer failed to finish the connection itself.
    Failed,
}

impl WeaverLinkReason {
    pub const ALL: [Self; 18] = [
        Self::NotAvailable,
        Self::Unreachable,
        Self::ClientNotWeaver,
        Self::ClientAddressInvalid,
        Self::BrowserAddressInvalid,
        Self::PublicAddressRequired,
        Self::FlowExpired,
        Self::Busy,
        Self::Denied,
        Self::AuthorizationRefused,
        Self::PermissionLost,
        Self::RegistrationRefused,
        Self::AnswerInvalid,
        Self::Ended,
        Self::ClientRejected,
        Self::AddressChanged,
        Self::AccessInsufficient,
        Self::Failed,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::NotAvailable => "WEAVER_LINK_NOT_AVAILABLE",
            Self::Unreachable => "WEAVER_LINK_UNREACHABLE",
            Self::ClientNotWeaver => "WEAVER_LINK_CLIENT_NOT_WEAVER",
            Self::ClientAddressInvalid => "WEAVER_LINK_CLIENT_ADDRESS_INVALID",
            Self::BrowserAddressInvalid => "WEAVER_LINK_BROWSER_ADDRESS_INVALID",
            Self::PublicAddressRequired => "WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED",
            Self::FlowExpired => "WEAVER_LINK_FLOW_EXPIRED",
            Self::Busy => "WEAVER_LINK_BUSY",
            Self::Denied => "WEAVER_LINK_DENIED",
            Self::AuthorizationRefused => "WEAVER_LINK_AUTHORIZATION_REFUSED",
            Self::PermissionLost => "WEAVER_LINK_PERMISSION_LOST",
            Self::RegistrationRefused => "WEAVER_LINK_REGISTRATION_REFUSED",
            Self::AnswerInvalid => "WEAVER_LINK_ANSWER_INVALID",
            Self::Ended => "WEAVER_LINK_ENDED",
            Self::ClientRejected => "WEAVER_LINK_CLIENT_REJECTED",
            Self::AddressChanged => "WEAVER_LINK_ADDRESS_CHANGED",
            Self::AccessInsufficient => "WEAVER_LINK_ACCESS_INSUFFICIENT",
            Self::Failed => "WEAVER_LINK_FAILED",
        }
    }

    /// The English sentence a client shows for a code it does not know.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NotAvailable => "this Weaver does not support linking; use an API key",
            Self::Unreachable => "Weaver could not be reached",
            Self::ClientNotWeaver => "only a Weaver download client can be linked",
            Self::ClientAddressInvalid => "the download client's address is not valid",
            Self::BrowserAddressInvalid => "the Weaver address for the browser is not valid",
            Self::PublicAddressRequired => {
                "open Scryer at its public URL to connect, or correct the public URL"
            }
            Self::FlowExpired => "the connection expired or was started in another browser",
            Self::Busy => "too many connections are waiting; try again shortly",
            Self::Denied => "access was declined at Weaver",
            Self::AuthorizationRefused => "Weaver refused the request to connect",
            Self::PermissionLost => "you may no longer change download clients",
            Self::RegistrationRefused => "Weaver would not register Scryer",
            Self::AnswerInvalid => "Weaver sent an answer Scryer cannot use",
            Self::Ended => "the link was ended at Weaver; connect again",
            Self::ClientRejected => "Weaver no longer knows Scryer; connect again",
            Self::AddressChanged => {
                "the download client points at another Weaver than the one it is linked to"
            }
            Self::AccessInsufficient => {
                "Weaver does not let a connected app do this; update Weaver"
            }
            Self::Failed => "Scryer could not finish the connection",
        }
    }

    /// The reason for a failed exchange with Weaver.
    pub fn from_oauth(error: &OAuthError) -> Self {
        match error {
            OAuthError::AuthorizationRefused {
                code: ProviderErrorCode::AccessDenied,
                ..
            } => return Self::Denied,
            OAuthError::ProviderHttpStatus {
                status: 408 | 429 | 500..,
                ..
            } => return Self::Unreachable,
            _ => {}
        }
        match error.reason() {
            Reason::ProviderUnreachable
            | Reason::ProviderTimeout
            | Reason::ProviderTls
            | Reason::ProviderAddressRefused
            | Reason::ProviderUnavailable => Self::Unreachable,
            Reason::IssuerInvalid => Self::ClientAddressInvalid,
            Reason::ServerMetadataInvalid
            | Reason::ServerMetadataIssuerMismatch
            | Reason::ServerMetadataUnsupported
            | Reason::EndpointOriginMismatch
            | Reason::EndpointNotOffered => Self::NotAvailable,
            Reason::StateMismatch => Self::FlowExpired,
            Reason::AuthorizationRefused => Self::AuthorizationRefused,
            Reason::RegistrationRefused => Self::RegistrationRefused,
            Reason::GrantInvalid => Self::Ended,
            Reason::ClientRejected => Self::ClientRejected,
            Reason::ProviderHttpStatus
            | Reason::ResponseTooLarge
            | Reason::ResponseMalformed
            | Reason::CallbackMalformed
            | Reason::IssuerParameterMissing
            | Reason::IssuerParameterMismatch
            | Reason::TokenRequestRefused
            | Reason::TokenResponseInvalid
            | Reason::RegistrationResponseInvalid
            | Reason::RevocationRefused => Self::AnswerInvalid,
            // Scryer's own part, and the identity checks linking never makes.
            Reason::ClientIdInvalid
            | Reason::ClientSecretInvalid
            | Reason::RedirectUriInvalid
            | Reason::ScopeInvalid
            | Reason::EndpointInvalid
            | Reason::PkceVerifierInvalid
            | Reason::PkceChallengeInvalid
            | Reason::GroupsClaimNameInvalid
            | Reason::CaCertificateInvalid
            | Reason::DiscoveryInvalid
            | Reason::DiscoveryIssuerMismatch
            | Reason::DiscoveryUnsupported
            | Reason::JwksInvalid
            | Reason::KeyUnknown
            | Reason::TokenMalformed
            | Reason::TokenHeaderUnsupported
            | Reason::TokenTypeRejected
            | Reason::TokenAlgorithmRejected
            | Reason::TokenSignatureInvalid
            | Reason::TokenIssuerMismatch
            | Reason::TokenAudienceMismatch
            | Reason::TokenAzpMismatch
            | Reason::TokenExpired
            | Reason::TokenNotYetValid
            | Reason::TokenTooOld
            | Reason::TokenClaimMissing
            | Reason::TokenClaimInvalid
            | Reason::NonceMismatch
            | Reason::AtHashMismatch
            | Reason::AuthTimeTooOld
            | Reason::AuthTimeBeforeRequest
            | Reason::UserInfoSubjectMismatch
            | Reason::UserInfoFormatUnsupported
            | Reason::LogoutNotSupported
            | Reason::PostLogoutRedirectInvalid
            | Reason::LogoutTokenEventMissing
            | Reason::LogoutTokenNoncePresent
            | Reason::LogoutTokenSubjectMissing
            | Reason::LogoutTokenSessionOnly
            | Reason::LogoutTokenRepeated
            | Reason::RandomUnavailable => Self::Failed,
        }
    }

    /// [`Self::from_oauth`] for the metadata document, where any answer that
    /// is not the document means this Weaver cannot be linked.
    pub fn from_metadata(error: &OAuthError) -> Self {
        match Self::from_oauth(error) {
            Self::AnswerInvalid => Self::NotAvailable,
            other => other,
        }
    }

    pub fn refused(self) -> crate::AppError {
        crate::AppError::validation_refused(self.code(), self.sentence())
    }
}

impl From<WeaverLinkBreak> for WeaverLinkReason {
    fn from(value: WeaverLinkBreak) -> Self {
        match value {
            WeaverLinkBreak::Ended => Self::Ended,
            WeaverLinkBreak::ClientRejected => Self::ClientRejected,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_media_auth::Endpoint;

    #[test]
    fn every_reason_has_its_own_code() {
        let mut seen = std::collections::HashSet::new();
        for reason in WeaverLinkReason::ALL {
            let code = reason.code();
            assert!(code.starts_with("WEAVER_LINK_"), "{code}");
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{code}"
            );
            assert!(seen.insert(code), "{code} is used twice");
        }
    }

    #[test]
    fn a_server_that_cannot_answer_now_is_not_one_without_linking() {
        let status = |status| OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::ServerMetadata,
            status,
        };
        for (error, expected) in [
            (status(404), WeaverLinkReason::NotAvailable),
            (status(302), WeaverLinkReason::NotAvailable),
            (status(429), WeaverLinkReason::Unreachable),
            (status(503), WeaverLinkReason::Unreachable),
            (
                OAuthError::ProviderTimeout {
                    endpoint: Endpoint::ServerMetadata,
                },
                WeaverLinkReason::Unreachable,
            ),
            (
                OAuthError::ServerMetadataIssuerMismatch,
                WeaverLinkReason::NotAvailable,
            ),
        ] {
            assert_eq!(WeaverLinkReason::from_metadata(&error), expected);
        }
    }
}
