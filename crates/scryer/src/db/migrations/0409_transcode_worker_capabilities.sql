-- What a transcode worker's ffmpeg and hardware can do, as it reported at its
-- last check-in: one JSON document per worker, replaced whole when a check-in
-- carries a different one (the BLAKE3 digest tells) and never written by a
-- heartbeat. The row goes when the worker is removed.
CREATE TABLE transcode_worker_capabilities (
    worker_id TEXT NOT NULL PRIMARY KEY REFERENCES transcode_workers(id),
    digest TEXT NOT NULL,
    capabilities_json TEXT NOT NULL,
    received_at TEXT NOT NULL
);
