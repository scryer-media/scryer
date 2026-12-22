-- Deleting a title ends the disc titles of its imports: find them by the
-- title of the optical import or of the copy job.
CREATE INDEX idx_transcode_jobs_title ON transcode_jobs(title_id);
CREATE INDEX idx_optical_imports_title ON optical_imports(title_id)
    WHERE title_id IS NOT NULL;
