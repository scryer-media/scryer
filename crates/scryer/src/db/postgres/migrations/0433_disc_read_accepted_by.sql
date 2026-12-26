-- Who accepted a disc's read for a title that plays a file the read could
-- not read whole, and when. Null while nobody did, and for a read accepted
-- before this was kept.
ALTER TABLE disc_import_titles ADD COLUMN unreadable_accepted_by TEXT;
ALTER TABLE disc_import_titles ADD COLUMN unreadable_accepted_at timestamp with time zone;
