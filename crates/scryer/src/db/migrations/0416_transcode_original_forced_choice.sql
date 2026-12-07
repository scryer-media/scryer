-- Keep or delete the original is a forced operator choice with no default.
-- A saved "keep" may have come from the former default rather than a choice,
-- so it becomes "unchosen": the original is kept and the quality profile is
-- shown as needing a choice. "delete" was never a default and stays.
UPDATE quality_profile_transcoding
SET original = 'unchosen'
WHERE original = 'keep';
