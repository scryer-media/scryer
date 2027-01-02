-- The OAuth link of a Weaver download client, used in place of an API key.
--
-- One row per linked client. `issuer` and `oauth_client_id` name the Weaver
-- that issued the link and Scryer's registration there. `refresh_token` is
-- sealed like the client's own configuration. `state` says whether the link
-- still works. Access tokens are never stored.
CREATE TABLE IF NOT EXISTS weaver_links (
    download_client_id TEXT PRIMARY KEY NOT NULL,
    issuer TEXT NOT NULL,
    oauth_client_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    refresh_token TEXT NOT NULL,
    state TEXT NOT NULL,
    linked_at TEXT NOT NULL,
    FOREIGN KEY(download_client_id) REFERENCES download_clients(id) ON DELETE CASCADE
);
