-- What became of an import's disc once its read ended, when Scryer ejected
-- it or tried to: `ejected` or `failed`, with the refusal code of a failed
-- eject. Both are cleared by the next change to the read.
ALTER TABLE optical_imports ADD COLUMN disc_eject TEXT;
ALTER TABLE optical_imports ADD COLUMN disc_eject_code TEXT;
