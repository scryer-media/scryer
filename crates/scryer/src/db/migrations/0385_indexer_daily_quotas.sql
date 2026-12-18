-- Optional per-indexer limits on what this Scryer instance sends in a UTC
-- calendar day, beside the monthly ones. NULL means no limit.
ALTER TABLE indexers ADD COLUMN max_requests_per_day INTEGER;
ALTER TABLE indexers ADD COLUMN max_grabs_per_day INTEGER;

-- Usage counted against the daily limits shares the indexer's one usage row.
-- The daily counters are rewritten in place when a new UTC day starts
-- (`day_start` is `YYYY-MM-DD`), so only the current day is ever kept.
ALTER TABLE indexer_monthly_usage ADD COLUMN day_start TEXT;
ALTER TABLE indexer_monthly_usage ADD COLUMN day_request_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE indexer_monthly_usage ADD COLUMN day_grab_count INTEGER NOT NULL DEFAULT 0;
