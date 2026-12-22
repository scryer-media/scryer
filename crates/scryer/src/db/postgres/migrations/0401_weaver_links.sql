-- The OAuth link of a Weaver download client, used in place of an API key.
-- See the SQLite twin for what the columns mean.
CREATE TABLE IF NOT EXISTS weaver_links (
    download_client_id TEXT PRIMARY KEY NOT NULL
        REFERENCES download_clients(id) ON DELETE CASCADE,
    issuer TEXT NOT NULL,
    oauth_client_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    refresh_token TEXT NOT NULL,
    state TEXT NOT NULL,
    linked_at TIMESTAMPTZ NOT NULL
);
