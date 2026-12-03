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
