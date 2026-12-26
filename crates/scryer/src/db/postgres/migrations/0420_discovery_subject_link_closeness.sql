-- How close a discovery item is to each library title that led to it, 0 to 1,
-- as the metadata gateway measured it. A rail named after one title orders by
-- it. NULL when it was not measured, as on every row stored before this.
ALTER TABLE discovery_item_subject_links ADD COLUMN closeness double precision;
