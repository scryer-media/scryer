-- A media file's failed analysis attempt leaves the media file row for a keyed
-- table of its own, stored as a zstd frame like the analysis itself. The
-- attempt's revision, time and status stay on the media file row.
--
-- Rows already holding an attempt are moved by a background pass that
-- compresses them; until it reaches a row, readers fall back to the old
-- column. The attempt row goes with its media file through the foreign key.

CREATE TABLE media_file_analysis_attempts (
    media_file_id text PRIMARY KEY NOT NULL REFERENCES media_files(id) ON DELETE CASCADE,
    analysis bytea NOT NULL
);
