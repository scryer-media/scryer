-- A title's library layout settings leave its tag bag for typed columns; see
-- the SQLite file.

ALTER TABLE titles ADD COLUMN use_season_folders boolean;
ALTER TABLE titles ADD COLUMN library_numbering text;
ALTER TABLE titles ADD COLUMN library_layout_applied boolean NOT NULL DEFAULT false;
ALTER TABLE titles ADD COLUMN community_layout_available boolean NOT NULL DEFAULT false;
