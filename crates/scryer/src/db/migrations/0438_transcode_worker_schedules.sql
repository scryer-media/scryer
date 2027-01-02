-- When a transcode worker may run jobs. A worker with no row follows the
-- instance schedule. Kept apart from the worker's record, which a worker
-- Scryer starts gets anew whenever its key changes. windows_json holds the
-- worker's own weekly windows in the form the instance schedule is stored in:
-- a short bounded list that is read and replaced whole and never searched.
CREATE TABLE transcode_worker_schedules (
    executor_kind TEXT NOT NULL,
    executor_id TEXT NOT NULL,
    mode TEXT NOT NULL,
    windows_json TEXT,
    PRIMARY KEY (executor_kind, executor_id)
);
