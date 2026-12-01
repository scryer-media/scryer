-- Deleting a quality profile is refused while a title fills an added quality
-- profile with it. That check reads the distinct quality profiles titles
-- choose, which this index serves without reading every title's row.
CREATE INDEX idx_title_quality_profile_slots_profile
    ON title_quality_profile_slots (quality_profile_id)
    WHERE quality_profile_id IS NOT NULL;
