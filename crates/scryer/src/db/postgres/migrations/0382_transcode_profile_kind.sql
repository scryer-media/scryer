-- A transcode profile's kind: encode, or remux (a Blu-ray disc's title
-- copied into one Matroska file). Only an Encode profile has a level, and an
-- Expert one keeps its own ffmpeg arguments in expert_json.
ALTER TABLE transcode_profiles ADD COLUMN kind text NOT NULL DEFAULT 'encode';
ALTER TABLE transcode_profiles ALTER COLUMN kind DROP DEFAULT;
ALTER TABLE transcode_profiles ALTER COLUMN level DROP NOT NULL;
ALTER TABLE transcode_profiles ADD COLUMN expert_json text;
