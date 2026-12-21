-- Integer ids for the Sonarr/Radarr compatibility API. Arr clients address
-- records by integer and keep those ids between calls; Scryer's rows are keyed
-- by text. Each row maps one Scryer record of one kind (title, episode, media
-- file, library root) to an integer allocated when the record is first served.
--
-- AUTOINCREMENT keeps an id from ever being issued twice, even after the
-- highest row is removed. One sequence serves every kind, so an id names at
-- most one record of any kind.
--
-- Retention: rows are kept forever, except history ids (kinds history_grab,
-- history_failed and history_import), which are pruned with their source
-- rows. A row is a few dozen bytes, there is at most one per record ever
-- served, and keeping it means an id a client still holds for a deleted
-- record keeps resolving to that record (and so to a 404), never to another
-- one. AUTOINCREMENT keeps a pruned history id from being issued again.
CREATE TABLE IF NOT EXISTS arr_compat_ids (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    kind TEXT NOT NULL,
    scryer_id TEXT NOT NULL,
    UNIQUE (kind, scryer_id)
);

-- Commands started through the compatibility API (POST /api/v3/command). A
-- command has its own integer id, never reused, and records the user who
-- posted it: only that user may read it back.
--
-- Retention: a command is removed by the workflow-operation housekeeping pass
-- once none of its search runs remain in workflow_operations, and its run rows
-- go with it in the same pass.
CREATE TABLE IF NOT EXISTS arr_compat_commands (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    actor_user_id TEXT NOT NULL
);

-- The search runs one command started, in the order its ids were named. The
-- primary key serves both reads: a command's runs, and the prune by command.
CREATE TABLE IF NOT EXISTS arr_compat_command_runs (
    command_id INTEGER NOT NULL,
    position INTEGER NOT NULL,
    run_id TEXT NOT NULL,
    PRIMARY KEY (command_id, position)
);
