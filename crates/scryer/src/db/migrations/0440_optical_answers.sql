ALTER TABLE optical_unreadable_files ADD COLUMN doubt TEXT NOT NULL DEFAULT 'reported';
ALTER TABLE optical_imports ADD COLUMN unvouched_accepted_by TEXT;
ALTER TABLE optical_imports ADD COLUMN unvouched_accepted_at TEXT;
ALTER TABLE optical_imports ADD COLUMN existing_files TEXT;
ALTER TABLE optical_imports ADD COLUMN unvouched_declined INTEGER NOT NULL DEFAULT 0;
