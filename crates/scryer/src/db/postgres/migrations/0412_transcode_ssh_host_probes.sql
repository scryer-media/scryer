-- The last probe of each SSH transcode host: when it ran, the reason code of
-- the first check that failed (NULL when every check passed) with its
-- sentence, and what it found as one JSON document. What the host's ffmpeg
-- can do is kept apart, read only when asked for, and is NULL when ffmpeg
-- did not run. One row per host, replaced by each probe; the row goes when
-- the host is removed.
CREATE TABLE transcode_ssh_host_probes (
    ssh_host_id text NOT NULL PRIMARY KEY REFERENCES transcode_ssh_hosts(id),
    probed_at timestamptz NOT NULL,
    reason text,
    message text,
    probe_json text NOT NULL,
    capabilities_json text
);
