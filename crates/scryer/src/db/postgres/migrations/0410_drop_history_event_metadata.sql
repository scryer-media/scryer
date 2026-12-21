-- Nothing reads or writes it any more. On its own because SQLite rewrites the
-- table to drop a column, so the upgrade screen names this step while it runs.
ALTER TABLE history_events DROP COLUMN metadata_json;
