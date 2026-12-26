-- Titles a user marked as not interested in discovery. The row keeps the
-- title and year it was dismissed under, because discovery's own rows are
-- pruned. A user keeps a bounded number of them, the newest; they go with the
-- user.
CREATE TABLE user_discovery_dismissals (
    user_id text NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- The discovery target key, trimmed and in lower case.
    target_key text NOT NULL,
    facet text NOT NULL CHECK (facet IN ('movie', 'series', 'anime')),
    display_title text NOT NULL,
    year integer,
    dismissed_at timestamptz NOT NULL,
    PRIMARY KEY (user_id, target_key)
);

CREATE INDEX idx_user_discovery_dismissals_recent
    ON user_discovery_dismissals (user_id, dismissed_at DESC, target_key);
