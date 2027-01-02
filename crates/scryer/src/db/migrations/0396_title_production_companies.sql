-- A library movie's production companies from SMG, in TMDB's order. Metadata
-- hydration replaces a title's rows as a set, an empty set included, and a
-- rematch clears them. Rows go with their title. Poster overlays read them to
-- tell which streaming service made a movie.
CREATE TABLE title_production_companies (
    title_id TEXT NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    sort_index INTEGER NOT NULL,
    name TEXT NOT NULL,
    PRIMARY KEY (title_id, sort_index)
);
