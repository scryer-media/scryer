-- A season's poster as the metadata gateway gives it. Catalog-only: no
-- rewrite, no backfill; a season gets its poster at its next refresh.
ALTER TABLE collections ADD COLUMN poster_url TEXT;
