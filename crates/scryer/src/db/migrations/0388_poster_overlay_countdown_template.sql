-- The template drawn as the lifecycle deletion countdown. NULL draws the
-- built-in one, as it does once the chosen template is deleted.
ALTER TABLE poster_overlay_settings
    ADD COLUMN countdown_template_id TEXT REFERENCES poster_overlay_templates(id) ON DELETE SET NULL;
