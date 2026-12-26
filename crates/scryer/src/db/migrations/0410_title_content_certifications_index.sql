-- Serves the catalog's age rating filter. Built after the rows are in, in one
-- pass, instead of being maintained through every one of them.
CREATE INDEX idx_title_content_certifications_value
    ON title_content_certifications (LOWER(TRIM(country)), UPPER(TRIM(value)), title_id);
