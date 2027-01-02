-- A title's monitoring settings leave its tag bag for typed columns. NULL is
-- no value of the title's own. The upgrade hook fills them from the bags.

ALTER TABLE titles ADD COLUMN monitor_type TEXT;
ALTER TABLE titles ADD COLUMN monitor_specials INTEGER;
ALTER TABLE titles ADD COLUMN inter_season_movies INTEGER;
ALTER TABLE titles ADD COLUMN filler_policy TEXT;
ALTER TABLE titles ADD COLUMN recap_policy TEXT;
