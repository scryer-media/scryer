-- A transcode profile's kind: encode, or remux (a Blu-ray disc's title
-- copied into one Matroska file). Only an Encode profile has a level, and an
-- Expert one keeps its own ffmpeg arguments in expert_json. A profile that
-- copied both the video and the audio becomes a Remux profile, and every other
-- one is an Encode profile.
ALTER TABLE transcode_profiles ADD COLUMN kind text NOT NULL DEFAULT 'encode';
ALTER TABLE transcode_profiles ALTER COLUMN kind DROP DEFAULT;
ALTER TABLE transcode_profiles ALTER COLUMN level DROP NOT NULL;
UPDATE transcode_profiles
   SET kind = 'remux', level = NULL
 WHERE video_json IS NULL AND audio_json IS NULL;
ALTER TABLE transcode_profiles ADD COLUMN expert_json text;
