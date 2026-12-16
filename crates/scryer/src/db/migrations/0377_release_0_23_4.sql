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

-- section: media_server_playback_season_items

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

-- section: poster_overlay_item_state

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

-- section: ui_catalog_view_sort

-- The order a user sorts a catalog in is remembered with the catalog's view
-- mode, per device class and facet. NULL means no sort was saved and the web
-- uses its default.
ALTER TABLE user_ui_catalog_views ADD COLUMN sort_key TEXT;
ALTER TABLE user_ui_catalog_views ADD COLUMN sort_direction TEXT;

-- section: user_saved_filters

-- Named filters a user saves for one scope (movies, series, anime, discover, wanted, calendar, history).
-- They are private to their user, kept until the user deletes them, and go
-- with the user. `conditions_json` is the filter the web sends to the page;
-- `view_json` optionally remembers the sort and layout that went with it.
CREATE TABLE user_saved_filters (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    scope TEXT NOT NULL,
    name TEXT NOT NULL,
    -- The name as the uniqueness check compares it: trimmed and lowercased.
    name_key TEXT NOT NULL,
    conditions_json TEXT NOT NULL,
    view_json TEXT,
    is_default INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Serves the per-scope list, ordered by name, and keeps names distinct.
CREATE UNIQUE INDEX idx_user_saved_filters_user_scope_name
    ON user_saved_filters(user_id, scope, name_key);

-- At most one default per user and scope.
CREATE UNIQUE INDEX idx_user_saved_filters_one_default
    ON user_saved_filters(user_id, scope)
    WHERE is_default = 1;

-- Where no default is set, a catalog reopens with the filters and sort last
-- used. On unless the user turns it off.
ALTER TABLE user_ui_settings ADD COLUMN restore_last_catalog_filters INTEGER NOT NULL DEFAULT 1;

-- section: user_saved_filter_defaults

-- Saved filters apply on every page that filters titles, so the filter a page
-- opens with no longer has to be one saved on that page. One row per user and
-- page; deleting the filter or the user removes it.
CREATE TABLE user_saved_filter_defaults (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    surface TEXT NOT NULL,
    saved_filter_id TEXT NOT NULL REFERENCES user_saved_filters(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, surface)
);

-- Serves the cascade from a deleted filter.
CREATE INDEX idx_user_saved_filter_defaults_filter
    ON user_saved_filter_defaults(saved_filter_id);

INSERT INTO user_saved_filter_defaults (user_id, surface, saved_filter_id)
SELECT user_id, scope, id FROM user_saved_filters WHERE is_default = 1;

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
    library_id TEXT NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    profile_slot TEXT NOT NULL CHECK (profile_slot <> ''),
    quality_profile_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    placement TEXT NOT NULL DEFAULT 'same_folder'
        CHECK (placement IN ('same_folder', 'second_root')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (library_id, profile_slot)
);

-- A library adds each quality profile at most once.
CREATE UNIQUE INDEX idx_library_quality_profile_slots_profile
    ON library_quality_profile_slots (library_id, quality_profile_id);

-- A title's own choice for one of its library's added quality profiles:
-- switched off, or filled by another quality profile. No row means the
-- library's choice stands.
CREATE TABLE title_quality_profile_slots (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    profile_slot TEXT NOT NULL CHECK (profile_slot <> ''),
    enabled INTEGER NOT NULL DEFAULT 1,
    quality_profile_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (title_id, profile_slot)
);

-- Every existing file, link and scope row belongs to the main quality
-- profile. The episode link carries its file's key so one primary per episode
-- can be one primary per episode and quality profile.
ALTER TABLE media_files ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
ALTER TABLE file_episode_map ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
DROP INDEX idx_file_episode_map_one_primary_per_episode;
CREATE UNIQUE INDEX idx_file_episode_map_one_primary_per_episode
    ON file_episode_map (episode_id, profile_slot)
    WHERE role = 'primary';

ALTER TABLE pending_releases ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';
DROP INDEX idx_pending_releases_active_release_identity;
CREATE UNIQUE INDEX idx_pending_releases_active_release_identity
    ON pending_releases (release_identity, profile_slot)
    WHERE status IN ('waiting', 'standby', 'processing', 'needs_review');

ALTER TABLE download_submissions ADD COLUMN profile_slot TEXT NOT NULL DEFAULT '';

-- wanted_items holds one row per scope in a table constraint, which SQLite
-- can only change by rebuilding the table. release_decisions references it
-- and cascades from it, so its rows are held aside while wanted_items is
-- replaced and then written back; a decision whose scope no longer exists is
-- one the cascade would already have removed.
CREATE TABLE wanted_items_rebuild (
    id              TEXT NOT NULL PRIMARY KEY,
    title_id        TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    episode_id      TEXT REFERENCES episodes(id) ON DELETE CASCADE,
    media_type      TEXT NOT NULL,
    last_search_at  TEXT,
    status          TEXT NOT NULL DEFAULT 'wanted',
    grabbed_release TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    collection_id TEXT REFERENCES collections(id),
    series_movie_link_id TEXT REFERENCES series_movie_links(id),
    profile_slot TEXT NOT NULL DEFAULT '',
    UNIQUE(title_id, episode_id, profile_slot)
);
INSERT INTO wanted_items_rebuild
    (id, title_id, episode_id, media_type, last_search_at, status, grabbed_release,
     created_at, updated_at, collection_id, series_movie_link_id)
SELECT id, title_id, episode_id, media_type, last_search_at, status, grabbed_release,
       created_at, updated_at, collection_id, series_movie_link_id
  FROM wanted_items w
 -- A row whose parent is gone could only have been written with foreign keys
 -- off; the rebuilt table checks them, so such a row is left behind.
 WHERE EXISTS (SELECT 1 FROM titles t WHERE t.id = w.title_id)
   AND (w.episode_id IS NULL
        OR EXISTS (SELECT 1 FROM episodes e WHERE e.id = w.episode_id))
   AND (w.collection_id IS NULL
        OR EXISTS (SELECT 1 FROM collections c WHERE c.id = w.collection_id))
   AND (w.series_movie_link_id IS NULL
        OR EXISTS (SELECT 1 FROM series_movie_links l WHERE l.id = w.series_movie_link_id));

CREATE TABLE release_decisions_hold (
    id TEXT NOT NULL PRIMARY KEY,
    wanted_item_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
    release_title TEXT NOT NULL,
    release_url TEXT,
    release_size_bytes INTEGER,
    decision_code TEXT NOT NULL,
    candidate_score INTEGER NOT NULL,
    current_score INTEGER,
    score_delta INTEGER,
    explanation_json BLOB,
    created_at TEXT NOT NULL
);
INSERT INTO release_decisions_hold
    (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
     decision_code, candidate_score, current_score, score_delta, explanation_json, created_at)
SELECT id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
       decision_code, candidate_score, current_score, score_delta, explanation_json, created_at
  FROM release_decisions;
DROP TABLE release_decisions;
DROP TABLE wanted_items;
ALTER TABLE wanted_items_rebuild RENAME TO wanted_items;

CREATE TABLE release_decisions (
    id TEXT NOT NULL PRIMARY KEY,
    wanted_item_id TEXT NOT NULL REFERENCES wanted_items(id) ON DELETE CASCADE,
    title_id TEXT NOT NULL,
    release_title TEXT NOT NULL,
    release_url TEXT,
    release_size_bytes INTEGER,
    decision_code TEXT NOT NULL,
    candidate_score INTEGER NOT NULL,
    current_score INTEGER,
    score_delta INTEGER,
    explanation_json BLOB,
    created_at TEXT NOT NULL,
    profile_slot TEXT NOT NULL DEFAULT ''
);
INSERT INTO release_decisions
    (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
     decision_code, candidate_score, current_score, score_delta, explanation_json, created_at)
SELECT id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
       decision_code, candidate_score, current_score, score_delta, explanation_json, created_at
  FROM release_decisions_hold
 WHERE wanted_item_id IN (SELECT id FROM wanted_items);
DROP TABLE release_decisions_hold;

-- One scope row per quality profile. The unique indexes lead with the same
-- columns as before, so the reads they served are served the same way.
CREATE UNIQUE INDEX idx_wanted_items_series_movie_link
    ON wanted_items (series_movie_link_id, profile_slot)
    WHERE series_movie_link_id IS NOT NULL;
CREATE UNIQUE INDEX idx_wanted_items_movie_unique
    ON wanted_items (title_id, profile_slot)
    WHERE episode_id IS NULL
      AND collection_id IS NULL
      AND series_movie_link_id IS NULL;
CREATE UNIQUE INDEX idx_wanted_items_collection_id
    ON wanted_items (collection_id, profile_slot)
    WHERE collection_id IS NOT NULL AND episode_id IS NULL;
CREATE INDEX idx_wanted_items_episode
    ON wanted_items (episode_id);
CREATE INDEX idx_wanted_items_collection
    ON wanted_items (collection_id);
CREATE INDEX idx_wanted_items_status_updated_at
    ON wanted_items (status, updated_at);
CREATE INDEX idx_wanted_items_updated_at
    ON wanted_items (updated_at);
CREATE INDEX idx_wanted_items_title_id_id
    ON wanted_items (title_id, id);

CREATE INDEX idx_release_decisions_wanted
    ON release_decisions (wanted_item_id, created_at DESC);
CREATE INDEX idx_release_decisions_created_at
    ON release_decisions (created_at DESC);
CREATE INDEX idx_release_decisions_title_created_at
    ON release_decisions (title_id, created_at);
CREATE INDEX idx_release_decisions_identity
    ON release_decisions (wanted_item_id, release_title, decision_code);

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
    ADD COLUMN rule_switched_off_profiles_json TEXT NOT NULL DEFAULT '[]';

-- section: poster_overlay_countdown_template

-- The template drawn as the lifecycle deletion countdown. NULL draws the
-- built-in one, as it does once the chosen template is deleted.
ALTER TABLE poster_overlay_settings
    ADD COLUMN countdown_template_id TEXT REFERENCES poster_overlay_templates(id) ON DELETE SET NULL;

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
    applied_at TEXT NOT NULL
);

CREATE TABLE scene_numbering_shows (
    tvdb_id INTEGER PRIMARY KEY NOT NULL,
    follows_tvdb INTEGER NOT NULL
);

-- TVDB episodes tvdb_episode_start..tvdb_episode_end of tvdb_season are scene
-- episodes scene_episode_start.. of scene_season, in step; the scene absolute
-- number, when the scene uses one, steps from scene_absolute_start.
CREATE TABLE scene_numbering_ranges (
    tvdb_id INTEGER NOT NULL,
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
    tvdb_id INTEGER NOT NULL,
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
    names INTEGER NOT NULL,
    word_risk REAL,
    joint INTEGER NOT NULL
);

-- Names that mean one TVDB season of a series, such as a sequel's own title.
CREATE TABLE season_names (
    tvdb_id INTEGER NOT NULL,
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

-- 1 on a name the projection derived for the title (a scene name or a
-- written form), 0 on a name the title holds itself. Whether another title
-- holds a name is judged against held names only.
ALTER TABLE title_search_terms ADD COLUMN derived INTEGER NOT NULL DEFAULT 0;

-- section: poster_overlay_purge_mark

-- A title's poster master and rendered copies may go at the next
-- housekeeping run: set when its library's overlays are turned off or
-- reverted, or when the row is first written while they are off; cleared
-- when they are turned back on, which keeps the files for reuse.
-- Housekeeping removes a marked row and its files once nothing needs the
-- master any more: no countdown is pushed from it and no media server still
-- waits for it to be put back.
ALTER TABLE poster_overlay_state ADD COLUMN purge_marked_at TEXT;

-- Pages through the marked rows only.
CREATE INDEX idx_poster_overlay_state_purge_marked
    ON poster_overlay_state(title_id)
    WHERE purge_marked_at IS NOT NULL;

-- section: poster_overlay_episode_switch

-- Every episode with a file carries an overlay of its own. Offered only for
-- series and anime libraries, and separate from the poster switch.
ALTER TABLE poster_overlay_libraries
    ADD COLUMN episodes_enabled INTEGER NOT NULL DEFAULT 0;

-- section: poster_overlay_episode_masters

-- The episode master: Scryer's own copy of an episode's upstream still,
-- kept under the overlay data root for episodes in libraries with episode
-- overlays on. One row per episode that was fetched or tried. Rows go with
-- their episode, so with its title and library too. Reads find rows by
-- their primary key, except the retry read, which walks the index below.
CREATE TABLE poster_overlay_episode_masters (
    episode_id TEXT PRIMARY KEY NOT NULL REFERENCES episodes(id) ON DELETE CASCADE,
    -- The episode's series; its files sit in the series' folder.
    title_id TEXT NOT NULL,
    -- `ready` when the master and its small copy are on disk, `failed`
    -- when the last fetch did not produce them.
    master_state TEXT NOT NULL,
    -- BLAKE3 identity of the upstream URL the master was fetched from.
    source_identity TEXT NOT NULL,
    master_width INTEGER,
    master_height INTEGER,
    -- BLAKE3 digests of the stored master and small copy.
    master_digest TEXT,
    small_width INTEGER,
    small_height INTEGER,
    small_digest TEXT,
    fetched_at TEXT,
    -- Reason code of the last failure, and when it is tried again.
    failure_reason TEXT,
    failure_count INTEGER NOT NULL DEFAULT 0,
    retry_after TEXT,
    -- The overlay drawn from the master: the inputs it was drawn from, the
    -- digest of what was drawn, and when. NULL until one is drawn.
    render_input_hash TEXT,
    render_output_digest TEXT,
    rendered_at TEXT,
    updated_at TEXT NOT NULL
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
ALTER TABLE poster_overlay_episode_masters ADD COLUMN purge_marked_at TEXT;

-- Pages through the marked rows only.
CREATE INDEX idx_poster_overlay_episode_masters_purge_marked
    ON poster_overlay_episode_masters(episode_id)
    WHERE purge_marked_at IS NOT NULL;

-- section: poster_overlay_item_state_master_base

-- An episode title card drawn on Scryer's own episode master instead of on
-- an image captured from the server. Such a row keeps no captured file:
-- restoring it uploads the plain master. While it records an upload on a
-- connection whose push switch is on, housekeeping keeps that master.
ALTER TABLE poster_overlay_item_state ADD COLUMN master_base INTEGER NOT NULL DEFAULT 0;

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
    ADD COLUMN shape TEXT NOT NULL DEFAULT 'poster' CHECK (shape IN ('poster', 'episode'));

-- The episode template a library draws on its episode images. NULL selects
-- the built-in one, as it does once the chosen template is deleted.
ALTER TABLE poster_overlay_libraries
    ADD COLUMN episode_template_id TEXT REFERENCES poster_overlay_templates(id) ON DELETE SET NULL;

-- section: poster_overlay_push_facts

-- Whether the copy last pushed for an item carries a lifecycle countdown,
-- which the day's rollover redraws, as a fact of its own. Rows already
-- written carry it in their change key, after a `+`.
ALTER TABLE poster_overlay_push_state ADD COLUMN pushed_countdown INTEGER NOT NULL DEFAULT 0;

UPDATE poster_overlay_push_state SET pushed_countdown = 1 WHERE pushed_input_hash LIKE '%+%';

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
    ADD COLUMN poster_logo_choice TEXT NOT NULL DEFAULT 'provider'
        CHECK (poster_logo_choice IN ('provider', 'custom', 'none'));

UPDATE plex_collection_lists
   SET poster_logo_choice = CASE
           WHEN poster_logo_source = 'custom' THEN 'custom'
           WHEN poster_logo = 1 THEN 'provider'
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
    pack_id TEXT PRIMARY KEY NOT NULL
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
    media_file_id TEXT PRIMARY KEY NOT NULL REFERENCES media_files(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    -- The source file as it was: where it lived, its size, the size its
    -- release announced, and its analysed facts.
    file_path TEXT NOT NULL,
    original_file_path TEXT,
    size_bytes INTEGER NOT NULL,
    announced_size_bytes INTEGER,
    scan_status TEXT NOT NULL,
    -- zstd-compressed, as media_file_analyses stores it; NULL when the source
    -- had no published analysis.
    analysis BLOB,
    -- The analysed picture size, beside the blob so ranking queries read it.
    video_width INTEGER,
    video_height INTEGER,
    -- Its content hashes, when it had them.
    full_blake3 TEXT,
    move_crc TEXT,
    move_crc_algorithm TEXT,
    hash_computed_at TEXT,
    full_hash_mark TEXT,
    -- Its release identity.
    quality_id TEXT,
    resolution TEXT,
    scene_name TEXT,
    release_group TEXT,
    source_type TEXT,
    video_codec_parsed TEXT,
    audio_codec_parsed TEXT,
    audio_channels_parsed TEXT,
    edition TEXT,
    grabbed_release_title TEXT,
    grabbed_at TEXT,
    indexer_source TEXT,
    release_hash TEXT,
    release_listing_json TEXT,
    arr_file_evidence TEXT,
    acquisition_score INTEGER,
    -- How the file was produced.
    transcode_profile_id TEXT,
    transcode_profile_revision INTEGER,
    executor TEXT,
    encoder_name TEXT,
    encoder_version TEXT,
    started_at TEXT,
    finished_at TEXT,
    recorded_at TEXT NOT NULL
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
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    encoder TEXT NOT NULL,
    level TEXT,
    video_json TEXT,
    audio_json TEXT,
    expert_json TEXT,
    revision INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_transcode_profiles_name ON transcode_profiles(LOWER(name));

-- A quality profile's choice of transcode profile, and whether the original
-- is to be kept or deleted after a conversion. One row per quality profile, and
-- the quality profile store removes the row when its quality profile goes.
CREATE TABLE quality_profile_transcoding (
    quality_profile_id TEXT PRIMARY KEY NOT NULL,
    transcode_profile_id TEXT NOT NULL REFERENCES transcode_profiles(id),
    original TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_quality_profile_transcoding_profile
    ON quality_profile_transcoding(transcode_profile_id);

-- section: transcode_workers

-- Remote transcode workers. A worker is kept until an administrator removes
-- it. The check-in is one bounded JSON document, and the columns beside it are the
-- ones the list sorts or filters on.
CREATE TABLE transcode_workers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    enrolment_state TEXT NOT NULL,
    enrolment_expires_at TEXT,
    public_key TEXT,
    created_at TEXT NOT NULL,
    revoked_at TEXT,
    last_heartbeat_at TEXT,
    worker_version TEXT,
    protocol_version INTEGER,
    protocol_min_version INTEGER,
    ffmpeg_release_major INTEGER,
    ffmpeg_release_minor INTEGER,
    ffmpeg_source TEXT,
    current_run_id TEXT,
    check_in_json TEXT
);

CREATE UNIQUE INDEX idx_transcode_workers_name ON transcode_workers(LOWER(name));

-- Single-use enrolment tokens, stored only as their BLAKE3 hash. A used token
-- is burned, not deleted: it records the worker key that used it, so the same
-- worker may present it again if its welcome was lost. A token is deleted
-- when its worker is revoked or removed, and by housekeeping once it expires.
CREATE TABLE transcode_worker_enrolment_tokens (
    token_hash TEXT PRIMARY KEY NOT NULL,
    worker_id TEXT NOT NULL REFERENCES transcode_workers(id),
    expires_at TEXT NOT NULL,
    burned_by_key TEXT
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
ALTER TABLE workflow_operations ADD COLUMN progress_done INTEGER;
ALTER TABLE workflow_operations ADD COLUMN progress_total INTEGER;
ALTER TABLE workflow_operations ADD COLUMN progress_unit TEXT;
ALTER TABLE workflow_operations ADD COLUMN progress_rate REAL;
ALTER TABLE workflow_operations ADD COLUMN progress_estimated_finish_at TEXT;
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
ALTER TABLE transcode_workers ADD COLUMN key_fingerprint TEXT;

CREATE UNIQUE INDEX idx_transcode_workers_key_fingerprint
    ON transcode_workers(key_fingerprint);

CREATE TABLE transcode_link_identity (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    seed TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- section: transcode_worker_parked_jobs

-- Jobs a transcode worker parked: a pass kept failing in a way retrying does
-- not fix, so the worker stopped working on it and reported it. A row lives
-- until an administrator releases the job and the worker no longer lists it
-- among its parked jobs, or until the worker is removed. The worker holds at
-- most 64 parked jobs, so a worker's rows stay few.
CREATE TABLE transcode_worker_parked_jobs (
    worker_id TEXT NOT NULL REFERENCES transcode_workers(id),
    job_id TEXT NOT NULL,
    run INTEGER NOT NULL,
    reason TEXT NOT NULL,
    strikes INTEGER NOT NULL,
    error TEXT NOT NULL,
    parked_at TEXT NOT NULL,
    received_at TEXT NOT NULL,
    released_at TEXT,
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
    worker_id TEXT NOT NULL PRIMARY KEY REFERENCES transcode_workers(id),
    digest TEXT NOT NULL,
    capabilities_json TEXT NOT NULL,
    received_at TEXT NOT NULL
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
    id TEXT PRIMARY KEY NOT NULL,
    media_file_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
    facet TEXT,
    episode_id TEXT,
    profile_id TEXT NOT NULL,
    profile_revision INTEGER NOT NULL,
    executor TEXT NOT NULL,
    state TEXT NOT NULL,
    worker_id TEXT,
    run INTEGER NOT NULL,
    failed_runs INTEGER NOT NULL,
    confirmed_segments INTEGER NOT NULL,
    plan_json TEXT NOT NULL,
    ledger_json TEXT NOT NULL,
    source_path TEXT NOT NULL,
    source_size INTEGER NOT NULL,
    output_path TEXT,
    output_size INTEGER,
    output_blake3 TEXT,
    reason TEXT,
    reason_facts_json TEXT,
    detail TEXT,
    job_run_id TEXT,
    queued_by TEXT,
    queued_at TEXT NOT NULL,
    started_at TEXT,
    updated_at TEXT NOT NULL,
    finished_at TEXT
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
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    proxy_config_id TEXT NOT NULL,
    ffmpeg_path TEXT NOT NULL,
    scratch_dir TEXT NOT NULL,
    is_enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_transcode_ssh_hosts_name ON transcode_ssh_hosts(LOWER(name));
CREATE INDEX idx_transcode_ssh_hosts_proxy ON transcode_ssh_hosts(proxy_config_id);

-- Storage mappings of transcode executors (workers and SSH hosts): this path
-- prefix as Scryer sees it is the same storage as this prefix on the
-- executor. An executor's mappings are read and replaced together, in
-- position order, and deleted with the executor.
CREATE TABLE transcode_storage_mappings (
    executor_kind TEXT NOT NULL,
    executor_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    scryer_prefix TEXT NOT NULL,
    host_prefix TEXT NOT NULL,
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
    ssh_host_id TEXT NOT NULL PRIMARY KEY REFERENCES transcode_ssh_hosts(id),
    probed_at TEXT NOT NULL,
    reason TEXT,
    message TEXT,
    probe_json TEXT NOT NULL,
    capabilities_json TEXT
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
ALTER TABLE transcode_jobs ADD COLUMN original_choice TEXT;
ALTER TABLE transcode_jobs ADD COLUMN started_by TEXT;
ALTER TABLE transcode_jobs ADD COLUMN started_by_ref_id TEXT;

-- section: transcode_job_records

-- What a transcode was made with: the profile as it was queued, the choices
-- Scryer made, the encoder input and the tools that ran it, as one JSON
-- document. Written when each run starts, it goes with the job row. NULL
-- for a job not yet started.
ALTER TABLE transcode_jobs ADD COLUMN record_json TEXT;
-- The arguments a run Scryer drives started ffmpeg with, kept apart from
-- the record so the run writes them in one statement. Cleared whenever a
-- run's record is written.
ALTER TABLE transcode_jobs ADD COLUMN record_arguments_json TEXT;
-- What a worker reported running, with the run it reported for, kept apart
-- from the record so the report is one statement. Cleared whenever a run's
-- record is written, and read into the record only when its run matches.
ALTER TABLE transcode_jobs ADD COLUMN record_report_json TEXT;

-- section: transcode_job_clean_stop

-- Set by a clean shutdown on each job Scryer was running part of itself
-- (a pass of its own ffmpeg, the join or the placement), and cleared when
-- the queue is next read. A job found mid-way through such a part with no
-- mark was stopped by Scryer dying, so it fails instead of starting again.
ALTER TABLE transcode_jobs ADD COLUMN clean_stop INTEGER NOT NULL DEFAULT 0;
-- Set on a job Scryer died under while it placed its file, in the write
-- that keeps the job open at the next start: the check of whether that
-- placement landed has begun. A start that finds it set fails the job at
-- once, so the check itself cannot take Scryer down twice.
ALTER TABLE transcode_jobs ADD COLUMN placement_settle INTEGER NOT NULL DEFAULT 0;

-- section: media_file_source_transcode_records

-- The placed transcode's copy of its job's record. It goes with the source
-- row, which goes with the file. NULL for an external encode.
ALTER TABLE media_file_sources ADD COLUMN transcode_record TEXT;

-- section: poster_overlay_served_countdown

-- Whether the poster copies Scryer serves for a title carry a deletion
-- countdown, which the day's rollover redraws, or takes off once the date
-- goes. Copies written before this carried none.
ALTER TABLE poster_overlay_state ADD COLUMN served_countdown INTEGER NOT NULL DEFAULT 0;
-- Pages through the titles whose served copies show a countdown, in title
-- order.
CREATE INDEX idx_poster_overlay_state_served_countdown
    ON poster_overlay_state(served_countdown, title_id);

-- section: poster_overlay_episode_render_countdown

-- Whether the episode overlay Scryer serves carries a deletion countdown,
-- which the day's rollover redraws, or takes off once the date goes.
-- Overlays drawn before this carried none.
ALTER TABLE poster_overlay_episode_masters ADD COLUMN render_countdown INTEGER NOT NULL DEFAULT 0;
-- Pages through the titles with an episode overlay showing a countdown, in
-- title order.
CREATE INDEX idx_poster_overlay_episode_masters_render_countdown
    ON poster_overlay_episode_masters(render_countdown, title_id);

-- section: download_delete_remove_data

-- Whether an operator removal asks the download client to delete the
-- download's files as well. Commands queued before this kept the files.
ALTER TABLE download_queue_commands ADD COLUMN remove_data INTEGER NOT NULL DEFAULT 0;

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
