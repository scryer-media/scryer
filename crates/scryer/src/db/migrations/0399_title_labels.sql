-- A title's labels leave its tag bag for rows keyed by the tag registry's id,
-- in the order the title holds them. A series movie's labels do the same.
-- Renaming a tag now changes one registry row; deleting one cascades.
--
-- The upgrade hook fills both tables from the bags, registering any label the
-- registry does not define yet. The `tags` columns stay as they are, unread.

CREATE TABLE title_tags (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES title_tag_definitions(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    PRIMARY KEY (title_id, tag_id)
);

CREATE INDEX idx_title_tags_tag ON title_tags(tag_id, title_id);

CREATE TABLE series_movie_link_tags (
    series_movie_link_id TEXT NOT NULL REFERENCES series_movie_links(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES title_tag_definitions(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    PRIMARY KEY (series_movie_link_id, tag_id)
);

CREATE INDEX idx_series_movie_link_tags_tag
    ON series_movie_link_tags(tag_id, series_movie_link_id);

-- Labels by owner, without an `id` column of their own, so a title read can
-- aggregate them with a subquery that names its own row's `id` unqualified.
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

-- Each owner's labels as one JSON list in order, read by a title read as
-- `(SELECT labels FROM title_label_lists WHERE title_id = id)`.
CREATE VIEW title_label_lists AS
SELECT title_tags.title_id,
       json_group_array(title_tag_definitions.label ORDER BY title_tags.position) AS labels
  FROM title_tags
  JOIN title_tag_definitions ON title_tag_definitions.id = title_tags.tag_id
 GROUP BY title_tags.title_id;

CREATE VIEW series_movie_link_label_lists AS
SELECT series_movie_link_tags.series_movie_link_id,
       json_group_array(title_tag_definitions.label ORDER BY series_movie_link_tags.position) AS labels
  FROM series_movie_link_tags
  JOIN title_tag_definitions ON title_tag_definitions.id = series_movie_link_tags.tag_id
 GROUP BY series_movie_link_tags.series_movie_link_id;
