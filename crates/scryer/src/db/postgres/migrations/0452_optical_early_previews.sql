-- Stills of a disc's titles that its worker made ahead of the read. The pictures
-- are files in the import's scratch folder, named by title, part and sample;
-- part 0 is the whole title. How the work ended, and which stills were tried
-- and did not come, are kept beside them.
CREATE TABLE optical_early_previews (
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    title bigint NOT NULL,
    part bigint NOT NULL,
    sample bigint NOT NULL,
    samples bigint NOT NULL,
    at_ms bigint NOT NULL,
    length_ms bigint NOT NULL,
    chapter bigint,
    size_bytes bigint NOT NULL,
    PRIMARY KEY (optical_import_id, title, part, sample)
);

CREATE TABLE optical_early_preview_misses (
    optical_import_id text NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    title bigint NOT NULL,
    part bigint NOT NULL,
    sample bigint NOT NULL,
    fault text NOT NULL,
    PRIMARY KEY (optical_import_id, title, part, sample)
);

CREATE TABLE optical_early_preview_ends (
    optical_import_id text PRIMARY KEY NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    state text NOT NULL,
    cause text,
    ended_at timestamp with time zone NOT NULL
);
