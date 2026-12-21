-- A discovery title's content ratings, one row per country and one per
-- certification, in place of the JSON list in
-- `discovery_titles.content_ratings_json`, which nothing reads any more. The
-- upgrade hook fills them, so the discovery conditions read the same ratings
-- before the next discovery run as after it.
CREATE TABLE discovery_title_content_ratings (
    discovery_title_id text NOT NULL REFERENCES discovery_titles(id) ON DELETE CASCADE,
    sort_index integer NOT NULL,
    country text NOT NULL,
    age_rating integer,
    age_rating_source text,
    PRIMARY KEY (discovery_title_id, sort_index)
);

CREATE TABLE discovery_title_content_certifications (
    discovery_title_id text NOT NULL,
    sort_index integer NOT NULL,
    position integer NOT NULL,
    country text NOT NULL,
    value text NOT NULL,
    source text NOT NULL,
    release_type integer,
    PRIMARY KEY (discovery_title_id, sort_index, position),
    FOREIGN KEY (discovery_title_id, sort_index)
        REFERENCES discovery_title_content_ratings(discovery_title_id, sort_index)
        ON DELETE CASCADE
);
