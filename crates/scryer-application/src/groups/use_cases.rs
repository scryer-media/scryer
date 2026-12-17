//! Group use cases: who may read and change groups, input checks, and the
//! change each one sends through the guarded write.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use scryer_domain::{
    AppPermission, AppPermissionMask, ConfigurationChangeAction, Id, LibraryPermission,
    LibraryPermissionMask, PermissionGroup, User, UserAuthorization,
};

use super::guard::{GuardRefusals, admin_guard};
use super::{
    AccessChange, AccessChangeOutcome, GroupMemberPage, GroupPage, GroupWrite,
    MAX_GROUP_DESCRIPTION_CHARS, MAX_GROUP_NAME_CHARS, MAX_GROUP_PAGE, MAX_ITEMS_PER_CHANGE,
    MAX_MEMBER_PAGE, UserGroupMembership, group_name_key, refusal,
};
use crate::{AppError, AppResult, AppUseCase};

/// A group as a client sends it to create or replace one. Library masks may
/// arrive expanded; they are normalized before they are stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupDraft {
    pub name: String,
    pub description: String,
    pub app_permissions: AppPermissionMask,
    pub all_libraries_permissions: LibraryPermissionMask,
    pub library_permissions: Vec<(String, LibraryPermissionMask)>,
}

/// Where one permission a user holds comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PermissionSource {
    /// Stored on the user's own account.
    User,
    /// Granted by one of the user's groups.
    Group {
        group_id: String,
        group_name: String,
    },
}

/// One permission a user holds and every source it comes from. An app
/// permission has no library. A library permission with no library is held
/// on every library, including libraries created later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionSourceGrant {
    pub app_permission: Option<AppPermission>,
    pub library_permission: Option<LibraryPermission>,
    pub library_id: Option<String>,
    pub sources: Vec<PermissionSource>,
}

fn require_items_within_limit(count: usize) -> AppResult<()> {
    if count > MAX_ITEMS_PER_CHANGE {
        return Err(AppError::validation_refused(
            refusal::TOO_MANY_ITEMS,
            format!("at most {MAX_ITEMS_PER_CHANGE} users or groups can be named at once"),
        ));
    }
    Ok(())
}

fn validated_group_write(id: String, draft: GroupDraft) -> AppResult<GroupWrite> {
    let name = draft.name.trim().to_string();
    if name.is_empty()
        || name.chars().count() > MAX_GROUP_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(AppError::validation_refused(
            refusal::NAME_INVALID,
            format!(
                "a group name must have 1 to {MAX_GROUP_NAME_CHARS} characters and no control characters"
            ),
        ));
    }
    let description = draft.description.trim().to_string();
    if description.chars().count() > MAX_GROUP_DESCRIPTION_CHARS
        || description
            .chars()
            .any(|character| character.is_control() && character != '\n')
    {
        return Err(AppError::validation_refused(
            refusal::DESCRIPTION_INVALID,
            format!(
                "a group description must have at most {MAX_GROUP_DESCRIPTION_CHARS} characters and no control characters"
            ),
        ));
    }
    require_items_within_limit(draft.library_permissions.len())?;
    let mut library_permissions = BTreeMap::new();
    for (library_id, permissions) in draft.library_permissions {
        let permissions = permissions.normalized_for_storage();
        if !permissions.is_empty() {
            library_permissions
                .entry(library_id)
                .or_insert(LibraryPermissionMask::NONE)
                .insert(permissions);
        }
    }
    Ok(GroupWrite {
        id,
        name_key: group_name_key(&name),
        name,
        description,
        app_permissions: draft.app_permissions,
        all_libraries_permissions: draft.all_libraries_permissions.normalized_for_storage(),
        library_permissions,
    })
}

fn distinct(ids: Vec<String>) -> Vec<String> {
    ids.into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Every source of every permission a user holds, from their own
/// authorization and their groups.
pub(crate) fn permission_sources(
    own: &UserAuthorization,
    groups: &[PermissionGroup],
) -> Vec<PermissionSourceGrant> {
    let group_source = |group: &PermissionGroup| PermissionSource::Group {
        group_id: group.id.clone(),
        group_name: group.name.clone(),
    };
    let full_library = UserAuthorization::full_admin().default_library;
    // What a group grants on every library.
    let group_everywhere = |group: &PermissionGroup| {
        let mut mask = group.all_libraries_permissions.with_request_shadowing();
        if group
            .app_permissions
            .contains(AppPermissionMask::MANAGE_PERMISSIONS)
        {
            mask.insert(full_library);
        }
        mask
    };
    let mut grants = Vec::new();

    for permission in UserAuthorization::full_admin().app.to_permissions() {
        let bit = AppPermissionMask::from_permission(permission);
        let mut sources = Vec::new();
        if own.app.contains(bit) {
            sources.push(PermissionSource::User);
        }
        sources.extend(
            groups
                .iter()
                .filter(|group| group.app_permissions.contains(bit))
                .map(group_source),
        );
        if !sources.is_empty() {
            grants.push(PermissionSourceGrant {
                app_permission: Some(permission),
                library_permission: None,
                library_id: None,
                sources,
            });
        }
    }

    let mut push_library =
        |library_id: Option<&str>,
         own_mask: LibraryPermissionMask,
         group_mask: &dyn Fn(&PermissionGroup) -> LibraryPermissionMask| {
            for permission in full_library.to_permissions() {
                let bit = LibraryPermissionMask::from_permission(permission);
                let mut sources = Vec::new();
                if own_mask.with_request_shadowing().contains(bit) {
                    sources.push(PermissionSource::User);
                }
                sources.extend(
                    groups
                        .iter()
                        .filter(|group| group_mask(group).contains(bit))
                        .map(group_source),
                );
                if !sources.is_empty() {
                    grants.push(PermissionSourceGrant {
                        app_permission: None,
                        library_permission: Some(permission),
                        library_id: library_id.map(str::to_string),
                        sources,
                    });
                }
            }
        };

    push_library(None, own.default_library, &group_everywhere);

    let mut library_ids: BTreeSet<&str> = own.libraries.keys().map(String::as_str).collect();
    for group in groups {
        library_ids.extend(group.library_permissions.keys().map(String::as_str));
    }
    for library_id in library_ids {
        let own_mask = own.library_permissions(library_id);
        let group_mask = |group: &PermissionGroup| {
            let mut mask = group_everywhere(group);
            if let Some(chosen) = group.library_permissions.get(library_id) {
                mask.insert(chosen.with_request_shadowing());
            }
            mask
        };
        push_library(Some(library_id), own_mask, &group_mask);
    }
    grants
}

impl AppUseCase {
    async fn require_group_reader(&self, actor: &User) -> AppResult<()> {
        let authorization = self.authorization_for_actor(actor).await?;
        if authorization.has_any_app_permission(AppPermissionMask::from_permissions([
            AppPermission::ManageUsers,
            AppPermission::ManagePermissions,
        ])) {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::error_reasons::authorization::ACTION_PERMISSION_DENIED,
                "You do not have permission to perform this action".to_string(),
            ))
        }
    }

    async fn require_group_editor(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageUsers)
            .await?;
        self.require_app_permission(actor, AppPermission::ManagePermissions)
            .await
    }

    /// The guard every group change runs under.
    async fn group_change_guard(&self, actor: &User) -> AppResult<super::AccessGuard> {
        let form_login_enabled = self.load_security_settings().await?.form_login_enabled;
        Ok(admin_guard(
            Some(actor.id.clone()),
            form_login_enabled,
            GuardRefusals::groups(),
        ))
    }

    async fn apply_group_change(
        &self,
        actor: &User,
        change: AccessChange,
    ) -> AppResult<AccessChangeOutcome> {
        let guard = self.group_change_guard(actor).await?;
        self.services
            .identity
            .groups
            .apply_access_change(change, guard)
            .await
    }

    fn group_not_found(group_id: &str) -> AppError {
        AppError::not_found_reason(refusal::NOT_FOUND, format!("group {group_id}"))
    }

    /// One page of groups by name, with member counts.
    pub async fn list_permission_groups(
        &self,
        actor: &User,
        limit: Option<usize>,
        offset: usize,
    ) -> AppResult<GroupPage> {
        self.require_group_reader(actor).await?;
        let limit = limit.unwrap_or(MAX_GROUP_PAGE).clamp(1, MAX_GROUP_PAGE);
        self.services
            .identity
            .groups
            .list_groups(limit, offset)
            .await
    }

    pub async fn get_permission_group(
        &self,
        actor: &User,
        group_id: &str,
    ) -> AppResult<PermissionGroup> {
        self.require_group_reader(actor).await?;
        self.services
            .identity
            .groups
            .get_group(group_id)
            .await?
            .ok_or_else(|| Self::group_not_found(group_id))
    }

    /// One page of a group's members by username.
    pub async fn list_permission_group_members(
        &self,
        actor: &User,
        group_id: &str,
        limit: Option<usize>,
        offset: usize,
    ) -> AppResult<GroupMemberPage> {
        self.require_group_reader(actor).await?;
        let limit = limit.unwrap_or(MAX_MEMBER_PAGE).clamp(1, MAX_MEMBER_PAGE);
        self.services
            .identity
            .groups
            .list_group_members(group_id, limit, offset)
            .await
    }

    pub async fn create_permission_group(
        &self,
        actor: &User,
        draft: GroupDraft,
    ) -> AppResult<PermissionGroup> {
        self.require_group_editor(actor).await?;
        let write = validated_group_write(Id::new().0, draft)?;
        let group_id = write.id.clone();
        self.apply_group_change(actor, AccessChange::CreateGroup(write))
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "permission_group",
            Some(group_id.clone()),
            ConfigurationChangeAction::Saved,
        )
        .await;
        self.services
            .identity
            .groups
            .get_group(&group_id)
            .await?
            .ok_or_else(|| Self::group_not_found(&group_id))
    }

    /// Replace a group's name, description and permissions. Returns the group
    /// and the members whose permissions may have changed.
    pub async fn update_permission_group(
        &self,
        actor: &User,
        group_id: &str,
        draft: GroupDraft,
    ) -> AppResult<(PermissionGroup, Vec<String>)> {
        self.require_group_editor(actor).await?;
        let write = validated_group_write(group_id.to_string(), draft)?;
        let outcome = self
            .apply_group_change(actor, AccessChange::UpdateGroup(write))
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "permission_group",
            Some(group_id.to_string()),
            ConfigurationChangeAction::Updated,
        )
        .await;
        let group = self
            .services
            .identity
            .groups
            .get_group(group_id)
            .await?
            .ok_or_else(|| Self::group_not_found(group_id))?;
        Ok((group, outcome.affected_user_ids))
    }

    /// Delete a group. Returns the users who were its members.
    pub async fn delete_permission_group(
        &self,
        actor: &User,
        group_id: &str,
    ) -> AppResult<Vec<String>> {
        self.require_group_editor(actor).await?;
        let outcome = self
            .apply_group_change(
                actor,
                AccessChange::DeleteGroup {
                    group_id: group_id.to_string(),
                },
            )
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "permission_group",
            Some(group_id.to_string()),
            ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(outcome.affected_user_ids)
    }

    /// Add users to a group by hand. Returns the users added.
    pub async fn add_permission_group_members(
        &self,
        actor: &User,
        group_id: &str,
        user_ids: Vec<String>,
    ) -> AppResult<Vec<String>> {
        self.require_group_editor(actor).await?;
        require_items_within_limit(user_ids.len())?;
        let outcome = self
            .apply_group_change(
                actor,
                AccessChange::AddGroupMembers {
                    group_id: group_id.to_string(),
                    user_ids: distinct(user_ids),
                },
            )
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "permission_group_members",
            Some(group_id.to_string()),
            ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(outcome.affected_user_ids)
    }

    /// Remove users' manual memberships of a group. Returns the users
    /// removed.
    pub async fn remove_permission_group_members(
        &self,
        actor: &User,
        group_id: &str,
        user_ids: Vec<String>,
    ) -> AppResult<Vec<String>> {
        self.require_group_editor(actor).await?;
        require_items_within_limit(user_ids.len())?;
        let outcome = self
            .apply_group_change(
                actor,
                AccessChange::RemoveGroupMembers {
                    group_id: group_id.to_string(),
                    user_ids: distinct(user_ids),
                },
            )
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "permission_group_members",
            Some(group_id.to_string()),
            ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(outcome.affected_user_ids)
    }

    /// Make a user's manual memberships exactly `group_ids`. Memberships
    /// from single sign-on stay. Returns the users whose permissions may have
    /// changed.
    pub async fn set_user_permission_groups(
        &self,
        actor: &User,
        user_id: &str,
        group_ids: Vec<String>,
    ) -> AppResult<Vec<String>> {
        self.require_group_editor(actor).await?;
        require_items_within_limit(group_ids.len())?;
        let outcome = self
            .apply_group_change(
                actor,
                AccessChange::SetUserManualGroups {
                    user_id: user_id.to_string(),
                    group_ids: distinct(group_ids),
                },
            )
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "user_groups",
            Some(user_id.to_string()),
            ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(outcome.affected_user_ids)
    }

    /// Each user's group memberships, keyed by user id, in one read.
    pub async fn permission_group_memberships_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>> {
        self.services
            .identity
            .groups
            .group_memberships_for_users(user_ids)
            .await
    }

    /// Where each permission a user holds comes from.
    pub async fn permission_sources_for_user(
        &self,
        user: &User,
    ) -> AppResult<Vec<PermissionSourceGrant>> {
        let own = self.load_own_user_authorization(user).await?;
        let memberships = self
            .services
            .identity
            .groups
            .group_memberships_for_users(std::slice::from_ref(&user.id))
            .await?
            .remove(&user.id)
            .unwrap_or_default();
        let group_ids = distinct(
            memberships
                .into_iter()
                .map(|membership| membership.group_id)
                .collect(),
        );
        let mut groups = self
            .services
            .identity
            .groups
            .groups_by_ids(&group_ids)
            .await?;
        groups.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(permission_sources(&own, &groups))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn group(id: &str, app: AppPermissionMask, all: LibraryPermissionMask) -> PermissionGroup {
        PermissionGroup {
            id: id.into(),
            name: id.to_uppercase(),
            description: String::new(),
            app_permissions: app,
            all_libraries_permissions: all,
            library_permissions: BTreeMap::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn names_are_trimmed_folded_and_bounded() {
        let write = validated_group_write(
            "g".into(),
            GroupDraft {
                name: "  Family Viewers ".into(),
                ..GroupDraft::default()
            },
        )
        .expect("valid name");
        assert_eq!(write.name, "Family Viewers");
        assert_eq!(write.name_key, "family viewers");
        for name in ["   ", "a\u{7}b", &"x".repeat(MAX_GROUP_NAME_CHARS + 1)] {
            let error = validated_group_write(
                "g".into(),
                GroupDraft {
                    name: name.to_string(),
                    ..GroupDraft::default()
                },
            )
            .expect_err("invalid name");
            assert_eq!(error.validation_reason(), Some(refusal::NAME_INVALID));
        }
    }

    #[test]
    fn library_masks_are_normalized_and_empty_ones_dropped() {
        let write = validated_group_write(
            "g".into(),
            GroupDraft {
                name: "Editors".into(),
                library_permissions: vec![
                    (
                        "lib-a".into(),
                        LibraryPermissionMask::MANAGE_TITLES.with_request_shadowing(),
                    ),
                    ("lib-b".into(), LibraryPermissionMask::NONE),
                ],
                all_libraries_permissions: LibraryPermissionMask::AUTO_APPROVE_REQUESTS
                    .with_request_shadowing(),
                ..GroupDraft::default()
            },
        )
        .expect("valid group");
        assert_eq!(
            write.library_permissions,
            BTreeMap::from([("lib-a".to_string(), LibraryPermissionMask::MANAGE_TITLES)])
        );
        assert_eq!(
            write.all_libraries_permissions,
            LibraryPermissionMask::AUTO_APPROVE_REQUESTS
        );
    }

    #[test]
    fn sources_name_the_user_and_each_group() {
        let own = UserAuthorization {
            app: AppPermissionMask::MANAGE_LISTS,
            libraries: HashMap::from([("lib-a".to_string(), LibraryPermissionMask::VIEW)]),
            ..UserAuthorization::default()
        };
        let lists = group(
            "lists",
            AppPermissionMask::MANAGE_LISTS,
            LibraryPermissionMask::NONE,
        );
        let mut viewers = group(
            "viewers",
            AppPermissionMask::NONE,
            LibraryPermissionMask::REQUEST,
        );
        viewers
            .library_permissions
            .insert("lib-b".into(), LibraryPermissionMask::VIEW);
        let grants = permission_sources(&own, &[lists, viewers]);

        let find = |app: Option<AppPermission>,
                    library: Option<LibraryPermission>,
                    library_id: Option<&str>| {
            grants
                .iter()
                .find(|grant| {
                    grant.app_permission == app
                        && grant.library_permission == library
                        && grant.library_id.as_deref() == library_id
                })
                .map(|grant| grant.sources.clone())
        };
        let group_source = |id: &str| PermissionSource::Group {
            group_id: id.into(),
            group_name: id.to_uppercase(),
        };
        assert_eq!(
            find(Some(AppPermission::ManageLists), None, None),
            Some(vec![PermissionSource::User, group_source("lists")])
        );
        assert_eq!(
            find(None, Some(LibraryPermission::Request), None),
            Some(vec![group_source("viewers")])
        );
        assert_eq!(
            find(None, Some(LibraryPermission::View), Some("lib-a")),
            Some(vec![PermissionSource::User])
        );
        assert_eq!(
            find(None, Some(LibraryPermission::Request), Some("lib-a")),
            Some(vec![group_source("viewers")])
        );
        assert_eq!(
            find(None, Some(LibraryPermission::View), Some("lib-b")),
            Some(vec![group_source("viewers")])
        );
        assert_eq!(find(None, Some(LibraryPermission::View), None), None);
    }
}
