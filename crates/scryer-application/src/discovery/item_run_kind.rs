//! What produced a stored or built discovery item.

crate::reason_codes! {
    /// The kind of run an item came from. Items built on the spot, outside a
    /// run, name what they were built from.
    pub enum DiscoveryItemRunKind {
        /// The feed every instance reads.
        PublicFeed => "public_feed",
        /// A full recommendation run over the library.
        ContextSnapshot => "context_snapshot",
        /// A recommendation run over what changed since the last one.
        ContextIncremental => "context_incremental",
        /// The titles stored as alike to one library title.
        TitleMoreLikeThis => "title_more_like_this",
        /// A row of a member's watchlist, with no stored item behind it.
        Watchlist => "watchlist",
        /// A gateway title, with no stored item behind it.
        GatewayTitle => "gateway_title",
    }
}

/// A run kind read from storage; one a newer build wrote is kept as written.
pub type StoredDiscoveryItemRunKind = crate::reason_codes::StoredReason<DiscoveryItemRunKind>;

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn stored_run_kinds_keep_their_text() {
        assert_eq!(
            DiscoveryItemRunKind::CODES,
            [
                "public_feed",
                "context_snapshot",
                "context_incremental",
                "title_more_like_this",
                "watchlist",
                "gateway_title",
            ]
        );
        for kind in DiscoveryItemRunKind::ALL {
            assert_eq!(
                StoredDiscoveryItemRunKind::parse(kind.code()).known(),
                Some(*kind)
            );
        }
        let newer = StoredDiscoveryItemRunKind::parse("library_context");
        assert_eq!(newer.known(), None);
        assert_eq!(newer.code(), "library_context");
    }
}
