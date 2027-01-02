-- Where a disc's read leaves the disc: sent to Scryer, or kept on the worker
-- that reads it; and why it was sent.
ALTER TABLE optical_imports ADD COLUMN disc_place text NOT NULL DEFAULT 'scryer';
ALTER TABLE optical_imports ADD COLUMN upload_reason text;
-- The same of the earlier read a new one is started over.
ALTER TABLE optical_imports ADD COLUMN earlier_disc_place text;
ALTER TABLE optical_imports ADD COLUMN earlier_upload_reason text;
