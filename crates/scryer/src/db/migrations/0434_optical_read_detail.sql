-- What the worker said of the last read that did not end well, in its own
-- words and bounded: shown to the operator beside the reason code, never
-- read by Scryer.
ALTER TABLE optical_imports ADD COLUMN read_detail TEXT;

-- What ended it before any reader took part: a code and the facts that code
-- has. One document, as each code has facts of its own and they are only
-- ever read together with the import, like a reader's own cause in
-- readers_tried_json.
ALTER TABLE optical_imports ADD COLUMN read_cause_json TEXT;
