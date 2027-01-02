-- The titles one person played most recently, newest first, read from the index
-- alone: the personalized discovery shelf asks for them on every home load.
CREATE INDEX IF NOT EXISTS idx_media_server_signals_recent_plays
    ON media_server_user_media_signals
        (scryer_user_id, played, last_played_at DESC, scryer_title_id);
