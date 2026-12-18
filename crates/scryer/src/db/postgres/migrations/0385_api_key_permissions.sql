-- An API key either acts with its owner's full permissions ('full') or
-- holds a permission set of its own and acts only with what both allow
-- ('limited'). Keys that exist keep full access and MCP use.
ALTER TABLE api_keys ADD COLUMN access_kind text NOT NULL DEFAULT 'full'
    CHECK (access_kind IN ('full', 'limited'));
ALTER TABLE api_keys ADD COLUMN mcp_access boolean NOT NULL DEFAULT true;

-- A limited key owns a permission set, so permission sets gain a third
-- owner column.
ALTER TABLE permission_sets
    ADD COLUMN api_key_id text UNIQUE REFERENCES api_keys(id) ON DELETE CASCADE;
ALTER TABLE permission_sets DROP CONSTRAINT permission_sets_check;
ALTER TABLE permission_sets ADD CONSTRAINT permission_sets_check
    CHECK (num_nonnulls(user_id, group_id, api_key_id) = 1);

-- A media issue's recycle can resume after a restart as its reviewer. When
-- a limited API key confirmed it, a copy of that key's limit is kept so the
-- resumed work does no more than the key could.
ALTER TABLE media_issues ADD COLUMN reviewed_by_limit_json text;
