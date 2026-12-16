-- The worker an SSH transcode host runs: the absolute path of its
-- scryer-transcode executable on the host. Empty for a host saved before the
-- path was asked for; Scryer starts nothing on such a host until it is set.
ALTER TABLE transcode_ssh_hosts ADD COLUMN worker_path text NOT NULL DEFAULT '';
