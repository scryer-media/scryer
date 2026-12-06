-- Whether the copy last pushed for an item carries a lifecycle countdown,
-- which the day's rollover redraws, as a fact of its own. Rows already
-- written carry it in their change key, after a `+`.
ALTER TABLE poster_overlay_push_state ADD COLUMN pushed_countdown boolean NOT NULL DEFAULT false;

UPDATE poster_overlay_push_state SET pushed_countdown = true WHERE pushed_input_hash LIKE '%+%';

-- Pages through the titles whose pushed copy shows a countdown, in title
-- order.
DROP INDEX idx_poster_overlay_push_state_countdown;
CREATE INDEX idx_poster_overlay_push_state_countdown
    ON poster_overlay_push_state(pushed_countdown, title_id);

-- Title poster pushes keep no poster from the server.
ALTER TABLE poster_overlay_push_state DROP COLUMN original_tag;
ALTER TABLE poster_overlay_push_state DROP COLUMN original_digest;
ALTER TABLE poster_overlay_push_state DROP COLUMN captured_at;

-- Which logo a collection poster draws: the provider's, the image uploaded
-- for the list, or none. One value in place of the provider-logo switch and
-- the source that overrode it.
ALTER TABLE plex_collection_lists
    ADD COLUMN poster_logo_choice text NOT NULL DEFAULT 'provider'
        CHECK (poster_logo_choice IN ('provider', 'custom', 'none'));

UPDATE plex_collection_lists
   SET poster_logo_choice = CASE
           WHEN poster_logo_source = 'custom' THEN 'custom'
           WHEN poster_logo THEN 'provider'
           ELSE 'none'
       END;

ALTER TABLE plex_collection_lists DROP COLUMN poster_logo;
ALTER TABLE plex_collection_lists DROP COLUMN poster_logo_source;
