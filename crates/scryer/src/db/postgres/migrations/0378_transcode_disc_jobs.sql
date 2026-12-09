-- A transcode job's subject is a media file or a held disc import: a job
-- that remuxes a disc folder into one Matroska file names the import it
-- finishes, and has no media file until that import places the result.
-- Exactly one of the two is set. `disc_json` holds what the disc job reads
-- and writes: the title's play items, their byte ranges and tracks, the
-- chapters, the stage it is in, and the clip sizes it checks each run.
-- NULL for a media file's job.
ALTER TABLE transcode_jobs ALTER COLUMN media_file_id DROP NOT NULL;
ALTER TABLE transcode_jobs ADD COLUMN import_id text;
ALTER TABLE transcode_jobs ADD COLUMN disc_json text;
ALTER TABLE transcode_jobs ADD CONSTRAINT transcode_jobs_one_subject
    CHECK ((media_file_id IS NULL) <> (import_id IS NULL));

-- One job that has not ended per disc import.
CREATE UNIQUE INDEX idx_transcode_jobs_open_import
    ON transcode_jobs(import_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');
