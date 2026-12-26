-- Whether an optical import's last read went without the disc's hash check.
ALTER TABLE optical_imports ADD COLUMN hashes_unverified boolean NOT NULL DEFAULT false;
