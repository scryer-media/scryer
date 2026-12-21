-- A title's labels leave its tag bag for rows keyed by the tag registry's id;
-- see the SQLite file.

CREATE TABLE title_tags (
    title_id text NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    tag_id text NOT NULL REFERENCES title_tag_definitions(id) ON DELETE CASCADE,
    position integer NOT NULL,
    PRIMARY KEY (title_id, tag_id)
);

CREATE INDEX idx_title_tags_tag ON title_tags(tag_id, title_id);

CREATE TABLE series_movie_link_tags (
    series_movie_link_id text NOT NULL REFERENCES series_movie_links(id) ON DELETE CASCADE,
    tag_id text NOT NULL REFERENCES title_tag_definitions(id) ON DELETE CASCADE,
    position integer NOT NULL,
    PRIMARY KEY (series_movie_link_id, tag_id)
);

CREATE INDEX idx_series_movie_link_tags_tag
    ON series_movie_link_tags(tag_id, series_movie_link_id);

CREATE VIEW title_tag_labels AS
SELECT title_tags.title_id, title_tags.position, title_tag_definitions.label
  FROM title_tags
  JOIN title_tag_definitions ON title_tag_definitions.id = title_tags.tag_id;

CREATE VIEW series_movie_link_tag_labels AS
SELECT series_movie_link_tags.series_movie_link_id,
       series_movie_link_tags.position,
       title_tag_definitions.label
  FROM series_movie_link_tags
  JOIN title_tag_definitions ON title_tag_definitions.id = series_movie_link_tags.tag_id;

-- Each owner's labels as one JSON list in order; see the SQLite file.
CREATE VIEW title_label_lists AS
SELECT title_tags.title_id,
       jsonb_agg(title_tag_definitions.label ORDER BY title_tags.position) AS labels
  FROM title_tags
  JOIN title_tag_definitions ON title_tag_definitions.id = title_tags.tag_id
 GROUP BY title_tags.title_id;

CREATE VIEW series_movie_link_label_lists AS
SELECT series_movie_link_tags.series_movie_link_id,
       jsonb_agg(title_tag_definitions.label ORDER BY series_movie_link_tags.position) AS labels
  FROM series_movie_link_tags
  JOIN title_tag_definitions ON title_tag_definitions.id = series_movie_link_tags.tag_id
 GROUP BY series_movie_link_tags.series_movie_link_id;
