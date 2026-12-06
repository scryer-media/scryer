-- The last probe of each SSH transcode host: when it ran, the reason code of
-- the first check that failed (NULL when every check passed) with its
-- sentence, and what it found as one JSON document. What the host's ffmpeg
-- can do is kept apart, read only when asked for, and is NULL when ffmpeg
-- did not run. One row per host, replaced by each probe; the row goes when
-- the host is removed.
CREATE TABLE transcode_ssh_host_probes (
    ssh_host_id TEXT NOT NULL PRIMARY KEY REFERENCES transcode_ssh_hosts(id),
    probed_at TEXT NOT NULL,
    reason TEXT,
    message TEXT,
    probe_json TEXT NOT NULL,
    capabilities_json TEXT
);
