-- The CPU threads a transcode executor gives a pass's software work: NULL
-- leaves the choice to each library on the machine the pass runs on.
ALTER TABLE transcode_workers
    ADD COLUMN cpu_threads INTEGER CHECK (cpu_threads BETWEEN 1 AND 1024);
ALTER TABLE transcode_ssh_hosts
    ADD COLUMN cpu_threads INTEGER CHECK (cpu_threads BETWEEN 1 AND 1024);
