-- Where a title's Library numbering lays each episode out, beside the official
-- season_number and episode_number. NULL on every column means the episode is
-- laid out under its official numbers, which is every episode of a title left
-- on the default. Hydration writes them for a title set to a non-official
-- layout; the ordinary episode writes never touch them.
ALTER TABLE episodes ADD COLUMN layout_season_number bigint;
ALTER TABLE episodes ADD COLUMN layout_episode_number bigint;
ALTER TABLE episodes ADD COLUMN layout_season_name text;

-- The layout season each community entry of a title was given the first time
-- it was laid out, keyed by the entry's AniDB id (else AniList, else MAL) as
-- `anidb:<id>`. The id columns hold every id the entry has carried, so the
-- row still matches an entry that later gains or loses one. Later hydrations
-- reuse the number, so an upstream renumbering never moves a season this
-- instance already laid out. `numbering` names the
-- layout the row belongs to. Rows go with their title, and a rematch clears
-- them.
CREATE TABLE title_library_layout_assignments (
    title_id text NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    numbering text NOT NULL,
    entry_key text NOT NULL,
    season_number bigint NOT NULL,
    anidb_id bigint,
    anilist_id bigint,
    mal_id bigint,
    created_at timestamp with time zone NOT NULL,
    PRIMARY KEY (title_id, numbering, entry_key)
);

-- One entry per layout season: a second entry offered a number another entry
-- already holds is left unnumbered rather than merged into that season.
CREATE UNIQUE INDEX title_library_layout_assignments_season
    ON title_library_layout_assignments (title_id, numbering, season_number);
