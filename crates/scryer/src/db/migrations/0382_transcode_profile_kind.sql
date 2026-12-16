-- A transcode profile's kind: encode, or remux (a Blu-ray disc's title
-- copied into one Matroska file). Only an Encode profile has a level, and an
-- Expert one keeps its own ffmpeg arguments in expert_json. A profile that
-- copied both the video and the audio becomes a Remux profile, and every other
-- one is an Encode profile.
--
-- SQLite cannot drop NOT NULL from a column, so the table is rebuilt. The
-- quality profiles' choices reference it, so they are copied aside, dropped
-- before it and restored after, which gives the same result whether or not
-- foreign-key enforcement is on.
CREATE TABLE quality_profile_transcoding_0382_backup (
    quality_profile_id TEXT PRIMARY KEY NOT NULL,
    transcode_profile_id TEXT NOT NULL,
    original TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT INTO quality_profile_transcoding_0382_backup (
    quality_profile_id, transcode_profile_id, original, updated_at
)
SELECT quality_profile_id, transcode_profile_id, original, updated_at
  FROM quality_profile_transcoding;

DROP TABLE quality_profile_transcoding;

CREATE TABLE transcode_profiles_0382 (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    encoder TEXT NOT NULL,
    level TEXT,
    video_json TEXT,
    audio_json TEXT,
    expert_json TEXT,
    revision INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT INTO transcode_profiles_0382 (
    id, name, kind, encoder, level, video_json, audio_json, expert_json, revision,
    created_at, updated_at
)
SELECT id, name, kind, encoder, CASE WHEN kind = 'remux' THEN NULL ELSE level END,
       video_json, audio_json, NULL, revision, created_at, updated_at
  FROM (
    SELECT transcode_profiles.*,
           CASE WHEN video_json IS NULL AND audio_json IS NULL
                THEN 'remux' ELSE 'encode' END AS kind
      FROM transcode_profiles
  );

DROP TABLE transcode_profiles;

ALTER TABLE transcode_profiles_0382 RENAME TO transcode_profiles;

CREATE UNIQUE INDEX idx_transcode_profiles_name ON transcode_profiles(LOWER(name));

CREATE TABLE quality_profile_transcoding (
    quality_profile_id TEXT PRIMARY KEY NOT NULL,
    transcode_profile_id TEXT NOT NULL REFERENCES transcode_profiles(id),
    original TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_quality_profile_transcoding_profile
    ON quality_profile_transcoding(transcode_profile_id);

INSERT INTO quality_profile_transcoding (
    quality_profile_id, transcode_profile_id, original, updated_at
)
SELECT quality_profile_id, transcode_profile_id, original, updated_at
  FROM quality_profile_transcoding_0382_backup;

DROP TABLE quality_profile_transcoding_0382_backup;
