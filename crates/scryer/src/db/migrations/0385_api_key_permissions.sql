-- An API key either acts with its owner's full permissions ('full') or
-- holds a permission set of its own and acts only with what both allow
-- ('limited'). Keys that exist keep full access and MCP use.
ALTER TABLE api_keys ADD COLUMN access_kind TEXT NOT NULL DEFAULT 'full'
    CHECK (access_kind IN ('full', 'limited'));
ALTER TABLE api_keys ADD COLUMN mcp_access INTEGER NOT NULL DEFAULT 1;

-- A limited key owns a permission set, so permission sets gain a third
-- owner column. SQLite cannot alter a CHECK, so the table is rebuilt; its
-- library rows are held aside first so dropping the old table removes none.
CREATE TABLE permission_set_libraries_hold (
    set_id TEXT NOT NULL,
    library_id TEXT NOT NULL,
    permission_mask INTEGER NOT NULL,
    PRIMARY KEY (set_id, library_id)
);

INSERT INTO permission_set_libraries_hold (set_id, library_id, permission_mask)
SELECT set_id, library_id, permission_mask FROM permission_set_libraries;

DROP TABLE permission_set_libraries;

CREATE TABLE permission_sets_0385 (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    group_id TEXT UNIQUE REFERENCES permission_groups(id) ON DELETE CASCADE,
    api_key_id TEXT UNIQUE REFERENCES api_keys(id) ON DELETE CASCADE,
    app_permission_mask INTEGER NOT NULL DEFAULT 0,
    all_libraries_permission_mask INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL,
    CHECK ((user_id IS NOT NULL) + (group_id IS NOT NULL) + (api_key_id IS NOT NULL) = 1)
);

INSERT INTO permission_sets_0385
    (id, user_id, group_id, app_permission_mask, all_libraries_permission_mask, updated_at)
SELECT id, user_id, group_id, app_permission_mask, all_libraries_permission_mask, updated_at
  FROM permission_sets;

DROP TABLE permission_sets;
ALTER TABLE permission_sets_0385 RENAME TO permission_sets;

CREATE TABLE permission_set_libraries (
    set_id TEXT NOT NULL REFERENCES permission_sets(id) ON DELETE CASCADE,
    library_id TEXT NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    permission_mask INTEGER NOT NULL,
    PRIMARY KEY (set_id, library_id)
);

INSERT INTO permission_set_libraries (set_id, library_id, permission_mask)
SELECT set_id, library_id, permission_mask FROM permission_set_libraries_hold;

DROP TABLE permission_set_libraries_hold;

-- Removing a library removes its rows.
CREATE INDEX idx_permission_set_libraries_library
    ON permission_set_libraries(library_id);

-- A media issue's recycle can resume after a restart as its reviewer. When
-- a limited API key confirmed it, a copy of that key's limit is kept so the
-- resumed work does no more than the key could.
ALTER TABLE media_issues ADD COLUMN reviewed_by_limit_json TEXT;
