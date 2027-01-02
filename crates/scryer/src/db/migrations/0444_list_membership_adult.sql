-- The metadata gateway's adult answer for the title a list entry names. NULL means
-- it is not known yet; the list's next sync asks.
ALTER TABLE list_memberships ADD COLUMN is_adult INTEGER;
