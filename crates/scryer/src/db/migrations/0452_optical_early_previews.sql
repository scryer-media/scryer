-- Stills of a disc's titles that its worker made ahead of the read. The pictures
-- are files in the import's scratch folder, named by title, part and sample;
-- part 0 is the whole title. How the work ended, and which stills were tried
-- and did not come, are kept beside them.
CREATE TABLE optical_early_previews (
    optical_import_id TEXT NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    title INTEGER NOT NULL,
    part INTEGER NOT NULL,
    sample INTEGER NOT NULL,
    samples INTEGER NOT NULL,
    at_ms INTEGER NOT NULL,
    length_ms INTEGER NOT NULL,
    chapter INTEGER,
    size_bytes INTEGER NOT NULL,
    PRIMARY KEY (optical_import_id, title, part, sample)
);

CREATE TABLE optical_early_preview_misses (
    optical_import_id TEXT NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    title INTEGER NOT NULL,
    part INTEGER NOT NULL,
    sample INTEGER NOT NULL,
    fault TEXT NOT NULL,
    PRIMARY KEY (optical_import_id, title, part, sample)
);

CREATE TABLE optical_early_preview_ends (
    optical_import_id TEXT PRIMARY KEY NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    state TEXT NOT NULL,
    cause TEXT,
    ended_at TEXT NOT NULL
);
