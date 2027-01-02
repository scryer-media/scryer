-- An open import keeps what its operator picked, so that its dialog comes back
-- as it was left: the library title and quality profile, and for each disc
-- title whether it is chosen, cleared or taken out, and who said so.
-- A start that has to scan the disc first is kept too, and goes on when the
-- scan ends. drive_generation is the worker's count of discs put in the drive,
-- as it stood when the disc was inspected.
ALTER TABLE optical_imports ADD COLUMN drive_generation INTEGER;
ALTER TABLE optical_imports ADD COLUMN drive_generation_at TEXT;
ALTER TABLE optical_imports ADD COLUMN draft_title_id TEXT;
ALTER TABLE optical_imports ADD COLUMN draft_quality_profile_id TEXT;
ALTER TABLE optical_imports ADD COLUMN start_waiting_by TEXT;
ALTER TABLE optical_imports ADD COLUMN start_waiting_at TEXT;
ALTER TABLE optical_imports ADD COLUMN start_waiting_mode TEXT;
ALTER TABLE optical_imports ADD COLUMN same_disc_import_id TEXT;

CREATE INDEX idx_optical_imports_drive_disc
    ON optical_imports (drive_generation, worker_id, drive_id);
CREATE INDEX idx_optical_imports_start_waiting
    ON optical_imports (worker_id, id)
    WHERE start_waiting_at IS NOT NULL;

CREATE TABLE optical_draft_titles (
    optical_import_id TEXT NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    disc_title_id TEXT NOT NULL,
    state TEXT NOT NULL,
    origin TEXT NOT NULL,
    asked_for INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (optical_import_id, disc_title_id)
);

CREATE TABLE optical_draft_episodes (
    optical_import_id TEXT NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    disc_title_id TEXT NOT NULL,
    episode_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY (optical_import_id, disc_title_id, episode_id)
);

-- How the operator has a title listed: one row for each run of chapters, or
-- a single row with first_chapter 0 for a title kept whole.
CREATE TABLE optical_draft_pieces (
    optical_import_id TEXT NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    disc_title_id TEXT NOT NULL,
    first_chapter INTEGER NOT NULL,
    last_chapter INTEGER,
    PRIMARY KEY (optical_import_id, disc_title_id, first_chapter)
);
