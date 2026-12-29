//! Permission sets, groups, their members, and the guarded write every
//! access change runs through.

use std::collections::{BTreeSet, HashMap};

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::identity::refusal;
use scryer_application::{
    AccessChange, AccessChangeOutcome, AccessGuard, AccessRepository, AdminCensus, AppError,
    AppResult, GrantScope, GrantedSets, GroupDraft, GroupListEntry, GroupListParts, GroupMember,
    GroupMemberPage, GroupPage, MemberListParts, RegroupedMembers, UserGroupMembership,
    UserPermissionSets,
};
use scryer_domain::{
    AppPermissionMask, GroupMembershipSource, Id, LibraryPermissionMask, PermissionGroup,
    PermissionSet, UserAccountKind, UserLoginStatus,
};

use super::USER_ID_BATCH;
use super::store::{UserStore, delete_user_tx, update_login_status_tx};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

/// Key of the transaction-scoped Postgres lock that serializes access
/// changes, so two changes cannot both pass the administrator guard against
/// the same starting state. On SQLite the writer gate already does.
const ACCESS_CHANGE_LOCK_KEY: i64 = 0x6163_6365_7373_6368;

fn placeholders(count: usize) -> String {
    vec!["{}"; count].join(", ")
}

fn text_args(ids: &[String]) -> Vec<SqlArg> {
    ids.iter().map(|id| SqlArg::Text(id.clone())).collect()
}

fn app_mask(row: &SqlRow, column: &str) -> AppResult<AppPermissionMask> {
    Ok(AppPermissionMask::from_bits_retain(row.i64(column)? as u64))
}

fn library_mask(row: &SqlRow, column: &str) -> AppResult<LibraryPermissionMask> {
    Ok(LibraryPermissionMask::from_bits_retain(
        row.i64(column)? as u64
    ))
}

fn membership_source(row: &SqlRow) -> AppResult<GroupMembershipSource> {
    let kind = row.text("source_kind")?;
    GroupMembershipSource::from_storage(&kind, &row.text("source_id")?)
        .ok_or_else(|| AppError::Repository(format!("invalid group membership source kind {kind}")))
}

fn distinct_ids(ids: &[String]) -> Vec<String> {
    ids.iter()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Who a permission set belongs to.
#[derive(Clone, Copy)]
pub(crate) enum SetOwner<'a> {
    User(&'a str),
    Group(&'a str),
    ApiKey(&'a str),
}

impl SetOwner<'_> {
    fn column(self) -> &'static str {
        match self {
            Self::User(_) => "user_id",
            Self::Group(_) => "group_id",
            Self::ApiKey(_) => "api_key_id",
        }
    }

    fn id(self) -> String {
        match self {
            Self::User(id) | Self::Group(id) | Self::ApiKey(id) => id.to_string(),
        }
    }
}

/// The sets of these API keys, keyed by key id; a key with no stored set
/// is absent. Two statements per bind-safe chunk of ids.
pub(crate) async fn read_api_key_sets(
    datastore: &StoreDatastore,
    key_ids: &[String],
) -> AppResult<HashMap<String, PermissionSet>> {
    let mut sets: HashMap<String, PermissionSet> = HashMap::new();
    let ids = distinct_ids(key_ids);
    for chunk in ids.chunks(USER_ID_BATCH) {
        let sql = format!(
            "SELECT api_key_id, app_permission_mask, all_libraries_permission_mask
               FROM permission_sets
              WHERE api_key_id IN ({})",
            placeholders(chunk.len())
        );
        for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &text_args(chunk)).await? {
            let set = sets.entry(row.text("api_key_id")?).or_default();
            set.app = app_mask(&row, "app_permission_mask")?;
            set.all_libraries = library_mask(&row, "all_libraries_permission_mask")?;
        }
        let sql = format!(
            "SELECT s.api_key_id, l.library_id, l.permission_mask
               FROM permission_sets s
               JOIN permission_set_libraries l ON l.set_id = s.id
              WHERE s.api_key_id IN ({})",
            placeholders(chunk.len())
        );
        for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &text_args(chunk)).await? {
            sets.entry(row.text("api_key_id")?)
                .or_default()
                .libraries
                .insert(
                    row.text("library_id")?,
                    library_mask(&row, "permission_mask")?,
                );
        }
    }
    Ok(sets)
}

fn mask_arg(bits: u64) -> SqlArg {
    SqlArg::I64(bits as i64)
}

/// The owner's set as stored, or an empty set if it has none.
pub(crate) async fn read_set_tx(
    tx: &mut SqlTx<'_>,
    owner: SetOwner<'_>,
) -> AppResult<PermissionSet> {
    let column = owner.column();
    let mut set = PermissionSet::default();
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!(
            "SELECT app_permission_mask, all_libraries_permission_mask
               FROM permission_sets WHERE {column} = {{}}"
        ),
        &[SqlArg::Text(owner.id())],
    )
    .await?
    else {
        return Ok(set);
    };
    set.app = app_mask(&row, "app_permission_mask")?;
    set.all_libraries = library_mask(&row, "all_libraries_permission_mask")?;
    for row in SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT l.library_id, l.permission_mask
               FROM permission_sets s
               JOIN permission_set_libraries l ON l.set_id = s.id
              WHERE s.{column} = {{}}"
        ),
        &[SqlArg::Text(owner.id())],
    )
    .await?
    {
        set.libraries.insert(
            row.text("library_id")?,
            library_mask(&row, "permission_mask")?,
        );
    }
    Ok(set)
}

/// Replace the owner's whole set with `set`, normalized for storage.
/// Writes nothing, and returns false, when the stored set is already that
/// set, or when a user or key with no set would be given an empty one. A library
/// deleted since the set was chosen is left out, as its deletion removes
/// every row that names it.
pub(crate) async fn write_set_tx(
    tx: &mut SqlTx<'_>,
    owner: SetOwner<'_>,
    set: &PermissionSet,
) -> AppResult<bool> {
    let mut set = set.clone().normalized_for_storage();
    if !set.libraries.is_empty() {
        let chosen: Vec<String> = set.libraries.keys().cloned().collect();
        for gone in missing_ids_tx(tx, "libraries", &chosen).await? {
            set.libraries.remove(&gone);
        }
    }
    let column = owner.column();
    let now = Utc::now();
    let existing = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!("SELECT id FROM permission_sets WHERE {column} = {{}}"),
        &[SqlArg::Text(owner.id())],
    )
    .await?;
    let set_id = match existing {
        Some(row) => {
            let set_id = row.text("id")?;
            if read_set_tx(tx, owner).await? == set {
                return Ok(false);
            }
            tx.execute(
                "UPDATE permission_sets
                    SET app_permission_mask = {}, all_libraries_permission_mask = {}, updated_at = {}
                  WHERE id = {}",
                &[
                    mask_arg(set.app.bits()),
                    mask_arg(set.all_libraries.bits()),
                    SqlArg::Timestamp(now),
                    SqlArg::Text(set_id.clone()),
                ],
            )
            .await?;
            tx.execute(
                "DELETE FROM permission_set_libraries WHERE set_id = {}",
                &[SqlArg::Text(set_id.clone())],
            )
            .await?;
            set_id
        }
        None if !matches!(owner, SetOwner::Group(_)) && set == PermissionSet::default() => {
            return Ok(false);
        }
        None => {
            let set_id = Id::new().0;
            tx.execute(
                &format!(
                    "INSERT INTO permission_sets
                        (id, {column}, app_permission_mask, all_libraries_permission_mask, updated_at)
                     VALUES ({{}}, {{}}, {{}}, {{}}, {{}})"
                ),
                &[
                    SqlArg::Text(set_id.clone()),
                    SqlArg::Text(owner.id()),
                    mask_arg(set.app.bits()),
                    mask_arg(set.all_libraries.bits()),
                    SqlArg::Timestamp(now),
                ],
            )
            .await?;
            set_id
        }
    };
    let rows = set
        .libraries
        .iter()
        .map(|(library_id, mask)| {
            vec![
                SqlArg::Text(set_id.clone()),
                SqlArg::Text(library_id.clone()),
                mask_arg(mask.bits()),
            ]
        })
        .collect();
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO permission_set_libraries (set_id, library_id, permission_mask)",
        3,
        rows,
        "",
    )
    .await?;
    Ok(true)
}

const GROUP_COLUMNS: &str = "g.id, g.name, g.description, g.created_at, g.updated_at, \
     s.app_permission_mask, s.all_libraries_permission_mask";

const GROUP_FROM: &str = "permission_groups g JOIN permission_sets s ON s.group_id = g.id";

fn row_to_group(row: &SqlRow) -> AppResult<PermissionGroup> {
    Ok(PermissionGroup {
        id: row.text("id")?,
        name: row.text("name")?,
        description: row.text("description")?,
        permissions: PermissionSet {
            app: app_mask(row, "app_permission_mask")?,
            all_libraries: library_mask(row, "all_libraries_permission_mask")?,
            libraries: Default::default(),
        },
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

/// Fill in the library rows of `groups`, read by group id.
async fn attach_library_masks(store: &UserStore, groups: &mut [PermissionGroup]) -> AppResult<()> {
    let ids: Vec<String> = groups.iter().map(|group| group.id.clone()).collect();
    let mut masks: HashMap<String, PermissionSet> = HashMap::new();
    for chunk in ids.chunks(USER_ID_BATCH) {
        let sql = format!(
            "SELECT s.group_id, l.library_id, l.permission_mask
               FROM permission_sets s
               JOIN permission_set_libraries l ON l.set_id = s.id
              WHERE s.group_id IN ({})",
            placeholders(chunk.len())
        );
        for row in
            SqlRuntime::fetch_all(store.datastore.read_exec(), &sql, &text_args(chunk)).await?
        {
            masks
                .entry(row.text("group_id")?)
                .or_default()
                .libraries
                .insert(
                    row.text("library_id")?,
                    library_mask(&row, "permission_mask")?,
                );
        }
    }
    for group in groups {
        if let Some(set) = masks.remove(&group.id) {
            group.permissions.libraries = set.libraries;
        }
    }
    Ok(())
}

/// Every user who holds at least one app permission, of their own or from
/// a group.
async fn read_admin_census(exec: SqlExec<'_, '_>) -> AppResult<AdminCensus> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT u.id AS user_id, u.status, u.account_kind, u.password_hash,
                s.app_permission_mask AS app_mask
           FROM users u
           JOIN permission_sets s ON s.user_id = u.id
          WHERE s.app_permission_mask <> 0
         UNION ALL
         SELECT u.id AS user_id, u.status, u.account_kind, u.password_hash,
                s.app_permission_mask AS app_mask
           FROM users u
           JOIN permission_group_members m ON m.user_id = u.id
           JOIN permission_sets s ON s.group_id = m.group_id
          WHERE s.app_permission_mask <> 0",
        &[],
    )
    .await?;
    let mut census = AdminCensus::default();
    for row in rows {
        let status = row.text("status")?;
        let login_enabled = UserLoginStatus::parse_storage(&status)
            .ok_or_else(|| AppError::Repository(format!("invalid user login status {status}")))?
            .is_enabled();
        let account_kind = row.text("account_kind")?;
        let local_credentials = UserAccountKind::parse(&account_kind)
            .ok_or_else(|| AppError::Repository(format!("invalid account kind {account_kind}")))?
            .allows_local_credentials();
        census.add(
            row.text("user_id")?,
            login_enabled,
            local_credentials,
            row.opt_text("password_hash")?,
            app_mask(&row, "app_mask")?,
        );
    }
    Ok(census)
}

async fn require_group_tx(tx: &mut SqlTx<'_>, group_id: &str) -> AppResult<()> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM permission_groups WHERE id = {}",
        &[SqlArg::Text(group_id.to_string())],
    )
    .await?;
    if row.is_none() {
        return Err(AppError::not_found_reason(
            refusal::GroupRefusal::NotFound,
            format!("group {group_id}"),
        ));
    }
    Ok(())
}

/// The ids in `ids` that `table` has no row for.
async fn missing_ids_tx(
    tx: &mut SqlTx<'_>,
    table: &'static str,
    ids: &[String],
) -> AppResult<Vec<String>> {
    let mut found = BTreeSet::new();
    for chunk in ids.chunks(USER_ID_BATCH) {
        let sql = format!(
            "SELECT id FROM {table} WHERE id IN ({})",
            placeholders(chunk.len())
        );
        for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &text_args(chunk)).await? {
            found.insert(row.text("id")?);
        }
    }
    Ok(ids
        .iter()
        .filter(|id| !found.contains(*id))
        .cloned()
        .collect())
}

async fn require_users_tx(tx: &mut SqlTx<'_>, user_ids: &[String]) -> AppResult<()> {
    let missing = missing_ids_tx(tx, "users", user_ids).await?;
    if let Some(user_id) = missing.first() {
        return Err(AppError::not_found_reason(
            refusal::GroupRefusal::MemberNotFound,
            format!("user {user_id}"),
        ));
    }
    Ok(())
}

async fn require_name_free_tx(
    tx: &mut SqlTx<'_>,
    group_id: &str,
    group: &GroupDraft,
) -> AppResult<()> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM permission_groups WHERE name_key = {} AND id <> {}",
        &[
            SqlArg::Text(scryer_application::identity::group_name_key(&group.name)),
            SqlArg::Text(group_id.to_string()),
        ],
    )
    .await?;
    if row.is_some() {
        return Err(AppError::validation_refused(
            refusal::GroupRefusal::NameTaken,
            format!("a group named {} already exists", group.name),
        ));
    }
    let library_ids: Vec<String> = group.permissions.libraries.keys().cloned().collect();
    let missing = missing_ids_tx(tx, "libraries", &library_ids).await?;
    if let Some(library_id) = missing.first() {
        return Err(AppError::not_found_reason(
            refusal::GroupRefusal::LibraryNotFound,
            format!("library {library_id}"),
        ));
    }
    Ok(())
}

async fn group_member_ids_tx(tx: &mut SqlTx<'_>, group_id: &str) -> AppResult<Vec<String>> {
    SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT DISTINCT user_id FROM permission_group_members WHERE group_id = {} ORDER BY user_id",
        &[SqlArg::Text(group_id.to_string())],
    )
    .await?
    .iter()
    .map(|row| row.text("user_id"))
    .collect()
}

async fn insert_manual_memberships_tx(
    tx: &mut SqlTx<'_>,
    pairs: impl Iterator<Item = (String, String)>,
) -> AppResult<()> {
    insert_manual_memberships_counted_tx(tx, pairs).await?;
    Ok(())
}

/// The users holding a membership from this provider, or with `outside`,
/// only those holding one in a group outside that set.
async fn oidc_member_ids_tx(
    tx: &mut SqlTx<'_>,
    provider_id: &str,
    outside: Option<&BTreeSet<String>>,
) -> AppResult<Vec<String>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT user_id, group_id FROM permission_group_members
          WHERE source_kind = {} AND source_id = {}",
        &[
            SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
            SqlArg::Text(provider_id.to_string()),
        ],
    )
    .await?;
    let mut users = BTreeSet::new();
    for row in &rows {
        let group_id = row.text("group_id")?;
        if outside.is_none_or(|kept| !kept.contains(&group_id)) {
            users.insert(row.text("user_id")?);
        }
    }
    Ok(users.into_iter().collect())
}

async fn sync_oidc_memberships_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    provider_id: &str,
    group_ids: Option<&[String]>,
    add_manual_group_ids: &[String],
) -> AppResult<AccessChangeOutcome> {
    require_users_tx(tx, &[user_id.to_string()]).await?;
    let mut changed = false;
    if let Some(group_ids) = group_ids {
        // A group deleted since the mappings were read is skipped.
        let wanted = distinct_ids(group_ids);
        let missing: BTreeSet<String> = missing_ids_tx(tx, "permission_groups", &wanted)
            .await?
            .into_iter()
            .collect();
        let wanted: BTreeSet<String> = wanted
            .into_iter()
            .filter(|id| !missing.contains(id))
            .collect();
        let held: BTreeSet<String> = SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            "SELECT group_id FROM permission_group_members
              WHERE user_id = {} AND source_kind = {} AND source_id = {}",
            &[
                SqlArg::Text(user_id.to_string()),
                SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                SqlArg::Text(provider_id.to_string()),
            ],
        )
        .await?
        .iter()
        .map(|row| row.text("group_id"))
        .collect::<AppResult<_>>()?;
        if held != wanted {
            changed = true;
            tx.execute(
                "DELETE FROM permission_group_members
                  WHERE user_id = {} AND source_kind = {} AND source_id = {}",
                &[
                    SqlArg::Text(user_id.to_string()),
                    SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                    SqlArg::Text(provider_id.to_string()),
                ],
            )
            .await?;
            let now = Utc::now();
            let rows = wanted
                .into_iter()
                .map(|group_id| {
                    vec![
                        SqlArg::Text(group_id),
                        SqlArg::Text(user_id.to_string()),
                        SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                        SqlArg::Text(provider_id.to_string()),
                        SqlArg::Timestamp(now),
                    ]
                })
                .collect();
            SqlRuntime::execute_batch_insert(
                tx,
                "INSERT INTO permission_group_members
                    (group_id, user_id, source_kind, source_id, created_at)",
                5,
                rows,
                "ON CONFLICT DO NOTHING",
            )
            .await?;
        }
    }
    if !add_manual_group_ids.is_empty() {
        let wanted = distinct_ids(add_manual_group_ids);
        let missing: BTreeSet<String> = missing_ids_tx(tx, "permission_groups", &wanted)
            .await?
            .into_iter()
            .collect();
        let inserted = insert_manual_memberships_counted_tx(
            tx,
            wanted
                .into_iter()
                .filter(|id| !missing.contains(id))
                .map(|group_id| (group_id, user_id.to_string())),
        )
        .await?;
        changed |= inserted > 0;
    }
    Ok(user_set_outcome(user_id, changed))
}

async fn set_oidc_group_mappings_tx(
    tx: &mut SqlTx<'_>,
    provider_id: &str,
    mappings: &[scryer_application::identity::oidc::OidcGroupMapping],
) -> AppResult<AccessChangeOutcome> {
    let wanted: BTreeSet<(String, String)> = mappings
        .iter()
        .map(|mapping| (mapping.provider_group.clone(), mapping.group_id.clone()))
        .collect();
    let group_ids: Vec<String> = wanted.iter().map(|(_, group)| group.clone()).collect();
    let group_ids = distinct_ids(&group_ids);
    let missing = missing_ids_tx(tx, "permission_groups", &group_ids).await?;
    if let Some(group_id) = missing.first() {
        return Err(AppError::not_found_reason(
            refusal::GroupRefusal::NotFound,
            format!("group {group_id}"),
        ));
    }
    let current: BTreeSet<(String, String)> = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT provider_group, group_id FROM oidc_group_mappings WHERE provider_id = {}",
        &[SqlArg::Text(provider_id.to_string())],
    )
    .await?
    .iter()
    .map(|row| Ok((row.text("provider_group")?, row.text("group_id")?)))
    .collect::<AppResult<_>>()?;
    if current == wanted {
        return Ok(AccessChangeOutcome::default());
    }
    tx.execute(
        "DELETE FROM oidc_group_mappings WHERE provider_id = {}",
        &[SqlArg::Text(provider_id.to_string())],
    )
    .await?;
    let now = Utc::now();
    let rows = wanted
        .iter()
        .map(|(provider_group, group_id)| {
            vec![
                SqlArg::Text(provider_id.to_string()),
                SqlArg::Text(provider_group.clone()),
                SqlArg::Text(group_id.clone()),
                SqlArg::Timestamp(now),
            ]
        })
        .collect();
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO oidc_group_mappings (provider_id, provider_group, group_id, created_at)",
        4,
        rows,
        "ON CONFLICT DO NOTHING",
    )
    .await?;
    let kept: BTreeSet<String> = group_ids.into_iter().collect();
    let affected_user_ids = oidc_member_ids_tx(tx, provider_id, Some(&kept)).await?;
    if !affected_user_ids.is_empty() {
        let held = SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            "SELECT DISTINCT group_id FROM permission_group_members
              WHERE source_kind = {} AND source_id = {}",
            &[
                SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                SqlArg::Text(provider_id.to_string()),
            ],
        )
        .await?;
        let dropped: Vec<String> = held
            .iter()
            .map(|row| row.text("group_id"))
            .collect::<AppResult<Vec<_>>>()?
            .into_iter()
            .filter(|group_id| !kept.contains(group_id))
            .collect();
        for chunk in dropped.chunks(USER_ID_BATCH) {
            let sql = format!(
                "DELETE FROM permission_group_members
                  WHERE source_kind = {{}} AND source_id = {{}} AND group_id IN ({})",
                placeholders(chunk.len())
            );
            let mut args = vec![
                SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                SqlArg::Text(provider_id.to_string()),
            ];
            args.extend(text_args(chunk));
            tx.execute(&sql, &args).await?;
        }
    }
    Ok(AccessChangeOutcome {
        affected_user_ids,
        user: None,
    })
}

async fn insert_manual_memberships_counted_tx(
    tx: &mut SqlTx<'_>,
    pairs: impl Iterator<Item = (String, String)>,
) -> AppResult<u64> {
    let now = Utc::now();
    let rows = pairs
        .map(|(group_id, user_id)| {
            vec![
                SqlArg::Text(group_id),
                SqlArg::Text(user_id),
                SqlArg::Text(GroupMembershipSource::MANUAL_KIND.to_string()),
                SqlArg::Text(String::new()),
                SqlArg::Timestamp(now),
            ]
        })
        .collect();
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO permission_group_members
            (group_id, user_id, source_kind, source_id, created_at)",
        5,
        rows,
        "ON CONFLICT DO NOTHING",
    )
    .await
}

/// The outcome of writing one user's own set: they are affected only when
/// it changed.
fn user_set_outcome(user_id: &str, changed: bool) -> AccessChangeOutcome {
    AccessChangeOutcome {
        affected_user_ids: if changed {
            vec![user_id.to_string()]
        } else {
            Vec::new()
        },
        user: None,
    }
}

async fn apply_change_tx(
    tx: &mut SqlTx<'_>,
    change: &AccessChange,
) -> AppResult<AccessChangeOutcome> {
    match change {
        AccessChange::CreateGroup { group_id, group } => {
            require_name_free_tx(tx, group_id, group).await?;
            let now = Utc::now();
            tx.execute(
                "INSERT INTO permission_groups
                    (id, name, name_key, description, created_at, updated_at)
                 VALUES ({}, {}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(group_id.clone()),
                    SqlArg::Text(group.name.clone()),
                    SqlArg::Text(scryer_application::identity::group_name_key(&group.name)),
                    SqlArg::Text(group.description.clone()),
                    SqlArg::Timestamp(now),
                    SqlArg::Timestamp(now),
                ],
            )
            .await?;
            write_set_tx(tx, SetOwner::Group(group_id), &group.permissions).await?;
            Ok(AccessChangeOutcome::default())
        }
        AccessChange::UpdateGroup { group_id, group } => {
            require_group_tx(tx, group_id).await?;
            require_name_free_tx(tx, group_id, group).await?;
            tx.execute(
                "UPDATE permission_groups
                    SET name = {}, name_key = {}, description = {}, updated_at = {}
                  WHERE id = {}",
                &[
                    SqlArg::Text(group.name.clone()),
                    SqlArg::Text(scryer_application::identity::group_name_key(&group.name)),
                    SqlArg::Text(group.description.clone()),
                    SqlArg::Timestamp(Utc::now()),
                    SqlArg::Text(group_id.clone()),
                ],
            )
            .await?;
            // A new name or description changes nobody's access.
            let affected_user_ids =
                if write_set_tx(tx, SetOwner::Group(group_id), &group.permissions).await? {
                    group_member_ids_tx(tx, group_id).await?
                } else {
                    Vec::new()
                };
            Ok(AccessChangeOutcome {
                affected_user_ids,
                user: None,
            })
        }
        AccessChange::DeleteGroup { group_id } => {
            require_group_tx(tx, group_id).await?;
            let affected_user_ids = group_member_ids_tx(tx, group_id).await?;
            tx.execute(
                "DELETE FROM permission_groups WHERE id = {}",
                &[SqlArg::Text(group_id.clone())],
            )
            .await?;
            Ok(AccessChangeOutcome {
                affected_user_ids,
                user: None,
            })
        }
        AccessChange::AddGroupMembers { group_id, user_ids } => {
            require_group_tx(tx, group_id).await?;
            let user_ids = distinct_ids(user_ids);
            require_users_tx(tx, &user_ids).await?;
            let mut already: BTreeSet<String> = BTreeSet::new();
            for chunk in user_ids.chunks(USER_ID_BATCH) {
                let sql = format!(
                    "SELECT user_id FROM permission_group_members
                      WHERE group_id = {{}} AND source_kind = {{}} AND user_id IN ({})",
                    placeholders(chunk.len())
                );
                let mut args = vec![
                    SqlArg::Text(group_id.clone()),
                    SqlArg::Text(GroupMembershipSource::MANUAL_KIND.to_string()),
                ];
                args.extend(text_args(chunk));
                for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await? {
                    already.insert(row.text("user_id")?);
                }
            }
            let added: Vec<String> = user_ids
                .into_iter()
                .filter(|user_id| !already.contains(user_id))
                .collect();
            insert_manual_memberships_tx(
                tx,
                added
                    .iter()
                    .map(|user_id| (group_id.clone(), user_id.clone())),
            )
            .await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: added,
                user: None,
            })
        }
        AccessChange::RemoveGroupMembers { group_id, user_ids } => {
            require_group_tx(tx, group_id).await?;
            let user_ids = distinct_ids(user_ids);
            let mut sources: HashMap<String, BTreeSet<String>> = HashMap::new();
            for chunk in user_ids.chunks(USER_ID_BATCH) {
                let sql = format!(
                    "SELECT user_id, source_kind FROM permission_group_members
                      WHERE group_id = {{}} AND user_id IN ({})",
                    placeholders(chunk.len())
                );
                let mut args = vec![SqlArg::Text(group_id.clone())];
                args.extend(text_args(chunk));
                for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await? {
                    sources
                        .entry(row.text("user_id")?)
                        .or_default()
                        .insert(row.text("source_kind")?);
                }
            }
            if let Some((user_id, _)) = sources
                .iter()
                .find(|(_, kinds)| !kinds.contains(GroupMembershipSource::MANUAL_KIND))
            {
                return Err(AppError::validation_refused(
                    refusal::GroupRefusal::MembershipOwnedBySso,
                    format!(
                        "user {user_id} belongs to this group through single sign-on and cannot be removed by hand"
                    ),
                ));
            }
            let removed: Vec<String> = user_ids
                .into_iter()
                .filter(|user_id| sources.contains_key(user_id))
                .collect();
            for chunk in removed.chunks(USER_ID_BATCH) {
                let sql = format!(
                    "DELETE FROM permission_group_members
                      WHERE group_id = {{}} AND source_kind = {{}} AND user_id IN ({})",
                    placeholders(chunk.len())
                );
                let mut args = vec![
                    SqlArg::Text(group_id.clone()),
                    SqlArg::Text(GroupMembershipSource::MANUAL_KIND.to_string()),
                ];
                args.extend(text_args(chunk));
                tx.execute(&sql, &args).await?;
            }
            Ok(AccessChangeOutcome {
                affected_user_ids: removed,
                user: None,
            })
        }
        AccessChange::SetUserManualGroups { user_id, group_ids } => {
            require_users_tx(tx, std::slice::from_ref(user_id)).await?;
            let group_ids = distinct_ids(group_ids);
            let missing = missing_ids_tx(tx, "permission_groups", &group_ids).await?;
            if let Some(group_id) = missing.first() {
                return Err(AppError::not_found_reason(
                    refusal::GroupRefusal::NotFound,
                    format!("group {group_id}"),
                ));
            }
            let current: BTreeSet<String> = SqlRuntime::fetch_all(
                SqlExec::Tx(tx),
                "SELECT group_id FROM permission_group_members
                  WHERE user_id = {} AND source_kind = {}",
                &[
                    SqlArg::Text(user_id.clone()),
                    SqlArg::Text(GroupMembershipSource::MANUAL_KIND.to_string()),
                ],
            )
            .await?
            .iter()
            .map(|row| row.text("group_id"))
            .collect::<AppResult<_>>()?;
            if current == group_ids.iter().cloned().collect::<BTreeSet<_>>() {
                return Ok(AccessChangeOutcome::default());
            }
            tx.execute(
                "DELETE FROM permission_group_members WHERE user_id = {} AND source_kind = {}",
                &[
                    SqlArg::Text(user_id.clone()),
                    SqlArg::Text(GroupMembershipSource::MANUAL_KIND.to_string()),
                ],
            )
            .await?;
            insert_manual_memberships_tx(
                tx,
                group_ids
                    .into_iter()
                    .map(|group_id| (group_id, user_id.clone())),
            )
            .await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: vec![user_id.clone()],
                user: None,
            })
        }
        AccessChange::SetUserAppPermissions {
            user_id,
            permissions,
        } => {
            let owner = SetOwner::User(user_id);
            require_users_tx(tx, std::slice::from_ref(user_id)).await?;
            let mut set = read_set_tx(tx, owner).await?;
            set.app = *permissions;
            Ok(user_set_outcome(
                user_id,
                write_set_tx(tx, owner, &set).await?,
            ))
        }
        AccessChange::SetUserLibraryPermissions { user_id, libraries } => {
            let owner = SetOwner::User(user_id);
            require_users_tx(tx, std::slice::from_ref(user_id)).await?;
            let mut set = read_set_tx(tx, owner).await?;
            set.libraries = libraries.clone();
            Ok(user_set_outcome(
                user_id,
                write_set_tx(tx, owner, &set).await?,
            ))
        }
        AccessChange::SetUserPermissions {
            user_id,
            permissions,
        } => {
            require_users_tx(tx, std::slice::from_ref(user_id)).await?;
            let changed = write_set_tx(tx, SetOwner::User(user_id), permissions).await?;
            Ok(user_set_outcome(user_id, changed))
        }
        AccessChange::SetUserLoginStatus {
            user_id,
            status,
            auth_session_version,
        } => {
            let user = update_login_status_tx(
                tx,
                user_id,
                status.as_storage_str().to_string(),
                auth_session_version.clone(),
            )
            .await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: vec![user_id.clone()],
                user: Some(user),
            })
        }
        AccessChange::DeleteUser { user_id } => {
            delete_user_tx(tx, user_id).await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: vec![user_id.clone()],
                user: None,
            })
        }
        AccessChange::SyncOidcMemberships {
            user_id,
            provider_id,
            group_ids,
            add_manual_group_ids,
        } => {
            sync_oidc_memberships_tx(
                tx,
                user_id,
                provider_id,
                group_ids.as_deref(),
                add_manual_group_ids,
            )
            .await
        }
        AccessChange::SetOidcGroupMappings {
            provider_id,
            mappings,
        } => set_oidc_group_mappings_tx(tx, provider_id, mappings).await,
        AccessChange::DeleteOidcProvider { provider_id } => {
            let affected_user_ids = oidc_member_ids_tx(tx, provider_id, None).await?;
            tx.execute(
                "DELETE FROM permission_group_members WHERE source_kind = {} AND source_id = {}",
                &[
                    SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                    SqlArg::Text(provider_id.clone()),
                ],
            )
            .await?;
            for statement in [
                "DELETE FROM user_external_accounts WHERE oidc_provider_id = {}",
                "DELETE FROM oidc_claim_links WHERE provider_id = {}",
                "DELETE FROM oidc_group_mappings WHERE provider_id = {}",
                "DELETE FROM oidc_provider_starting_groups WHERE provider_id = {}",
                "DELETE FROM oidc_providers WHERE id = {}",
            ] {
                tx.execute(statement, &[SqlArg::Text(provider_id.clone())])
                    .await?;
            }
            Ok(AccessChangeOutcome {
                affected_user_ids,
                user: None,
            })
        }
        AccessChange::ChangeOidcIssuer {
            provider_id,
            issuer,
        } => {
            let affected_user_ids = oidc_member_ids_tx(tx, provider_id, None).await?;
            tx.execute(
                "DELETE FROM permission_group_members WHERE source_kind = {} AND source_id = {}",
                &[
                    SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                    SqlArg::Text(provider_id.clone()),
                ],
            )
            .await?;
            tx.execute(
                "DELETE FROM user_external_accounts WHERE oidc_provider_id = {}",
                &[SqlArg::Text(provider_id.clone())],
            )
            .await?;
            tx.execute(
                "UPDATE oidc_providers SET issuer = {}, updated_at = {} WHERE id = {}",
                &[
                    SqlArg::Text(issuer.clone()),
                    SqlArg::Timestamp(Utc::now()),
                    SqlArg::Text(provider_id.clone()),
                ],
            )
            .await?;
            Ok(AccessChangeOutcome {
                affected_user_ids,
                user: None,
            })
        }
        AccessChange::UnlinkOidcIdentity { account_id } => {
            unlink_oidc_identity_tx(tx, account_id).await
        }
    }
}

/// Removes a single sign-on link and the memberships its provider set for
/// the user, unless it is the user's last way to sign in.
async fn unlink_oidc_identity_tx(
    tx: &mut SqlTx<'_>,
    account_id: &str,
) -> AppResult<AccessChangeOutcome> {
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT user_id, oidc_provider_id FROM user_external_accounts
          WHERE id = {} AND oidc_provider_id IS NOT NULL",
        &[SqlArg::Text(account_id.to_string())],
    )
    .await?
    else {
        return Err(AppError::not_found_reason(
            crate::error_reasons::ExternalAccountReason::NotFound,
            format!("external account {account_id}"),
        ));
    };
    let user_id = row.text("user_id")?;
    let provider_id = row.text("oidc_provider_id")?;
    // Hold the user's row so a concurrent change to their other ways of
    // signing in waits, as the external account removal does.
    tx.execute(
        "UPDATE users SET auth_session_version = auth_session_version WHERE id = {}",
        &[SqlArg::Text(user_id.clone())],
    )
    .await?;
    let removed = tx
        .execute(
            "DELETE FROM user_external_accounts
              WHERE id = {}
                AND (
                     status = 'pending_claim'
                     OR EXISTS (SELECT 1 FROM users
                                 WHERE id = {} AND password_hash IS NOT NULL)
                     OR EXISTS (SELECT 1 FROM webauthn_credentials WHERE user_id = {})
                     OR EXISTS (SELECT 1 FROM user_external_accounts
                                 WHERE user_id = {} AND status = 'active' AND id <> {})
                )",
            &[
                SqlArg::Text(account_id.to_string()),
                SqlArg::Text(user_id.clone()),
                SqlArg::Text(user_id.clone()),
                SqlArg::Text(user_id.clone()),
                SqlArg::Text(account_id.to_string()),
            ],
        )
        .await?;
    if removed == 0 {
        return Err(AppError::validation_refused(
            crate::error_reasons::AccountReason::LastSignInMethodRequired,
            "cannot remove the last available sign-in method",
        ));
    }
    let memberships = tx
        .execute(
            "DELETE FROM permission_group_members
              WHERE user_id = {} AND source_kind = {} AND source_id = {}",
            &[
                SqlArg::Text(user_id.clone()),
                SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                SqlArg::Text(provider_id),
            ],
        )
        .await?;
    Ok(user_set_outcome(&user_id, memberships > 0))
}

/// The two reads of some users' own sets and their groups' sets.
struct UserSetsRead {
    masks: String,
    libraries: String,
    args: Vec<SqlArg>,
}

impl UserSetsRead {
    fn of(chunk: &[String]) -> Self {
        Self::matching(&placeholders(chunk.len()), text_args(chunk))
    }

    /// Everyone belonging to this group, by hand or through a provider.
    fn of_members(group_id: &str) -> Self {
        Self::matching(
            "SELECT member.user_id FROM permission_group_members member
              WHERE member.group_id = {}",
            vec![SqlArg::Text(group_id.to_string())],
        )
    }

    /// Everyone holding a membership this provider set in a group outside
    /// `kept_group_ids`. The mappings a provider may have bound that list.
    fn of_provider_members(provider_id: &str, kept_group_ids: &BTreeSet<&str>) -> Self {
        let mut members = "SELECT member.user_id FROM permission_group_members member
              WHERE member.source_kind = {} AND member.source_id = {}"
            .to_string();
        let mut args = vec![
            SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
            SqlArg::Text(provider_id.to_string()),
        ];
        if !kept_group_ids.is_empty() {
            members.push_str(&format!(
                " AND member.group_id NOT IN ({})",
                placeholders(kept_group_ids.len())
            ));
            args.extend(
                kept_group_ids
                    .iter()
                    .map(|group_id| SqlArg::Text((*group_id).to_string())),
            );
        }
        Self::matching(&members, args)
    }

    /// Everyone holding a link to this provider, or a membership it set.
    fn of_provider(provider_id: &str) -> Self {
        Self::matching(
            "SELECT account.user_id FROM user_external_accounts account
              WHERE account.oidc_provider_id = {}
             UNION
             SELECT member.user_id FROM permission_group_members member
              WHERE member.source_kind = {} AND member.source_id = {}",
            vec![
                SqlArg::Text(provider_id.to_string()),
                SqlArg::Text(GroupMembershipSource::OIDC_KIND.to_string()),
                SqlArg::Text(provider_id.to_string()),
            ],
        )
    }

    /// The users a change alters without naming them; `None` for nobody.
    fn of_regrouped(members: &RegroupedMembers<'_>) -> Option<Self> {
        match members {
            RegroupedMembers::Nobody => None,
            RegroupedMembers::OfGroup(group_id) => Some(Self::of_members(group_id)),
            RegroupedMembers::FromProvider {
                provider_id,
                kept_group_ids,
            } => Some(Self::of_provider_members(provider_id, kept_group_ids)),
            RegroupedMembers::OfProvider(provider_id) => Some(Self::of_provider(provider_id)),
        }
    }

    /// The users `marks` lists inside `IN (...)`, which takes `args`.
    fn matching(marks: &str, args: Vec<SqlArg>) -> Self {
        let args = [args.clone(), args].concat();
        Self {
            masks: format!(
                "SELECT s.user_id AS user_id, 1 AS own,
                        s.app_permission_mask, s.all_libraries_permission_mask
                   FROM permission_sets s
                  WHERE s.user_id IN ({marks})
                 UNION ALL
                 SELECT m.user_id AS user_id, 0 AS own,
                        s.app_permission_mask, s.all_libraries_permission_mask
                   FROM permission_group_members m
                   JOIN permission_sets s ON s.group_id = m.group_id
                  WHERE m.user_id IN ({marks})"
            ),
            libraries: format!(
                "SELECT s.user_id AS user_id, 1 AS own, l.library_id, l.permission_mask
                   FROM permission_sets s
                   JOIN permission_set_libraries l ON l.set_id = s.id
                  WHERE s.user_id IN ({marks})
                 UNION ALL
                 SELECT m.user_id AS user_id, 0 AS own, l.library_id, l.permission_mask
                   FROM permission_group_members m
                   JOIN permission_sets s ON s.group_id = m.group_id
                   JOIN permission_set_libraries l ON l.set_id = s.id
                  WHERE m.user_id IN ({marks})"
            ),
            args,
        }
    }

    async fn fetch_tx(
        &self,
        tx: &mut SqlTx<'_>,
        sets: &mut HashMap<String, UserPermissionSets>,
    ) -> AppResult<()> {
        let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), &self.masks, &self.args).await?;
        add_user_masks(sets, &rows)?;
        let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), &self.libraries, &self.args).await?;
        add_user_libraries(sets, &rows)
    }
}

/// The set a [`UserSetsRead`] row adds to: the user's own, or their groups'.
fn row_set<'a>(
    sets: &'a mut HashMap<String, UserPermissionSets>,
    row: &SqlRow,
) -> AppResult<&'a mut PermissionSet> {
    let entry = sets.entry(row.text("user_id")?).or_default();
    Ok(if row.i64("own")? == 1 {
        &mut entry.own
    } else {
        &mut entry.groups
    })
}

fn add_user_masks(
    sets: &mut HashMap<String, UserPermissionSets>,
    rows: &[SqlRow],
) -> AppResult<()> {
    for row in rows {
        let set = row_set(sets, row)?;
        set.app.insert(app_mask(row, "app_permission_mask")?);
        set.all_libraries
            .insert(library_mask(row, "all_libraries_permission_mask")?);
    }
    Ok(())
}

fn add_user_libraries(
    sets: &mut HashMap<String, UserPermissionSets>,
    rows: &[SqlRow],
) -> AppResult<()> {
    for row in rows {
        let mask = library_mask(row, "permission_mask")?;
        row_set(sets, row)?
            .libraries
            .entry(row.text("library_id")?)
            .or_default()
            .insert(mask);
    }
    Ok(())
}

/// The sets a change sets, as they are now in the write.
async fn read_granted_sets_tx(tx: &mut SqlTx<'_>, scope: GrantScope<'_>) -> AppResult<GrantedSets> {
    let mut granted = GrantedSets::default();
    match scope {
        GrantScope::Users(user_ids) => {
            for chunk in distinct_ids(user_ids).chunks(USER_ID_BATCH) {
                UserSetsRead::of(chunk)
                    .fetch_tx(tx, &mut granted.users)
                    .await?;
            }
        }
        GrantScope::Group(group_id) => {
            granted.group = read_set_tx(tx, SetOwner::Group(group_id)).await?;
        }
        GrantScope::Nothing => {}
    }
    Ok(granted)
}

#[async_trait]
impl AccessRepository for UserStore {
    async fn permission_sets_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, UserPermissionSets>> {
        let mut sets = HashMap::new();
        for chunk in distinct_ids(user_ids).chunks(USER_ID_BATCH) {
            let read = UserSetsRead::of(chunk);
            let exec = self.datastore.read_exec();
            add_user_masks(
                &mut sets,
                &SqlRuntime::fetch_all(exec, &read.masks, &read.args).await?,
            )?;
            let exec = self.datastore.read_exec();
            add_user_libraries(
                &mut sets,
                &SqlRuntime::fetch_all(exec, &read.libraries, &read.args).await?,
            )?;
        }
        Ok(sets)
    }

    async fn list_groups(
        &self,
        limit: usize,
        offset: usize,
        parts: GroupListParts,
    ) -> AppResult<GroupPage> {
        let total = if parts.total {
            Some(
                SqlRuntime::fetch_optional(
                    self.datastore.read_exec(),
                    "SELECT COUNT(*) AS total FROM permission_groups",
                    &[],
                )
                .await?
                .map(|row| row.i64("total"))
                .transpose()?
                .unwrap_or(0),
            )
        } else {
            None
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {GROUP_COLUMNS} FROM {GROUP_FROM}
                  ORDER BY g.name_key, g.id LIMIT {{}} OFFSET {{}}"
            ),
            &[
                SqlArg::I64(limit as i64),
                SqlArg::I64(i64::try_from(offset).unwrap_or(i64::MAX)),
            ],
        )
        .await?;
        let mut groups = rows
            .iter()
            .map(row_to_group)
            .collect::<AppResult<Vec<_>>>()?;
        if parts.library_rows {
            attach_library_masks(self, &mut groups).await?;
        }
        let mut counts: HashMap<String, i64> = HashMap::new();
        if parts.member_counts {
            let ids: Vec<String> = groups.iter().map(|group| group.id.clone()).collect();
            for chunk in ids.chunks(USER_ID_BATCH) {
                let sql = format!(
                    "SELECT group_id, COUNT(DISTINCT user_id) AS member_count
                       FROM permission_group_members
                      WHERE group_id IN ({})
                      GROUP BY group_id",
                    placeholders(chunk.len())
                );
                for row in
                    SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &text_args(chunk))
                        .await?
                {
                    counts.insert(row.text("group_id")?, row.i64("member_count")?);
                }
            }
        }
        Ok(GroupPage {
            groups: groups
                .into_iter()
                .map(|group| GroupListEntry {
                    member_count: parts
                        .member_counts
                        .then(|| counts.get(&group.id).copied().unwrap_or(0)),
                    group,
                })
                .collect(),
            total,
        })
    }

    async fn groups_by_ids(&self, group_ids: &[String]) -> AppResult<Vec<PermissionGroup>> {
        let ids = distinct_ids(group_ids);
        let mut groups = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(USER_ID_BATCH) {
            let sql = format!(
                "SELECT {GROUP_COLUMNS} FROM {GROUP_FROM} WHERE g.id IN ({})
                  ORDER BY g.name_key, g.id",
                placeholders(chunk.len())
            );
            for row in
                SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &text_args(chunk)).await?
            {
                groups.push(row_to_group(&row)?);
            }
        }
        attach_library_masks(self, &mut groups).await?;
        Ok(groups)
    }

    async fn list_group_members(
        &self,
        group_id: &str,
        limit: usize,
        offset: usize,
        parts: MemberListParts,
    ) -> AppResult<GroupMemberPage> {
        let group_arg = SqlArg::Text(group_id.to_string());
        if SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id FROM permission_groups WHERE id = {}",
            std::slice::from_ref(&group_arg),
        )
        .await?
        .is_none()
        {
            return Err(AppError::not_found_reason(
                refusal::GroupRefusal::NotFound,
                format!("group {group_id}"),
            ));
        }
        let total = if parts.total {
            Some(
                SqlRuntime::fetch_optional(
                    self.datastore.read_exec(),
                    "SELECT COUNT(DISTINCT user_id) AS total FROM permission_group_members WHERE group_id = {}",
                    std::slice::from_ref(&group_arg),
                )
                .await?
                .map(|row| row.i64("total"))
                .transpose()?
                .unwrap_or(0),
            )
        } else {
            None
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT m.user_id, u.username
               FROM permission_group_members m
               JOIN users u ON u.id = m.user_id
              WHERE m.group_id = {}
              GROUP BY m.user_id, u.username
              ORDER BY u.username, m.user_id
              LIMIT {} OFFSET {}",
            &[
                group_arg.clone(),
                SqlArg::I64(limit as i64),
                SqlArg::I64(i64::try_from(offset).unwrap_or(i64::MAX)),
            ],
        )
        .await?;
        let mut members = Vec::with_capacity(rows.len());
        for row in &rows {
            members.push(GroupMember {
                user_id: row.text("user_id")?,
                username: row.text("username")?,
                sources: Vec::new(),
            });
        }
        if parts.sources {
            let ids: Vec<String> = members
                .iter()
                .map(|member| member.user_id.clone())
                .collect();
            let mut sources: HashMap<String, Vec<GroupMembershipSource>> = HashMap::new();
            for chunk in ids.chunks(USER_ID_BATCH) {
                let sql = format!(
                    "SELECT user_id, source_kind, source_id FROM permission_group_members
                      WHERE group_id = {{}} AND user_id IN ({})
                      ORDER BY source_kind, source_id",
                    placeholders(chunk.len())
                );
                let mut args = vec![group_arg.clone()];
                args.extend(text_args(chunk));
                for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                    sources
                        .entry(row.text("user_id")?)
                        .or_default()
                        .push(membership_source(&row)?);
                }
            }
            for member in &mut members {
                member.sources = sources.remove(&member.user_id).unwrap_or_default();
            }
        }
        Ok(GroupMemberPage { members, total })
    }

    async fn group_memberships_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>> {
        let ids = distinct_ids(user_ids);
        let mut memberships: HashMap<String, Vec<UserGroupMembership>> = HashMap::new();
        for chunk in ids.chunks(USER_ID_BATCH) {
            let sql = format!(
                "SELECT m.user_id, m.group_id, g.name, m.source_kind, m.source_id
                   FROM permission_group_members m
                   JOIN permission_groups g ON g.id = m.group_id
                  WHERE m.user_id IN ({})
                  ORDER BY g.name_key, m.group_id, m.source_kind, m.source_id",
                placeholders(chunk.len())
            );
            for row in
                SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &text_args(chunk)).await?
            {
                memberships
                    .entry(row.text("user_id")?)
                    .or_default()
                    .push(UserGroupMembership {
                        group_id: row.text("group_id")?,
                        group_name: row.text("name")?,
                        source: membership_source(&row)?,
                    });
            }
        }
        Ok(memberships)
    }

    async fn admin_census(&self) -> AppResult<AdminCensus> {
        read_admin_census(self.datastore.read_exec()).await
    }

    async fn apply_access_change(
        &self,
        change: AccessChange,
        guard: AccessGuard,
    ) -> AppResult<AccessChangeOutcome> {
        SqlRuntime::run_in_transaction(&self.datastore, "apply_access_change", move |tx| {
            let change = change.clone();
            let guard = guard.clone();
            Box::pin(async move {
                if let SqlTx::Postgres(_) = tx {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "SELECT pg_advisory_xact_lock({})",
                        &[SqlArg::I64(ACCESS_CHANGE_LOCK_KEY)],
                    )
                    .await?;
                }
                let before = read_admin_census(SqlExec::Tx(tx)).await?;
                let granted_before = match guard.grant_limit() {
                    Some(limit) => {
                        let granted = read_granted_sets_tx(tx, change.grant_scope()).await?;
                        limit.check_rank(&granted.users)?;
                        let regrouped = change.regrouped_members(&granted.group);
                        if let Some(read) = UserSetsRead::of_regrouped(&regrouped) {
                            let mut members = HashMap::new();
                            read.fetch_tx(tx, &mut members).await?;
                            limit.check_rank(&members)?;
                        }
                        Some(granted)
                    }
                    None => None,
                };
                let outcome = apply_change_tx(tx, &change).await?;
                let after = read_admin_census(SqlExec::Tx(tx)).await?;
                guard.check_administrators(&before, &after)?;
                if let (Some(limit), Some(granted_before)) = (guard.grant_limit(), granted_before) {
                    let granted_after = read_granted_sets_tx(tx, change.grant_scope()).await?;
                    limit.check(&granted_before, &granted_after)?;
                }
                Ok(outcome)
            })
        })
        .await
    }
}
