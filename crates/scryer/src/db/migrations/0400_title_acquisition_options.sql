-- A title's quality profile and release numbering leave its tag bag for
-- typed columns. NULL is no override: the library's profile, and `auto`
-- numbering. The upgrade hook fills them from the bags.

ALTER TABLE titles ADD COLUMN quality_profile_id TEXT;
ALTER TABLE titles ADD COLUMN release_numbering TEXT;
