-- Jobs a transcode worker parked: a pass kept failing in a way retrying does
-- not fix, so the worker stopped working on it and reported it. A row lives
-- until an administrator releases the job and the worker no longer lists it
-- among its parked jobs, or until the worker is removed. The worker holds at
-- most 64 parked jobs, so a worker's rows stay few.
CREATE TABLE transcode_worker_parked_jobs (
    worker_id text NOT NULL REFERENCES transcode_workers(id),
    job_id text NOT NULL,
    run bigint NOT NULL,
    reason text NOT NULL,
    strikes bigint NOT NULL,
    error text NOT NULL,
    parked_at timestamptz NOT NULL,
    received_at timestamptz NOT NULL,
    released_at timestamptz,
    PRIMARY KEY (worker_id, job_id)
);

CREATE INDEX idx_transcode_worker_parked_jobs_listing
    ON transcode_worker_parked_jobs(worker_id, released_at, parked_at DESC, job_id);
