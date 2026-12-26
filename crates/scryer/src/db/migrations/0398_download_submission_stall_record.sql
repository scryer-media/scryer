-- How long a torrent had been observed without download progress, and the
-- bytes it had, so a long stall is not forgotten by a restart. Both are null
-- for a download that is not stalled.
ALTER TABLE download_submissions ADD COLUMN stalled_seconds INTEGER;
ALTER TABLE download_submissions ADD COLUMN stalled_bytes_done INTEGER;
