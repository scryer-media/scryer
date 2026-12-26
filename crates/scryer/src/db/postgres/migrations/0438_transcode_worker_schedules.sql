-- When a transcode worker may run jobs. A worker with no row follows the
-- instance schedule. Kept apart from the worker's record, which a worker
-- Scryer starts gets anew whenever its key changes. windows_json holds the
-- worker's own weekly windows in the form the instance schedule is stored in:
-- a short bounded list that is read and replaced whole and never searched.
CREATE TABLE transcode_worker_schedules (
    executor_kind text NOT NULL,
    executor_id text NOT NULL,
    mode text NOT NULL,
    windows_json text,
    PRIMARY KEY (executor_kind, executor_id)
);
