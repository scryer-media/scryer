-- The operator's own disc key files, handed to every worker that reads
-- discs. The bytes are kept in Scryer's key folder under the id; at most
-- 16 rows, removed only when the operator removes the file.
CREATE TABLE optical_key_files (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 255),
    size_bytes INTEGER NOT NULL CHECK (size_bytes BETWEEN 1 AND 268435456),
    blake3 TEXT NOT NULL CHECK (length(blake3) = 64),
    created_by TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_optical_key_files_created
    ON optical_key_files(created_at, id);
