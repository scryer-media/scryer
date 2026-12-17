-- Every poster and background the metadata gateway lists for a title, best
-- first by `rank`. `titles.poster_url` and `titles.background_url` are
-- resolved from these rows: the title's choice when it has one and the host
-- still serves it, otherwise the lowest-ranked listed row the host serves.
-- `listed = 0` keeps a chosen row the gateway stopped listing; no other
-- unlisted row is kept. `unavailable_at` records that the image host refused
-- the address.
CREATE TABLE title_artworks (
    id TEXT PRIMARY KEY NOT NULL,
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('poster', 'fanart')),
    url TEXT NOT NULL,
    thumbnail_url TEXT,
    source TEXT NOT NULL,
    language TEXT,
    width INTEGER,
    height INTEGER,
    rank INTEGER NOT NULL,
    listed INTEGER NOT NULL DEFAULT 1,
    unavailable_at TEXT,
    UNIQUE (title_id, kind, url)
);

-- Lists one title's artwork of a kind in rank order.
CREATE INDEX idx_title_artworks_title_kind_rank
    ON title_artworks(title_id, kind, rank);

-- The artwork a user picked for a title, one per kind. It names a row of
-- `title_artworks` by id; that row is kept while the choice exists.
CREATE TABLE title_artwork_choices (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('poster', 'fanart')),
    artwork_id TEXT NOT NULL,
    chosen_by TEXT,
    chosen_at TEXT NOT NULL,
    PRIMARY KEY (title_id, kind)
);
