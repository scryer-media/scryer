-- A read of a disc that an earlier read left ready keeps that earlier read
-- until it delivers its own files: what the import goes back to when it does
-- not, and whether it went back after a read that failed.
ALTER TABLE optical_imports ADD COLUMN earlier_read_job_id text;
ALTER TABLE optical_imports ADD COLUMN earlier_copy_mode text;
ALTER TABLE optical_imports ADD COLUMN earlier_received_bytes bigint;
ALTER TABLE optical_imports ADD COLUMN earlier_read_kept boolean NOT NULL DEFAULT false;
