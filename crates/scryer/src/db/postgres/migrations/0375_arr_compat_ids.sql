-- Integer ids for the Sonarr/Radarr compatibility API. Arr clients address
-- records by integer and keep those ids between calls; Scryer's rows are keyed
-- by text. Each row maps one Scryer record of one kind (title, episode, media
-- file, library root) to an integer allocated when the record is first served.
--
-- The serial sequence never issues a value twice, and a restore moves it past
-- the highest restored id. One sequence serves every kind, so an id names at
-- most one record of any kind.
--
-- Retention: rows are kept forever. A row is a few dozen bytes, there is at
-- most one per record ever served, and keeping it means an id a client still
-- holds for a deleted record keeps resolving to that record (and so to a
-- 404), never to another one.
CREATE TABLE IF NOT EXISTS arr_compat_ids (
    id BIGSERIAL PRIMARY KEY NOT NULL,
    kind TEXT NOT NULL,
    scryer_id TEXT NOT NULL,
    UNIQUE (kind, scryer_id)
);
