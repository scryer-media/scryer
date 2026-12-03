-- The per-library managed bytes and the catalog's media-size sums read each
-- title's files for their path, size and id. With those in the index the
-- sums are answered from the index alone, without reading the wide file rows.
-- It also serves every lookup the title-and-path index served, which it
-- replaces.
CREATE INDEX idx_media_files_title_path_size
    ON media_files (title_id, file_path) INCLUDE (size_bytes, id);
DROP INDEX IF EXISTS idx_media_files_title_path;
