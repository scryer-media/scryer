-- An inspection owns no import until the operator starts the read.
-- Started rows go with import history. Terminal inspections without an
-- import use the same retention cutoff through the history index below.
CREATE TABLE optical_imports (
    id text PRIMARY KEY NOT NULL,
    import_id text REFERENCES imports(id) ON DELETE CASCADE,
    created_by text NOT NULL,
    worker_id text NOT NULL,
    drive_id text NOT NULL,
    disc_fingerprint text,
    disc_label text,
    disc_type text,
    state text NOT NULL CHECK (state IN ('open', 'completed', 'cancelled', 'expired', 'failed')),
    read_phase text NOT NULL CHECK (read_phase IN (
        'none', 'navigating', 'navigation_failed', 'queued', 'reading',
        'held_for_disc', 'waiting_for_worker', 'ready', 'failed'
    )),
    attempt bigint NOT NULL DEFAULT 0 CHECK (attempt BETWEEN 0 AND 4294967295),
    read_job_id text,
    selection_phase text NOT NULL CHECK (selection_phase IN ('awaiting', 'confirmed')),
    attention_code text,
    reader_kind text,
    readers_tried_json text NOT NULL DEFAULT '[]',
    total_bytes bigint NOT NULL DEFAULT 0 CHECK (total_bytes >= 0),
    reserved_bytes bigint NOT NULL DEFAULT 0 CHECK (reserved_bytes >= 0),
    received_bytes bigint NOT NULL DEFAULT 0 CHECK (received_bytes >= 0),
    expires_at timestamp with time zone NOT NULL,
    selection_json text CHECK (octet_length(selection_json) <= 1048576),
    title_id text,
    library_id text,
    attention_facts_json text,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);

CREATE UNIQUE INDEX idx_optical_imports_import
    ON optical_imports(import_id)
    WHERE import_id IS NOT NULL;

CREATE UNIQUE INDEX idx_optical_imports_active_drive
    ON optical_imports(worker_id, drive_id)
    WHERE state = 'open' AND read_phase IN ('navigating', 'queued', 'reading');

CREATE INDEX idx_optical_imports_open_worker
    ON optical_imports(worker_id, read_phase, id)
    WHERE state = 'open';

CREATE INDEX idx_optical_imports_expires
    ON optical_imports(expires_at, id)
    WHERE state = 'open';

CREATE INDEX idx_optical_imports_history
    ON optical_imports(updated_at, id)
    WHERE import_id IS NULL AND state <> 'open';

-- The import list, newest first: every state, the open ones, and one
-- ended state at a time.
CREATE INDEX idx_optical_imports_listing
    ON optical_imports(created_at, id);

CREATE INDEX idx_optical_imports_open_listing
    ON optical_imports(created_at, id)
    WHERE state = 'open';

CREATE INDEX idx_optical_imports_ended_listing
    ON optical_imports(state, created_at, id)
    WHERE state IN ('completed', 'cancelled', 'expired', 'failed');
