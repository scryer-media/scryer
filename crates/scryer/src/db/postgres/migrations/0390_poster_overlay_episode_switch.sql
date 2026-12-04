-- Every episode with a file carries an overlay of its own. Offered only for
-- series and anime libraries, and separate from the poster switch.
ALTER TABLE poster_overlay_libraries
    ADD COLUMN episodes_enabled boolean NOT NULL DEFAULT false;
