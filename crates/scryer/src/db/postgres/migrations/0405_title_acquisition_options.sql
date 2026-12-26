-- A title's quality profile and release numbering leave its tag bag for
-- typed columns; see the SQLite file.

ALTER TABLE titles ADD COLUMN quality_profile_id text;
ALTER TABLE titles ADD COLUMN release_numbering text;
