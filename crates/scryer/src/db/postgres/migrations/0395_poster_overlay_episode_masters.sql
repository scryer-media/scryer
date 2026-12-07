-- The episode master: Scryer's own copy of an episode's upstream still,
-- kept under the overlay data root for episodes in libraries with episode
-- overlays on. One row per episode that was fetched or tried. Rows go with
-- their episode, so with its title and library too. Reads find rows by
-- their primary key, except the retry read, which walks the index below.
CREATE TABLE poster_overlay_episode_masters (
    episode_id text PRIMARY KEY NOT NULL REFERENCES episodes(id) ON DELETE CASCADE,
    -- The episode's series; its files sit in the series' folder.
    title_id text NOT NULL,
    -- `ready` when the master and its small copy are on disk, `failed`
    -- when the last fetch did not produce them.
    master_state text NOT NULL,
    -- BLAKE3 identity of the upstream URL the master was fetched from.
    source_identity text NOT NULL,
    master_width bigint,
    master_height bigint,
    -- BLAKE3 digests of the stored master and small copy.
    master_digest text,
    small_width bigint,
    small_height bigint,
    small_digest text,
    fetched_at timestamptz,
    -- Reason code of the last failure, and when it is tried again.
    failure_reason text,
    failure_count bigint NOT NULL DEFAULT 0,
    retry_after timestamptz,
    -- The overlay drawn from the master: the inputs it was drawn from, the
    -- digest of what was drawn, and when. NULL until one is drawn.
    render_input_hash text,
    render_output_digest text,
    rendered_at timestamptz,
    updated_at timestamptz NOT NULL
);

-- Failed masters in the order they fall due, for the periodic retry read.
CREATE INDEX idx_poster_overlay_episode_masters_retry
    ON poster_overlay_episode_masters (master_state, retry_after, episode_id);
