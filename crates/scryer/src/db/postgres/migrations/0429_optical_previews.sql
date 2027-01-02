-- The previews of an optical import that wait, run or failed. A preview
-- that finished is listed in the import's own previews folder instead, and
-- its row goes. `deadline_at` is when a waiting or running preview is
-- ended; `expected` is how many files its pass writes, so what its uploads
-- left can be removed by name. The table stays small: Scryer holds at most
-- 32 previews open and keeps the 64 failures that ended last, and an
-- import's rows go with its folder.
CREATE TABLE optical_previews (
    job_id text PRIMARY KEY NOT NULL,
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    number integer NOT NULL,
    request_json text NOT NULL,
    state text NOT NULL CHECK (state IN ('waiting', 'running', 'failed')),
    worker_id text,
    reason text,
    expected integer NOT NULL,
    deadline_at timestamp with time zone NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);

CREATE INDEX idx_optical_previews_import ON optical_previews(optical_import_id);
