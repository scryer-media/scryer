-- An inspection owns no import until the operator starts the read.
-- Started rows go with import history. Terminal inspections without an
-- import use the same retention cutoff through the history index below.
CREATE TABLE optical_imports (
    id TEXT PRIMARY KEY NOT NULL,
    import_id TEXT REFERENCES imports(id) ON DELETE CASCADE,
    created_by TEXT NOT NULL,
    worker_id TEXT NOT NULL,
    drive_id TEXT NOT NULL,
    disc_fingerprint TEXT,
    disc_label TEXT,
    disc_type TEXT,
    state TEXT NOT NULL CHECK (state IN ('open', 'completed', 'cancelled', 'expired', 'failed')),
    read_phase TEXT NOT NULL CHECK (read_phase IN (
        'none', 'navigating', 'navigation_failed', 'queued', 'reading',
        'held_for_disc', 'waiting_for_worker', 'ready', 'failed'
    )),
    attempt INTEGER NOT NULL DEFAULT 0 CHECK (attempt BETWEEN 0 AND 4294967295),
    read_job_id TEXT,
    selection_phase TEXT NOT NULL CHECK (selection_phase IN ('awaiting', 'confirmed')),
    attention_code TEXT,
    reader_kind TEXT,
    readers_tried_json TEXT NOT NULL DEFAULT '[]',
    total_bytes INTEGER NOT NULL DEFAULT 0 CHECK (total_bytes >= 0),
    reserved_bytes INTEGER NOT NULL DEFAULT 0 CHECK (reserved_bytes >= 0),
    received_bytes INTEGER NOT NULL DEFAULT 0 CHECK (received_bytes >= 0),
    expires_at TEXT NOT NULL,
    selection_json TEXT CHECK (length(CAST(selection_json AS BLOB)) <= 1048576),
    title_id TEXT,
    library_id TEXT,
    attention_facts_json TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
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
