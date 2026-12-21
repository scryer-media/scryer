-- An API key either acts with its owner's full permissions ('full') or
-- holds a permission set of its own and acts only with what both allow
-- ('limited'). Keys that exist keep full access and MCP use.
ALTER TABLE api_keys ADD COLUMN access_kind TEXT NOT NULL DEFAULT 'full'
    CHECK (access_kind IN ('full', 'limited'));
ALTER TABLE api_keys ADD COLUMN mcp_access INTEGER NOT NULL DEFAULT 1;

-- A media issue's recycle can resume after a restart as its reviewer. When
-- a limited API key confirmed it, a copy of that key's limit is kept so the
-- resumed work does no more than the key could.
ALTER TABLE media_issues ADD COLUMN reviewed_by_limit_json TEXT;
