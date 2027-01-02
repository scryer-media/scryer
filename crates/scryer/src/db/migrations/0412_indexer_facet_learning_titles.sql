-- The titles behind an `indexer_facet_learning` row, oldest first by position,
-- in place of the JSON list in its `empty_title_ids` column, which nothing
-- reads any more.
CREATE TABLE indexer_facet_learning_titles (
    indexer_id TEXT NOT NULL,
    facet TEXT NOT NULL,
    title_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY (indexer_id, facet, title_id),
    FOREIGN KEY (indexer_id, facet)
        REFERENCES indexer_facet_learning(indexer_id, facet) ON DELETE CASCADE
) WITHOUT ROWID;
