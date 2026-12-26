-- The certifications of a title's content ratings, one row each, in place of
-- the JSON list in `title_content_ratings.certifications_json`, which nothing
-- reads any more. The upgrade hook fills them. `country` repeats the rating's
-- so the index can answer which titles hold a country's certification.
CREATE TABLE title_content_certifications (
    title_id text NOT NULL,
    sort_index integer NOT NULL,
    position integer NOT NULL,
    country text NOT NULL,
    value text NOT NULL,
    source text NOT NULL,
    release_type integer,
    PRIMARY KEY (title_id, sort_index, position),
    FOREIGN KEY (title_id, sort_index)
        REFERENCES title_content_ratings(title_id, sort_index) ON DELETE CASCADE
);
