-- Transcode jobs: one media file encoded with one transcode profile. A job
-- that has not ended (queued, running, paused or assembling) stays until it
-- ends, and at most one such job exists per media file. Failed, refused and
-- cancelled jobs are deleted by housekeeping under history retention.
-- Assembled jobs are kept, as their output still waits in Scryer's scratch.
-- No foreign key to the media file, as a job outlives the file's row.
CREATE TABLE transcode_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    media_file_id TEXT NOT NULL,
    title_id TEXT NOT NULL,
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
    finished_at TEXT
);

-- One job that has not ended per media file.
CREATE UNIQUE INDEX idx_transcode_jobs_open_media_file
    ON transcode_jobs(media_file_id)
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
