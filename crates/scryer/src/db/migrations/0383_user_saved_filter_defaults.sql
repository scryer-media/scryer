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
