-- The review queue's unfiltered list reads one library's reports newest
-- first. The status index cannot serve that order without a status, so the
-- list sorted every report of the library.
CREATE INDEX idx_media_issues_library_created
    ON media_issues (library_id, created_at, id);
