-- Profile matches ignore case, as they did on the tag value.
CREATE INDEX idx_titles_quality_profile_id ON titles(LOWER(quality_profile_id));
