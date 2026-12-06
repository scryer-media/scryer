-- An episode master and its copies may go at the next housekeeping run:
-- set when its library's episode overlays are turned off or reverted, or
-- when the row is written while they are off; cleared when they are turned
-- back on, which keeps the files for reuse. Housekeeping removes a marked
-- row, then its files, while the library's episode overlays stay off.
ALTER TABLE poster_overlay_episode_masters ADD COLUMN purge_marked_at timestamptz;

-- Pages through the marked rows only.
CREATE INDEX idx_poster_overlay_episode_masters_purge_marked
    ON poster_overlay_episode_masters(episode_id)
    WHERE purge_marked_at IS NOT NULL;
