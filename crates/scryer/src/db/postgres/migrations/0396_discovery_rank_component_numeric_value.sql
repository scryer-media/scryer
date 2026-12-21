-- A discovery rank component's value is a number from SMG; keep it as one.
-- Rows already written keep their text in component_value and are read
-- through it until discovery history pruning removes them. Adding a
-- nullable column without a default rewrites no rows.
ALTER TABLE discovery_item_rank_components ADD COLUMN component_numeric_value DOUBLE PRECISION;
