CREATE INDEX idx_media_issues_library_reporter_created
    ON media_issues (library_id, reporter_user_id, created_at, id);
