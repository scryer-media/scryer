-- A read of a disc that an earlier read left ready keeps that earlier read
-- until it delivers its own files: what the import goes back to when it does
-- not, and whether it went back after a read that failed.
ALTER TABLE optical_imports ADD COLUMN earlier_read_job_id TEXT;
ALTER TABLE optical_imports ADD COLUMN earlier_copy_mode TEXT;
ALTER TABLE optical_imports ADD COLUMN earlier_received_bytes INTEGER;
ALTER TABLE optical_imports ADD COLUMN earlier_read_kept INTEGER NOT NULL DEFAULT 0;
