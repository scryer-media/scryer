-- Season posters and episode title cards that carry a lifecycle countdown
-- badge, one row per connection and season or episode. A row with an
-- original digest has the server's own image kept on disk, which is uploaded
-- back before the row goes. Rows go once the original is back on the server,
-- once the image was changed on the server, when the item is gone from the
-- server, and with their connection. No foreign key to titles: a deleted
-- title's rows still let the next pass put its originals back.
CREATE TABLE poster_overlay_item_state (
    connection_id TEXT NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    -- `season` or `episode`.
    entity_kind TEXT NOT NULL,
    -- The season's collection id or the episode's id.
    entity_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
    -- NULL when the server has no item Scryer can address.
    provider_item_id TEXT,
    -- The image captured before the first badge.
    original_tag TEXT,
    original_digest TEXT,
    original_format TEXT,
    -- The badge last handled, and what was uploaded for it.
    state_key TEXT,
    pushed_format TEXT,
    pushed_bytes_digest TEXT,
    pushed_tag TEXT,
    -- Reason code when the item takes no badge.
    skip_reason TEXT,
    changed_on_server INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    captured_at TEXT,
    pushed_at TEXT,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (connection_id, entity_kind, entity_id)
);

CREATE INDEX idx_poster_overlay_item_state_title ON poster_overlay_item_state(title_id);
