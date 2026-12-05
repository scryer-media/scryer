-- Remote transcode workers. A worker is kept until an administrator removes
-- it. The check-in is one bounded JSON document, and the columns beside it are the
-- ones the list sorts or filters on.
CREATE TABLE transcode_workers (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    enrolment_state text NOT NULL,
    enrolment_expires_at timestamptz,
    public_key text,
    created_at timestamptz NOT NULL,
    revoked_at timestamptz,
    last_heartbeat_at timestamptz,
    worker_version text,
    protocol_version bigint,
    protocol_min_version bigint,
    ffmpeg_release_major bigint,
    ffmpeg_release_minor bigint,
    ffmpeg_binary text,
    current_run_id text,
    check_in_json text
);

CREATE UNIQUE INDEX idx_transcode_workers_name ON transcode_workers(LOWER(name));

-- Single-use enrolment tokens, stored only as their BLAKE3 hash. A used token
-- is burned, not deleted: it records the worker key that used it, so the same
-- worker may present it again if its welcome was lost. A token is deleted
-- when its worker is revoked or removed, and by housekeeping once it expires.
CREATE TABLE transcode_worker_enrolment_tokens (
    token_hash text PRIMARY KEY NOT NULL,
    worker_id text NOT NULL REFERENCES transcode_workers(id),
    expires_at timestamptz NOT NULL,
    burned_by_key text
);

CREATE INDEX idx_transcode_worker_enrolment_tokens_worker
    ON transcode_worker_enrolment_tokens(worker_id);
CREATE INDEX idx_transcode_worker_enrolment_tokens_expires
    ON transcode_worker_enrolment_tokens(expires_at);
