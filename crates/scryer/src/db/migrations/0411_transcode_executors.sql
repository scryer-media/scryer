-- SSH transcode hosts: machines Scryer runs ffmpeg on through one of its SSH
-- tunnel proxy configurations. A host names the configuration and copies
-- nothing from it; a configuration a host names cannot be deleted. A host is
-- kept until an administrator removes it.
CREATE TABLE transcode_ssh_hosts (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    proxy_config_id TEXT NOT NULL,
    ffmpeg_path TEXT NOT NULL,
    scratch_dir TEXT NOT NULL,
    is_enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_transcode_ssh_hosts_name ON transcode_ssh_hosts(LOWER(name));
CREATE INDEX idx_transcode_ssh_hosts_proxy ON transcode_ssh_hosts(proxy_config_id);

-- Storage mappings of transcode executors (workers and SSH hosts): this path
-- prefix as Scryer sees it is the same storage as this prefix on the
-- executor. An executor's mappings are read and replaced together, in
-- position order, and deleted with the executor.
CREATE TABLE transcode_storage_mappings (
    executor_kind TEXT NOT NULL,
    executor_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    scryer_prefix TEXT NOT NULL,
    host_prefix TEXT NOT NULL,
    PRIMARY KEY (executor_kind, executor_id, position)
);
