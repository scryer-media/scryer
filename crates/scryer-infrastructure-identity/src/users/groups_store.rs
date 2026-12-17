//! Permission groups, their members, and the guarded write every access
//! change runs through.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::groups::GroupListEntry;
use scryer_application::groups::refusal;
use scryer_application::{
    AccessChange, AccessChangeOutcome, AccessGuard, AdminCensus, AppError, AppResult, GroupMember,
    GroupMemberPage, GroupPage, GroupWrite, PermissionGroupRepository, UserGroupMembership,
};
use scryer_domain::{
    AppPermissionMask, GroupGrants, GroupMembershipSource, LibraryPermissionMask, PermissionGroup,
    UserAccountKind, UserLoginStatus,
};

use super::USER_ID_BATCH;
use super::store::{
    UserStore, delete_user_tx, update_login_status_tx, upsert_app_permission_mask_tx,
};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx};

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

const GROUP_COLUMNS: &str = "id, name, description, app_permission_mask, \
     all_libraries_permission_mask, created_at, updated_at";

fn row_to_group(row: &SqlRow) -> AppResult<PermissionGroup> {
    Ok(PermissionGroup {
        id: row.text("id")?,
        name: row.text("name")?,
        description: row.text("description")?,
        app_permissions: app_mask(row, "app_permission_mask")?,
        all_libraries_permissions: library_mask(row, "all_libraries_permission_mask")?,
        library_permissions: BTreeMap::new(),
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

/// Fill in the library masks of `groups`, read by group id.
async fn attach_library_masks(
    exec_store: &UserStore,
    groups: &mut [PermissionGroup],
) -> AppResult<()> {
    let ids: Vec<String> = groups.iter().map(|group| group.id.clone()).collect();
    let mut masks: HashMap<String, BTreeMap<String, LibraryPermissionMask>> = HashMap::new();
    for chunk in ids.chunks(USER_ID_BATCH) {
        let sql = format!(
            "SELECT group_id, library_id, permission_mask
               FROM permission_group_library_masks
              WHERE group_id IN ({})",
            placeholders(chunk.len())
        );
        for row in
            SqlRuntime::fetch_all(exec_store.datastore.read_exec(), &sql, &text_args(chunk)).await?
        {
            masks.entry(row.text("group_id")?).or_default().insert(
                row.text("library_id")?,
                library_mask(&row, "permission_mask")?,
            );
        }
    }
    for group in groups {
        if let Some(group_masks) = masks.remove(&group.id) {
            group.library_permissions = group_masks;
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
                COALESCE(a.permission_mask, 0) AS own_mask,
                COALESCE(g.app_permission_mask, 0) AS group_mask
           FROM users u
           LEFT JOIN user_app_permission_masks a ON a.user_id = u.id
           LEFT JOIN permission_group_members m ON m.user_id = u.id
           LEFT JOIN permission_groups g ON g.id = m.group_id
          WHERE COALESCE(a.permission_mask, 0) <> 0
             OR COALESCE(g.app_permission_mask, 0) <> 0",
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
        let mut app = app_mask(&row, "own_mask")?;
        app.insert(app_mask(&row, "group_mask")?);
        census.add(
            row.text("user_id")?,
            login_enabled,
            local_credentials,
            row.opt_text("password_hash")?,
            app,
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
            refusal::NOT_FOUND,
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
            refusal::MEMBER_NOT_FOUND,
            format!("user {user_id}"),
        ));
    }
    Ok(())
}

async fn require_name_free_tx(tx: &mut SqlTx<'_>, write: &GroupWrite) -> AppResult<()> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM permission_groups WHERE name_key = {} AND id <> {}",
        &[
            SqlArg::Text(write.name_key.clone()),
            SqlArg::Text(write.id.clone()),
        ],
    )
    .await?;
    if row.is_some() {
        return Err(AppError::validation_refused(
            refusal::NAME_TAKEN,
            format!("a group named {} already exists", write.name),
        ));
    }
    let library_ids: Vec<String> = write.library_permissions.keys().cloned().collect();
    let missing = missing_ids_tx(tx, "libraries", &library_ids).await?;
    if let Some(library_id) = missing.first() {
        return Err(AppError::not_found_reason(
            refusal::LIBRARY_NOT_FOUND,
            format!("library {library_id}"),
        ));
    }
    Ok(())
}

async fn insert_group_library_masks_tx(tx: &mut SqlTx<'_>, write: &GroupWrite) -> AppResult<()> {
    let now = Utc::now();
    let rows = write
        .library_permissions
        .iter()
        .filter(|(_, mask)| !mask.is_empty())
        .map(|(library_id, mask)| {
            vec![
                SqlArg::Text(write.id.clone()),
                SqlArg::Text(library_id.clone()),
                SqlArg::I64(mask.bits() as i64),
                SqlArg::Timestamp(now),
            ]
        })
        .collect();
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO permission_group_library_masks
            (group_id, library_id, permission_mask, updated_at)",
        4,
        rows,
        "",
    )
    .await?;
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
    .await?;
    Ok(())
}

async fn apply_change_tx(
    tx: &mut SqlTx<'_>,
    change: &AccessChange,
) -> AppResult<AccessChangeOutcome> {
    match change {
        AccessChange::CreateGroup(write) => {
            require_name_free_tx(tx, write).await?;
            let now = Utc::now();
            tx.execute(
                "INSERT INTO permission_groups
                    (id, name, name_key, description, app_permission_mask,
                     all_libraries_permission_mask, created_at, updated_at)
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(write.id.clone()),
                    SqlArg::Text(write.name.clone()),
                    SqlArg::Text(write.name_key.clone()),
                    SqlArg::Text(write.description.clone()),
                    SqlArg::I64(write.app_permissions.bits() as i64),
                    SqlArg::I64(write.all_libraries_permissions.bits() as i64),
                    SqlArg::Timestamp(now),
                    SqlArg::Timestamp(now),
                ],
            )
            .await?;
            insert_group_library_masks_tx(tx, write).await?;
            Ok(AccessChangeOutcome::default())
        }
        AccessChange::UpdateGroup(write) => {
            require_group_tx(tx, &write.id).await?;
            require_name_free_tx(tx, write).await?;
            tx.execute(
                "UPDATE permission_groups
                    SET name = {}, name_key = {}, description = {}, app_permission_mask = {},
                        all_libraries_permission_mask = {}, updated_at = {}
                  WHERE id = {}",
                &[
                    SqlArg::Text(write.name.clone()),
                    SqlArg::Text(write.name_key.clone()),
                    SqlArg::Text(write.description.clone()),
                    SqlArg::I64(write.app_permissions.bits() as i64),
                    SqlArg::I64(write.all_libraries_permissions.bits() as i64),
                    SqlArg::Timestamp(Utc::now()),
                    SqlArg::Text(write.id.clone()),
                ],
            )
            .await?;
            tx.execute(
                "DELETE FROM permission_group_library_masks WHERE group_id = {}",
                &[SqlArg::Text(write.id.clone())],
            )
            .await?;
            insert_group_library_masks_tx(tx, write).await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: group_member_ids_tx(tx, &write.id).await?,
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
            insert_manual_memberships_tx(
                tx,
                user_ids
                    .iter()
                    .map(|user_id| (group_id.clone(), user_id.clone())),
            )
            .await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: user_ids,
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
                    refusal::MEMBERSHIP_OWNED_BY_SSO,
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
                    refusal::NOT_FOUND,
                    format!("group {group_id}"),
                ));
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
            require_users_tx(tx, std::slice::from_ref(user_id)).await?;
            upsert_app_permission_mask_tx(tx, user_id, *permissions).await?;
            Ok(AccessChangeOutcome {
                affected_user_ids: vec![user_id.clone()],
                user: None,
            })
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
    }
}

#[async_trait]
impl PermissionGroupRepository for UserStore {
    async fn group_grants_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, GroupGrants>> {
        let ids = distinct_ids(user_ids);
        let mut grants: HashMap<String, GroupGrants> = HashMap::new();
        for chunk in ids.chunks(USER_ID_BATCH) {
            let args = text_args(chunk);
            let sql = format!(
                "SELECT m.user_id, g.app_permission_mask, g.all_libraries_permission_mask
                   FROM permission_group_members m
                   JOIN permission_groups g ON g.id = m.group_id
                  WHERE m.user_id IN ({})",
                placeholders(chunk.len())
            );
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                grants.entry(row.text("user_id")?).or_default().add_group(
                    app_mask(&row, "app_permission_mask")?,
                    library_mask(&row, "all_libraries_permission_mask")?,
                );
            }
            let sql = format!(
                "SELECT m.user_id, l.library_id, l.permission_mask
                   FROM permission_group_members m
                   JOIN permission_group_library_masks l ON l.group_id = m.group_id
                  WHERE m.user_id IN ({})",
                placeholders(chunk.len())
            );
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                grants.entry(row.text("user_id")?).or_default().add_library(
                    row.text("library_id")?,
                    library_mask(&row, "permission_mask")?,
                );
            }
        }
        grants.retain(|_, grants| !grants.is_empty());
        Ok(grants)
    }

    async fn list_groups(&self, limit: usize, offset: usize) -> AppResult<GroupPage> {
        let total = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS total FROM permission_groups",
            &[],
        )
        .await?
        .map(|row| row.i64("total"))
        .transpose()?
        .unwrap_or(0);
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {GROUP_COLUMNS} FROM permission_groups
                  ORDER BY name_key, id LIMIT {{}} OFFSET {{}}"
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
        attach_library_masks(self, &mut groups).await?;
        let mut counts: HashMap<String, i64> = HashMap::new();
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
                SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &text_args(chunk)).await?
            {
                counts.insert(row.text("group_id")?, row.i64("member_count")?);
            }
        }
        Ok(GroupPage {
            groups: groups
                .into_iter()
                .map(|group| GroupListEntry {
                    member_count: counts.get(&group.id).copied().unwrap_or(0),
                    group,
                })
                .collect(),
            total,
        })
    }

    async fn get_group(&self, group_id: &str) -> AppResult<Option<PermissionGroup>> {
        Ok(self
            .groups_by_ids(&[group_id.to_string()])
            .await?
            .into_iter()
            .next())
    }

    async fn groups_by_ids(&self, group_ids: &[String]) -> AppResult<Vec<PermissionGroup>> {
        let ids = distinct_ids(group_ids);
        let mut groups = Vec::new();
        for chunk in ids.chunks(USER_ID_BATCH) {
            let sql = format!(
                "SELECT {GROUP_COLUMNS} FROM permission_groups WHERE id IN ({})",
                placeholders(chunk.len())
            );
            for row in
                SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &text_args(chunk)).await?
            {
                groups.push(row_to_group(&row)?);
            }
        }
        attach_library_masks(self, &mut groups).await?;
        groups.sort_by(|left, right| left.name.cmp(&right.name).then(left.id.cmp(&right.id)));
        Ok(groups)
    }

    async fn list_group_members(
        &self,
        group_id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<GroupMemberPage> {
        if self.get_group(group_id).await?.is_none() {
            return Err(AppError::not_found_reason(
                refusal::NOT_FOUND,
                format!("group {group_id}"),
            ));
        }
        let group_arg = SqlArg::Text(group_id.to_string());
        let total = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(DISTINCT user_id) AS total FROM permission_group_members WHERE group_id = {}",
            std::slice::from_ref(&group_arg),
        )
        .await?
        .map(|row| row.i64("total"))
        .transpose()?
        .unwrap_or(0);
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
                let outcome = apply_change_tx(tx, &change).await?;
                let after = read_admin_census(SqlExec::Tx(tx)).await?;
                guard(&before, &after)?;
                Ok(outcome)
            })
        })
        .await
    }
}
