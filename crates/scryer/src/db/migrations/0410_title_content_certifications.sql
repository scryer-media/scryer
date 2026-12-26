-- The certifications of a title's content ratings, one row each, in place of
-- the JSON list in `title_content_ratings.certifications_json`, which nothing
-- reads any more. The upgrade hook fills them. `country` repeats the rating's
-- so the index can answer which titles hold a country's certification.
CREATE TABLE title_content_certifications (
    title_id TEXT NOT NULL,
    sort_index INTEGER NOT NULL,
    position INTEGER NOT NULL,
    country TEXT NOT NULL,
    value TEXT NOT NULL,
    source TEXT NOT NULL,
    release_type INTEGER,
    PRIMARY KEY (title_id, sort_index, position),
    FOREIGN KEY (title_id, sort_index)
        REFERENCES title_content_ratings(title_id, sort_index) ON DELETE CASCADE
) WITHOUT ROWID;
