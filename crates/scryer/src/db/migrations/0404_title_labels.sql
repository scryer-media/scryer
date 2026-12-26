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

-- Each owner's labels as one JSON list in order, read by a title read as
-- `(SELECT labels FROM title_label_lists WHERE title_id = id)`. The list is a
-- subquery of the owner's own row, not a grouped join: SQLite does not push
-- the owner's id into a grouped view and would build every owner's list to
-- read one. CROSS JOIN keeps the owner's rows on the outside of the join, so
-- the registry is searched by id and never scanned. The views have no `id` column, so that `id` is the title's.
CREATE VIEW title_label_lists AS
SELECT owner.id AS title_id,
       (SELECT json_group_array(title_tag_definitions.label ORDER BY title_tags.position)
           FROM title_tags
           CROSS JOIN title_tag_definitions ON title_tag_definitions.id = title_tags.tag_id
          WHERE title_tags.title_id = owner.id) AS labels
  FROM titles AS owner;

CREATE VIEW series_movie_link_label_lists AS
SELECT owner.id AS series_movie_link_id,
       (SELECT json_group_array(title_tag_definitions.label ORDER BY series_movie_link_tags.position)
           FROM series_movie_link_tags
           CROSS JOIN title_tag_definitions ON title_tag_definitions.id = series_movie_link_tags.tag_id
          WHERE series_movie_link_tags.series_movie_link_id = owner.id) AS labels
  FROM series_movie_links AS owner;
