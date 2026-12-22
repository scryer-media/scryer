-- The languages of a file's audio, comma separated, so a list of files reads
-- them without its analysis document. NULL until the file's analysis is next
-- stored, or the startup migration that reads stored analyses reaches it.
ALTER TABLE media_files ADD COLUMN IF NOT EXISTS audio_languages TEXT;

-- The media file page of a library, in each order it can be read in. Each
-- index holds an order's terms, ending with the file id, so a page is read in
-- order, either direction, and stops at its limit. The title order walks the
-- catalog order indexes titles already has.
CREATE INDEX IF NOT EXISTS idx_media_files_size_order
    ON media_files(size_bytes, id);

CREATE INDEX IF NOT EXISTS idx_media_files_created_order
    ON media_files(created_at, id);

-- By the quality label a file shows, best tier first or last: the tier of its
-- picture size, else its stored label, else its stored resolution.
CREATE INDEX IF NOT EXISTS idx_media_files_quality_order ON media_files (
    (CASE UPPER(CASE WHEN video_width >= 7680 OR video_height >= 4200 THEN '4320p' WHEN video_width >= 3200 OR video_height >= 2100 THEN '4K' WHEN video_width >= 2400 OR video_height >= 1300 THEN '1440p' WHEN video_width >= 1800 OR video_height >= 1000 THEN '1080p' WHEN video_width >= 1200 OR video_height >= 700 THEN '720p' WHEN video_width >= 1000 OR video_height >= 560 THEN '576p' WHEN video_width > 0 AND video_height > 0 THEN '480p' WHEN TRIM(COALESCE(quality_id, '')) <> '' THEN TRIM(quality_id) ELSE TRIM(COALESCE(resolution, '')) END) WHEN '4320P' THEN 9 WHEN '4K' THEN 8 WHEN '2160P' THEN 8 WHEN '1440P' THEN 7 WHEN '1080P' THEN 6 WHEN '1080I' THEN 5 WHEN '720P' THEN 4 WHEN '576P' THEN 3 WHEN '480P' THEN 2 WHEN '360P' THEN 1 ELSE 0 END),
    (CASE WHEN video_width >= 7680 OR video_height >= 4200 THEN '4320p' WHEN video_width >= 3200 OR video_height >= 2100 THEN '4K' WHEN video_width >= 2400 OR video_height >= 1300 THEN '1440p' WHEN video_width >= 1800 OR video_height >= 1000 THEN '1080p' WHEN video_width >= 1200 OR video_height >= 700 THEN '720p' WHEN video_width >= 1000 OR video_height >= 560 THEN '576p' WHEN video_width > 0 AND video_height > 0 THEN '480p' WHEN TRIM(COALESCE(quality_id, '')) <> '' THEN TRIM(quality_id) ELSE TRIM(COALESCE(resolution, '')) END) COLLATE "C",
    id
);

CREATE INDEX IF NOT EXISTS idx_media_files_release_group_order ON media_files (
    (LOWER(COALESCE(release_group, ''))) COLLATE "C",
    id
);
