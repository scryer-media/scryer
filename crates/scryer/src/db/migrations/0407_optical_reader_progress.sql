-- How far the worker's reader has read an import's disc, when it says:
-- bytes read of the bytes it will read. Null when unknown.
ALTER TABLE optical_imports ADD COLUMN reader_read_bytes INTEGER;
ALTER TABLE optical_imports ADD COLUMN reader_total_bytes INTEGER;
