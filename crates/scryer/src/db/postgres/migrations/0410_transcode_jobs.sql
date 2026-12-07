-- Transcode jobs: one media file encoded with one transcode profile. A job
-- that has not ended (queued, running, paused or assembling) stays until it
-- ends, and at most one such job exists per media file. Failed, refused and
-- cancelled jobs are deleted by housekeeping under history retention.
-- Assembled jobs are kept, as their output still waits in Scryer's scratch.
-- No foreign key to the media file, as a job outlives the file's row.
CREATE TABLE transcode_jobs (
    id text PRIMARY KEY NOT NULL,
    media_file_id text NOT NULL,
    title_id text NOT NULL,
    episode_id text,
    profile_id text NOT NULL,
    profile_revision bigint NOT NULL,
    executor text NOT NULL,
    state text NOT NULL,
    worker_id text,
    run bigint NOT NULL,
    failed_runs bigint NOT NULL,
    confirmed_segments bigint NOT NULL,
    plan_json text NOT NULL,
    ledger_json text NOT NULL,
    source_path text NOT NULL,
    source_size bigint NOT NULL,
    output_path text,
    output_size bigint,
    output_blake3 text,
    reason text,
    reason_facts_json text,
    detail text,
    job_run_id text,
    queued_by text,
    queued_at timestamptz NOT NULL,
    started_at timestamptz,
    updated_at timestamptz NOT NULL,
    finished_at timestamptz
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
