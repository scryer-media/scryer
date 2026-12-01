-- Season posters and episode title cards that carry a lifecycle countdown
-- badge, one row per connection and season or episode. A row with an
-- original digest has the server's own image kept on disk, which is uploaded
-- back before the row goes. Rows go once the original is back on the server,
-- once the image was changed on the server, when the item is gone from the
-- server, and with their connection. No foreign key to titles: a deleted
-- title's rows still let the next pass put its originals back.
CREATE TABLE poster_overlay_item_state (
    connection_id text NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    -- `season` or `episode`.
    entity_kind text NOT NULL,
    -- The season's collection id or the episode's id.
    entity_id text NOT NULL,
    title_id text NOT NULL,
    -- NULL when the server has no item Scryer can address.
    provider_item_id text,
    -- The image captured before the first badge.
    original_tag text,
    original_digest text,
    original_format text,
    -- The badge last handled, and what was uploaded for it.
    state_key text,
    pushed_format text,
    pushed_bytes_digest text,
    pushed_tag text,
    -- Reason code when the item takes no badge.
    skip_reason text,
    changed_on_server boolean NOT NULL DEFAULT false,
    last_error text,
    captured_at timestamptz,
    pushed_at timestamptz,
    updated_at timestamptz NOT NULL,
    PRIMARY KEY (connection_id, entity_kind, entity_id)
);

CREATE INDEX idx_poster_overlay_item_state_title ON poster_overlay_item_state(title_id);
