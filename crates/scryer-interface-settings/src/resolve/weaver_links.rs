use crate::weaver_links::{
    WeaverLinkAvailabilityValue, WeaverLinkPayload, WeaverLinkProblemPayload, WeaverLinkScopeValue,
};
use scryer_application::weaver_link::{WeaverLinkAvailability, WeaverLinkScope, WeaverLinkView};

impl From<WeaverLinkAvailability> for WeaverLinkAvailabilityValue {
    fn from(value: WeaverLinkAvailability) -> Self {
        match value {
            WeaverLinkAvailability::Available => Self::Available,
            WeaverLinkAvailability::NotAvailable => Self::NotAvailable,
            WeaverLinkAvailability::Unreachable => Self::Unreachable,
        }
    }
}

impl From<WeaverLinkScope> for WeaverLinkScopeValue {
    fn from(value: WeaverLinkScope) -> Self {
        match value {
            WeaverLinkScope::Read => Self::Read,
            WeaverLinkScope::Control => Self::Control,
            WeaverLinkScope::Admin => Self::Admin,
        }
    }
}

impl From<WeaverLinkView> for WeaverLinkPayload {
    fn from(view: WeaverLinkView) -> Self {
        Self {
            scope: view.scope.into(),
            linked_at: view.linked_at,
            problem: view.problem.map(|reason| WeaverLinkProblemPayload {
                reason: reason.code().to_string(),
                message: reason.sentence().to_string(),
            }),
        }
    }
}
