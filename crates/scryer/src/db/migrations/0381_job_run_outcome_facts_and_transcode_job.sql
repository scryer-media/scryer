-- The facts behind a job run's outcome reason, as a JSON object of fact key
-- to value, beside the reason code.
ALTER TABLE workflow_operations ADD COLUMN outcome_facts_json TEXT;

-- The transcode job a transcode run shows, kept after the run ends. It is
-- cleared when the job's row is pruned, through this index.
ALTER TABLE workflow_operations ADD COLUMN transcode_job_id TEXT;
CREATE INDEX idx_workflow_operations_transcode_job
    ON workflow_operations (transcode_job_id)
    WHERE transcode_job_id IS NOT NULL;
