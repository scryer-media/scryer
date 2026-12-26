-- The operator's own disc key files, handed to every worker that reads
-- discs. The bytes are kept in Scryer's key folder under the id; at most
-- 16 rows, removed only when the operator removes the file.
CREATE TABLE optical_key_files (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL CHECK (length(name) BETWEEN 1 AND 255),
    size_bytes bigint NOT NULL CHECK (size_bytes BETWEEN 1 AND 268435456),
    blake3 text NOT NULL CHECK (length(blake3) = 64),
    created_by text NOT NULL,
    created_at timestamp with time zone NOT NULL
);

CREATE INDEX idx_optical_key_files_created
    ON optical_key_files(created_at, id);
