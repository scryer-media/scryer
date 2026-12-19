-- Check the timing of downloaded subtitles by default.
--
-- A subtitle that scores above `subtitles.sync_threshold_*` is not checked.
-- The old defaults, 90 for series and 70 for movies, were also the default
-- minimum scores, so nothing good enough to download was ever checked. The new
-- defaults, 99 and 98, leave out only a subtitle whose score equals a match by
-- file hash.
--
-- Saving the subtitle settings page stores every value on it, so instances
-- hold the old defaults as values of their own. Those are moved along with the
-- default where they left nothing to check: the stored threshold is the old
-- default and the minimum score is at least as high. Any other threshold is
-- kept.

UPDATE settings_values
   SET value_json = '99'
 WHERE settings_values.value_json::text = '90'
   AND setting_definition_id IN (
       SELECT id FROM settings_definitions
        WHERE key_name = 'subtitles.sync_threshold_series'
   )
   AND NOT EXISTS (
       SELECT 1
         FROM settings_values AS minimum
         JOIN settings_definitions AS definition
           ON definition.id = minimum.setting_definition_id
        WHERE definition.key_name = 'subtitles.minimum_score_series'
          AND CASE WHEN jsonb_typeof(minimum.value_json) = 'number'
                     THEN (minimum.value_json #>> '{}')::numeric ELSE 90 END < 90
   );

UPDATE settings_values
   SET value_json = '98'
 WHERE settings_values.value_json::text = '70'
   AND setting_definition_id IN (
       SELECT id FROM settings_definitions
        WHERE key_name = 'subtitles.sync_threshold_movie'
   )
   AND NOT EXISTS (
       SELECT 1
         FROM settings_values AS minimum
         JOIN settings_definitions AS definition
           ON definition.id = minimum.setting_definition_id
        WHERE definition.key_name = 'subtitles.minimum_score_movie'
          AND CASE WHEN jsonb_typeof(minimum.value_json) = 'number'
                     THEN (minimum.value_json #>> '{}')::numeric ELSE 70 END < 70
   );
