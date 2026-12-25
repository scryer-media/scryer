-- The reader that reads an import's disc now, once its worker said that it
-- started. Null before that, when the worker does not say which one it is, and
-- while no read runs.
ALTER TABLE optical_imports ADD COLUMN reader_running text;
