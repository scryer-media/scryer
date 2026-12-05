-- Reference data fetched from the metadata gateway as one bundle: scene
-- numbering per TVDB series, the known release-group list and the names that
-- mean one season of a series. Every table is
-- replaced whole when a bundle with a new hash arrives, so none of them grows
-- beyond one bundle; an unchanged hash writes nothing.

-- The bundle these tables were filled from. No row means none was applied.
CREATE TABLE reference_bundle_state (
    id TEXT PRIMARY KEY NOT NULL CHECK (id = 'current'),
    blake3 TEXT NOT NULL,
    format INTEGER NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE scene_numbering_shows (
    tvdb_id BIGINT PRIMARY KEY NOT NULL,
    follows_tvdb BOOLEAN NOT NULL
);

-- TVDB episodes tvdb_episode_start..tvdb_episode_end of tvdb_season are scene
-- episodes scene_episode_start.. of scene_season, in step; the scene absolute
-- number, when the scene uses one, steps from scene_absolute_start.
CREATE TABLE scene_numbering_ranges (
    tvdb_id BIGINT NOT NULL,
    tvdb_season INTEGER NOT NULL,
    tvdb_episode_start INTEGER NOT NULL,
    tvdb_episode_end INTEGER NOT NULL,
    scene_season INTEGER NOT NULL,
    scene_episode_start INTEGER NOT NULL,
    scene_absolute_start INTEGER,
    PRIMARY KEY (tvdb_id, tvdb_season, tvdb_episode_start)
);

-- Names releases use for a series. scene_season NULL means every season.
CREATE TABLE scene_numbering_names (
    tvdb_id BIGINT NOT NULL,
    ordinal INTEGER NOT NULL,
    name TEXT NOT NULL,
    scene_season INTEGER,
    PRIMARY KEY (tvdb_id, ordinal)
);

CREATE TABLE known_release_groups (
    group_key TEXT PRIMARY KEY NOT NULL,
    display TEXT NOT NULL,
    tier TEXT NOT NULL,
    place TEXT NOT NULL,
    names BIGINT NOT NULL,
    word_risk DOUBLE PRECISION,
    joint BOOLEAN NOT NULL
);

-- Names that mean one TVDB season of a series, such as a sequel's own title.
CREATE TABLE season_names (
    tvdb_id BIGINT NOT NULL,
    name TEXT NOT NULL,
    season INTEGER NOT NULL,
    PRIMARY KEY (tvdb_id, name)
);
