-- The attempts at a disc read: which one is on, whether the last of them
-- failed too and the read waits for the operator (its phase then reads
-- 'failed', so a new read may be started from it as from any failed one),
-- how many of the read's files are here over all of them, how the last
-- failed attempt failed, and when the next one starts.
ALTER TABLE optical_imports ADD COLUMN read_paused boolean NOT NULL DEFAULT false;
ALTER TABLE optical_imports ADD COLUMN read_attempt bigint NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_finished_files bigint NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_total_files bigint NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_failure text;
ALTER TABLE optical_imports ADD COLUMN read_retry_at timestamp with time zone;

-- Whether two attempts at the read got different bytes of the file.
ALTER TABLE optical_unreadable_files ADD COLUMN reads_disagree boolean NOT NULL DEFAULT false;
