-- A title's monitoring settings leave its tag bag for typed columns; see the
-- SQLite file.

ALTER TABLE titles ADD COLUMN monitor_type text;
ALTER TABLE titles ADD COLUMN monitor_specials boolean;
ALTER TABLE titles ADD COLUMN inter_season_movies boolean;
ALTER TABLE titles ADD COLUMN filler_policy text;
ALTER TABLE titles ADD COLUMN recap_policy text;
