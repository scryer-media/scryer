-- What the worker's look at the bytes of an import's last whole-disc read
-- found, whichever reader wrote them. `read_job_id` is the read it is of: it
-- says nothing of the files of any other. The rows go with their import, and
-- a later read of the same import replaces them.
CREATE TABLE optical_read_evidence (
    optical_import_id text PRIMARY KEY NOT NULL REFERENCES optical_imports(id) ON DELETE CASCADE,
    read_job_id text NOT NULL,
    undecided text,
    reread text
);

-- One row for each title of the disc, at most 99, with its sectors of 2,048
-- bytes counted.
CREATE TABLE optical_title_evidence (
    optical_import_id text NOT NULL REFERENCES optical_read_evidence(optical_import_id) ON DELETE CASCADE,
    title_number bigint NOT NULL,
    verdict text NOT NULL,
    undecided text,
    expected_sectors bigint NOT NULL,
    walked_sectors bigint NOT NULL,
    bad_sectors bigint NOT NULL,
    descramble_passed bigint NOT NULL,
    descramble_failed bigint NOT NULL,
    descramble_untested bigint NOT NULL,
    descramble_unproven bigint NOT NULL,
    PRIMARY KEY (optical_import_id, title_number)
);

-- The checks that ran on a title, each once.
CREATE TABLE optical_title_checks (
    optical_import_id text NOT NULL,
    title_number bigint NOT NULL,
    check_kind text NOT NULL,
    outcome text NOT NULL,
    PRIMARY KEY (optical_import_id, title_number, check_kind),
    FOREIGN KEY (optical_import_id, title_number)
        REFERENCES optical_title_evidence(optical_import_id, title_number) ON DELETE CASCADE
);

-- The kinds of fault a title's sectors have, each once, and where the first
-- is: the file by its path in the navigation listing, and the sector from
-- the file's start.
CREATE TABLE optical_title_faults (
    optical_import_id text NOT NULL,
    title_number bigint NOT NULL,
    kind text NOT NULL,
    sectors bigint NOT NULL,
    first_path text,
    first_sector bigint NOT NULL,
    PRIMARY KEY (optical_import_id, title_number, kind),
    FOREIGN KEY (optical_import_id, title_number)
        REFERENCES optical_title_evidence(optical_import_id, title_number) ON DELETE CASCADE
);
