-- The attempts at a disc read: which one is on, whether the last of them
-- failed too and the read waits for the operator (its phase then reads
-- 'failed', so a new read may be started from it as from any failed one),
-- how many of the read's files are here over all of them, how the last
-- failed attempt failed, and when the next one starts.
ALTER TABLE optical_imports ADD COLUMN read_paused INTEGER NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_attempt INTEGER NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_finished_files INTEGER NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_total_files INTEGER NOT NULL DEFAULT 0;
ALTER TABLE optical_imports ADD COLUMN read_failure TEXT;
ALTER TABLE optical_imports ADD COLUMN read_retry_at TEXT;

-- Whether two attempts at the read got different bytes of the file.
ALTER TABLE optical_unreadable_files ADD COLUMN reads_disagree INTEGER NOT NULL DEFAULT 0;
