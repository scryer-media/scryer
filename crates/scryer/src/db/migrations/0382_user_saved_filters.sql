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
