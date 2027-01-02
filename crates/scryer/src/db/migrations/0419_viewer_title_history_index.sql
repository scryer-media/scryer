-- What one person finished of a given title, read from the index alone: the
-- personalized discovery shelf totals the finished episodes, movie plays and
-- favourites of the titles that person played on every home load.
CREATE INDEX IF NOT EXISTS idx_media_server_signals_viewer_title
    ON media_server_user_media_signals
        (scryer_user_id, scryer_title_id, kind, played, scryer_episode_id, play_count,
         is_favorite);
