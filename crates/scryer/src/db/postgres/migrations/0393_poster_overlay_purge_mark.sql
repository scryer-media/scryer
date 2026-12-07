-- A title's poster master and rendered copies may go at the next
-- housekeeping run: set when its library's overlays are turned off or
-- reverted, or when the row is first written while they are off; cleared
-- when they are turned back on, which keeps the files for reuse.
-- Housekeeping removes a marked row and its files once nothing needs the
-- master any more: no countdown is pushed from it and no media server still
-- waits for it to be put back.
ALTER TABLE poster_overlay_state ADD COLUMN purge_marked_at timestamptz;

-- Pages through the marked rows only.
CREATE INDEX idx_poster_overlay_state_purge_marked
    ON poster_overlay_state(title_id)
    WHERE purge_marked_at IS NOT NULL;
