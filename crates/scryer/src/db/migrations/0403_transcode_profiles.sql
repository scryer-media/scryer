-- Saved transcode profiles: how a file is converted, at one of three levels
-- of detail. The video and audio settings are JSON, and NULL means that part of
-- the file is copied unchanged. `revision` rises when what the profile
-- produces changes, so a produced file records the revision it was made with.
CREATE TABLE transcode_profiles (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    encoder TEXT NOT NULL,
    level TEXT NOT NULL,
    video_json TEXT,
    audio_json TEXT,
    revision INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_transcode_profiles_name ON transcode_profiles(LOWER(name));

-- A quality profile's choice of transcode profile, and whether the original
-- is to be kept or deleted after a conversion. One row per quality profile, and
-- the quality profile store removes the row when its quality profile goes.
CREATE TABLE quality_profile_transcoding (
    quality_profile_id TEXT PRIMARY KEY NOT NULL,
    transcode_profile_id TEXT NOT NULL REFERENCES transcode_profiles(id),
    original TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_quality_profile_transcoding_profile
    ON quality_profile_transcoding(transcode_profile_id);
