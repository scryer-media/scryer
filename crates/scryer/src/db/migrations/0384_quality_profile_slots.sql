-- A title can keep files under more than one quality profile. Its main
-- quality profile is resolved as before and is filed under the empty key ''.
-- A library can add further quality profiles, each under its own stable
-- non-empty key, and a title can switch one off or swap the quality profile
-- behind it. Both tables are configuration: their rows go with their library
-- or title (ON DELETE CASCADE) and nothing else prunes them.
--
-- quality_profile_id has no foreign key: saving a quality profile scope
-- deletes and rewrites its rows, which a key would either refuse or cascade.
CREATE TABLE library_quality_profile_slots (
    library_id TEXT NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    profile_slot TEXT NOT NULL CHECK (profile_slot <> ''),
    quality_profile_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    placement TEXT NOT NULL DEFAULT 'same_folder'
        CHECK (placement IN ('same_folder', 'second_root')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (library_id, profile_slot)
);

-- A library adds each quality profile at most once.
CREATE UNIQUE INDEX idx_library_quality_profile_slots_profile
    ON library_quality_profile_slots (library_id, quality_profile_id);

-- A title's own choice for one of its library's added quality profiles:
-- switched off, or filled by another quality profile. No row means the
-- library's choice stands.
CREATE TABLE title_quality_profile_slots (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    profile_slot TEXT NOT NULL CHECK (profile_slot <> ''),
    enabled INTEGER NOT NULL DEFAULT 1,
    quality_profile_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (title_id, profile_slot)
);

-- Every existing file, link and scope row belongs to the main quality
-- profile. The episode link carries its file's key so one primary per episode
-- can be one primary per episode and quality profile.
ALTER TABLE media_files ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
ALTER TABLE file_episode_map ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
DROP INDEX idx_file_episode_map_one_primary_per_episode;
CREATE UNIQUE INDEX idx_file_episode_map_one_primary_per_episode
    ON file_episode_map (episode_id, profile_slot)
    WHERE role = 'primary';

ALTER TABLE pending_releases ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
DROP INDEX idx_pending_releases_active_release_identity;
CREATE UNIQUE INDEX idx_pending_releases_active_release_identity
    ON pending_releases (release_identity, profile_slot)
    WHERE status IN ('waiting', 'standby', 'processing', 'needs_review');

ALTER TABLE download_submissions ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';

-- wanted_items holds one row per scope in a table constraint, which SQLite
-- can only change by rebuilding the table. release_decisions references it
-- and cascades from it, so its rows are held aside while wanted_items is
-- replaced and then written back; a decision whose scope no longer exists is
-- one the cascade would already have removed.
CREATE TABLE wanted_items_rebuild (
    id              TEXT NOT NULL PRIMARY KEY,
    title_id        TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    episode_id      TEXT REFERENCES episodes(id) ON DELETE CASCADE,
    media_type      TEXT NOT NULL,
    last_search_at  TEXT,
    status          TEXT NOT NULL DEFAULT 'wanted',
    grabbed_release TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    collection_id TEXT REFERENCES collections(id),
    series_movie_link_id TEXT REFERENCES series_movie_links(id),
    profile_slot TEXT NOT NULL DEFAULT '',
    UNIQUE(title_id, episode_id, profile_slot)
);
INSERT INTO wanted_items_rebuild
    (id, title_id, episode_id, media_type, last_search_at, status, grabbed_release,
     created_at, updated_at, collection_id, series_movie_link_id)
SELECT id, title_id, episode_id, media_type, last_search_at, status, grabbed_release,
       created_at, updated_at, collection_id, series_movie_link_id
  FROM wanted_items w
 -- A row whose parent is gone could only have been written with foreign keys
 -- off; the rebuilt table checks them, so such a row is left behind.
 WHERE EXISTS (SELECT 1 FROM titles t WHERE t.id = w.title_id)
   AND (w.episode_id IS NULL
        OR EXISTS (SELECT 1 FROM episodes e WHERE e.id = w.episode_id))
   AND (w.collection_id IS NULL
        OR EXISTS (SELECT 1 FROM collections c WHERE c.id = w.collection_id))
   AND (w.series_movie_link_id IS NULL
        OR EXISTS (SELECT 1 FROM series_movie_links l WHERE l.id = w.series_movie_link_id));

CREATE TABLE release_decisions_hold (
    id TEXT NOT NULL PRIMARY KEY,
    wanted_item_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
    release_title TEXT NOT NULL,
    release_url TEXT,
    release_size_bytes INTEGER,
    decision_code TEXT NOT NULL,
    candidate_score INTEGER NOT NULL,
    current_score INTEGER,
    score_delta INTEGER,
    explanation_json BLOB,
    created_at TEXT NOT NULL
);
INSERT INTO release_decisions_hold
    (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
     decision_code, candidate_score, current_score, score_delta, explanation_json, created_at)
SELECT id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
       decision_code, candidate_score, current_score, score_delta, explanation_json, created_at
  FROM release_decisions;
DROP TABLE release_decisions;
DROP TABLE wanted_items;
ALTER TABLE wanted_items_rebuild RENAME TO wanted_items;

CREATE TABLE release_decisions (
    id TEXT NOT NULL PRIMARY KEY,
    wanted_item_id TEXT NOT NULL REFERENCES wanted_items(id) ON DELETE CASCADE,
    title_id TEXT NOT NULL,
    release_title TEXT NOT NULL,
    release_url TEXT,
    release_size_bytes INTEGER,
    decision_code TEXT NOT NULL,
    candidate_score INTEGER NOT NULL,
    current_score INTEGER,
    score_delta INTEGER,
    explanation_json BLOB,
    created_at TEXT NOT NULL,
    profile_slot TEXT NOT NULL DEFAULT ''
);
INSERT INTO release_decisions
    (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
     decision_code, candidate_score, current_score, score_delta, explanation_json, created_at)
SELECT id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
       decision_code, candidate_score, current_score, score_delta, explanation_json, created_at
  FROM release_decisions_hold
 WHERE wanted_item_id IN (SELECT id FROM wanted_items);
DROP TABLE release_decisions_hold;

-- One scope row per quality profile. The unique indexes lead with the same
-- columns as before, so the reads they served are served the same way.
CREATE UNIQUE INDEX idx_wanted_items_series_movie_link
    ON wanted_items (series_movie_link_id, profile_slot)
    WHERE series_movie_link_id IS NOT NULL;
CREATE UNIQUE INDEX idx_wanted_items_movie_unique
    ON wanted_items (title_id, profile_slot)
    WHERE episode_id IS NULL
      AND collection_id IS NULL
      AND series_movie_link_id IS NULL;
CREATE UNIQUE INDEX idx_wanted_items_collection_id
    ON wanted_items (collection_id, profile_slot)
    WHERE collection_id IS NOT NULL AND episode_id IS NULL;
CREATE INDEX idx_wanted_items_episode
    ON wanted_items (episode_id);
CREATE INDEX idx_wanted_items_collection
    ON wanted_items (collection_id);
CREATE INDEX idx_wanted_items_status_updated_at
    ON wanted_items (status, updated_at);
CREATE INDEX idx_wanted_items_updated_at
    ON wanted_items (updated_at);
CREATE INDEX idx_wanted_items_title_id_id
    ON wanted_items (title_id, id);

CREATE INDEX idx_release_decisions_wanted
    ON release_decisions (wanted_item_id, created_at DESC);
CREATE INDEX idx_release_decisions_created_at
    ON release_decisions (created_at DESC);
CREATE INDEX idx_release_decisions_title_created_at
    ON release_decisions (title_id, created_at);
CREATE INDEX idx_release_decisions_identity
    ON release_decisions (wanted_item_id, release_title, decision_code);
