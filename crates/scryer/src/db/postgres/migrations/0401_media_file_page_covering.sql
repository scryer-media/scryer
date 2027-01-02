-- The orders of the media file page, now holding library files alone, without
-- the recycled and those being replaced by an upgrade, and with the title a
-- file belongs to, so a page far into a library is reached without reading the
-- rows of the files before it. The columns an indexed expression is made of are
-- held too: without them PostgreSQL reads each row.
DROP INDEX IF EXISTS idx_media_files_size_order;
CREATE INDEX IF NOT EXISTS idx_media_files_size_order
    ON media_files(size_bytes, id) INCLUDE (title_id)
    WHERE CASE WHEN (POSITION('/.scryer-recycle/' IN file_path) = 0 AND POSITION('/.scry-ur-' IN file_path) = 0 AND POSITION('/.scryer-upgrade-replacement-' IN file_path) = 0) THEN TRUE ELSE FALSE END;

DROP INDEX IF EXISTS idx_media_files_created_order;
CREATE INDEX IF NOT EXISTS idx_media_files_created_order
    ON media_files(created_at, id) INCLUDE (title_id)
    WHERE CASE WHEN (POSITION('/.scryer-recycle/' IN file_path) = 0 AND POSITION('/.scry-ur-' IN file_path) = 0 AND POSITION('/.scryer-upgrade-replacement-' IN file_path) = 0) THEN TRUE ELSE FALSE END;

DROP INDEX IF EXISTS idx_media_files_quality_order;
CREATE INDEX IF NOT EXISTS idx_media_files_quality_order ON media_files (
    (CASE UPPER(CASE WHEN video_width >= 7680 OR video_height >= 4200 THEN '4320p' WHEN video_width >= 3200 OR video_height >= 2100 THEN '4K' WHEN video_width >= 2400 OR video_height >= 1300 THEN '1440p' WHEN video_width >= 1800 OR video_height >= 1000 THEN '1080p' WHEN video_width >= 1200 OR video_height >= 700 THEN '720p' WHEN video_width >= 1000 OR video_height >= 560 THEN '576p' WHEN video_width > 0 AND video_height > 0 THEN '480p' WHEN TRIM(COALESCE(quality_id, '')) <> '' THEN TRIM(quality_id) ELSE TRIM(COALESCE(resolution, '')) END) WHEN '4320P' THEN 9 WHEN '4K' THEN 8 WHEN '2160P' THEN 8 WHEN '1440P' THEN 7 WHEN '1080P' THEN 6 WHEN '1080I' THEN 5 WHEN '720P' THEN 4 WHEN '576P' THEN 3 WHEN '480P' THEN 2 WHEN '360P' THEN 1 ELSE 0 END),
    (CASE WHEN video_width >= 7680 OR video_height >= 4200 THEN '4320p' WHEN video_width >= 3200 OR video_height >= 2100 THEN '4K' WHEN video_width >= 2400 OR video_height >= 1300 THEN '1440p' WHEN video_width >= 1800 OR video_height >= 1000 THEN '1080p' WHEN video_width >= 1200 OR video_height >= 700 THEN '720p' WHEN video_width >= 1000 OR video_height >= 560 THEN '576p' WHEN video_width > 0 AND video_height > 0 THEN '480p' WHEN TRIM(COALESCE(quality_id, '')) <> '' THEN TRIM(quality_id) ELSE TRIM(COALESCE(resolution, '')) END) COLLATE "C",
    id
) INCLUDE (title_id, video_width, video_height, quality_id, resolution)
    WHERE CASE WHEN (POSITION('/.scryer-recycle/' IN file_path) = 0 AND POSITION('/.scry-ur-' IN file_path) = 0 AND POSITION('/.scryer-upgrade-replacement-' IN file_path) = 0) THEN TRUE ELSE FALSE END;

DROP INDEX IF EXISTS idx_media_files_release_group_order;
CREATE INDEX IF NOT EXISTS idx_media_files_release_group_order ON media_files (
    (LOWER(COALESCE(release_group, ''))) COLLATE "C",
    id
) INCLUDE (title_id, release_group)
    WHERE CASE WHEN (POSITION('/.scryer-recycle/' IN file_path) = 0 AND POSITION('/.scry-ur-' IN file_path) = 0 AND POSITION('/.scryer-upgrade-replacement-' IN file_path) = 0) THEN TRUE ELSE FALSE END;

-- The release groups as stored, so a filter's choices are found by stepping
-- from one group to the next instead of reading every file.
CREATE INDEX IF NOT EXISTS idx_media_files_release_group
    ON media_files(release_group, id) INCLUDE (title_id)
    WHERE CASE WHEN (POSITION('/.scryer-recycle/' IN file_path) = 0 AND POSITION('/.scry-ur-' IN file_path) = 0 AND POSITION('/.scryer-upgrade-replacement-' IN file_path) = 0) THEN TRUE ELSE FALSE END;
