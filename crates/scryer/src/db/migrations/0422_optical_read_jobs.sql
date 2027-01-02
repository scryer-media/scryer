-- Transcode jobs gain a third subject: the read of an inspected optical
-- disc into Scryer's scratch. Such a job names its optical import in
-- `optical_import_id` and has no profile and no catalog source, so those
-- columns are set only for the other two subjects. `optical_json` holds what
-- the read needs from the drive: the drive, the disc generation and
-- fingerprint it was inspected at, and the readers to try in order. NULL for
-- every other job. At most one job that has not ended reads each optical
-- import.
CREATE TABLE transcode_jobs_optical_migrated (
    id TEXT PRIMARY KEY NOT NULL,
    media_file_id TEXT,
    import_id TEXT,
    optical_import_id TEXT,
    title_id TEXT NOT NULL,
    facet TEXT,
    episode_id TEXT,
    profile_id TEXT,
    profile_revision INTEGER NOT NULL,
    executor TEXT NOT NULL,
    state TEXT NOT NULL,
    worker_id TEXT,
    run INTEGER NOT NULL,
    failed_runs INTEGER NOT NULL,
    confirmed_segments INTEGER NOT NULL,
    plan_json TEXT NOT NULL,
    ledger_json TEXT NOT NULL,
    disc_json TEXT,
    optical_json TEXT,
    source_path TEXT,
    source_size INTEGER,
    output_path TEXT,
    output_size INTEGER,
    output_blake3 TEXT,
    reason TEXT,
    reason_facts_json TEXT,
    detail TEXT,
    job_run_id TEXT,
    queued_by TEXT,
    queued_at TEXT NOT NULL,
    started_at TEXT,
    updated_at TEXT NOT NULL,
    finished_at TEXT,
    failure_pass_end TEXT,
    failure_exit_code INTEGER,
    original_choice TEXT,
    started_by TEXT NOT NULL,
    started_by_ref_id TEXT,
    record_json TEXT,
    record_arguments_json TEXT,
    record_report_json TEXT,
    clean_stop INTEGER NOT NULL DEFAULT 0,
    placement_settle INTEGER NOT NULL DEFAULT 0,
    CONSTRAINT transcode_jobs_one_subject CHECK (
        (media_file_id IS NOT NULL) + (import_id IS NOT NULL)
            + (optical_import_id IS NOT NULL) = 1
    ),
    CONSTRAINT transcode_jobs_source_or_optical CHECK (
        (optical_import_id IS NULL) = (
            profile_id IS NOT NULL AND source_path IS NOT NULL
                AND source_size IS NOT NULL
        )
    ),
    CONSTRAINT transcode_jobs_optical_read CHECK (
        (optical_import_id IS NULL) = (optical_json IS NULL)
    )
);

INSERT INTO transcode_jobs_optical_migrated (id, media_file_id, import_id, title_id, facet, episode_id, profile_id, profile_revision, executor, state, worker_id, run, failed_runs, confirmed_segments, plan_json, ledger_json, disc_json, source_path, source_size, output_path, output_size, output_blake3, reason, reason_facts_json, detail, job_run_id, queued_by, queued_at, started_at, updated_at, finished_at, failure_pass_end, failure_exit_code, original_choice, started_by, started_by_ref_id, record_json, record_arguments_json, record_report_json, clean_stop, placement_settle)
SELECT id, media_file_id, import_id, title_id, facet, episode_id, profile_id, profile_revision, executor, state, worker_id, run, failed_runs, confirmed_segments, plan_json, ledger_json, disc_json, source_path, source_size, output_path, output_size, output_blake3, reason, reason_facts_json, detail, job_run_id, queued_by, queued_at, started_at, updated_at, finished_at, failure_pass_end, failure_exit_code, original_choice, started_by, started_by_ref_id, record_json, record_arguments_json, record_report_json, clean_stop, placement_settle
FROM transcode_jobs;

DROP TABLE transcode_jobs;
ALTER TABLE transcode_jobs_optical_migrated RENAME TO transcode_jobs;

-- One job that has not ended per media file, and per disc import.
CREATE UNIQUE INDEX idx_transcode_jobs_open_media_file
    ON transcode_jobs(media_file_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');
CREATE UNIQUE INDEX idx_transcode_jobs_open_import
    ON transcode_jobs(import_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');

-- The list, newest first, and filtered by state or by media file. The state
-- index also serves the queue's read of its open jobs at startup.
CREATE INDEX idx_transcode_jobs_listing ON transcode_jobs(queued_at DESC, id DESC);
CREATE INDEX idx_transcode_jobs_state_listing
    ON transcode_jobs(state, queued_at DESC, id DESC);
CREATE INDEX idx_transcode_jobs_media_file_listing
    ON transcode_jobs(media_file_id, queued_at DESC, id DESC);

-- Housekeeping: ended jobs past history retention.
CREATE INDEX idx_transcode_jobs_ended ON transcode_jobs(state, finished_at);

-- Activity's waiting transcodes: jobs no run shows yet, in queue order, and
-- those one user queued. The missing run leads each key so the read seeks it
-- instead of scanning the jobs of one state and sorting them.
CREATE INDEX idx_transcode_jobs_waiting ON transcode_jobs(job_run_id, queued_at, id)
    WHERE job_run_id IS NULL AND state IN ('queued', 'paused');
CREATE INDEX idx_transcode_jobs_waiting_by_user
    ON transcode_jobs(queued_by, job_run_id, queued_at, id)
    WHERE job_run_id IS NULL AND state IN ('queued', 'paused');
CREATE UNIQUE INDEX idx_transcode_jobs_open_optical_import
    ON transcode_jobs(optical_import_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');
