-- Facets an operator narrowed an installed rule pack's rule to. Null means the
-- rule applies to every facet it declares.
ALTER TABLE rule_sets ADD COLUMN facet_scope TEXT;
