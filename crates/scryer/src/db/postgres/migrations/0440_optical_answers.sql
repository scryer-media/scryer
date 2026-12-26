ALTER TABLE optical_unreadable_files ADD COLUMN doubt text NOT NULL DEFAULT 'reported';
ALTER TABLE optical_imports ADD COLUMN unvouched_accepted_by text;
ALTER TABLE optical_imports ADD COLUMN unvouched_accepted_at timestamp with time zone;
ALTER TABLE optical_imports ADD COLUMN existing_files text;
ALTER TABLE optical_imports ADD COLUMN unvouched_declined boolean NOT NULL DEFAULT false;
