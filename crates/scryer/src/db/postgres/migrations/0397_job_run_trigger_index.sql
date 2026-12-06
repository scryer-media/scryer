-- Job-run history filtered by what started the runs, newest first.
CREATE INDEX IF NOT EXISTS idx_workflow_operations_trigger_started
    ON workflow_operations (trigger_source, started_at DESC)
    WHERE job_key IS NOT NULL;
