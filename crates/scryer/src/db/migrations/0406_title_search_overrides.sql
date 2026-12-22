-- A title's search languages and aliases leave its tag bag for ordered child
-- rows. `search_languages_override` set with no language rows is an explicit
-- override that searches in none. Aliases keep their case and order. The
-- upgrade hook fills them from the bags.

ALTER TABLE titles ADD COLUMN search_languages_override INTEGER NOT NULL DEFAULT 0;

CREATE TABLE title_search_languages (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    language TEXT NOT NULL,
    PRIMARY KEY (title_id, position)
);

CREATE TABLE title_search_aliases (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    alias TEXT NOT NULL,
    PRIMARY KEY (title_id, position)
);

-- Each title's languages and aliases as one JSON list in order, read by a
-- title read the same way as its labels.
CREATE VIEW title_search_language_lists AS
SELECT owner.id AS title_id,
       (SELECT json_group_array(language ORDER BY position)
           FROM title_search_languages
          WHERE title_search_languages.title_id = owner.id) AS languages
  FROM titles AS owner;

CREATE VIEW title_search_alias_lists AS
SELECT owner.id AS title_id,
       (SELECT json_group_array(alias ORDER BY position)
           FROM title_search_aliases
          WHERE title_search_aliases.title_id = owner.id) AS aliases
  FROM titles AS owner;
