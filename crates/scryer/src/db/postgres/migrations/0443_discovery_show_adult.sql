-- Discovery leaves out adult titles unless the viewer asks for them.
ALTER TABLE user_ui_settings ADD COLUMN discovery_show_adult boolean NOT NULL DEFAULT FALSE;
