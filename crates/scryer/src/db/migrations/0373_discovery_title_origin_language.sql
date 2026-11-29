-- The original language and origin country SMG reports for a discovery
-- target. Discovery compares them with the languages the library already
-- holds. NULL means SMG did not say, which ranks exactly like before.
ALTER TABLE discovery_titles ADD COLUMN original_language TEXT;
ALTER TABLE discovery_titles ADD COLUMN origin_country TEXT;

-- The discovery affinity profile now also reads each owned title's language
-- and country, so a real change to either replaces the affinity revision.
-- Rewriting the same value does not.
CREATE TRIGGER IF NOT EXISTS titles_language_update_bump_affinity_revision
AFTER UPDATE OF language, country ON titles
WHEN OLD.language IS NOT NEW.language OR OLD.country IS NOT NEW.country
BEGIN
    INSERT INTO discovery_affinity_revision (id, revision)
    VALUES (1, lower(hex(randomblob(16))))
    ON CONFLICT (id) DO UPDATE SET revision = excluded.revision;
END;
