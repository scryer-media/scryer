-- Groups of users that share permissions. A member holds everything its
-- groups grant on top of the permissions stored on the account itself.
-- `name_key` is the name folded for comparison, so two groups cannot have
-- names that differ only in case. `all_libraries_permission_mask` applies to
-- every library, including libraries created later.
CREATE TABLE permission_groups (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    name_key TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT '',
    app_permission_mask INTEGER NOT NULL DEFAULT 0,
    all_libraries_permission_mask INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- What a group grants on one chosen library.
CREATE TABLE permission_group_library_masks (
    group_id TEXT NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    library_id TEXT NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    permission_mask INTEGER NOT NULL,
    updated_at TEXT NOT NULL,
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
    group_id TEXT NOT NULL REFERENCES permission_groups(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    source_kind TEXT NOT NULL CHECK (source_kind IN ('manual', 'oidc')),
    source_id TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    PRIMARY KEY (group_id, user_id, source_kind, source_id)
);

-- Reads a user's groups when their permissions are loaded.
CREATE INDEX idx_permission_group_members_user
    ON permission_group_members(user_id);
