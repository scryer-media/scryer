-- The Wanted page narrowed by OCR state: monitored rows of one library
-- in one state, by title and then file, a page at a time; and its count.
CREATE INDEX idx_subtitle_missing_page_ocr
    ON subtitle_missing(library_id, monitored, ocr_state, sort_title, media_file_id);
