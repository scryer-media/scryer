-- Failed job runs stay in Activity until someone dismisses them. Failures from
-- before this release count as dismissed, so the first visit after an upgrade
-- does not open on old ones.
ALTER TABLE workflow_operations ADD COLUMN dismissed_at TIMESTAMPTZ;

UPDATE workflow_operations
SET dismissed_at = updated_at
WHERE job_key IS NOT NULL AND status = 'failed';

-- The undismissed failures, newest first. Housekeeping prunes failed runs, so
-- this stays small. Status leads so SQLite picks it over the older status index.
CREATE INDEX idx_workflow_operations_undismissed_failures
    ON workflow_operations (status, started_at DESC, id DESC)
    WHERE job_key IS NOT NULL AND status = 'failed' AND dismissed_at IS NULL;
