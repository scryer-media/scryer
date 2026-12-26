-- The stream files a disc read delivered with bytes its reader could not
-- read, one row per file of the import's last read; `unreadable_bytes` is
-- null when the reader could not tell how many. The rows go with their
-- import, and a later read of the same import replaces them. At most one
-- row per stream file of the disc.
CREATE TABLE optical_unreadable_files (
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    path text NOT NULL,
    unreadable_bytes bigint,
    PRIMARY KEY (optical_import_id, path)
);

-- The facts beside a title's reason code, as a JSON object of fact name
-- to a string or a list of strings, and whether the operator accepted the
-- read for a title that plays an unreadable file.
ALTER TABLE disc_import_titles ADD COLUMN reason_facts_json text;
ALTER TABLE disc_import_titles ADD COLUMN unreadable_accepted boolean NOT NULL DEFAULT false;
