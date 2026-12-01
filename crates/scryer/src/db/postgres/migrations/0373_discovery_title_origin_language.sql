-- The original language and origin country SMG reports for a discovery
-- target. Discovery compares them with the languages the library already
-- holds. NULL means SMG did not say, which ranks exactly like before.
ALTER TABLE discovery_titles ADD COLUMN original_language text;
ALTER TABLE discovery_titles ADD COLUMN origin_country text;

-- The discovery affinity profile now also reads each owned title's language
-- and country, so a real change to either replaces the affinity revision.
-- Rewriting the same value does not.
DROP TRIGGER IF EXISTS titles_language_update_bump_affinity_revision ON titles;
CREATE TRIGGER titles_language_update_bump_affinity_revision
AFTER UPDATE OF language, country ON titles
FOR EACH ROW
WHEN (OLD.language IS DISTINCT FROM NEW.language OR OLD.country IS DISTINCT FROM NEW.country)
EXECUTE FUNCTION discovery_affinity_bump_revision();
