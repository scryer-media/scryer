-- The titles of a disc import, each copied by its own job and placed or
-- ended on its own. A disc folder download has one, and a disc read from a
-- worker's drive has one per title the operator chose.
CREATE TABLE disc_import_titles (
    import_id text NOT NULL,
    disc_title_id text NOT NULL,
    episode_ids_json text NOT NULL DEFAULT '[]',
    job_id text,
    state text NOT NULL
        CHECK (state IN ('pending', 'running', 'placed', 'held', 'failed', 'cancelled')),
    reason_code text,
    result_json text,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    PRIMARY KEY (import_id, disc_title_id)
);

-- A disc job names the title it copies, so one import can copy several.
ALTER TABLE transcode_jobs ADD COLUMN disc_title_id text;
UPDATE transcode_jobs
    SET disc_title_id = disc_json::jsonb ->> 'title_id'
    WHERE import_id IS NOT NULL AND disc_json IS NOT NULL;

-- One job that has not ended per disc import and title.
DROP INDEX idx_transcode_jobs_open_import;
CREATE UNIQUE INDEX idx_transcode_jobs_open_import_title
    ON transcode_jobs(import_id, disc_title_id)
    WHERE state IN ('queued', 'running', 'paused', 'assembling');

-- Every disc import with a copy that has not ended gets its title, bound to
-- that copy, with the import's current result.
INSERT INTO disc_import_titles
    (import_id, disc_title_id, episode_ids_json, job_id, state, reason_code, result_json,
     created_at, updated_at)
SELECT jobs.import_id, jobs.disc_title_id, '[]', jobs.id, 'running', NULL, imports.result_json::text,
       jobs.queued_at, jobs.updated_at
FROM transcode_jobs jobs
JOIN imports ON imports.id = jobs.import_id
WHERE jobs.import_id IS NOT NULL
  AND jobs.disc_title_id IS NOT NULL
  AND jobs.state IN ('queued', 'running', 'paused', 'assembling');
