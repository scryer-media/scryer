-- Poster overlays, poster push to media servers, and Plex collections from
-- lists.

CREATE TABLE poster_overlay_templates (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    svg text NOT NULL,
    content_hash text NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE TABLE poster_overlay_libraries (
    library_id text PRIMARY KEY NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    enabled boolean NOT NULL DEFAULT false,
    -- NULL selects the built-in default template.
    template_id text REFERENCES poster_overlay_templates(id) ON DELETE SET NULL,
    updated_at timestamptz NOT NULL
);

CREATE TABLE poster_overlay_settings (
    id text PRIMARY KEY NOT NULL,
    reconcile_interval_seconds bigint NOT NULL DEFAULT 21600,
    -- Posters show when a lifecycle rule will delete a title, season or
    -- episode.
    show_deletion_dates boolean NOT NULL DEFAULT false,
    updated_at timestamptz NOT NULL
);

CREATE TABLE poster_overlay_state (
    title_id text PRIMARY KEY NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    original_path text,
    original_hash text,
    -- Identity of the upstream artwork the original was taken from.
    source_identity text,
    input_hash text,
    output_hash text,
    template_version text,
    fields_json text,
    rendered_at timestamptz,
    last_error text,
    -- The output is the deletion countdown alone, drawn because a lifecycle
    -- rule dates the title while its library has overlays off.
    countdown_only boolean NOT NULL DEFAULT false,
    updated_at timestamptz NOT NULL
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
    connection_id text PRIMARY KEY NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    enabled boolean NOT NULL DEFAULT false,
    push_format text,
    updated_at timestamptz NOT NULL
);

-- Posters pushed to a media server: per connection, title and server item
-- (a movie Plex shows as several versions has one item per version), what
-- was uploaded and the server's image tag right after, so a pass uploads
-- again only when the poster changed, and a poster replaced on the server
-- is left alone. No foreign key to titles: a deleted title's rows still let
-- the next pass put its posters back.
CREATE TABLE poster_overlay_push_state (
    connection_id text NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    title_id text NOT NULL,
    provider_item_id text NOT NULL,
    -- What the upload showed: the input hash of the title or version.
    pushed_input_hash text,
    -- The format the copy was sent in, and the digest of the bytes last
    -- sent, recorded before the upload.
    pushed_format text,
    pushed_bytes_hash text,
    pushed_thumb text,
    pushed_at timestamptz,
    changed_on_server boolean NOT NULL DEFAULT false,
    last_error text,
    -- The poster the server showed before Scryer's first upload, kept on
    -- disk and uploaded back on restore.
    original_tag text,
    original_digest text,
    captured_at timestamptz,
    updated_at timestamptz NOT NULL,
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
    subscription_id text PRIMARY KEY NOT NULL REFERENCES list_subscriptions(id) ON DELETE CASCADE,
    enabled boolean NOT NULL DEFAULT false,
    position bigint,
    poster_enabled boolean NOT NULL DEFAULT false,
    poster_background text,
    poster_text text,
    poster_logo boolean NOT NULL DEFAULT true,
    -- `custom` draws the image uploaded for the list; NULL lets
    -- `poster_logo` choose between the provider's logo and none.
    poster_logo_source text,
    updated_at timestamptz NOT NULL
);

-- Plex items Scryer added to a collection. No foreign key to lists or
-- titles: when either goes away, the row lets the next pass take the item
-- back out of the collection.
CREATE TABLE plex_collection_members (
    connection_id text NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    subscription_id text NOT NULL,
    provider_item_id text NOT NULL,
    title_id text NOT NULL,
    collection_name text NOT NULL,
    pushed_at timestamptz,
    last_error text,
    updated_at timestamptz NOT NULL,
    PRIMARY KEY (connection_id, subscription_id, provider_item_id)
);

CREATE INDEX idx_plex_collection_members_subscription ON plex_collection_members(subscription_id);

-- Each list provider holds a block of collection sort numbers.
CREATE TABLE plex_collection_providers (
    provider text PRIMARY KEY NOT NULL,
    slot bigint NOT NULL UNIQUE,
    updated_at timestamptz NOT NULL
);

CREATE TABLE plex_collection_titles (
    connection_id text NOT NULL REFERENCES media_server_connections(id) ON DELETE CASCADE,
    subscription_id text NOT NULL,
    section_id text NOT NULL,
    collection_key text NOT NULL,
    sort_title text NOT NULL,
    poster_hash text,
    poster_thumb text,
    updated_at timestamptz NOT NULL,
    PRIMARY KEY (connection_id, subscription_id, section_id)
);

-- A Jellyfin connection whose server is Silo: Silo's native API address,
-- and the server identity Silo reported there when the connection was last
-- saved or tested. A NULL identity means the server was not detected as Silo.
ALTER TABLE jellyfin_media_server_details ADD COLUMN silo_api_url text;
ALTER TABLE jellyfin_media_server_details ADD COLUMN silo_server_id text;
