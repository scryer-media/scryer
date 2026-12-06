-- A media file produced from another file (an encode) keeps the facts of the
-- file it was made from, as that file's row held them, so the upgrade cycle
-- judges it by its source. One row per produced file, keyed by the file; the
-- row goes when its media file row goes.
--
-- `kind` is 'transcode' for an encode Scryer ran and 'external_encode' for a
-- file a scan found replaced in place by something else. The transcode
-- columns (profile, executor, encoder, times) are NULL for an external encode.
CREATE TABLE media_file_sources (
    media_file_id text PRIMARY KEY NOT NULL REFERENCES media_files(id) ON DELETE CASCADE,
    kind text NOT NULL,
    -- The source file as it was: where it lived, its size, the size its
    -- release announced, and its analysed facts.
    file_path text NOT NULL,
    original_file_path text,
    size_bytes bigint NOT NULL,
    announced_size_bytes bigint,
    scan_status text NOT NULL,
    -- zstd-compressed, as media_file_analyses stores it; NULL when the source
    -- had no published analysis.
    analysis bytea,
    -- The analysed picture size, beside the blob so ranking queries read it.
    video_width integer,
    video_height integer,
    -- Its content hashes, when it had them.
    full_blake3 text,
    move_crc text,
    move_crc_algorithm text,
    hash_computed_at timestamptz,
    full_hash_mark text,
    -- Its release identity.
    quality_id text,
    resolution text,
    scene_name text,
    release_group text,
    source_type text,
    video_codec_parsed text,
    audio_codec_parsed text,
    audio_channels_parsed text,
    edition text,
    grabbed_release_title text,
    grabbed_at timestamptz,
    indexer_source text,
    release_hash text,
    release_listing_json text,
    arr_file_evidence text,
    acquisition_score bigint,
    -- How the file was produced.
    transcode_profile_id text,
    transcode_profile_revision bigint,
    executor text,
    encoder_name text,
    encoder_version text,
    started_at timestamptz,
    finished_at timestamptz,
    recorded_at timestamptz NOT NULL
);
