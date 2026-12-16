-- A transcode job's subject is a media file or a held disc import: a job
-- that remuxes a disc folder into one Matroska file names the import it
-- finishes, and has no media file until that import places the result.
-- Exactly one of the two is set. `disc_json` holds what the disc job reads
-- and writes: the title's play items, their byte ranges and tracks, the
-- chapters, the stage it is in, and the clip sizes it checks each run.
-- NULL for a media file's job.
--
-- Nothing references transcode_jobs, so the rebuild drops the old table
-- directly.
CREATE TABLE transcode_jobs_0380 (
    id TEXT PRIMARY KEY NOT NULL,
    media_file_id TEXT,
    import_id TEXT,
    title_id TEXT NOT NULL,
    facet TEXT,
    episode_id TEXT,
    profile_id TEXT NOT NULL,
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
    source_path TEXT NOT NULL,
    source_size INTEGER NOT NULL,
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
    started_by TEXT,
    started_by_ref_id TEXT,
    record_json TEXT,
    record_arguments_json TEXT,
    record_report_json TEXT,
    clean_stop INTEGER NOT NULL DEFAULT 0,
    placement_settle INTEGER NOT NULL DEFAULT 0,
    CHECK ((media_file_id IS NULL) <> (import_id IS NULL))
);

INSERT INTO transcode_jobs_0380 (
    id, media_file_id, import_id, title_id, facet, episode_id, profile_id, profile_revision,
    executor, state, worker_id, run, failed_runs, confirmed_segments, plan_json, ledger_json,
    disc_json, source_path, source_size, output_path, output_size, output_blake3, reason,
    reason_facts_json, detail, job_run_id, queued_by, queued_at, started_at, updated_at,
    finished_at, failure_pass_end, failure_exit_code, original_choice, started_by,
    started_by_ref_id, record_json, record_arguments_json, record_report_json, clean_stop,
    placement_settle
)
SELECT id, media_file_id, NULL, title_id, facet, episode_id, profile_id, profile_revision,
       executor, state, worker_id, run, failed_runs, confirmed_segments, plan_json, ledger_json,
       NULL, source_path, source_size, output_path, output_size, output_blake3, reason,
       reason_facts_json, detail, job_run_id, queued_by, queued_at, started_at, updated_at,
       finished_at, failure_pass_end, failure_exit_code, original_choice, started_by,
       started_by_ref_id, record_json, record_arguments_json, record_report_json, clean_stop,
       placement_settle
  FROM transcode_jobs;

DROP TABLE transcode_jobs;

ALTER TABLE transcode_jobs_0380 RENAME TO transcode_jobs;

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
-- those one user queued.
CREATE INDEX idx_transcode_jobs_waiting ON transcode_jobs(job_run_id, queued_at, id)
    WHERE job_run_id IS NULL AND state IN ('queued', 'paused');
CREATE INDEX idx_transcode_jobs_waiting_by_user
    ON transcode_jobs(queued_by, job_run_id, queued_at, id)
    WHERE job_run_id IS NULL AND state IN ('queued', 'paused');
