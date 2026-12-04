-- Common job-run fields: what started a run beyond its trigger source, where
-- it runs, the reason code of its outcome, and typed progress any client can
-- draw without knowing the job. A null worker means the run is on Scryer.
ALTER TABLE workflow_operations ADD COLUMN trigger_ref_id TEXT;
ALTER TABLE workflow_operations ADD COLUMN runs_on_worker TEXT;
ALTER TABLE workflow_operations ADD COLUMN outcome_reason TEXT;
ALTER TABLE workflow_operations ADD COLUMN progress_done BIGINT;
ALTER TABLE workflow_operations ADD COLUMN progress_total BIGINT;
ALTER TABLE workflow_operations ADD COLUMN progress_unit TEXT;
ALTER TABLE workflow_operations ADD COLUMN progress_rate DOUBLE PRECISION;
ALTER TABLE workflow_operations ADD COLUMN progress_estimated_finish_at TIMESTAMPTZ;
ALTER TABLE workflow_operations ADD COLUMN progress_phase TEXT;

-- Paused and cancelling runs are still active.
DROP INDEX IF EXISTS idx_workflow_operations_active_job_started;
CREATE INDEX idx_workflow_operations_active_job_started
    ON workflow_operations (started_at ASC)
    WHERE job_key IS NOT NULL
      AND status IN ('queued', 'running', 'discovering', 'paused', 'cancelling');
