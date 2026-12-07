-- A media file produced from another file (an encode) keeps the facts of the
-- file it was made from, as that file's row held them, so the upgrade cycle
-- judges it by its source. One row per produced file, keyed by the file; the
-- row goes when its media file row goes.
--
-- `kind` is 'transcode' for an encode Scryer ran and 'external_encode' for a
-- file a scan found replaced in place by something else. The transcode
-- columns (profile, executor, encoder, times) are NULL for an external encode.
CREATE TABLE media_file_sources (
    media_file_id TEXT PRIMARY KEY NOT NULL REFERENCES media_files(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    -- The source file as it was: where it lived, its size, the size its
    -- release announced, and its analysed facts.
    file_path TEXT NOT NULL,
    original_file_path TEXT,
    size_bytes INTEGER NOT NULL,
    announced_size_bytes INTEGER,
    scan_status TEXT NOT NULL,
    -- zstd-compressed, as media_file_analyses stores it; NULL when the source
    -- had no published analysis.
    analysis BLOB,
    -- The analysed picture size, beside the blob so ranking queries read it.
    video_width INTEGER,
    video_height INTEGER,
    -- Its content hashes, when it had them.
    full_blake3 TEXT,
    move_crc TEXT,
    move_crc_algorithm TEXT,
    hash_computed_at TEXT,
    full_hash_mark TEXT,
    -- Its release identity.
    quality_id TEXT,
    resolution TEXT,
    scene_name TEXT,
    release_group TEXT,
    source_type TEXT,
    video_codec_parsed TEXT,
    audio_codec_parsed TEXT,
    audio_channels_parsed TEXT,
    edition TEXT,
    grabbed_release_title TEXT,
    grabbed_at TEXT,
    indexer_source TEXT,
    release_hash TEXT,
    release_listing_json TEXT,
    arr_file_evidence TEXT,
    acquisition_score INTEGER,
    -- How the file was produced.
    transcode_profile_id TEXT,
    transcode_profile_revision INTEGER,
    executor TEXT,
    encoder_name TEXT,
    encoder_version TEXT,
    started_at TEXT,
    finished_at TEXT,
    recorded_at TEXT NOT NULL
);
