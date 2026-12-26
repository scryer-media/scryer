-- What the worker's look at the bytes of an import's last whole-disc read
-- found, whichever reader wrote them. `read_job_id` is the read it is of: it
-- says nothing of the files of any other. The rows go with their import, and
-- a later read of the same import replaces them.
CREATE TABLE optical_read_evidence (
    optical_import_id TEXT PRIMARY KEY NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    read_job_id TEXT NOT NULL,
    undecided TEXT,
    reread TEXT
);

-- One row for each title of the disc, at most 99, with its sectors of 2,048
-- bytes counted.
CREATE TABLE optical_title_evidence (
    optical_import_id TEXT NOT NULL REFERENCES optical_read_evidence(optical_import_id) ON DELETE CASCADE,
    title_number INTEGER NOT NULL,
    verdict TEXT NOT NULL,
    undecided TEXT,
    expected_sectors INTEGER NOT NULL,
    walked_sectors INTEGER NOT NULL,
    bad_sectors INTEGER NOT NULL,
    descramble_passed INTEGER NOT NULL,
    descramble_failed INTEGER NOT NULL,
    descramble_untested INTEGER NOT NULL,
    descramble_unproven INTEGER NOT NULL,
    PRIMARY KEY (optical_import_id, title_number)
);

-- The checks that ran on a title, each once.
CREATE TABLE optical_title_checks (
    optical_import_id TEXT NOT NULL,
    title_number INTEGER NOT NULL,
    check_kind TEXT NOT NULL,
    outcome TEXT NOT NULL,
    PRIMARY KEY (optical_import_id, title_number, check_kind),
    FOREIGN KEY (optical_import_id, title_number)
        REFERENCES optical_title_evidence(optical_import_id, title_number) ON DELETE CASCADE
);

-- The kinds of fault a title's sectors have, each once, and where the first
-- is: the file by its path in the navigation listing, and the sector from
-- the file's start.
CREATE TABLE optical_title_faults (
    optical_import_id TEXT NOT NULL,
    title_number INTEGER NOT NULL,
    kind TEXT NOT NULL,
    sectors INTEGER NOT NULL,
    first_path TEXT,
    first_sector INTEGER NOT NULL,
    PRIMARY KEY (optical_import_id, title_number, kind),
    FOREIGN KEY (optical_import_id, title_number)
        REFERENCES optical_title_evidence(optical_import_id, title_number) ON DELETE CASCADE
);
