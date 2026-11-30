-- What an archive extraction's last failed attempt failed on, beside its
-- reason code: 'content' (the archives) or 'environment' (Scryer's side).
-- Rows written before this column have none and count as environment.
ALTER TABLE archive_extractions ADD COLUMN last_failure_kind TEXT;
