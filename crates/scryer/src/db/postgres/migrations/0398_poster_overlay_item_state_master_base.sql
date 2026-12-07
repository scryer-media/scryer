-- An episode title card drawn on Scryer's own episode master instead of on
-- an image captured from the server. Such a row keeps no captured file:
-- restoring it uploads the plain master. While it records an upload on a
-- connection whose push switch is on, housekeeping keeps that master.
ALTER TABLE poster_overlay_item_state ADD COLUMN master_base boolean NOT NULL DEFAULT false;

-- The rows of one episode, for the housekeeping check above.
CREATE INDEX idx_poster_overlay_item_state_entity ON poster_overlay_item_state(entity_id);

-- Titles with an episode overlay drawn, in title order, so a pass finds the
-- titles whose episode overlays may be pushed.
CREATE INDEX idx_poster_overlay_episode_masters_title_rendered
    ON poster_overlay_episode_masters(title_id)
    WHERE render_output_digest IS NOT NULL;
