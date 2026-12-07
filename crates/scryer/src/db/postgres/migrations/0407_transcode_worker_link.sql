-- The worker link. A worker is found by the BLAKE3 fingerprint of its
-- identity key, set when it enrols. Scryer's own link identity is one row:
-- the seed of its ML-DSA key, encrypted with the master key when one is set.
ALTER TABLE transcode_workers ADD COLUMN key_fingerprint text;

CREATE UNIQUE INDEX idx_transcode_workers_key_fingerprint
    ON transcode_workers(key_fingerprint);

CREATE TABLE transcode_link_identity (
    id bigint PRIMARY KEY NOT NULL CHECK (id = 1),
    seed text NOT NULL,
    created_at timestamptz NOT NULL
);
