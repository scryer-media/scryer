-- What the worker said of the last read that did not end well, in its own
-- words and bounded: shown to the operator beside the reason code, never
-- read by Scryer.
ALTER TABLE optical_imports ADD COLUMN read_detail text;
