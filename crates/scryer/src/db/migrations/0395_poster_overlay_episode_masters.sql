-- The episode master: Scryer's own copy of an episode's upstream still,
-- kept under the overlay data root for episodes in libraries with episode
-- overlays on. One row per episode that was fetched or tried. Rows go with
-- their episode, so with its title and library too. Reads find rows by
-- their primary key, except the retry read, which walks the index below.
CREATE TABLE poster_overlay_episode_masters (
    episode_id TEXT PRIMARY KEY NOT NULL REFERENCES episodes(id) ON DELETE CASCADE,
    -- The episode's series; its files sit in the series' folder.
    title_id TEXT NOT NULL,
    -- `ready` when the master and its small copy are on disk, `failed`
    -- when the last fetch did not produce them.
    master_state TEXT NOT NULL,
    -- BLAKE3 identity of the upstream URL the master was fetched from.
    source_identity TEXT NOT NULL,
    master_width INTEGER,
    master_height INTEGER,
    -- BLAKE3 digests of the stored master and small copy.
    master_digest TEXT,
    small_width INTEGER,
    small_height INTEGER,
    small_digest TEXT,
    fetched_at TEXT,
    -- Reason code of the last failure, and when it is tried again.
    failure_reason TEXT,
    failure_count INTEGER NOT NULL DEFAULT 0,
    retry_after TEXT,
    -- The overlay drawn from the master: the inputs it was drawn from, the
    -- digest of what was drawn, and when. NULL until one is drawn.
    render_input_hash TEXT,
    render_output_digest TEXT,
    rendered_at TEXT,
    updated_at TEXT NOT NULL
);

-- Failed masters in the order they fall due, for the periodic retry read.
CREATE INDEX idx_poster_overlay_episode_masters_retry
    ON poster_overlay_episode_masters (master_state, retry_after, episode_id);
