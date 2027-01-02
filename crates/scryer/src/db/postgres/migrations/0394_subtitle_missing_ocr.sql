-- Whether OCR of an image subtitle serves a missing row, and why it failed.
--
-- `ocr_state` is NULL when OCR does not serve the row; `immediate` when it
-- serves a file that was just imported, analysed or upgraded; `backlog`
-- when it waits for the nightly run; `failed` when generation failed, with
-- the subtitle reason code in `ocr_failure_reason`.
ALTER TABLE subtitle_missing ADD COLUMN ocr_state TEXT
    CHECK (ocr_state IS NULL OR ocr_state IN ('immediate', 'backlog', 'failed'));
ALTER TABLE subtitle_missing ADD COLUMN ocr_failure_reason TEXT;

-- The OCR lanes read their rows by state in file order.
CREATE INDEX idx_subtitle_missing_ocr
    ON subtitle_missing(ocr_state, media_file_id)
    WHERE ocr_state IS NOT NULL;
