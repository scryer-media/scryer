-- The single sign-on provider (OpenID Connect). There is at most one:
-- `singleton` keeps a second row out. `client_secret` is encrypted the way
-- other stored secrets are. `callback_url` is the address Scryer told the
-- operator to register when the settings were last saved.
CREATE TABLE oidc_providers (
    id TEXT PRIMARY KEY NOT NULL,
    singleton INTEGER NOT NULL DEFAULT 1 UNIQUE CHECK (singleton = 1),
    display_name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    issuer TEXT NOT NULL,
    client_id TEXT NOT NULL,
    client_secret TEXT NOT NULL,
    extra_scopes TEXT NOT NULL DEFAULT '',
    groups_claim TEXT NOT NULL DEFAULT 'groups',
    required_group TEXT,
    add_new_users INTEGER NOT NULL DEFAULT 0 CHECK (add_new_users IN (0, 1)),
    ca_certificate_pem TEXT,
    require_second_factor INTEGER NOT NULL DEFAULT 0 CHECK (require_second_factor IN (0, 1)),
    callback_url TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- The groups someone added on their first sign-in joins by hand.
CREATE TABLE oidc_provider_starting_groups (
    provider_id TEXT NOT NULL REFERENCES oidc_providers(id) ON DELETE CASCADE,
    group_id TEXT NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    PRIMARY KEY (provider_id, group_id)
);

CREATE INDEX idx_oidc_provider_starting_groups_group
    ON oidc_provider_starting_groups(group_id);

-- One provider group name leading to one Scryer group. Names are compared
-- exactly; several names may lead to the same group.
CREATE TABLE oidc_group_mappings (
    provider_id TEXT NOT NULL REFERENCES oidc_providers(id) ON DELETE CASCADE,
    provider_group TEXT NOT NULL,
    group_id TEXT NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (provider_id, provider_group, group_id)
);

CREATE INDEX idx_oidc_group_mappings_group
    ON oidc_group_mappings(group_id);

-- A single-use link an administrator makes so one user can join their
-- provider identity to their account. Only a keyed hash of the link's
-- token is kept. A link is deleted when it is used; expired links are
-- deleted when another link is made or claimed.
CREATE TABLE oidc_claim_links (
    id TEXT PRIMARY KEY NOT NULL,
    provider_id TEXT NOT NULL REFERENCES oidc_providers(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

CREATE INDEX idx_oidc_claim_links_user ON oidc_claim_links(user_id);
CREATE INDEX idx_oidc_claim_links_expires ON oidc_claim_links(expires_at);

-- Finds the memberships a provider set, to remove them with the provider
-- or its mappings.
CREATE INDEX idx_permission_group_members_source
    ON permission_group_members(source_kind, source_id);

-- An external account lives either on a media server connection or at the
-- single sign-on provider, never both. For the provider, an identity is the
-- issuer and `external_user_id`, the subject, unique per provider, and a
-- user links one identity.
CREATE TABLE user_external_accounts_oidc_migrated (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    provider TEXT NOT NULL,
    connection_id TEXT,
    oidc_provider_id TEXT,
    oidc_issuer TEXT,
    external_user_id TEXT,
    username TEXT NOT NULL,
    display_name TEXT,
    avatar_url TEXT,
    status TEXT NOT NULL,
    verified_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    last_login_at TEXT,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (connection_id) REFERENCES media_server_connections(id),
    FOREIGN KEY (oidc_provider_id) REFERENCES oidc_providers(id) ON DELETE CASCADE,
    CHECK (provider IN ('plex', 'jellyfin', 'emby', 'oidc')),
    CHECK ((provider = 'oidc') = (oidc_provider_id IS NOT NULL)),
    CHECK ((provider = 'oidc') = (oidc_issuer IS NOT NULL)),
    CHECK ((connection_id IS NULL) <> (oidc_provider_id IS NULL)),
    CHECK (status IN ('pending_claim', 'active', 'disabled'))
);

INSERT INTO user_external_accounts_oidc_migrated (
    id, user_id, provider, connection_id, oidc_provider_id, external_user_id,
    username, display_name, avatar_url, status, verified_at, created_at,
    updated_at, last_login_at
)
SELECT
    id, user_id, provider, connection_id, NULL, external_user_id,
    username, display_name, avatar_url, status, verified_at, created_at,
    updated_at, last_login_at
FROM user_external_accounts;

DROP TABLE user_external_accounts;
ALTER TABLE user_external_accounts_oidc_migrated RENAME TO user_external_accounts;

CREATE UNIQUE INDEX idx_user_external_accounts_pending_username
    ON user_external_accounts (provider, connection_id, LOWER(username))
    WHERE status = 'pending_claim' AND external_user_id IS NULL;
CREATE UNIQUE INDEX idx_user_external_accounts_provider_identity
    ON user_external_accounts (provider, connection_id, external_user_id);
CREATE UNIQUE INDEX idx_user_external_accounts_user_provider_connection
    ON user_external_accounts (user_id, provider, connection_id);
CREATE INDEX idx_user_external_accounts_user_status
    ON user_external_accounts (user_id, status);
-- Media server rows leave `oidc_provider_id` NULL, so neither index
-- constrains them.
CREATE UNIQUE INDEX idx_user_external_accounts_oidc_subject
    ON user_external_accounts (oidc_provider_id, oidc_issuer, external_user_id);
CREATE UNIQUE INDEX idx_user_external_accounts_oidc_user
    ON user_external_accounts (user_id, oidc_provider_id);

-- A sign-in through the provider can be asked for Scryer's own second
-- factor as well. Pending verifications are short-lived and are dropped.
DELETE FROM webauthn_challenges WHERE login_verification_challenge_id IS NOT NULL;
DELETE FROM login_verification_challenges;

CREATE TABLE login_verification_challenges_oidc_migrated (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    login_method TEXT NOT NULL,
    persist_session INTEGER NOT NULL,
    allow_passkey INTEGER NOT NULL,
    allow_totp INTEGER NOT NULL,
    auth_session_version TEXT,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    CHECK (login_method IN ('local_password', 'jellyfin', 'emby', 'oidc')),
    CHECK (persist_session IN (0, 1)),
    CHECK (allow_passkey IN (0, 1)),
    CHECK (allow_totp IN (0, 1))
);

DROP TABLE login_verification_challenges;
ALTER TABLE login_verification_challenges_oidc_migrated
    RENAME TO login_verification_challenges;

CREATE INDEX idx_login_verification_challenges_user_id
    ON login_verification_challenges (user_id);

CREATE INDEX idx_login_verification_challenges_expires_at
    ON login_verification_challenges (expires_at);
