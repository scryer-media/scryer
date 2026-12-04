-- The built-in countdown style drawn when no countdown template is chosen.
-- Unknown values read back as the default corner ribbon.
ALTER TABLE poster_overlay_settings
    ADD COLUMN countdown_style TEXT NOT NULL DEFAULT 'corner_ribbon';
