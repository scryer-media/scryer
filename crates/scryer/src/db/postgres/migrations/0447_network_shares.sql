-- Network shares the operator added. Each is served under the folder
-- /smb/<host>/<share> (with the port after the host when it is not 445),
-- so the server, port and share name are the natural key: one row per
-- folder. The account name and password are encrypted with the instance
-- key, like every other credential at rest.
CREATE TABLE network_shares (
    id text PRIMARY KEY NOT NULL,
    host text NOT NULL,
    port integer NOT NULL,
    share text NOT NULL,
    username_encrypted text NOT NULL,
    password_encrypted text NOT NULL,
    domain text NOT NULL DEFAULT '',
    require_encryption boolean NOT NULL DEFAULT false,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    UNIQUE (host, port, share)
);
