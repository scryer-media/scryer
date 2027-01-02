-- An open import keeps what its operator picked, so that its dialog comes back
-- as it was left: the library title and quality profile, and for each disc
-- title whether it is chosen, cleared or taken out, and who said so.
-- A start that has to scan the disc first is kept too, and goes on when the
-- scan ends. drive_generation is the worker's count of discs put in the drive,
-- as it stood when the disc was inspected.
ALTER TABLE optical_imports ADD COLUMN drive_generation bigint;
ALTER TABLE optical_imports ADD COLUMN drive_generation_at timestamp with time zone;
ALTER TABLE optical_imports ADD COLUMN draft_title_id text;
ALTER TABLE optical_imports ADD COLUMN draft_quality_profile_id text;
ALTER TABLE optical_imports ADD COLUMN start_waiting_by text;
ALTER TABLE optical_imports ADD COLUMN start_waiting_at timestamp with time zone;
ALTER TABLE optical_imports ADD COLUMN start_waiting_mode text;
ALTER TABLE optical_imports ADD COLUMN same_disc_import_id text;

CREATE INDEX idx_optical_imports_drive_disc
    ON optical_imports (drive_generation, worker_id, drive_id);
CREATE INDEX idx_optical_imports_start_waiting
    ON optical_imports (worker_id, id)
    WHERE start_waiting_at IS NOT NULL;

CREATE TABLE optical_draft_titles (
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    disc_title_id text NOT NULL,
    state text NOT NULL,
    origin text NOT NULL,
    asked_for boolean NOT NULL DEFAULT false,
    PRIMARY KEY (optical_import_id, disc_title_id)
);

CREATE TABLE optical_draft_episodes (
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    disc_title_id text NOT NULL,
    episode_id text NOT NULL,
    position bigint NOT NULL,
    PRIMARY KEY (optical_import_id, disc_title_id, episode_id)
);

-- How the operator has a title listed: one row for each run of chapters, or
-- a single row with first_chapter 0 for a title kept whole.
CREATE TABLE optical_draft_pieces (
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    disc_title_id text NOT NULL,
    first_chapter bigint NOT NULL,
    last_chapter bigint,
    PRIMARY KEY (optical_import_id, disc_title_id, first_chapter)
);
