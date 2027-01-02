-- The protocols an indexer client may use, one bit each, in place of the JSON
-- list in `protocols_json`, which nothing reads any more.
ALTER TABLE indexer_api_clients
    ADD COLUMN protocols INTEGER NOT NULL DEFAULT 0;
