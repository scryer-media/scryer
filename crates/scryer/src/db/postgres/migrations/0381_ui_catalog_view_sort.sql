-- The order a user sorts a catalog in is remembered with the catalog's view
-- mode, per device class and facet. NULL means no sort was saved and the web
-- uses its default.
ALTER TABLE user_ui_catalog_views ADD COLUMN sort_key text;
ALTER TABLE user_ui_catalog_views ADD COLUMN sort_direction text;
