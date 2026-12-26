-- What each linked viewer finished, by the ids metadata sources know it under,
-- so discovery can tell a watched title that is in no library. One row per id
-- a movie or series carries. A row outlives the item on the media server. It
-- goes with the link, the connection or the user, or once no sweep has seen it
-- for two years.
CREATE TABLE media_server_watched_identities (
    connection_id text NOT NULL
        REFERENCES media_server_connections(id) ON DELETE CASCADE,
    external_user_id text NOT NULL,
    media_kind text NOT NULL CHECK (media_kind IN ('movie', 'series')),
    source text NOT NULL CHECK (source IN ('tmdb', 'tvdb', 'imdb')),
    external_id text NOT NULL,
    scryer_user_id text NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- 1 for a movie; for a series, how many of its episodes were finished.
    finished_items bigint NOT NULL,
    last_played_at timestamptz,
    last_seen_at timestamptz NOT NULL,
    PRIMARY KEY (connection_id, external_user_id, media_kind, source, external_id)
);

-- One viewer's newest titles, answered from the index alone.
CREATE INDEX idx_media_server_watched_identities_user
    ON media_server_watched_identities
        (scryer_user_id, media_kind, last_played_at DESC NULLS LAST, source, external_id,
         finished_items);

CREATE INDEX idx_media_server_watched_identities_seen
    ON media_server_watched_identities (last_seen_at);

-- Discovery leaves out what the viewer already watched, on by default.
ALTER TABLE user_ui_settings ADD COLUMN discovery_hide_watched boolean NOT NULL DEFAULT TRUE;
