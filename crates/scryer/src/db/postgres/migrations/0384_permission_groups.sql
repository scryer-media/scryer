-- Groups of users that share permissions. A member holds everything its
-- groups grant on top of the permissions stored on the account itself.
-- `name_key` is the name folded for comparison, so two groups cannot have
-- names that differ only in case.
CREATE TABLE permission_groups (
    id text PRIMARY KEY NOT NULL,
    name text NOT NULL,
    name_key text NOT NULL UNIQUE,
    description text NOT NULL DEFAULT '',
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);

-- The permissions one user, one group or one limited API key holds.
-- Exactly one owner column is set; deleting the owner deletes its set. An
-- owner with no set holds nothing. `all_libraries_permission_mask` applies to every library,
-- including libraries created later.
CREATE TABLE permission_sets (
    id text PRIMARY KEY NOT NULL,
    user_id text UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    group_id text UNIQUE REFERENCES permission_groups(id) ON DELETE CASCADE,
    api_key_id text UNIQUE REFERENCES api_keys(id) ON DELETE CASCADE,
    app_permission_mask bigint NOT NULL DEFAULT 0,
    all_libraries_permission_mask bigint NOT NULL DEFAULT 0,
    updated_at timestamp with time zone NOT NULL,
    CHECK (num_nonnulls(user_id, group_id, api_key_id) = 1)
);

-- What a set holds on one chosen library.
CREATE TABLE permission_set_libraries (
    set_id text NOT NULL REFERENCES permission_sets(id) ON DELETE CASCADE,
    library_id text NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
    permission_mask bigint NOT NULL,
    PRIMARY KEY (set_id, library_id)
);

-- Removing a library removes its rows.
CREATE INDEX idx_permission_set_libraries_library
    ON permission_set_libraries(library_id);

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

-- Every user with an app mask or a library row gets a set holding exactly
-- those permissions. Users had no all-libraries permissions; an
-- administrator's access to libraries without a row still comes from
-- Manage Permissions.
INSERT INTO permission_sets (id, user_id, app_permission_mask, all_libraries_permission_mask, updated_at)
SELECT md5(random()::text || clock_timestamp()::text || owners.user_id),
       owners.user_id,
       COALESCE((SELECT a.permission_mask FROM user_app_permission_masks a WHERE a.user_id = owners.user_id), 0),
       0,
       COALESCE(
           (SELECT a.updated_at FROM user_app_permission_masks a WHERE a.user_id = owners.user_id),
           (SELECT MAX(l.updated_at) FROM user_library_permission_masks l WHERE l.user_id = owners.user_id),
           now()
       )
  FROM (
        SELECT user_id FROM user_app_permission_masks
        UNION
        SELECT user_id FROM user_library_permission_masks
       ) owners
  JOIN users u ON u.id = owners.user_id;

INSERT INTO permission_set_libraries (set_id, library_id, permission_mask)
SELECT s.id, l.library_id, l.permission_mask
  FROM user_library_permission_masks l
  JOIN permission_sets s ON s.user_id = l.user_id
  JOIN libraries lib ON lib.id = l.library_id;

DROP TABLE user_library_permission_masks;
DROP TABLE user_app_permission_masks;
