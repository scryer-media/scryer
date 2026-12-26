-- What a disc's read copies: the whole disc, or the titles chosen before it.
ALTER TABLE optical_imports ADD COLUMN copy_mode text NOT NULL DEFAULT 'whole_disc';
-- Whether MakeMKV's own titles of the disc are known, and why finding them
-- failed.
ALTER TABLE optical_imports ADD COLUMN title_scan text NOT NULL DEFAULT 'none';
ALTER TABLE optical_imports ADD COLUMN title_scan_code text;
