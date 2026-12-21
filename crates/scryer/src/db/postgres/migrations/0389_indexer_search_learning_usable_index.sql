-- Tell whether an indexer has ever returned a usable result for a media facet
-- without reading every title it was asked about. The predicate is a literal,
-- so SQLite can use this partial index too.
CREATE INDEX IF NOT EXISTS idx_indexer_search_learning_usable
    ON indexer_search_learning(indexer_id, facet)
    WHERE usable_successes > 0;
