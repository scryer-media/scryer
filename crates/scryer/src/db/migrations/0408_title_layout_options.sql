-- A title's library layout settings leave its tag bag for typed columns.
-- NULL is no value of the title's own. The upgrade hook fills them from the
-- bags.

ALTER TABLE titles ADD COLUMN use_season_folders INTEGER;
ALTER TABLE titles ADD COLUMN library_numbering TEXT;
ALTER TABLE titles ADD COLUMN library_layout_applied INTEGER NOT NULL DEFAULT 0;
ALTER TABLE titles ADD COLUMN community_layout_available INTEGER NOT NULL DEFAULT 0;
