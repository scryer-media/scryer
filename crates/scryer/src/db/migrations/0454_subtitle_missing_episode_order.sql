-- The Wanted page lists a title's files by season and episode: the first episode
-- a file carries, or zero for a file with none. The title's id keeps two titles
-- of one name apart.
ALTER TABLE subtitle_missing ADD COLUMN season_number INTEGER NOT NULL DEFAULT 0;
ALTER TABLE subtitle_missing ADD COLUMN episode_number INTEGER NOT NULL DEFAULT 0;

DROP INDEX idx_subtitle_missing_page;
CREATE INDEX idx_subtitle_missing_page
    ON subtitle_missing(library_id, monitored, sort_title, title_id, season_number,
                        episode_number, media_file_id);

DROP INDEX idx_subtitle_missing_page_ocr;
CREATE INDEX idx_subtitle_missing_page_ocr
    ON subtitle_missing(library_id, monitored, ocr_state, sort_title, title_id,
                        season_number, episode_number, media_file_id);

-- The worker fills the new columns in, a page of titles at a time.
INSERT INTO subtitle_missing_rebuilds (scope, library_id, after_title_id, version)
VALUES ('all', NULL, NULL, 0)
ON CONFLICT (scope) DO UPDATE SET
    after_title_id = NULL,
    version = subtitle_missing_rebuilds.version + 1;
