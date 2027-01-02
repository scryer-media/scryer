-- Serves the discovery age rating condition. Built after the rows are in, in
-- one pass.
CREATE INDEX idx_discovery_title_content_certifications_value
    ON discovery_title_content_certifications
       (LOWER(TRIM(country)), UPPER(TRIM(value)), discovery_title_id);
