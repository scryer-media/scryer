-- Remote transcode workers. A worker is kept until an administrator removes
-- it. The check-in is one bounded JSON document, and the columns beside it are the
-- ones the list sorts or filters on.
CREATE TABLE transcode_workers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    enrolment_state TEXT NOT NULL,
    enrolment_expires_at TEXT,
    public_key TEXT,
    created_at TEXT NOT NULL,
    revoked_at TEXT,
    last_heartbeat_at TEXT,
    worker_version TEXT,
    protocol_version INTEGER,
    protocol_min_version INTEGER,
    ffmpeg_release_major INTEGER,
    ffmpeg_release_minor INTEGER,
    ffmpeg_source TEXT,
    current_run_id TEXT,
    check_in_json TEXT
);

CREATE UNIQUE INDEX idx_transcode_workers_name ON transcode_workers(LOWER(name));

-- Single-use enrolment tokens, stored only as their BLAKE3 hash. A used token
-- is burned, not deleted: it records the worker key that used it, so the same
-- worker may present it again if its welcome was lost. A token is deleted
-- when its worker is revoked or removed, and by housekeeping once it expires.
CREATE TABLE transcode_worker_enrolment_tokens (
    token_hash TEXT PRIMARY KEY NOT NULL,
    worker_id TEXT NOT NULL REFERENCES transcode_workers(id),
    expires_at TEXT NOT NULL,
    burned_by_key TEXT
);

CREATE INDEX idx_transcode_worker_enrolment_tokens_worker
    ON transcode_worker_enrolment_tokens(worker_id);
CREATE INDEX idx_transcode_worker_enrolment_tokens_expires
    ON transcode_worker_enrolment_tokens(expires_at);
