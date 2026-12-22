-- Network shares the operator added. Each is served under the folder
-- /smb/<host>/<share> (with the port after the host when it is not 445),
-- so the server, port and share name are the natural key: one row per
-- folder. The account name and password are encrypted with the instance
-- key, like every other credential at rest.
CREATE TABLE network_shares (
    id TEXT PRIMARY KEY NOT NULL,
    host TEXT NOT NULL,
    port INTEGER NOT NULL,
    share TEXT NOT NULL,
    username_encrypted TEXT NOT NULL,
    password_encrypted TEXT NOT NULL,
    domain TEXT NOT NULL DEFAULT '',
    require_encryption INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (host, port, share)
);
