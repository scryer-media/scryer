-- Why a discovery item is there, as its DiscoveryTopReason code. Nullable:
-- items written before this release, and items with no reason, carry none.
-- Adding a nullable column without a default rewrites no rows.
ALTER TABLE discovery_items ADD COLUMN top_reason SMALLINT;

-- Each discovery item's rank components, packed into one blob and read one
-- item at a time. The row goes with its item. discovery_item_rank_components
-- is no longer written or read; its rows go with their items as runs are
-- replaced and pruned.
CREATE TABLE discovery_item_rank_blobs (
    item_id TEXT PRIMARY KEY NOT NULL REFERENCES discovery_items(id) ON DELETE CASCADE,
    components BYTEA NOT NULL
);
