-- A title's search languages and aliases leave its tag bag for ordered child
-- rows; see the SQLite file.

ALTER TABLE titles ADD COLUMN search_languages_override boolean NOT NULL DEFAULT false;

CREATE TABLE title_search_languages (
    title_id text NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    position integer NOT NULL,
    language text NOT NULL,
    PRIMARY KEY (title_id, position)
);

CREATE TABLE title_search_aliases (
    title_id text NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    position integer NOT NULL,
    alias text NOT NULL,
    PRIMARY KEY (title_id, position)
);

-- Each title's languages and aliases as one JSON list in order; see the
-- SQLite file.
CREATE VIEW title_search_language_lists AS
SELECT owner.id AS title_id,
       (SELECT jsonb_agg(language ORDER BY position)
           FROM title_search_languages
          WHERE title_search_languages.title_id = owner.id) AS languages
  FROM titles AS owner;

CREATE VIEW title_search_alias_lists AS
SELECT owner.id AS title_id,
       (SELECT jsonb_agg(alias ORDER BY position)
           FROM title_search_aliases
          WHERE title_search_aliases.title_id = owner.id) AS aliases
  FROM titles AS owner;
