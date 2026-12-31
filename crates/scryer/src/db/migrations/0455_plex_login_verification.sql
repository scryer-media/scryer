-- A sign-in through Plex asks an account with a second factor for it. Pending
-- verifications are short-lived and are dropped.
DELETE FROM webauthn_challenges WHERE login_verification_challenge_id IS NOT NULL;
DELETE FROM login_verification_challenges;

CREATE TABLE login_verification_challenges_plex_migrated (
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
    CHECK (login_method IN ('local_password', 'jellyfin', 'emby', 'oidc', 'plex')),
    CHECK (persist_session IN (0, 1)),
    CHECK (allow_passkey IN (0, 1)),
    CHECK (allow_totp IN (0, 1))
);

DROP TABLE login_verification_challenges;
ALTER TABLE login_verification_challenges_plex_migrated
    RENAME TO login_verification_challenges;

CREATE INDEX idx_login_verification_challenges_user_id
    ON login_verification_challenges (user_id);

CREATE INDEX idx_login_verification_challenges_expires_at
    ON login_verification_challenges (expires_at);
