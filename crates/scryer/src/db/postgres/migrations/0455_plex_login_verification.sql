-- A sign-in through Plex asks an account with a second factor for it.
ALTER TABLE login_verification_challenges
    DROP CONSTRAINT login_verification_challenges_login_method_check;
ALTER TABLE login_verification_challenges
    ADD CONSTRAINT login_verification_challenges_login_method_check
    CHECK (login_method IN ('local_password', 'jellyfin', 'emby', 'oidc', 'plex'));
