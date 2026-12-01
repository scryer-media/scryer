-- The library mapping also names the media server's season item for a
-- season, keyed by the season's collection id.
ALTER TABLE media_server_playback_items
    DROP CONSTRAINT IF EXISTS media_server_playback_items_entity_kind_check;
ALTER TABLE media_server_playback_items
    ADD CONSTRAINT media_server_playback_items_entity_kind_check
    CHECK (entity_kind IN ('title', 'episode', 'season'));
