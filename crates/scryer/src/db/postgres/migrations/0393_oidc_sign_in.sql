-- The single sign-on provider (OpenID Connect). There is at most one:
-- `singleton` keeps a second row out. `client_secret` is encrypted the way
-- other stored secrets are. `callback_url` is the address Scryer told the
-- operator to register when the settings were last saved.
CREATE TABLE oidc_providers (
    id text PRIMARY KEY NOT NULL,
    singleton integer NOT NULL DEFAULT 1 UNIQUE CHECK (singleton = 1),
    display_name text NOT NULL,
    enabled boolean NOT NULL DEFAULT TRUE,
    issuer text NOT NULL,
    client_id text NOT NULL,
    client_secret text NOT NULL,
    extra_scopes text NOT NULL DEFAULT '',
    groups_claim text NOT NULL DEFAULT 'groups',
    required_group text,
    add_new_users boolean NOT NULL DEFAULT FALSE,
    ca_certificate_pem text,
    require_second_factor boolean NOT NULL DEFAULT FALSE,
    callback_url text NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);

-- The groups someone added on their first sign-in joins by hand.
CREATE TABLE oidc_provider_starting_groups (
    provider_id text NOT NULL REFERENCES oidc_providers(id) ON DELETE CASCADE,
    group_id text NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    PRIMARY KEY (provider_id, group_id)
);

CREATE INDEX idx_oidc_provider_starting_groups_group
    ON oidc_provider_starting_groups(group_id);

-- One provider group name leading to one Scryer group. Names are compared
-- exactly; several names may lead to the same group.
CREATE TABLE oidc_group_mappings (
    provider_id text NOT NULL REFERENCES oidc_providers(id) ON DELETE CASCADE,
    provider_group text NOT NULL,
    group_id text NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    created_at timestamp with time zone NOT NULL,
    PRIMARY KEY (provider_id, provider_group, group_id)
);

CREATE INDEX idx_oidc_group_mappings_group
    ON oidc_group_mappings(group_id);

-- A single-use link an administrator makes so one user can join their
-- provider identity to their account. Only a keyed hash of the link's
-- token is kept. A link is deleted when it is used; expired links are
-- deleted when another link is made or claimed.
CREATE TABLE oidc_claim_links (
    id text PRIMARY KEY NOT NULL,
    provider_id text NOT NULL REFERENCES oidc_providers(id) ON DELETE CASCADE,
    user_id text NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash text NOT NULL UNIQUE,
    created_at timestamp with time zone NOT NULL,
    expires_at timestamp with time zone NOT NULL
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
ALTER TABLE user_external_accounts
    ALTER COLUMN connection_id DROP NOT NULL;
ALTER TABLE user_external_accounts
    ADD COLUMN oidc_provider_id text REFERENCES oidc_providers(id) ON DELETE CASCADE;
ALTER TABLE user_external_accounts
    ADD COLUMN oidc_issuer text;
ALTER TABLE user_external_accounts
    DROP CONSTRAINT user_external_accounts_provider_check;
ALTER TABLE user_external_accounts
    ADD CONSTRAINT user_external_accounts_provider_check
    CHECK (provider IN ('plex', 'jellyfin', 'emby', 'oidc'));
ALTER TABLE user_external_accounts
    ADD CONSTRAINT user_external_accounts_oidc_provider_check
    CHECK ((provider = 'oidc') = (oidc_provider_id IS NOT NULL));
ALTER TABLE user_external_accounts
    ADD CONSTRAINT user_external_accounts_oidc_issuer_check
    CHECK ((provider = 'oidc') = (oidc_issuer IS NOT NULL));
ALTER TABLE user_external_accounts
    ADD CONSTRAINT user_external_accounts_one_home_check
    CHECK ((connection_id IS NULL) <> (oidc_provider_id IS NULL));

-- Media server rows leave `oidc_provider_id` NULL, so neither index
-- constrains them.
CREATE UNIQUE INDEX idx_user_external_accounts_oidc_subject
    ON user_external_accounts (oidc_provider_id, oidc_issuer, external_user_id);
CREATE UNIQUE INDEX idx_user_external_accounts_oidc_user
    ON user_external_accounts (user_id, oidc_provider_id);

-- A sign-in through the provider can be asked for Scryer's own second
-- factor as well.
ALTER TABLE login_verification_challenges
    DROP CONSTRAINT login_verification_challenges_login_method_check;
ALTER TABLE login_verification_challenges
    ADD CONSTRAINT login_verification_challenges_login_method_check
    CHECK (login_method IN ('local_password', 'jellyfin', 'emby', 'oidc'));
