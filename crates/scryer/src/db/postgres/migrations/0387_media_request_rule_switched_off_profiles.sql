-- The added quality profiles the request rules switch off on the title a
-- request creates, stamped when the rules judge the request, so a person who
-- approves it later applies the rules' choice unless they make their own.
-- A JSON array of quality profile keys.
ALTER TABLE media_requests
    ADD COLUMN rule_switched_off_profiles_json text NOT NULL DEFAULT '[]';
