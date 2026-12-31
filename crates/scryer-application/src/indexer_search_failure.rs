//! Why a release search that reached no answer failed.
//!
//! The reason travels on [`AppError::TemporaryUnavailable`], so a client gets
//! `TEMPORARY_UNAVAILABLE` with the reason beside it and, when an indexer named
//! one, the delay before the next search. The sentence is for people only.

crate::reason_codes! {
    /// Why every indexer a search asked failed to answer it.
    pub enum IndexerSearchFailureReason {
        /// Every indexer that was asked failed, and at least one of them did so
        /// without asking for the search to be repeated later.
        AllFailed => "INDEXER_SEARCH_ALL_FAILED",
        /// Every indexer that was asked is asking to be left alone for a while: a
        /// rate limit, or a deferral with a delay.
        Deferred => "INDEXER_SEARCH_DEFERRED",
    }
}

impl IndexerSearchFailureReason {
    /// The stable code clients read.
    pub const fn as_str(self) -> &'static str {
        self.code()
    }
}

#[cfg(all(test, unit_test_group = "2"))]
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
