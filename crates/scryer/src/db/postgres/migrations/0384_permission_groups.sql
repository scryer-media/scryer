-- Groups of users that share permissions. A member holds everything its
-- groups grant on top of the permissions stored on the account itself.
-- `name_key` is the name folded for comparison, so two groups cannot have
-- names that differ only in case. `all_libraries_permission_mask` applies to
-- every library, including libraries created later.
CREATE TABLE permission_groups (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    name_key text NOT NULL UNIQUE,
    description text NOT NULL DEFAULT '',
    app_permission_mask bigint NOT NULL DEFAULT 0,
    all_libraries_permission_mask bigint NOT NULL DEFAULT 0,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);

-- What a group grants on one chosen library.
CREATE TABLE permission_group_library_masks (
    group_id text NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    library_id text NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    permission_mask bigint NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    PRIMARY KEY (group_id, library_id)
);

-- Removing a library removes its group rows.
CREATE INDEX idx_permission_group_library_masks_library
    ON permission_group_library_masks(library_id);

-- Who belongs to a group, and why. `source_kind` is 'manual' for a
-- membership set by hand, with an empty `source_id`, or 'oidc' for one a
-- sign-in provider set, with the provider's id. One user can hold the same
-- membership from more than one source; removing one leaves the others.
CREATE TABLE permission_group_members (
    group_id text NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    user_id text NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    source_kind text NOT NULL CHECK (source_kind IN ('manual', 'oidc')),
    source_id text NOT NULL DEFAULT '',
    created_at timestamp with time zone NOT NULL,
    PRIMARY KEY (group_id, user_id, source_kind, source_id)
);

-- Reads a user's groups when their permissions are loaded.
CREATE INDEX idx_permission_group_members_user
    ON permission_group_members(user_id);
