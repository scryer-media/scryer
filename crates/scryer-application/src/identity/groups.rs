//! Group use cases: who may read and change groups, input checks, and the
//! change each one sends through the guarded write.

use std::collections::BTreeSet;

use scryer_domain::{
    AppPermission, AppPermissionMask, ConfigurationChangeAction, Id, PermissionGroup, User,
};

use super::guard::GuardRefusals;
use super::{
    AccessChange, GroupDraft, GroupListParts, GroupMemberPage, GroupPage,
    MAX_GROUP_DESCRIPTION_CHARS, MAX_GROUP_NAME_CHARS, MAX_GROUP_PAGE, MAX_ITEMS_PER_CHANGE,
    MAX_MEMBER_PAGE, MemberListParts, UserGroupMembership, refusal,
};
use crate::{AppError, AppResult, AppUseCase};
use std::collections::HashMap;

fn require_items_within_limit(count: usize) -> AppResult<()> {
    if count > MAX_ITEMS_PER_CHANGE {
        return Err(AppError::validation_refused(
            refusal::GroupRefusal::TooManyItems,
            format!("at most {MAX_ITEMS_PER_CHANGE} users or groups can be named at once"),
        ));
    }
    Ok(())
}

/// The draft as it is stored: name and description trimmed and checked,
/// permissions normalized.
fn validated_group(draft: GroupDraft) -> AppResult<GroupDraft> {
    let name = draft.name.trim().to_string();
    if name.is_empty()
        || name.chars().count() > MAX_GROUP_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(AppError::validation_refused(
            refusal::GroupRefusal::NameInvalid,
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
            refusal::GroupRefusal::DescriptionInvalid,
            format!(
                "a group description must have at most {MAX_GROUP_DESCRIPTION_CHARS} characters and no control characters"
            ),
        ));
    }
    require_items_within_limit(draft.permissions.libraries.len())?;
    Ok(GroupDraft {
        name,
        description,
        permissions: draft.permissions.normalized_for_storage(),
    })
}

fn distinct(ids: Vec<String>) -> Vec<String> {
    ids.into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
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
                crate::AuthorizationReason::ActionPermissionDenied,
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

    /// Check the editor, apply one group change and record it.
    async fn change_groups(
        &self,
        actor: &User,
        change: AccessChange,
        subject: &'static str,
        subject_id: &str,
        action: ConfigurationChangeAction,
    ) -> AppResult<Vec<String>> {
        self.require_group_editor(actor).await?;
        let outcome = self
            .apply_access_change(Some(actor), change, GuardRefusals::groups(), false)
            .await?;
        self.emit_configuration_changed_event(actor, subject, Some(subject_id.to_string()), action)
            .await;
        Ok(outcome.affected_user_ids)
    }

    fn group_not_found(group_id: &str) -> AppError {
        AppError::not_found_reason(refusal::GroupRefusal::NotFound, format!("group {group_id}"))
    }

    /// One page of groups by name, reading only the `parts` asked for.
    pub async fn list_permission_groups(
        &self,
        actor: &User,
        limit: Option<usize>,
        offset: usize,
        parts: GroupListParts,
    ) -> AppResult<GroupPage> {
        self.require_group_reader(actor).await?;
        let limit = limit.unwrap_or(MAX_GROUP_PAGE).clamp(1, MAX_GROUP_PAGE);
        self.services
            .identity
            .access
            .list_groups(limit, offset, parts)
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
            .access
            .groups_by_ids(&[group_id.to_string()])
            .await?
            .pop()
            .ok_or_else(|| Self::group_not_found(group_id))
    }

    /// One page of a group's members by username.
    pub async fn list_permission_group_members(
        &self,
        actor: &User,
        group_id: &str,
        limit: Option<usize>,
        offset: usize,
        parts: MemberListParts,
    ) -> AppResult<GroupMemberPage> {
        self.require_group_reader(actor).await?;
        let limit = limit.unwrap_or(MAX_MEMBER_PAGE).clamp(1, MAX_MEMBER_PAGE);
        self.services
            .identity
            .access
            .list_group_members(group_id, limit, offset, parts)
            .await
    }

    pub async fn create_permission_group(
        &self,
        actor: &User,
        draft: GroupDraft,
    ) -> AppResult<PermissionGroup> {
        let group = validated_group(draft)?;
        let group_id = Id::new().0;
        self.change_groups(
            actor,
            AccessChange::CreateGroup {
                group_id: group_id.clone(),
                group,
            },
            "permission_group",
            &group_id,
            ConfigurationChangeAction::Saved,
        )
        .await?;
        self.get_permission_group(actor, &group_id).await
    }

    /// Replace a group's name, description and permissions.
    pub async fn update_permission_group(
        &self,
        actor: &User,
        group_id: &str,
        draft: GroupDraft,
    ) -> AppResult<PermissionGroup> {
        let group = validated_group(draft)?;
        self.change_groups(
            actor,
            AccessChange::UpdateGroup {
                group_id: group_id.to_string(),
                group,
            },
            "permission_group",
            group_id,
            ConfigurationChangeAction::Updated,
        )
        .await?;
        self.get_permission_group(actor, group_id).await
    }

    /// Delete a group; returns its former members.
    pub async fn delete_permission_group(
        &self,
        actor: &User,
        group_id: &str,
    ) -> AppResult<Vec<String>> {
        self.change_groups(
            actor,
            AccessChange::DeleteGroup {
                group_id: group_id.to_string(),
            },
            "permission_group",
            group_id,
            ConfigurationChangeAction::Deleted,
        )
        .await
    }

    /// Add users to a group by hand; returns the users whose membership
    /// changed.
    pub async fn add_permission_group_members(
        &self,
        actor: &User,
        group_id: &str,
        user_ids: Vec<String>,
    ) -> AppResult<Vec<String>> {
        require_items_within_limit(user_ids.len())?;
        self.change_groups(
            actor,
            AccessChange::AddGroupMembers {
                group_id: group_id.to_string(),
                user_ids: distinct(user_ids),
            },
            "permission_group_members",
            group_id,
            ConfigurationChangeAction::Updated,
        )
        .await
    }

    /// Remove users' manual memberships of a group; returns the users whose
    /// membership changed.
    pub async fn remove_permission_group_members(
        &self,
        actor: &User,
        group_id: &str,
        user_ids: Vec<String>,
    ) -> AppResult<Vec<String>> {
        require_items_within_limit(user_ids.len())?;
        self.change_groups(
            actor,
            AccessChange::RemoveGroupMembers {
                group_id: group_id.to_string(),
                user_ids: distinct(user_ids),
            },
            "permission_group_members",
            group_id,
            ConfigurationChangeAction::Updated,
        )
        .await
    }

    /// Make a user's manual memberships exactly `group_ids`. Memberships
    /// from single sign-on stay.
    pub async fn set_user_permission_groups(
        &self,
        actor: &User,
        user_id: &str,
        group_ids: Vec<String>,
    ) -> AppResult<()> {
        require_items_within_limit(group_ids.len())?;
        self.change_groups(
            actor,
            AccessChange::SetUserManualGroups {
                user_id: user_id.to_string(),
                group_ids: distinct(group_ids),
            },
            "user_groups",
            user_id,
            ConfigurationChangeAction::Updated,
        )
        .await
        .map(drop)
    }

    /// The groups with these ids, with all their permissions, in one read.
    /// The caller has already decided the actor may see them: they are the
    /// groups of users the actor was shown.
    pub async fn permission_groups_by_ids(
        &self,
        group_ids: &[String],
    ) -> AppResult<Vec<PermissionGroup>> {
        self.services.identity.access.groups_by_ids(group_ids).await
    }

    /// Each user's group memberships, keyed by user id, in one read.
    pub async fn permission_group_memberships_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>> {
        self.services
            .identity
            .access
            .group_memberships_for_users(user_ids)
            .await
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use scryer_domain::{LibraryPermissionMask, PermissionSet};
    use std::collections::BTreeMap;

    #[test]
    fn names_are_trimmed_and_bounded() {
        let group = validated_group(GroupDraft {
            name: "  Family Viewers ".into(),
            ..GroupDraft::default()
        })
        .expect("valid name");
        assert_eq!(group.name, "Family Viewers");
        assert_eq!(super::super::group_name_key(&group.name), "family viewers");
        for name in ["   ", "a\u{7}b", &"x".repeat(MAX_GROUP_NAME_CHARS + 1)] {
            let error = validated_group(GroupDraft {
                name: name.to_string(),
                ..GroupDraft::default()
            })
            .expect_err("invalid name");
            assert_eq!(
                error.validation_reason(),
                Some(refusal::GroupRefusal::NameInvalid.code())
            );
        }
    }

    #[test]
    fn library_masks_are_normalized_and_empty_ones_dropped() {
        let group = validated_group(GroupDraft {
            name: "Editors".into(),
            permissions: PermissionSet {
                libraries: BTreeMap::from([
                    (
                        "lib-a".to_string(),
                        LibraryPermissionMask::MANAGE_TITLES.with_request_shadowing(),
                    ),
                    ("lib-b".to_string(), LibraryPermissionMask::NONE),
                ]),
                all_libraries: LibraryPermissionMask::AUTO_APPROVE_REQUESTS
                    .with_request_shadowing(),
                ..PermissionSet::default()
            },
            ..GroupDraft::default()
        })
        .expect("valid group");
        assert_eq!(
            group.permissions.libraries,
            BTreeMap::from([("lib-a".to_string(), LibraryPermissionMask::MANAGE_TITLES)])
        );
        assert_eq!(
            group.permissions.all_libraries,
            LibraryPermissionMask::AUTO_APPROVE_REQUESTS
        );
    }
}
