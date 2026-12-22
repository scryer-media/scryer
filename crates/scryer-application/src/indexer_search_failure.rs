//! Why a release search that reached no answer failed.
//!
//! The reason travels on [`AppError::TemporaryUnavailable`], so a client gets
//! `TEMPORARY_UNAVAILABLE` with the reason beside it and, when an indexer named
//! one, the delay before the next search. The sentence is for people only.

use crate::AppError;

/// Why every indexer a search asked failed to answer it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IndexerSearchFailureReason {
    /// Every indexer that was asked failed, and at least one of them did so
    /// without asking for the search to be repeated later.
    AllFailed,
    /// Every indexer that was asked is asking to be left alone for a while: a
    /// rate limit, or a deferral with a delay.
    Deferred,
}

impl IndexerSearchFailureReason {
    /// Every reason, in declaration order.
    pub const ALL: &[Self] = &[Self::AllFailed, Self::Deferred];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AllFailed => "INDEXER_SEARCH_ALL_FAILED",
            Self::Deferred => "INDEXER_SEARCH_DEFERRED",
        }
    }

    /// The reason a wire string names, or `None` for any other string.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|reason| reason.as_str() == value)
    }

    /// The reason `error` carries, or `None` when it is not a failed search.
    pub fn of(error: &AppError) -> Option<Self> {
        error.reason().and_then(Self::parse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_strings_are_fixed_and_read_back() {
        assert_eq!(
            IndexerSearchFailureReason::AllFailed.as_str(),
            "INDEXER_SEARCH_ALL_FAILED"
        );
        assert_eq!(
            IndexerSearchFailureReason::Deferred.as_str(),
            "INDEXER_SEARCH_DEFERRED"
        );
        for reason in IndexerSearchFailureReason::ALL {
            assert_eq!(
                IndexerSearchFailureReason::parse(reason.as_str()),
                Some(*reason)
            );
        }
        assert_eq!(IndexerSearchFailureReason::parse("INDEXER_SEARCH"), None);
    }
}
