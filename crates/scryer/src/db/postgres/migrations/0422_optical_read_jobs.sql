-- Transcode jobs gain a third subject: the read of an inspected optical
-- disc into Scryer's scratch. Such a job names its optical import in
-- `optical_import_id` and has no profile and no catalog source, so those
-- columns are set only for the other two subjects. `optical_json` holds what
-- the read needs from the drive: the drive, the disc generation and
-- fingerprint it was inspected at, and the readers to try in order. NULL for
-- every other job. At most one job that has not ended reads each optical
-- import.
ALTER TABLE transcode_jobs ADD COLUMN optical_import_id text;
ALTER TABLE transcode_jobs ADD COLUMN optical_json text;
ALTER TABLE transcode_jobs ALTER COLUMN profile_id DROP NOT NULL;
ALTER TABLE transcode_jobs ALTER COLUMN source_path DROP NOT NULL;
ALTER TABLE transcode_jobs ALTER COLUMN source_size DROP NOT NULL;
ALTER TABLE transcode_jobs DROP CONSTRAINT transcode_jobs_one_subject;
ALTER TABLE transcode_jobs ADD CONSTRAINT transcode_jobs_one_subject
    CHECK (num_nonnulls(media_file_id, import_id, optical_import_id) = 1);
ALTER TABLE transcode_jobs ADD CONSTRAINT transcode_jobs_source_or_optical CHECK (
    (optical_import_id IS NULL) = (
        profile_id IS NOT NULL AND source_path IS NOT NULL
            AND source_size IS NOT NULL
    )
);
ALTER TABLE transcode_jobs ADD CONSTRAINT transcode_jobs_optical_read
    CHECK ((optical_import_id IS NULL) = (optical_json IS NULL));

CREATE UNIQUE INDEX idx_transcode_jobs_open_optical_import
    ON transcode_jobs(optical_import_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');
