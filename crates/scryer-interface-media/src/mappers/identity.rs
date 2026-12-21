use super::*;

pub fn from_user(user: User) -> UserPayload {
    from_user_with_auth_factor_status(user, scryer_application::UserAuthFactorStatus::default())
}

pub fn from_user_with_auth_factor_status(
    user: User,
    auth_factor_status: scryer_application::UserAuthFactorStatus,
) -> UserPayload {
    let login_status = user.login_status();
    let User {
        id,
        username,
        password_hash,
        password_change_required,
        account_kind,
        authorization,
        ..
    } = user;

    let app_permissions = authorization
        .app_permissions()
        .to_permissions()
        .into_iter()
        .map(AppPermissionValue::from_domain)
        .collect();
    let mut library_permissions = authorization
        .into_named_library_permissions()
        .into_iter()
        .map(
            |(library_id, permissions)| UserLibraryPermissionGrantPayload {
                library_id: library_id.into(),
                permissions: permissions
                    .with_request_shadowing()
                    .to_permissions()
                    .into_iter()
                    .map(LibraryPermissionValue::from_domain)
                    .collect(),
            },
        )
        .collect::<Vec<_>>();
    library_permissions
        .sort_by(|left, right| left.library_id.as_str().cmp(right.library_id.as_str()));

    UserPayload {
        id: id.into(),
        is_default_admin: username.eq_ignore_ascii_case("admin"),
        username,
        login_enabled: login_status.is_enabled(),
        has_password: password_hash.is_some(),
        password_change_required,
        has_mfa: auth_factor_status.has_mfa,
        has_passkey: auth_factor_status.has_passkey,
        account_kind: UserAccountKindValue::from_domain(account_kind),
        app_permissions,
        library_permissions,
    }
}

pub fn from_linked_account(account: scryer_domain::UserExternalAccount) -> LinkedAccountPayload {
    LinkedAccountPayload {
        id: account.id.into(),
        user_id: account.user_id.into(),
        provider: ExternalAccountProviderValue::from_domain(account.provider),
        connection_id: account.connection_id.into(),
        external_user_id: account.external_user_id,
        username: account.username,
        display_name: account.display_name,
        avatar_url: account.avatar_url,
        status: ExternalAccountStatusValue::from_domain(account.status),
        verified_at: account.verified_at,
        last_login_at: account.last_login_at,
        created_at: account.created_at,
        updated_at: account.updated_at,
    }
}

pub fn from_media_server_connection(
    connection: scryer_domain::MediaServerConnection,
) -> MediaServerConnectionPayload {
    let api_key_present = connection.api_key_present();
    let machine_id_present = connection.machine_id.is_some();
    let silo_detected = connection.is_silo();
    let emby_server_id_present = connection
        .emby_server_id
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty());
    MediaServerConnectionPayload {
        id: connection.id.into(),
        provider: MediaServerProviderValue::from_domain(connection.provider),
        display_name: connection.display_name,
        base_url: connection.base_url,
        external_url: connection.external_url,
        enabled: connection.enabled,
        login_enabled: connection.login_enabled,
        linking_enabled: connection.linking_enabled,
        auto_add_enabled: connection.auto_add_enabled,
        default_app_permissions: connection
            .default_app_permissions
            .to_permissions()
            .into_iter()
            .map(AppPermissionValue::from_domain)
            .collect(),
        default_library_grants: connection
            .default_library_grants
            .into_iter()
            .map(|grant| MediaServerDefaultLibraryGrantPayload {
                library_id: grant.library_id.into(),
                permissions: grant
                    .permissions
                    .with_request_shadowing()
                    .to_permissions()
                    .into_iter()
                    .map(LibraryPermissionValue::from_domain)
                    .collect(),
            })
            .collect(),
        machine_id_present,
        api_key_present,
        emby_server_id_present,
        emby_connect_enabled: connection.emby_connect_enabled,
        silo_detected,
        silo_api_url: connection.silo_api_url,
        path_mappings: connection
            .path_mappings
            .into_iter()
            .map(|mapping| MediaServerPathMappingPayload {
                source_path: mapping.source_path,
                destination_path: mapping.destination_path,
            })
            .collect(),
        // Filled in by the listing that reads sweep state alongside.
        watch_signal_sync: None,
        created_at: connection.created_at,
        updated_at: connection.updated_at,
    }
}

pub fn from_media_server_signal_sync_state(
    status: scryer_application::media_server_signals::MediaServerSignalSyncStatus,
) -> MediaServerWatchSignalSyncPayload {
    let state = status.state;
    MediaServerWatchSignalSyncPayload {
        last_started_at: state.last_started_at,
        last_clean_sweep_at: state.last_success_at,
        last_error: state.last_error,
        last_error_code: state.last_error_code,
        clean_sweep_stale: status.clean_sweep_stale,
        participant_count: state.participant_count,
        signal_count: state.signal_count,
    }
}

pub fn from_jellyfin_server_user(
    user: scryer_application::JellyfinServerUser,
) -> JellyfinServerUserPayload {
    JellyfinServerUserPayload {
        id: user.id,
        username: user.username,
        display_name: user.display_name,
        avatar_url: user.avatar_url,
    }
}

pub fn from_media_server_user(user: scryer_application::MediaServerUser) -> MediaServerUserPayload {
    MediaServerUserPayload {
        id: user.id,
        username: user.username,
        display_name: user.display_name,
        avatar_url: user.avatar_url,
    }
}

pub fn from_media_server_connection_account(
    account: scryer_application::MediaServerConnectionAccount,
) -> MediaServerConnectionAccountPayload {
    MediaServerConnectionAccountPayload {
        id: account.user.id,
        username: account.user.username,
        display_name: account.user.display_name,
        linked: account.linked,
    }
}

pub fn from_media_server_user_group(
    group: scryer_application::MediaServerUserGroup,
) -> MediaServerUserGroupPayload {
    MediaServerUserGroupPayload {
        connection_id: group.connection_id.into(),
        connection_name: group.connection_name,
        provider: ExternalAccountProviderValue::from_domain(group.provider),
        status: match group.status {
            scryer_application::MediaServerUserGroupStatus::Ready => {
                MediaServerUserGroupStatusValue::Ready
            }
            scryer_application::MediaServerUserGroupStatus::MissingCredentials => {
                MediaServerUserGroupStatusValue::MissingCredentials
            }
            scryer_application::MediaServerUserGroupStatus::Error => {
                MediaServerUserGroupStatusValue::Error
            }
        },
        error_message: group.error_message,
        users: group
            .users
            .into_iter()
            .map(from_media_server_user)
            .collect(),
    }
}

pub fn from_plex_server_discovery(
    server: scryer_application::PlexServerDiscovery,
) -> PlexServerDiscoveryPayload {
    PlexServerDiscoveryPayload {
        id: server.id,
        name: server.name,
    }
}

pub fn from_activity_event(event: ActivityEvent) -> ActivityEventPayload {
    ActivityEventPayload {
        id: event.id.into(),
        kind: ActivityKindValue::from_application(event.kind),
        severity: ActivitySeverityValue::from_application(event.severity),
        channels: event
            .channels
            .into_iter()
            .map(ActivityChannelValue::from_application)
            .collect(),
        actor_kind: event.actor_kind.into(),
        actor_user_id: event.actor_user_id.map(Into::into),
        actor_display_name: event.actor_display_name,
        title_id: event.title_id.map(Into::into),
        facet: event.facet.as_deref().and_then(MediaFacetValue::parse),
        episode_ids: event.episode_ids.into_iter().map(Into::into).collect(),
        release_name: event.release_name,
        message: event.message,
        occurred_at: event.occurred_at,
    }
}

fn library_grant_payloads(
    masks: impl IntoIterator<Item = (String, scryer_domain::LibraryPermissionMask)>,
) -> Vec<UserLibraryPermissionGrantPayload> {
    let mut grants = masks
        .into_iter()
        .map(
            |(library_id, permissions)| UserLibraryPermissionGrantPayload {
                library_id: library_id.into(),
                permissions: library_permission_values(permissions),
            },
        )
        .collect::<Vec<_>>();
    grants.sort_by(|left, right| left.library_id.as_str().cmp(right.library_id.as_str()));
    grants
}

fn library_permission_values(
    permissions: scryer_domain::LibraryPermissionMask,
) -> Vec<LibraryPermissionValue> {
    permissions
        .with_request_shadowing()
        .to_permissions()
        .into_iter()
        .map(LibraryPermissionValue::from_domain)
        .collect()
}

fn app_permission_values(permissions: scryer_domain::AppPermissionMask) -> Vec<AppPermissionValue> {
    permissions
        .to_permissions()
        .into_iter()
        .map(AppPermissionValue::from_domain)
        .collect()
}

/// The permissions stored on a user's own account, as the user editor reads
/// them.
pub fn own_app_permission_values(
    permissions: &scryer_domain::PermissionSet,
) -> Vec<AppPermissionValue> {
    app_permission_values(permissions.app)
}

/// The library rows stored on a user's own account, as the user editor reads
/// them.
pub fn own_library_permission_payloads(
    permissions: &scryer_domain::PermissionSet,
) -> Vec<UserLibraryPermissionGrantPayload> {
    library_grant_payloads(
        permissions
            .libraries
            .iter()
            .map(|(library_id, mask)| (library_id.clone(), *mask)),
    )
}

pub fn from_permission_group(group: scryer_domain::PermissionGroup) -> PermissionGroupPayload {
    PermissionGroupPayload {
        id: group.id.into(),
        name: group.name,
        description: group.description,
        app_permissions: app_permission_values(group.permissions.app),
        all_libraries_permissions: library_permission_values(group.permissions.all_libraries),
        library_permissions: library_grant_payloads(group.permissions.libraries),
        created_at: group.created_at,
        updated_at: group.updated_at,
    }
}

pub fn from_permission_group_page(
    page: scryer_application::GroupPage,
) -> PermissionGroupPagePayload {
    PermissionGroupPagePayload {
        groups: page
            .groups
            .into_iter()
            .map(|entry| PermissionGroupListEntryPayload {
                group: from_permission_group(entry.group),
                member_count: entry.member_count.unwrap_or_default(),
            })
            .collect(),
        // Parts the query did not select were not read, and their zero is
        // never sent.
        total: page.total.unwrap_or_default(),
    }
}

pub fn from_group_membership_source(
    source: scryer_domain::GroupMembershipSource,
) -> GroupMembershipSourcePayload {
    match source {
        scryer_domain::GroupMembershipSource::Manual => GroupMembershipSourcePayload {
            kind: GroupMembershipSourceKindValue::Manual,
            provider_id: None,
        },
        scryer_domain::GroupMembershipSource::Oidc { provider_id } => {
            GroupMembershipSourcePayload {
                kind: GroupMembershipSourceKindValue::Oidc,
                provider_id: Some(provider_id.into()),
            }
        }
    }
}

pub fn from_permission_group_member_page(
    page: scryer_application::GroupMemberPage,
) -> PermissionGroupMemberPagePayload {
    PermissionGroupMemberPagePayload {
        members: page
            .members
            .into_iter()
            .map(|member| PermissionGroupMemberPayload {
                user_id: member.user_id.into(),
                username: member.username,
                sources: member
                    .sources
                    .into_iter()
                    .map(from_group_membership_source)
                    .collect(),
            })
            .collect(),
        total: page.total.unwrap_or_default(),
    }
}

pub fn from_user_group_membership(
    membership: scryer_application::UserGroupMembership,
) -> UserGroupMembershipPayload {
    UserGroupMembershipPayload {
        group_id: membership.group_id.into(),
        group_name: membership.group_name,
        source: from_group_membership_source(membership.source),
    }
}

/// A group as the client sent it. Masks are normalized when stored.
pub fn group_draft_from_input(input: PermissionGroupInput) -> scryer_application::GroupDraft {
    scryer_application::GroupDraft {
        name: input.name,
        description: input.description.unwrap_or_default(),
        permissions: permission_set_from_values(
            input.app_permissions,
            input.all_libraries_permissions,
            input.library_permissions,
        ),
    }
}

/// An API key's permissions as the client sent them.
pub fn api_key_permissions_from_input(
    input: ApiKeyPermissionsInput,
) -> scryer_domain::PermissionSet {
    permission_set_from_values(
        input.app_permissions,
        input.all_libraries_permissions,
        input.library_permissions,
    )
}

fn permission_set_from_values(
    app_permissions: Vec<AppPermissionValue>,
    all_libraries_permissions: Vec<LibraryPermissionValue>,
    library_permissions: Vec<LibraryPermissionGrantInput>,
) -> scryer_domain::PermissionSet {
    scryer_domain::PermissionSet {
        app: scryer_domain::AppPermissionMask::from_permissions(
            app_permissions
                .into_iter()
                .map(AppPermissionValue::into_domain),
        ),
        all_libraries: scryer_domain::LibraryPermissionMask::from_permissions(
            all_libraries_permissions
                .into_iter()
                .map(LibraryPermissionValue::into_domain),
        ),
        libraries: library_permissions
            .into_iter()
            .map(|grant| {
                (
                    String::from(grant.library_id),
                    scryer_domain::LibraryPermissionMask::from_permissions(
                        grant
                            .permissions
                            .into_iter()
                            .map(LibraryPermissionValue::into_domain),
                    ),
                )
            })
            .collect(),
    }
}

/// An API key's non-secret metadata, with the permissions a limited key
/// holds.
pub fn from_api_key(key: scryer_application::ApiKeySummary, owner_username: &str) -> ApiKeyPayload {
    let (access_kind, permissions) = match key.access {
        scryer_application::ApiKeyAccess::Full => (
            ApiKeyAccessKindValue::Full,
            scryer_domain::PermissionSet::default(),
        ),
        scryer_application::ApiKeyAccess::Limited(permissions) => {
            (ApiKeyAccessKindValue::Limited, permissions)
        }
    };
    ApiKeyPayload {
        id: key.id.into(),
        actor: format!("api ({}) obo {owner_username}", key.label),
        label: key.label,
        expires_at: key.expires_at,
        revoked_at: key.revoked_at,
        last_used_at: key.last_used_at,
        created_at: key.created_at,
        provisioning_source: key.provisioning_source.as_str().to_owned(),
        access_kind,
        mcp_access: key.mcp_access,
        app_permissions: app_permission_values(permissions.app),
        all_libraries_permissions: library_permission_values(permissions.all_libraries),
        library_permissions: library_grant_payloads(permissions.libraries),
    }
}
