-- Subtitle language profiles and the stored list of files missing a subtitle.
--
-- A profile is an ordered list of wanted languages. Each item may carry an
-- audio condition, and the profile may name a cutoff: once a file has the
-- cutoff item, or any item when the cutoff is `any`, the items after it are
-- no longer wanted. The `default` profile is the one every library uses
-- until it names another; a title may name its own. The default profile
-- takes over the languages of the `subtitles.languages` setting, which is
-- retired here.
CREATE TABLE subtitle_language_profiles (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    items_json TEXT NOT NULL,
    cutoff_kind TEXT NOT NULL CHECK (cutoff_kind IN ('none', 'any', 'item')),
    cutoff_position INTEGER,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- The setting's stored value, or its default when it was never saved. A
-- value that is not a list of languages wanted nothing before and wants
-- nothing now.
INSERT INTO subtitle_language_profiles
    (id, name, items_json, cutoff_kind, cutoff_position, created_at, updated_at)
SELECT 'default',
       'Default',
       COALESCE(
           (SELECT CASE
                       WHEN json_valid(v.value_json) AND json_type(v.value_json) = 'array'
                           THEN v.value_json
                       WHEN json_valid(v.value_json) AND json_type(v.value_json) = 'text'
                            AND json_valid(json_extract(v.value_json, '$'))
                            AND json_type(json_extract(v.value_json, '$')) = 'array'
                           THEN json_extract(v.value_json, '$')
                   END
              FROM settings_values AS v
              JOIN settings_definitions AS d ON d.id = v.setting_definition_id
             WHERE d.key_name = 'subtitles.languages'
               AND v.scope = 'system'
               AND v.scope_id IS NULL
             LIMIT 1),
           '[]'),
       'none',
       NULL,
       strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
       strftime('%Y-%m-%dT%H:%M:%fZ', 'now');

DELETE FROM settings_definitions WHERE key_name = 'subtitles.languages';

-- The profile a library names. A library with no row uses the default.
CREATE TABLE library_subtitle_profiles (
    library_id TEXT PRIMARY KEY NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    profile_id TEXT NOT NULL REFERENCES subtitle_language_profiles(id)
);

-- Counts the libraries that name a profile before it is deleted.
CREATE INDEX idx_library_subtitle_profiles_profile
    ON library_subtitle_profiles(profile_id);

-- The profile a title names. A title with no row uses its library's.
CREATE TABLE title_subtitle_profiles (
    title_id TEXT PRIMARY KEY NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    profile_id TEXT NOT NULL REFERENCES subtitle_language_profiles(id)
);

-- Counts the titles that name a profile before it is deleted.
CREATE INDEX idx_title_subtitle_profiles_profile
    ON title_subtitle_profiles(profile_id);

-- One row per media file that misses a language its title's profile wants.
-- `sort_title` is the title's name in lower case, for page order. `due_at`
-- is when an automatic search may next look for the file, written
-- as fixed-width UTC text so text order is time order. A row whose file or
-- title is gone is removed the next time its title is worked out.
CREATE TABLE subtitle_missing (
    media_file_id TEXT PRIMARY KEY NOT NULL,
    title_id TEXT NOT NULL,
    library_id TEXT NOT NULL,
    facet TEXT NOT NULL,
    monitored INTEGER NOT NULL,
    sort_title TEXT NOT NULL,
    missing_json TEXT NOT NULL,
    due_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- The automatic search: monitored rows of one facet that are due, in due
-- order, a page at a time.
CREATE INDEX idx_subtitle_missing_due
    ON subtitle_missing(monitored, facet, due_at, media_file_id);

-- The Wanted page: monitored rows of the libraries a user may manage
-- subtitles in, by library and then title, a page at a time.
CREATE INDEX idx_subtitle_missing_page
    ON subtitle_missing(library_id, monitored, sort_title, media_file_id);

-- Working out one title's rows again.
CREATE INDEX idx_subtitle_missing_title
    ON subtitle_missing(title_id);

-- Titles whose rows are to be worked out again after a change that raises
-- no event. A later mark replaces an earlier one's version.
CREATE TABLE subtitle_missing_marks (
    title_id TEXT PRIMARY KEY NOT NULL,
    version INTEGER NOT NULL
);

-- Rebuilds asked for and not finished: `all`, or `library:<id>`. Each walks
-- titles in id order from `after_title_id`. The first one builds the list.
CREATE TABLE subtitle_missing_rebuilds (
    scope TEXT PRIMARY KEY NOT NULL,
    library_id TEXT,
    after_title_id TEXT,
    version INTEGER NOT NULL
);

INSERT INTO subtitle_missing_rebuilds (scope, library_id, after_title_id, version)
VALUES ('all', NULL, NULL, 0);

-- The subtitles recorded at a path, for any media file: deleting a video
-- keeps a subtitle in its Subs folder that another file still records.
CREATE INDEX idx_subtitle_downloads_file_path
    ON subtitle_downloads(file_path);

-- Subtitles Scryer chose itself below a full match, searched again for a
-- clearly better one until `expires_at`. `content_hash` is the BLAKE3 hash of
-- the file as Scryer left it; a file that no longer has it was edited and is
-- never replaced. A row goes when it expires, when the file was edited or
-- replaced, or with its download.
CREATE TABLE subtitle_upgrades (
    subtitle_download_id TEXT PRIMARY KEY NOT NULL
        REFERENCES subtitle_downloads(id) ON DELETE CASCADE,
    media_file_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
    score INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    attempts INTEGER NOT NULL,
    due_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

-- The upgrade pass: rows that are due, in due order.
CREATE INDEX idx_subtitle_upgrades_due
    ON subtitle_upgrades(due_at, subtitle_download_id);
