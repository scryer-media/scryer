//! The decision codes stored rows carry.

use super::release_search::ReleaseAutoDecisionCode;

/// Why a stored release decision or a held release ended up as it did: an
/// automatic search's decision, or one of the codes only a stored row has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedReleaseDecisionCode {
    Auto(ReleaseAutoDecisionCode),
    /// Recorded by earlier versions: accepted with nothing in the way.
    AcceptInitial,
    /// Recorded by earlier versions: accepted as an upgrade.
    AcceptUpgrade,
    /// Recorded by earlier versions: not enough better than the existing file.
    RejectInsufficientDelta,
    /// Recorded by earlier versions: too soon after the last grab.
    RejectCooldown,
    /// Recorded by earlier versions: the quality profile does not allow it.
    RejectNotAllowed,
    /// A held release was dropped because nothing wants it any more.
    WantedItemMissing,
    /// A held release was refused when its wait ended.
    PendingReleaseRejected,
    /// A held release failed when its wait ended.
    PendingReleaseProcessingError,
    /// A held release was dropped because another grab covers it.
    GrabbedOverlapRetired,
}

impl RecordedReleaseDecisionCode {
    /// The codes no automatic search records today.
    pub const STORED_ONLY: [Self; 9] = [
        Self::AcceptInitial,
        Self::AcceptUpgrade,
        Self::RejectInsufficientDelta,
        Self::RejectCooldown,
        Self::RejectNotAllowed,
        Self::WantedItemMissing,
        Self::PendingReleaseRejected,
        Self::PendingReleaseProcessingError,
        Self::GrabbedOverlapRetired,
    ];

    /// The code as stored and sent.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto(code) => code.as_str(),
            Self::AcceptInitial => "accept_initial",
            Self::AcceptUpgrade => "accept_upgrade",
            Self::RejectInsufficientDelta => "reject_insufficient_delta",
            Self::RejectCooldown => "reject_cooldown",
            Self::RejectNotAllowed => "reject_not_allowed",
            Self::WantedItemMissing => "wanted_item_missing",
            Self::PendingReleaseRejected => "pending_release_rejected",
            Self::PendingReleaseProcessingError => "pending_release_processing_error",
            Self::GrabbedOverlapRetired => "grabbed_overlap_retired",
        }
    }

    /// `None` for a code this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        ReleaseAutoDecisionCode::parse(code)
            .map(Self::Auto)
            .or_else(|| {
                Self::STORED_ONLY
                    .into_iter()
                    .find(|known| known.as_str() == code)
            })
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    #[test]
    fn stored_codes_read_back_and_unknown_ones_do_not() {
        assert_eq!(
            RecordedReleaseDecisionCode::parse("title_mismatch"),
            Some(RecordedReleaseDecisionCode::Auto(
                ReleaseAutoDecisionCode::TitleMismatch
            ))
        );
        for code in RecordedReleaseDecisionCode::STORED_ONLY {
            assert_eq!(ReleaseAutoDecisionCode::parse(code.as_str()), None);
            assert_eq!(
                RecordedReleaseDecisionCode::parse(code.as_str()),
                Some(code)
            );
        }
        for unknown in ["", "TITLE_MISMATCH", "something_newer"] {
            assert_eq!(RecordedReleaseDecisionCode::parse(unknown), None);
        }
    }
}
