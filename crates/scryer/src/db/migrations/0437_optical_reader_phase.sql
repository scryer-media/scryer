-- Whether the worker's reader still reads an import's disc: reading or
-- finished. Null when unknown, and from before it was kept.
ALTER TABLE optical_imports ADD COLUMN reader_phase TEXT;
