-- A discovery title's content ratings, one row per country and one per
-- certification, in place of the JSON list in
-- `discovery_titles.content_ratings_json`, which nothing reads any more. The
-- upgrade hook fills them, so the discovery conditions read the same ratings
-- before the next discovery run as after it.
CREATE TABLE discovery_title_content_ratings (
    discovery_title_id TEXT NOT NULL REFERENCES discovery_titles(id) ON DELETE CASCADE,
    sort_index INTEGER NOT NULL,
    country TEXT NOT NULL,
    age_rating INTEGER,
    age_rating_source TEXT,
    PRIMARY KEY (discovery_title_id, sort_index)
) WITHOUT ROWID;

CREATE TABLE discovery_title_content_certifications (
    discovery_title_id TEXT NOT NULL,
    sort_index INTEGER NOT NULL,
    position INTEGER NOT NULL,
    country TEXT NOT NULL,
    value TEXT NOT NULL,
    source TEXT NOT NULL,
    release_type INTEGER,
    PRIMARY KEY (discovery_title_id, sort_index, position),
    FOREIGN KEY (discovery_title_id, sort_index)
        REFERENCES discovery_title_content_ratings(discovery_title_id, sort_index)
        ON DELETE CASCADE
) WITHOUT ROWID;
