-- What a read of chosen titles takes of its disc, beside the whole disc's
-- size; null for a read of the whole disc. The read that one started over is
-- kept beside it, as its other facts are.
ALTER TABLE optical_imports ADD COLUMN read_total_bytes INTEGER;
ALTER TABLE optical_imports ADD COLUMN earlier_read_total_bytes INTEGER;
