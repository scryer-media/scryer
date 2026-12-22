-- A rule set's history keeps who did what and when for as long as history is
-- kept, and its Rego source for the newest three rows that carry one. Sources
-- leave the history row for a table of their own. A source goes with its row.
--
-- New values are zstd frames. SQL cannot compress, so the kept sources are
-- copied as their plain UTF-8 bytes, readers accept both forms, and a pass
-- after startup compresses them in batches.

CREATE TABLE rule_set_history_sources (
    history_id text PRIMARY KEY NOT NULL REFERENCES rule_set_history(id) ON DELETE CASCADE,
    source bytea NOT NULL
);

INSERT INTO rule_set_history_sources (history_id, source)
SELECT id, convert_to(rego_source, 'UTF8')
  FROM rule_set_history
 WHERE id IN (
    SELECT id
      FROM (
        SELECT id,
               ROW_NUMBER() OVER (
                   PARTITION BY rule_set_id ORDER BY created_at DESC, id DESC
               ) AS newest
          FROM rule_set_history
         WHERE rego_source IS NOT NULL
      ) ranked
     WHERE newest <= 3
 );

ALTER TABLE rule_set_history DROP COLUMN rego_source;

CREATE INDEX idx_rule_set_history_rule_set
    ON rule_set_history (rule_set_id, created_at DESC);
