-- The reader an operator named for an optical import's next read; NULL
-- reads with the default order.
ALTER TABLE optical_imports ADD COLUMN reader_choice text
    CHECK (reader_choice IS NULL OR reader_choice IN ('dvd_css', 'free_mkv', 'make_mkv'));
