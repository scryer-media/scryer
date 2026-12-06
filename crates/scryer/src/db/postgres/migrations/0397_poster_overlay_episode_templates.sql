-- What a template is drawn on: `poster` for a portrait title poster,
-- `episode` for a landscape episode image. Every template saved before is
-- a poster template.
ALTER TABLE poster_overlay_templates
    ADD COLUMN shape text NOT NULL DEFAULT 'poster' CHECK (shape IN ('poster', 'episode'));

-- The episode template a library draws on its episode images. NULL selects
-- the built-in one, as it does once the chosen template is deleted.
ALTER TABLE poster_overlay_libraries
    ADD COLUMN episode_template_id text REFERENCES poster_overlay_templates(id) ON DELETE SET NULL;
