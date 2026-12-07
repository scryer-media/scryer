-- Master rows by their episode id with letter case ignored, for the sweep
-- of master files, which keeps a file whose name differs from a row's id
-- only in case.
CREATE INDEX idx_poster_overlay_episode_masters_id_case
    ON poster_overlay_episode_masters (lower(episode_id));
