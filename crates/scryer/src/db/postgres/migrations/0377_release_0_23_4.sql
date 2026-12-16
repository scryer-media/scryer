-- Every schema change of release 0.23.4, one migration per engine. Each
-- section below is one change, in the order it was made, and keeps its own
-- notes.

-- section: lifecycle_poster_deletion_date

-- Intentionally a no-op: this version is kept so the versions after it stay
-- contiguous. Whether posters show lifecycle deletion dates is a poster
-- overlay setting, created with poster_overlay_settings.

-- section: poster_overlays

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

-- section: media_server_playback_season_items

-- The library mapping also names the media server's season item for a
-- season, keyed by the season's collection id.
ALTER TABLE media_server_playback_items
    DROP CONSTRAINT IF EXISTS media_server_playback_items_entity_kind_check;
ALTER TABLE media_server_playback_items
    ADD CONSTRAINT media_server_playback_items_entity_kind_check
    CHECK (entity_kind IN ('title', 'episode', 'season'));

-- section: poster_overlay_item_state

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

-- section: ui_catalog_view_sort

-- The order a user sorts a catalog in is remembered with the catalog's view
-- mode, per device class and facet. NULL means no sort was saved and the web
-- uses its default.
ALTER TABLE user_ui_catalog_views ADD COLUMN sort_key text;
ALTER TABLE user_ui_catalog_views ADD COLUMN sort_direction text;

-- section: user_saved_filters

-- Named filters a user saves for one scope (movies, series, anime, discover, wanted, calendar, history).
-- They are private to their user, kept until the user deletes them, and go
-- with the user. `conditions_json` is the filter the web sends to the page;
-- `view_json` optionally remembers the sort and layout that went with it.
CREATE TABLE user_saved_filters (
    id text PRIMARY KEY NOT NULL,
    user_id text NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    scope text NOT NULL,
    name text NOT NULL,
    -- The name as the uniqueness check compares it: trimmed and lowercased.
    name_key text NOT NULL,
    conditions_json text NOT NULL,
    view_json text,
    is_default boolean NOT NULL DEFAULT FALSE,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

-- Serves the per-scope list, ordered by name, and keeps names distinct.
CREATE UNIQUE INDEX idx_user_saved_filters_user_scope_name
    ON user_saved_filters(user_id, scope, name_key);

-- At most one default per user and scope.
CREATE UNIQUE INDEX idx_user_saved_filters_one_default
    ON user_saved_filters(user_id, scope)
    WHERE is_default;

-- Where no default is set, a catalog reopens with the filters and sort last
-- used. On unless the user turns it off.
ALTER TABLE user_ui_settings ADD COLUMN restore_last_catalog_filters boolean NOT NULL DEFAULT TRUE;

-- section: user_saved_filter_defaults

-- Saved filters apply on every page that filters titles, so the filter a page
-- opens with no longer has to be one saved on that page. One row per user and
-- page; deleting the filter or the user removes it.
CREATE TABLE user_saved_filter_defaults (
    user_id text NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    surface text NOT NULL,
    saved_filter_id text NOT NULL REFERENCES user_saved_filters(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, surface)
);

-- Serves the cascade from a deleted filter.
CREATE INDEX idx_user_saved_filter_defaults_filter
    ON user_saved_filter_defaults(saved_filter_id);

INSERT INTO user_saved_filter_defaults (user_id, surface, saved_filter_id)
SELECT user_id, scope, id FROM user_saved_filters WHERE is_default;

DROP INDEX idx_user_saved_filters_one_default;
ALTER TABLE user_saved_filters DROP COLUMN is_default;

-- section: quality_profile_slots

-- A title can keep files under more than one quality profile. Its main
-- quality profile is resolved as before and is filed under the empty key ''.
-- A library can add further quality profiles, each under its own stable
-- non-empty key, and a title can switch one off or swap the quality profile
-- behind it. Both tables are configuration: their rows go with their library
-- or title (ON DELETE CASCADE) and nothing else prunes them.
--
-- quality_profile_id has no foreign key: saving a quality profile scope
-- deletes and rewrites its rows, which a key would either refuse or cascade.
CREATE TABLE library_quality_profile_slots (
    library_id text NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    profile_slot text NOT NULL CHECK (profile_slot <> ''),
    quality_profile_id text NOT NULL,
    position bigint NOT NULL,
    placement text NOT NULL DEFAULT 'same_folder'
        CHECK (placement IN ('same_folder', 'second_root')),
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    PRIMARY KEY (library_id, profile_slot)
);

-- A library adds each quality profile at most once.
CREATE UNIQUE INDEX idx_library_quality_profile_slots_profile
    ON library_quality_profile_slots (library_id, quality_profile_id);

-- A title's own choice for one of its library's added quality profiles:
-- switched off, or filled by another quality profile. No row means the
-- library's choice stands.
CREATE TABLE title_quality_profile_slots (
    title_id text NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    profile_slot text NOT NULL CHECK (profile_slot <> ''),
    enabled boolean NOT NULL DEFAULT true,
    quality_profile_id text,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    PRIMARY KEY (title_id, profile_slot)
);

-- Every existing file, link and scope row belongs to the main quality
-- profile. The episode link carries its file's key so one primary per episode
-- can be one primary per episode and quality profile.
ALTER TABLE media_files ADD COLUMN profile_slot text NOT NULL DEFAULT '';
ALTER TABLE file_episode_map ADD COLUMN profile_slot text NOT NULL DEFAULT '';
DROP INDEX idx_file_episode_map_one_primary_per_episode;
CREATE UNIQUE INDEX idx_file_episode_map_one_primary_per_episode
    ON file_episode_map (episode_id, profile_slot)
    WHERE role = 'primary';

ALTER TABLE pending_releases ADD COLUMN profile_slot text NOT NULL DEFAULT '';
DROP INDEX idx_pending_releases_active_release_identity;
CREATE UNIQUE INDEX idx_pending_releases_active_release_identity
    ON pending_releases (release_identity, profile_slot)
    WHERE status IN ('waiting', 'standby', 'processing', 'needs_review');

ALTER TABLE download_submissions ADD COLUMN profile_slot text NOT NULL DEFAULT '';
ALTER TABLE release_decisions ADD COLUMN profile_slot text NOT NULL DEFAULT '';

-- One scope row per quality profile. The unique keys lead with the same
-- columns as before, so the reads they served are served the same way.
ALTER TABLE wanted_items ADD COLUMN profile_slot text NOT NULL DEFAULT '';
ALTER TABLE wanted_items DROP CONSTRAINT wanted_items_title_episode_key;
ALTER TABLE wanted_items
    ADD CONSTRAINT wanted_items_title_episode_key UNIQUE (title_id, episode_id, profile_slot);
DROP INDEX idx_wanted_items_series_movie_link;
CREATE UNIQUE INDEX idx_wanted_items_series_movie_link
    ON wanted_items (series_movie_link_id, profile_slot)
    WHERE series_movie_link_id IS NOT NULL;
DROP INDEX idx_wanted_items_movie_unique;
CREATE UNIQUE INDEX idx_wanted_items_movie_unique
    ON wanted_items (title_id, profile_slot)
    WHERE episode_id IS NULL
      AND collection_id IS NULL
      AND series_movie_link_id IS NULL;
DROP INDEX idx_wanted_items_collection_id;
CREATE UNIQUE INDEX idx_wanted_items_collection_id
    ON wanted_items (collection_id, profile_slot)
    WHERE collection_id IS NOT NULL AND episode_id IS NULL;

-- section: title_quality_profile_slot_profile_index

-- Deleting a quality profile is refused while a title fills an added quality
-- profile with it. That check reads the distinct quality profiles titles
-- choose, which this index serves without reading every title's row.
CREATE INDEX idx_title_quality_profile_slots_profile
    ON title_quality_profile_slots (quality_profile_id)
    WHERE quality_profile_id IS NOT NULL;

-- section: lifecycle_quality_profile_evaluations

-- A title filled by more than one quality profile is evaluated by a lifecycle
-- rule once as a whole and once for each of its quality profiles. Candidates,
-- their action runs and their terminal memberships record which evaluation
-- they belong to: '' is the title's main quality profile, which is also the
-- only evaluation of a title with no added quality profile, so every row
-- written before reads as that one.
ALTER TABLE lifecycle_candidates ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
ALTER TABLE lifecycle_action_runs ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
ALTER TABLE lifecycle_sequence_terminal_memberships
    ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';

-- One active candidate per rule, subject and evaluation.
DROP INDEX idx_lifecycle_candidates_active_subject;
CREATE UNIQUE INDEX idx_lifecycle_candidates_active_subject
    ON lifecycle_candidates(rule_set_id, subject_kind, subject_id, profile_slot)
    WHERE state NOT IN ('succeeded', 'failed', 'canceled', 'excluded');

-- One latched membership per rule revision, subject and evaluation.
DROP INDEX idx_lifecycle_sequence_terminal_memberships_active;
CREATE UNIQUE INDEX idx_lifecycle_sequence_terminal_memberships_active
    ON lifecycle_sequence_terminal_memberships(
        rule_set_id, revision_number, subject_kind, subject_id, profile_slot)
    WHERE released_at IS NULL;

-- section: media_request_rule_switched_off_profiles

-- The added quality profiles the request rules switch off on the title a
-- request creates, stamped when the rules judge the request, so a person who
-- approves it later applies the rules' choice unless they make their own.
-- A JSON array of quality profile keys.
ALTER TABLE media_requests
    ADD COLUMN rule_switched_off_profiles_json text NOT NULL DEFAULT '[]';

-- section: poster_overlay_countdown_template

-- The template drawn as the lifecycle deletion countdown. NULL draws the
-- built-in one, as it does once the chosen template is deleted.
ALTER TABLE poster_overlay_settings
    ADD COLUMN countdown_template_id text REFERENCES poster_overlay_templates(id) ON DELETE SET NULL;

-- section: poster_overlay_countdown_style

-- The built-in countdown style drawn when no countdown template is chosen.
-- Unknown values read back as the default corner ribbon.
ALTER TABLE poster_overlay_settings
    ADD COLUMN countdown_style TEXT NOT NULL DEFAULT 'corner_ribbon';

-- section: media_issue_queue_reporter_index

CREATE INDEX idx_media_issues_library_reporter_created
    ON media_issues (library_id, reporter_user_id, created_at, id);

-- section: reference_bundle

-- Reference data fetched from the metadata gateway as one bundle: scene
-- numbering per TVDB series, the known release-group list and the names that
-- mean one season of a series. Every table is
-- replaced whole when a bundle with a new hash arrives, so none of them grows
-- beyond one bundle; an unchanged hash writes nothing.

-- The bundle these tables were filled from. No row means none was applied.
CREATE TABLE reference_bundle_state (
    id TEXT PRIMARY KEY NOT NULL CHECK (id = 'current'),
    blake3 TEXT NOT NULL,
    format INTEGER NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE scene_numbering_shows (
    tvdb_id BIGINT PRIMARY KEY NOT NULL,
    follows_tvdb BOOLEAN NOT NULL
);

-- TVDB episodes tvdb_episode_start..tvdb_episode_end of tvdb_season are scene
-- episodes scene_episode_start.. of scene_season, in step; the scene absolute
-- number, when the scene uses one, steps from scene_absolute_start.
CREATE TABLE scene_numbering_ranges (
    tvdb_id BIGINT NOT NULL,
    tvdb_season INTEGER NOT NULL,
    tvdb_episode_start INTEGER NOT NULL,
    tvdb_episode_end INTEGER NOT NULL,
    scene_season INTEGER NOT NULL,
    scene_episode_start INTEGER NOT NULL,
    scene_absolute_start INTEGER,
    PRIMARY KEY (tvdb_id, tvdb_season, tvdb_episode_start)
);

-- Names releases use for a series. scene_season NULL means every season.
CREATE TABLE scene_numbering_names (
    tvdb_id BIGINT NOT NULL,
    ordinal INTEGER NOT NULL,
    name TEXT NOT NULL,
    scene_season INTEGER,
    PRIMARY KEY (tvdb_id, ordinal)
);

CREATE TABLE known_release_groups (
    group_key TEXT PRIMARY KEY NOT NULL,
    display TEXT NOT NULL,
    tier TEXT NOT NULL,
    place TEXT NOT NULL,
    names BIGINT NOT NULL,
    word_risk DOUBLE PRECISION,
    joint BOOLEAN NOT NULL
);

-- Names that mean one TVDB season of a series, such as a sequel's own title.
CREATE TABLE season_names (
    tvdb_id BIGINT NOT NULL,
    name TEXT NOT NULL,
    season INTEGER NOT NULL,
    PRIMARY KEY (tvdb_id, name)
);

-- section: title_search_compact_term

-- A name's lookup form with everything but its letters and digits taken
-- out, so two names that differ only in spacing or punctuation
-- (`Ember Second Light`, `EmberSecond Light`) share one indexed key. The
-- projection is rebuilt on the next start, which fills it for every row.
ALTER TABLE title_search_terms ADD COLUMN compact_term TEXT NOT NULL DEFAULT '';

CREATE INDEX idx_title_search_terms_kind_compact
    ON title_search_terms(term_kind, compact_term);

-- true on a name the projection derived for the title (a scene name or a
-- written form), false on a name the title holds itself. Whether another
-- title holds a name is judged against held names only.
ALTER TABLE title_search_terms ADD COLUMN derived BOOLEAN NOT NULL DEFAULT false;

-- section: poster_overlay_purge_mark

-- A title's poster master and rendered copies may go at the next
-- housekeeping run: set when its library's overlays are turned off or
-- reverted, or when the row is first written while they are off; cleared
-- when they are turned back on, which keeps the files for reuse.
-- Housekeeping removes a marked row and its files once nothing needs the
-- master any more: no countdown is pushed from it and no media server still
-- waits for it to be put back.
ALTER TABLE poster_overlay_state ADD COLUMN purge_marked_at timestamptz;

-- Pages through the marked rows only.
CREATE INDEX idx_poster_overlay_state_purge_marked
    ON poster_overlay_state(title_id)
    WHERE purge_marked_at IS NOT NULL;

-- section: poster_overlay_episode_switch

-- Every episode with a file carries an overlay of its own. Offered only for
-- series and anime libraries, and separate from the poster switch.
ALTER TABLE poster_overlay_libraries
    ADD COLUMN episodes_enabled boolean NOT NULL DEFAULT false;

-- section: poster_overlay_episode_masters

-- The episode master: Scryer's own copy of an episode's upstream still,
-- kept under the overlay data root for episodes in libraries with episode
-- overlays on. One row per episode that was fetched or tried. Rows go with
-- their episode, so with its title and library too. Reads find rows by
-- their primary key, except the retry read, which walks the index below.
CREATE TABLE poster_overlay_episode_masters (
    episode_id text PRIMARY KEY NOT NULL REFERENCES episodes(id) ON DELETE CASCADE,
    -- The episode's series; its files sit in the series' folder.
    title_id text NOT NULL,
    -- `ready` when the master and its small copy are on disk, `failed`
    -- when the last fetch did not produce them.
    master_state text NOT NULL,
    -- BLAKE3 identity of the upstream URL the master was fetched from.
    source_identity text NOT NULL,
    master_width bigint,
    master_height bigint,
    -- BLAKE3 digests of the stored master and small copy.
    master_digest text,
    small_width bigint,
    small_height bigint,
    small_digest text,
    fetched_at timestamptz,
    -- Reason code of the last failure, and when it is tried again.
    failure_reason text,
    failure_count bigint NOT NULL DEFAULT 0,
    retry_after timestamptz,
    -- The overlay drawn from the master: the inputs it was drawn from, the
    -- digest of what was drawn, and when. NULL until one is drawn.
    render_input_hash text,
    render_output_digest text,
    rendered_at timestamptz,
    updated_at timestamptz NOT NULL
);

-- Failed masters in the order they fall due, for the periodic retry read.
CREATE INDEX idx_poster_overlay_episode_masters_retry
    ON poster_overlay_episode_masters (master_state, retry_after, episode_id);

-- section: poster_overlay_episode_master_id_case

-- Master rows by their episode id with letter case ignored, for the sweep
-- of master files, which keeps a file whose name differs from a row's id
-- only in case.
CREATE INDEX idx_poster_overlay_episode_masters_id_case
    ON poster_overlay_episode_masters (lower(episode_id));

-- section: poster_overlay_episode_master_purge_mark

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

-- section: poster_overlay_item_state_master_base

-- An episode title card drawn on Scryer's own episode master instead of on
-- an image captured from the server. Such a row keeps no captured file:
-- restoring it uploads the plain master. While it records an upload on a
-- connection whose push switch is on, housekeeping keeps that master.
ALTER TABLE poster_overlay_item_state ADD COLUMN master_base boolean NOT NULL DEFAULT false;

-- The rows of one episode, for the housekeeping check above.
CREATE INDEX idx_poster_overlay_item_state_entity ON poster_overlay_item_state(entity_id);

-- Titles with an episode overlay drawn, in title order, so a pass finds the
-- titles whose episode overlays may be pushed.
CREATE INDEX idx_poster_overlay_episode_masters_title_rendered
    ON poster_overlay_episode_masters(title_id)
    WHERE render_output_digest IS NOT NULL;

-- section: poster_overlay_episode_templates

-- What a template is drawn on: `poster` for a portrait title poster,
-- `episode` for a landscape episode image. Every template saved before is
-- a poster template.
ALTER TABLE poster_overlay_templates
    ADD COLUMN shape text NOT NULL DEFAULT 'poster' CHECK (shape IN ('poster', 'episode'));

-- The episode template a library draws on its episode images. NULL selects
-- the built-in one, as it does once the chosen template is deleted.
ALTER TABLE poster_overlay_libraries
    ADD COLUMN episode_template_id text REFERENCES poster_overlay_templates(id) ON DELETE SET NULL;

-- section: poster_overlay_push_facts

-- Whether the copy last pushed for an item carries a lifecycle countdown,
-- which the day's rollover redraws, as a fact of its own. Rows already
-- written carry it in their change key, after a `+`.
ALTER TABLE poster_overlay_push_state ADD COLUMN pushed_countdown boolean NOT NULL DEFAULT false;

UPDATE poster_overlay_push_state SET pushed_countdown = true WHERE pushed_input_hash LIKE '%+%';

-- Pages through the titles whose pushed copy shows a countdown, in title
-- order.
DROP INDEX idx_poster_overlay_push_state_countdown;
CREATE INDEX idx_poster_overlay_push_state_countdown
    ON poster_overlay_push_state(pushed_countdown, title_id);

-- Title poster pushes keep no poster from the server.
ALTER TABLE poster_overlay_push_state DROP COLUMN original_tag;
ALTER TABLE poster_overlay_push_state DROP COLUMN original_digest;
ALTER TABLE poster_overlay_push_state DROP COLUMN captured_at;

-- Which logo a collection poster draws: the provider's, the image uploaded
-- for the list, or none. One value in place of the provider-logo switch and
-- the source that overrode it.
ALTER TABLE plex_collection_lists
    ADD COLUMN poster_logo_choice text NOT NULL DEFAULT 'provider'
        CHECK (poster_logo_choice IN ('provider', 'custom', 'none'));

UPDATE plex_collection_lists
   SET poster_logo_choice = CASE
           WHEN poster_logo_source = 'custom' THEN 'custom'
           WHEN poster_logo THEN 'provider'
           ELSE 'none'
       END;

ALTER TABLE plex_collection_lists DROP COLUMN poster_logo;
ALTER TABLE plex_collection_lists DROP COLUMN poster_logo_source;

-- section: rule_pack_dismissals

-- Packs an operator uninstalled on purpose. Startup installs the bundled
-- scoring pack only while it has no installation and no row here, so an
-- uninstall survives a restart. Installing the pack again removes its row.
-- One row per pack id at most.
CREATE TABLE rule_pack_dismissals (
    pack_id text PRIMARY KEY NOT NULL
);

-- section: media_file_sources

-- A media file produced from another file (an encode) keeps the facts of the
-- file it was made from, as that file's row held them, so the upgrade cycle
-- judges it by its source. One row per produced file, keyed by the file; the
-- row goes when its media file row goes.
--
-- `kind` is 'transcode' for an encode Scryer ran and 'external_encode' for a
-- file a scan found replaced in place by something else. The transcode
-- columns (profile, executor, encoder, times) are NULL for an external encode.
CREATE TABLE media_file_sources (
    media_file_id text PRIMARY KEY NOT NULL REFERENCES media_files(id) ON DELETE CASCADE,
    kind text NOT NULL,
    -- The source file as it was: where it lived, its size, the size its
    -- release announced, and its analysed facts.
    file_path text NOT NULL,
    original_file_path text,
    size_bytes bigint NOT NULL,
    announced_size_bytes bigint,
    scan_status text NOT NULL,
    -- zstd-compressed, as media_file_analyses stores it; NULL when the source
    -- had no published analysis.
    analysis bytea,
    -- The analysed picture size, beside the blob so ranking queries read it.
    video_width integer,
    video_height integer,
    -- Its content hashes, when it had them.
    full_blake3 text,
    move_crc text,
    move_crc_algorithm text,
    hash_computed_at timestamptz,
    full_hash_mark text,
    -- Its release identity.
    quality_id text,
    resolution text,
    scene_name text,
    release_group text,
    source_type text,
    video_codec_parsed text,
    audio_codec_parsed text,
    audio_channels_parsed text,
    edition text,
    grabbed_release_title text,
    grabbed_at timestamptz,
    indexer_source text,
    release_hash text,
    release_listing_json text,
    arr_file_evidence text,
    acquisition_score bigint,
    -- How the file was produced.
    transcode_profile_id text,
    transcode_profile_revision bigint,
    executor text,
    encoder_name text,
    encoder_version text,
    started_at timestamptz,
    finished_at timestamptz,
    recorded_at timestamptz NOT NULL
);

-- section: transcode_profiles

-- Saved transcode profiles: how a file is converted. `kind` is encode, or
-- remux (a Blu-ray disc's title copied into one Matroska file). Only an Encode
-- profile has a level, one of three levels of detail, and an Expert one keeps
-- its own ffmpeg arguments in expert_json. The video and audio settings are
-- JSON, and NULL means that part of the file is copied unchanged. `revision`
-- rises when what the profile produces changes, so a produced file records the
-- revision it was made with.
CREATE TABLE transcode_profiles (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    kind text NOT NULL,
    encoder text NOT NULL,
    level text,
    video_json text,
    audio_json text,
    expert_json text,
    revision bigint NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE UNIQUE INDEX idx_transcode_profiles_name ON transcode_profiles(LOWER(name));

-- A quality profile's choice of transcode profile, and whether the original
-- is to be kept or deleted after a conversion. One row per quality profile, and
-- the quality profile store removes the row when its quality profile goes.
CREATE TABLE quality_profile_transcoding (
    quality_profile_id text PRIMARY KEY NOT NULL,
    transcode_profile_id text NOT NULL REFERENCES transcode_profiles(id),
    original text NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE INDEX idx_quality_profile_transcoding_profile
    ON quality_profile_transcoding(transcode_profile_id);

-- section: transcode_workers

-- Remote transcode workers. A worker is kept until an administrator removes
-- it. The check-in is one bounded JSON document, and the columns beside it are the
-- ones the list sorts or filters on.
CREATE TABLE transcode_workers (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    enrolment_state text NOT NULL,
    enrolment_expires_at timestamptz,
    public_key text,
    created_at timestamptz NOT NULL,
    revoked_at timestamptz,
    last_heartbeat_at timestamptz,
    worker_version text,
    protocol_version bigint,
    protocol_min_version bigint,
    ffmpeg_release_major bigint,
    ffmpeg_release_minor bigint,
    ffmpeg_source text,
    current_run_id text,
    check_in_json text
);

CREATE UNIQUE INDEX idx_transcode_workers_name ON transcode_workers(LOWER(name));

-- Single-use enrolment tokens, stored only as their BLAKE3 hash. A used token
-- is burned, not deleted: it records the worker key that used it, so the same
-- worker may present it again if its welcome was lost. A token is deleted
-- when its worker is revoked or removed, and by housekeeping once it expires.
CREATE TABLE transcode_worker_enrolment_tokens (
    token_hash text PRIMARY KEY NOT NULL,
    worker_id text NOT NULL REFERENCES transcode_workers(id),
    expires_at timestamptz NOT NULL,
    burned_by_key text
);

CREATE INDEX idx_transcode_worker_enrolment_tokens_worker
    ON transcode_worker_enrolment_tokens(worker_id);
CREATE INDEX idx_transcode_worker_enrolment_tokens_expires
    ON transcode_worker_enrolment_tokens(expires_at);

-- section: job_run_activity

-- Common job-run fields: what started a run beyond its trigger source, where
-- it runs, the reason code of its outcome, and typed progress any client can
-- draw without knowing the job. A null worker means the run is on Scryer.
ALTER TABLE workflow_operations ADD COLUMN trigger_ref_id TEXT;
ALTER TABLE workflow_operations ADD COLUMN runs_on_worker TEXT;
ALTER TABLE workflow_operations ADD COLUMN outcome_reason TEXT;
ALTER TABLE workflow_operations ADD COLUMN progress_done BIGINT;
ALTER TABLE workflow_operations ADD COLUMN progress_total BIGINT;
ALTER TABLE workflow_operations ADD COLUMN progress_unit TEXT;
ALTER TABLE workflow_operations ADD COLUMN progress_rate DOUBLE PRECISION;
ALTER TABLE workflow_operations ADD COLUMN progress_estimated_finish_at TIMESTAMPTZ;
ALTER TABLE workflow_operations ADD COLUMN progress_phase TEXT;

-- Paused and cancelling runs are still active.
DROP INDEX IF EXISTS idx_workflow_operations_active_job_started;
CREATE INDEX idx_workflow_operations_active_job_started
    ON workflow_operations (started_at ASC)
    WHERE job_key IS NOT NULL
      AND status IN ('queued', 'running', 'discovering', 'paused', 'cancelling');

-- section: job_run_trigger_index

-- Job-run history filtered by what started the runs, newest first.
CREATE INDEX IF NOT EXISTS idx_workflow_operations_trigger_started
    ON workflow_operations (trigger_source, started_at DESC)
    WHERE job_key IS NOT NULL;

-- section: transcode_worker_link

-- The worker link. A worker is found by the BLAKE3 fingerprint of its
-- identity key, set when it enrols. Scryer's own link identity is one row:
-- the seed of its ML-DSA key, encrypted with the master key when one is set.
ALTER TABLE transcode_workers ADD COLUMN key_fingerprint text;

CREATE UNIQUE INDEX idx_transcode_workers_key_fingerprint
    ON transcode_workers(key_fingerprint);

CREATE TABLE transcode_link_identity (
    id bigint PRIMARY KEY NOT NULL CHECK (id = 1),
    seed text NOT NULL,
    created_at timestamptz NOT NULL
);

-- section: transcode_worker_parked_jobs

-- Jobs a transcode worker parked: a pass kept failing in a way retrying does
-- not fix, so the worker stopped working on it and reported it. A row lives
-- until an administrator releases the job and the worker no longer lists it
-- among its parked jobs, or until the worker is removed. The worker holds at
-- most 64 parked jobs, so a worker's rows stay few.
CREATE TABLE transcode_worker_parked_jobs (
    worker_id text NOT NULL REFERENCES transcode_workers(id),
    job_id text NOT NULL,
    run bigint NOT NULL,
    reason text NOT NULL,
    strikes bigint NOT NULL,
    error text NOT NULL,
    parked_at timestamptz NOT NULL,
    received_at timestamptz NOT NULL,
    released_at timestamptz,
    PRIMARY KEY (worker_id, job_id)
);

CREATE INDEX idx_transcode_worker_parked_jobs_listing
    ON transcode_worker_parked_jobs(worker_id, released_at, parked_at DESC, job_id);

-- section: transcode_worker_capabilities

-- What a transcode worker's ffmpeg and hardware can do, as it reported at its
-- last check-in: one JSON document per worker, replaced whole when a check-in
-- carries a different one (the BLAKE3 digest tells) and never written by a
-- heartbeat. The row goes when the worker is removed.
CREATE TABLE transcode_worker_capabilities (
    worker_id text NOT NULL PRIMARY KEY REFERENCES transcode_workers(id),
    digest text NOT NULL,
    capabilities_json text NOT NULL,
    received_at timestamptz NOT NULL
);

-- section: transcode_jobs

-- Transcode jobs: one media file encoded with one transcode profile. A job
-- that has not ended (queued, running, paused or assembling) stays until it
-- ends, and at most one such job exists per media file. Placed, failed,
-- refused and cancelled jobs are deleted by housekeeping under history
-- retention.
-- No foreign key to the media file, as a job outlives the file's row.
-- `facet` is the title's facet when the job was queued, so the queue can
-- cancel the queued jobs of a facet turned off without reading titles. NULL
-- when the title was not found then.
CREATE TABLE transcode_jobs (
    id text PRIMARY KEY NOT NULL,
    media_file_id text NOT NULL,
    title_id text NOT NULL,
    facet text,
    episode_id text,
    profile_id text NOT NULL,
    profile_revision bigint NOT NULL,
    executor text NOT NULL,
    state text NOT NULL,
    worker_id text,
    run bigint NOT NULL,
    failed_runs bigint NOT NULL,
    confirmed_segments bigint NOT NULL,
    plan_json text NOT NULL,
    ledger_json text NOT NULL,
    source_path text NOT NULL,
    source_size bigint NOT NULL,
    output_path text,
    output_size bigint,
    output_blake3 text,
    reason text,
    reason_facts_json text,
    detail text,
    job_run_id text,
    queued_by text,
    queued_at timestamptz NOT NULL,
    started_at timestamptz,
    updated_at timestamptz NOT NULL,
    finished_at timestamptz
);

-- One job that has not ended per media file.
CREATE UNIQUE INDEX idx_transcode_jobs_open_media_file
    ON transcode_jobs(media_file_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');

-- The list, newest first, and filtered by state or by media file. The state
-- index also serves the queue's read of its open jobs at startup.
CREATE INDEX idx_transcode_jobs_listing ON transcode_jobs(queued_at DESC, id DESC);
CREATE INDEX idx_transcode_jobs_state_listing
    ON transcode_jobs(state, queued_at DESC, id DESC);
CREATE INDEX idx_transcode_jobs_media_file_listing
    ON transcode_jobs(media_file_id, queued_at DESC, id DESC);

-- Housekeeping: ended jobs past history retention.
CREATE INDEX idx_transcode_jobs_ended ON transcode_jobs(state, finished_at);

-- Activity's waiting transcodes: jobs no run shows yet, in queue order, and
-- those one user queued. The missing run leads each key so the read seeks it
-- instead of scanning the jobs of one state and sorting them.
CREATE INDEX idx_transcode_jobs_waiting ON transcode_jobs(job_run_id, queued_at, id)
    WHERE job_run_id IS NULL AND state IN ('queued', 'paused');
CREATE INDEX idx_transcode_jobs_waiting_by_user
    ON transcode_jobs(queued_by, job_run_id, queued_at, id)
    WHERE job_run_id IS NULL AND state IN ('queued', 'paused');

-- section: transcode_executors

-- SSH transcode hosts: machines Scryer runs ffmpeg on through one of its SSH
-- tunnel proxy configurations. A host names the configuration and copies
-- nothing from it; a configuration a host names cannot be deleted. A host is
-- kept until an administrator removes it.
CREATE TABLE transcode_ssh_hosts (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    proxy_config_id text NOT NULL,
    ffmpeg_path text NOT NULL,
    scratch_dir text NOT NULL,
    is_enabled boolean NOT NULL DEFAULT TRUE,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE UNIQUE INDEX idx_transcode_ssh_hosts_name ON transcode_ssh_hosts(LOWER(name));
CREATE INDEX idx_transcode_ssh_hosts_proxy ON transcode_ssh_hosts(proxy_config_id);

-- Storage mappings of transcode executors (workers and SSH hosts): this path
-- prefix as Scryer sees it is the same storage as this prefix on the
-- executor. An executor's mappings are read and replaced together, in
-- position order, and deleted with the executor.
CREATE TABLE transcode_storage_mappings (
    executor_kind text NOT NULL,
    executor_id text NOT NULL,
    position bigint NOT NULL,
    scryer_prefix text NOT NULL,
    host_prefix text NOT NULL,
    PRIMARY KEY (executor_kind, executor_id, position)
);

-- section: transcode_ssh_host_probes

-- The last probe of each SSH transcode host: when it ran, the reason code of
-- the first check that failed (NULL when every check passed) with its
-- sentence, and what it found as one JSON document. What the host's ffmpeg
-- can do is kept apart, read only when asked for, and is NULL when ffmpeg
-- did not run. One row per host, replaced by each probe; the row goes when
-- the host is removed.
CREATE TABLE transcode_ssh_host_probes (
    ssh_host_id text NOT NULL PRIMARY KEY REFERENCES transcode_ssh_hosts(id),
    probed_at timestamptz NOT NULL,
    reason text,
    message text,
    probe_json text NOT NULL,
    capabilities_json text
);

-- section: transcode_executor_threads

-- The CPU threads a transcode executor gives a pass's software work: NULL
-- leaves the choice to each library on the machine the pass runs on.
ALTER TABLE transcode_workers
    ADD COLUMN cpu_threads INTEGER CHECK (cpu_threads BETWEEN 1 AND 1024);
ALTER TABLE transcode_ssh_hosts
    ADD COLUMN cpu_threads INTEGER CHECK (cpu_threads BETWEEN 1 AND 1024);

-- section: transcode_job_failure

-- How the pass that failed a transcode job ended, in their own columns
-- beside the job's reason: the pass's end code, and ffmpeg's exit status
-- when it exited with one. NULL for every job no pass failed.
ALTER TABLE transcode_jobs ADD COLUMN failure_pass_end TEXT;
ALTER TABLE transcode_jobs ADD COLUMN failure_exit_code INTEGER;

-- section: transcode_job_rule_choice

-- What started a transcode job and, when a lifecycle rule started it, what
-- the rule chose for the original file. All three are written when the job
-- is queued and never change. NULL on jobs queued before these columns.
--
-- `original_choice` is 'keep' or 'delete', as quality profile transcoding
-- stores the same choice. `started_by` is the job trigger source ('rule',
-- 'manual', ...), and `started_by_ref_id` the id of what started it, such as
-- the rule's id.
ALTER TABLE transcode_jobs ADD COLUMN original_choice text;
ALTER TABLE transcode_jobs ADD COLUMN started_by text;
ALTER TABLE transcode_jobs ADD COLUMN started_by_ref_id text;

-- section: transcode_job_records

-- What a transcode was made with: the profile as it was queued, the choices
-- Scryer made, the encoder input and the tools that ran it, as one JSON
-- document. Written when each run starts, it goes with the job row. NULL
-- for a job not yet started.
ALTER TABLE transcode_jobs ADD COLUMN record_json text;
-- The arguments a run Scryer drives started ffmpeg with, kept apart from
-- the record so the run writes them in one statement. Cleared whenever a
-- run's record is written.
ALTER TABLE transcode_jobs ADD COLUMN record_arguments_json text;
-- What a worker reported running, with the run it reported for, kept apart
-- from the record so the report is one statement. Cleared whenever a run's
-- record is written, and read into the record only when its run matches.
ALTER TABLE transcode_jobs ADD COLUMN record_report_json text;

-- section: transcode_job_clean_stop

-- Set by a clean shutdown on each job Scryer was running part of itself
-- (a pass of its own ffmpeg, the join or the placement), and cleared when
-- the queue is next read. A job found mid-way through such a part with no
-- mark was stopped by Scryer dying, so it fails instead of starting again.
ALTER TABLE transcode_jobs ADD COLUMN clean_stop boolean NOT NULL DEFAULT false;
-- Set on a job Scryer died under while it placed its file, in the write
-- that keeps the job open at the next start: the check of whether that
-- placement landed has begun. A start that finds it set fails the job at
-- once, so the check itself cannot take Scryer down twice.
ALTER TABLE transcode_jobs ADD COLUMN placement_settle boolean NOT NULL DEFAULT false;

-- section: media_file_source_transcode_records

-- The placed transcode's copy of its job's record. It goes with the source
-- row, which goes with the file. NULL for an external encode.
ALTER TABLE media_file_sources ADD COLUMN transcode_record text;

-- section: poster_overlay_served_countdown

-- Whether the poster copies Scryer serves for a title carry a deletion
-- countdown, which the day's rollover redraws, or takes off once the date
-- goes. Copies written before this carried none.
ALTER TABLE poster_overlay_state ADD COLUMN served_countdown boolean NOT NULL DEFAULT false;
-- Pages through the titles whose served copies show a countdown, in title
-- order.
CREATE INDEX idx_poster_overlay_state_served_countdown
    ON poster_overlay_state(served_countdown, title_id);

-- section: poster_overlay_episode_render_countdown

-- Whether the episode overlay Scryer serves carries a deletion countdown,
-- which the day's rollover redraws, or takes off once the date goes.
-- Overlays drawn before this carried none.
ALTER TABLE poster_overlay_episode_masters ADD COLUMN render_countdown boolean NOT NULL DEFAULT false;
-- Pages through the titles with an episode overlay showing a countdown, in
-- title order.
CREATE INDEX idx_poster_overlay_episode_masters_render_countdown
    ON poster_overlay_episode_masters(render_countdown, title_id);

-- section: download_delete_remove_data

-- Whether an operator removal asks the download client to delete the
-- download's files as well. Commands queued before this kept the files.
ALTER TABLE download_queue_commands ADD COLUMN remove_data boolean NOT NULL DEFAULT false;

-- section: library_scan_unmatched_linked_target

-- For a refused linked folder conversion, the targets its links read when it
-- was refused. A refresh skips a lasting refusal only while they read alike.
-- NULL for every other item.
ALTER TABLE library_scan_unmatched_items ADD COLUMN linked_target TEXT;

-- section: media_file_link_volume

-- The volume a file was last seen alive on, as the disk service names it. A
-- link that later leads nowhere has its record retired only when the folder
-- left above its target is still on that volume. NULL until a scan sees the
-- file.
ALTER TABLE media_files ADD COLUMN link_volume TEXT;

-- section: poster_overlay_template_countdown_style

-- The countdown a poster template draws over a dated title whose template
-- shows no lifecycle field itself. Unknown values read back as the default
-- corner ribbon. Episode templates keep the default and never draw it. Each
-- poster template starts with the style the settings chose for all of them,
-- which stays the built-in template's.
ALTER TABLE poster_overlay_templates
    ADD COLUMN countdown_style TEXT NOT NULL DEFAULT 'corner_ribbon';
UPDATE poster_overlay_templates
   SET countdown_style = COALESCE(
       (SELECT countdown_style FROM poster_overlay_settings WHERE id = 'default'),
       'corner_ribbon')
 WHERE shape = 'poster';
-- No template is drawn as the countdown any more; the column is not read.
UPDATE poster_overlay_settings SET countdown_template_id = NULL
 WHERE countdown_template_id IS NOT NULL;
