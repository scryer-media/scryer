-- A name's lookup form with everything but its letters and digits taken
-- out, so two names that differ only in spacing or punctuation
-- (`Ember Second Light`, `EmberSecond Light`) share one indexed key. The
-- projection is rebuilt on the next start, which fills it for every row.
ALTER TABLE title_search_terms ADD COLUMN compact_term TEXT NOT NULL DEFAULT '';

CREATE INDEX idx_title_search_terms_kind_compact
    ON title_search_terms(term_kind, compact_term);

-- true on a name the projection derived for the title (a scene name or a
-- written form), false on a name the title holds itself. Whether another
-- title holds a name is judged against held names only.
ALTER TABLE title_search_terms ADD COLUMN derived BOOLEAN NOT NULL DEFAULT false;
