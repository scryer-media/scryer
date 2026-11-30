-- What an archive extraction's last failed attempt failed on, beside its
-- reason code: 'content' (the archives) or 'environment' (Scryer's side).
-- Rows written before this column have none: a blocked one stays held for an
-- operator retry, and the attempts of any other are not counted.
ALTER TABLE archive_extractions ADD COLUMN last_failure_kind TEXT;
-- Consecutive extraction attempts that failed on Scryer's side; their
-- backoff grows with it. Reset by a failure of the archives, a success or
-- an operator retry.
ALTER TABLE archive_extractions ADD COLUMN environment_failures INTEGER NOT NULL DEFAULT 0;
