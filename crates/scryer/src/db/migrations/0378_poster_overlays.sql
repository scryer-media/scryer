-- Poster overlays, poster push to media servers, and Plex collections from
-- lists.

CREATE TABLE poster_overlay_templates (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    svg TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE poster_overlay_libraries (
    library_id TEXT PRIMARY KEY NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    enabled INTEGER NOT NULL DEFAULT 0,
    -- NULL selects the built-in default template.
    template_id TEXT REFERENCES poster_overlay_templates(id) ON DELETE SET NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE poster_overlay_settings (
    id TEXT PRIMARY KEY NOT NULL,
    reconcile_interval_seconds INTEGER NOT NULL DEFAULT 21600,
    -- Posters show when a lifecycle rule will delete a title, season or
    -- episode.
    show_deletion_dates INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

CREATE TABLE poster_overlay_state (
    title_id TEXT PRIMARY KEY NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    original_path TEXT,
    original_hash TEXT,
    -- Identity of the upstream artwork the original was taken from.
    source_identity TEXT,
    input_hash TEXT,
    output_hash TEXT,
    template_version TEXT,
    fields_json TEXT,
    rendered_at TEXT,
    last_error TEXT,
    -- The output is the deletion countdown alone, drawn because a lifecycle
    -- rule dates the title while its library has overlays off.
    countdown_only INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

-- Pages through the countdown-only titles a pass checks for a date.
CREATE INDEX idx_poster_overlay_state_countdown_only
    ON poster_overlay_state(countdown_only, title_id);

-- Pages through the titles a rule dates, one rule at a time.
CREATE INDEX idx_lifecycle_candidates_rule_title
    ON lifecycle_candidates(rule_set_id, title_id);

-- Media-server connections that receive rendered posters. A connection
-- without a row does not. `push_format` is the image format the server last
-- took a poster in (`avif`, `webp_lossless` or `jpeg`); pushes start from it.
CREATE TABLE poster_overlay_push_connections (
    connection_id TEXT PRIMARY KEY NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    enabled INTEGER NOT NULL DEFAULT 0,
    push_format TEXT,
    updated_at TEXT NOT NULL
);

-- Posters pushed to a media server: per connection, title and server item
-- (a movie Plex shows as several versions has one item per version), what
-- was uploaded and the server's image tag right after, so a pass uploads
-- again only when the poster changed, and a poster replaced on the server
-- is left alone. No foreign key to titles: a deleted title's rows still let
-- the next pass put its posters back.
CREATE TABLE poster_overlay_push_state (
    connection_id TEXT NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    title_id TEXT NOT NULL,
    provider_item_id TEXT NOT NULL,
    -- What the upload showed: the input hash of the title or version.
    pushed_input_hash TEXT,
    -- The format the copy was sent in, and the digest of the bytes last
    -- sent, recorded before the upload.
    pushed_format TEXT,
    pushed_bytes_hash TEXT,
    pushed_thumb TEXT,
    pushed_at TEXT,
    changed_on_server INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    -- The poster the server showed before Scryer's first upload, kept on
    -- disk and uploaded back on restore.
    original_tag TEXT,
    original_digest TEXT,
    captured_at TEXT,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (connection_id, title_id, provider_item_id)
);

CREATE INDEX idx_poster_overlay_push_state_title ON poster_overlay_push_state(title_id);

-- Pages through the titles whose pushed copy shows a countdown, which the
-- day's rollover redraws: only rows whose change key carries a stamp.
CREATE INDEX idx_poster_overlay_push_state_countdown
    ON poster_overlay_push_state(title_id)
    WHERE pushed_input_hash LIKE '%+%';

-- A public list switched on here is mirrored into Plex as a collection.
CREATE TABLE plex_collection_lists (
    subscription_id TEXT PRIMARY KEY NOT NULL REFERENCES list_subscriptions(id) ON DELETE CASCADE,
    enabled INTEGER NOT NULL DEFAULT 0,
    position INTEGER,
    poster_enabled INTEGER NOT NULL DEFAULT 0,
    poster_background TEXT,
    poster_text TEXT,
    poster_logo INTEGER NOT NULL DEFAULT 1,
    -- `custom` draws the image uploaded for the list; NULL lets
    -- `poster_logo` choose between the provider's logo and none.
    poster_logo_source TEXT,
    updated_at TEXT NOT NULL
);

-- Plex items Scryer added to a collection. No foreign key to lists or
-- titles: when either goes away, the row lets the next pass take the item
-- back out of the collection.
CREATE TABLE plex_collection_members (
    connection_id TEXT NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    subscription_id TEXT NOT NULL,
    provider_item_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
    collection_name TEXT NOT NULL,
    pushed_at TEXT,
    last_error TEXT,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (connection_id, subscription_id, provider_item_id)
);

CREATE INDEX idx_plex_collection_members_subscription ON plex_collection_members(subscription_id);

-- Each list provider holds a block of collection sort numbers.
CREATE TABLE plex_collection_providers (
    provider TEXT PRIMARY KEY NOT NULL,
    slot INTEGER NOT NULL UNIQUE,
    updated_at TEXT NOT NULL
);

CREATE TABLE plex_collection_titles (
    connection_id TEXT NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    subscription_id TEXT NOT NULL,
    section_id TEXT NOT NULL,
    collection_key TEXT NOT NULL,
    sort_title TEXT NOT NULL,
    poster_hash TEXT,
    poster_thumb TEXT,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (connection_id, subscription_id, section_id)
);

-- A Jellyfin connection whose server is Silo: Silo's native API address,
-- and the server identity Silo reported there when the connection was last
-- saved or tested. A NULL identity means the server was not detected as Silo.
ALTER TABLE jellyfin_media_server_details ADD COLUMN silo_api_url TEXT;
ALTER TABLE jellyfin_media_server_details ADD COLUMN silo_server_id TEXT;
