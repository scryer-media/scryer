-- The library mapping also names the media server's season item for a
-- season, keyed by the season's collection id. SQLite cannot alter a CHECK,
-- and `entity_kind` is part of the primary key, so the table is rebuilt with
-- the wider CHECK and its rows and indexes carried over.
CREATE TABLE media_server_playback_items_0378 (
    connection_id TEXT NOT NULL,
    entity_kind TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    provider_item_id TEXT NOT NULL,
    last_seen_at TEXT NOT NULL,
    PRIMARY KEY (connection_id, entity_kind, entity_id),
    FOREIGN KEY (connection_id) REFERENCES media_server_connections(id) ON DELETE CASCADE,
    CHECK (entity_kind IN ('title', 'episode', 'season'))
);

INSERT INTO media_server_playback_items_0378 (
    connection_id,
    entity_kind,
    entity_id,
    provider_item_id,
    last_seen_at
)
SELECT
    connection_id,
    entity_kind,
    entity_id,
    provider_item_id,
    last_seen_at
FROM media_server_playback_items;

DROP TABLE media_server_playback_items;
ALTER TABLE media_server_playback_items_0378 RENAME TO media_server_playback_items;

CREATE INDEX idx_media_server_playback_items_entity
    ON media_server_playback_items (entity_kind, entity_id);
CREATE INDEX idx_media_server_playback_items_provider_item
    ON media_server_playback_items (connection_id, provider_item_id);
