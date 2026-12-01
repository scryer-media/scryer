-- A title can keep files under more than one quality profile. Its main
-- quality profile is resolved as before and is filed under the empty key ''.
-- A library can add further quality profiles, each under its own stable
-- non-empty key, and a title can switch one off or swap the quality profile
-- behind it. Both tables are configuration: their rows go with their library
-- or title (ON DELETE CASCADE) and nothing else prunes them.
--
-- quality_profile_id has no foreign key: saving a quality profile scope
-- deletes and rewrites its rows, which a key would either refuse or cascade.
CREATE TABLE library_quality_profile_slots (
    library_id text NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    profile_slot text NOT NULL CHECK (profile_slot <> ''),
    quality_profile_id text NOT NULL,
    position bigint NOT NULL,
    placement text NOT NULL DEFAULT 'same_folder'
        CHECK (placement IN ('same_folder', 'second_root')),
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    PRIMARY KEY (library_id, profile_slot)
);

-- A library adds each quality profile at most once.
CREATE UNIQUE INDEX idx_library_quality_profile_slots_profile
    ON library_quality_profile_slots (library_id, quality_profile_id);

-- A title's own choice for one of its library's added quality profiles:
-- switched off, or filled by another quality profile. No row means the
-- library's choice stands.
CREATE TABLE title_quality_profile_slots (
    title_id text NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    profile_slot text NOT NULL CHECK (profile_slot <> ''),
    enabled boolean NOT NULL DEFAULT true,
    quality_profile_id text,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    PRIMARY KEY (title_id, profile_slot)
);

-- Every existing file, link and scope row belongs to the main quality
-- profile. The episode link carries its file's key so one primary per episode
-- can be one primary per episode and quality profile.
ALTER TABLE media_files ADD COLUMN profile_slot text NOT NULL DEFAULT '';
ALTER TABLE file_episode_map ADD COLUMN profile_slot text NOT NULL DEFAULT '';
DROP INDEX idx_file_episode_map_one_primary_per_episode;
CREATE UNIQUE INDEX idx_file_episode_map_one_primary_per_episode
    ON file_episode_map (episode_id, profile_slot)
    WHERE role = 'primary';

ALTER TABLE pending_releases ADD COLUMN profile_slot text NOT NULL DEFAULT '';
DROP INDEX idx_pending_releases_active_release_identity;
CREATE UNIQUE INDEX idx_pending_releases_active_release_identity
    ON pending_releases (release_identity, profile_slot)
    WHERE status IN ('waiting', 'standby', 'processing', 'needs_review');

ALTER TABLE download_submissions ADD COLUMN profile_slot text NOT NULL DEFAULT '';
ALTER TABLE release_decisions ADD COLUMN profile_slot text NOT NULL DEFAULT '';

-- One scope row per quality profile. The unique keys lead with the same
-- columns as before, so the reads they served are served the same way.
ALTER TABLE wanted_items ADD COLUMN profile_slot text NOT NULL DEFAULT '';
ALTER TABLE wanted_items DROP CONSTRAINT wanted_items_title_episode_key;
ALTER TABLE wanted_items
    ADD CONSTRAINT wanted_items_title_episode_key UNIQUE (title_id, episode_id, profile_slot);
DROP INDEX idx_wanted_items_series_movie_link;
CREATE UNIQUE INDEX idx_wanted_items_series_movie_link
    ON wanted_items (series_movie_link_id, profile_slot)
    WHERE series_movie_link_id IS NOT NULL;
DROP INDEX idx_wanted_items_movie_unique;
CREATE UNIQUE INDEX idx_wanted_items_movie_unique
    ON wanted_items (title_id, profile_slot)
    WHERE episode_id IS NULL
      AND collection_id IS NULL
      AND series_movie_link_id IS NULL;
DROP INDEX idx_wanted_items_collection_id;
CREATE UNIQUE INDEX idx_wanted_items_collection_id
    ON wanted_items (collection_id, profile_slot)
    WHERE collection_id IS NOT NULL AND episode_id IS NULL;
