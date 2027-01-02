import {
  hasGraphQlErrorReason,
  userFacingGraphQlErrorMessage,
} from "../../../lib/graphql/error-message.ts";
import type * as React from "react";
import { useCallback, useEffect, useState } from "react";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  ExternalAccountInvitesContainer,
  notifyExternalAccountInviteSourcesChanged,
} from "@/components/containers/settings/external-account-invites-container";
import { MemberListPoliciesContainer } from "@/components/containers/settings/member-list-policies-container";
import {
  PermissionGroupsContainer,
  usePermissionGroups,
} from "@/components/containers/settings/permission-groups-container";
import { OidcClaimLinkControl } from "@/components/containers/settings/oidc-claim-link-control";
import { SettingsUsersSection } from "@/components/views/settings/settings-users-section";
import {
  createUserMutation,
  deleteUserMutation,
  resetUserMfaMutation,
  setUserAppPermissionsMutation,
  setUserLibraryPermissionsMutation,
  setUserLoginEnabledMutation,
  setUserPasswordMutation,
  setUserPermissionGroupsMutation,
} from "@/lib/graphql/mutations";
import {
  librariesQuery,
  securitySettingsQuery,
  settingsUsersQuery,
  singleSignOnSignInQuery,
} from "@/lib/graphql/queries";
import { useAuth } from "@/lib/hooks/use-auth";
import { useSubsystemOffered } from "@/lib/subsystems/use-subsystems";
import { useClient } from "urql";
import type { LibraryRecord, UserRecord } from "@/lib/types";
import { useTranslate } from "@/lib/context/translate-context";
import {
  type GlobalStatusOptions,
  useGlobalStatus,
} from "@/lib/context/global-status-context";
import {
  APP_PERMISSIONS,
  LIBRARY_PERMISSIONS,
  hasAppPermission,
  normalizeLibraryPermissionsForStorage,
} from "@/lib/utils/permissions";
import { FORM_VALIDATION_STATUS } from "@/lib/utils/status-toast";

type LibraryGrantDrafts = Record<string, string[]>;

/** The account as the editor sees it: the permissions stored on it, not
 *  what its groups add. */
type SettingsUserRow = Omit<
  UserRecord,
  "appPermissions" | "libraryPermissions"
> & {
  ownAppPermissions: string[];
  ownLibraryPermissions: UserRecord["libraryPermissions"];
};

function normalizePermissions(values: string[] | null | undefined): string[] {
  return Array.from(
    new Set((values ?? []).map((value) => value.trim()).filter(Boolean)),
  );
}

function grantsToDrafts(
  grants: UserRecord["libraryPermissions"] | null | undefined,
): LibraryGrantDrafts {
  return Object.fromEntries(
    (grants ?? []).map((grant) => [
      grant.libraryId,
      normalizeLibraryPermissionsForStorage(
        normalizePermissions(grant.permissions),
      ),
    ]),
  );
}

/** The server's refusal of a password shorter than the configured minimum. */
const PASSWORD_OUT_OF_RANGE_REASON = "SECURITY_PASSWORD_OUT_OF_RANGE";

/** A password the server finds too short is a form mistake like any other. */
function passwordRefusalStatus(error: unknown): GlobalStatusOptions {
  return hasGraphQlErrorReason(
    error,
    PASSWORD_OUT_OF_RANGE_REASON,
    "VALIDATION_ERROR",
  )
    ? FORM_VALIDATION_STATUS
    : { level: "ERROR" };
}

export function SettingsUsersContainer() {
  const listsOffered = useSubsystemOffered("LISTS");
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [singleSignOnConfigured, setSingleSignOnConfigured] = useState(false);
  useEffect(() => {
    let cancelled = false;
    void client
      .query<{ singleSignOnSignIn?: { displayName: string } | null }>(
        singleSignOnSignInQuery,
        {},
      )
      .toPromise()
      .then(({ data }) => {
        if (!cancelled)
          setSingleSignOnConfigured(Boolean(data?.singleSignOnSignIn));
      })
      .catch(() => {
        // Claim links stay hidden when this cannot load.
      });
    return () => {
      cancelled = true;
    };
  }, [client]);
  const { user: currentUser } = useAuth();
  const canManageLists = hasAppPermission(
    currentUser,
    APP_PERMISSIONS.manageLists,
  );
  const [settingsUsers, setSettingsUsers] = useState<UserRecord[]>([]);
  const [libraries, setLibraries] = useState<LibraryRecord[]>([]);
  const [newUsername, setNewUsername] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [newAppPermissions, setNewAppPermissions] = useState<string[]>([]);
  const [newLibraryPermissionDrafts, setNewLibraryPermissionDrafts] =
    useState<LibraryGrantDrafts>({});
  const [userPasswordDrafts, setUserPasswordDrafts] = useState<
    Record<string, string>
  >({});
  const [userAppPermissionDrafts, setUserAppPermissionDrafts] = useState<
    Record<string, string[]>
  >({});
  const [userLibraryPermissionDrafts, setUserLibraryPermissionDrafts] =
    useState<Record<string, LibraryGrantDrafts>>({});
  const [mutatingUserId, setMutatingUserId] = useState<string | null>(null);
  const [pendingDeleteUser, setPendingDeleteUser] = useState<UserRecord | null>(
    null,
  );
  const [pendingDisableUser, setPendingDisableUser] =
    useState<UserRecord | null>(null);
  const [pendingResetMfaUser, setPendingResetMfaUser] =
    useState<UserRecord | null>(null);
  const canManagePermissions =
    currentUser?.appPermissions?.includes(APP_PERMISSIONS.managePermissions) ??
    false;

  const updateUserPasswordDraft = useCallback(
    (userId: string, value: string) => {
      setUserPasswordDrafts((previous) => ({ ...previous, [userId]: value }));
    },
    [],
  );

  const updateNewLibraryPermissions = useCallback(
    (changes: LibraryGrantDrafts) => {
      setNewLibraryPermissionDrafts((previous) => ({
        ...previous,
        ...changes,
      }));
    },
    [],
  );

  const updateUserAppPermissionDraft = useCallback(
    (userId: string, permissions: string[]) => {
      setUserAppPermissionDrafts((previous) => ({
        ...previous,
        [userId]: permissions,
      }));
    },
    [],
  );

  const updateUserLibraryPermissionDrafts = useCallback(
    (userId: string, changes: LibraryGrantDrafts) => {
      setUserLibraryPermissionDrafts((previous) => {
        const grants = previous[userId] ?? {};
        return {
          ...previous,
          [userId]: {
            ...grants,
            ...changes,
          },
        };
      });
    },
    [],
  );

  const refreshUsers = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(
          settingsUsersQuery,
          { includeLinkedMediaServers: true },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const users = (data.users || []).map(
        ({
          ownAppPermissions,
          ownLibraryPermissions,
          ...user
        }: SettingsUserRow): UserRecord => ({
          ...user,
          appPermissions: normalizePermissions(ownAppPermissions),
          libraryPermissions: (ownLibraryPermissions ?? []).map((grant) => ({
            libraryId: grant.libraryId,
            permissions: normalizeLibraryPermissionsForStorage(
              normalizePermissions(grant.permissions),
            ),
          })),
        }),
      );
      setSettingsUsers(users);
      setUserAppPermissionDrafts(
        Object.fromEntries(
          users.map((user: UserRecord) => [user.id, [...user.appPermissions]]),
        ),
      );
      setUserLibraryPermissionDrafts(
        Object.fromEntries(
          users.map((user: UserRecord) => [
            user.id,
            grantsToDrafts(user.libraryPermissions),
          ]),
        ),
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  const refreshLibraries = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(librariesQuery, { facet: null, permission: "VIEW" })
        .toPromise();
      if (error) throw error;
      setLibraries((data?.libraries ?? []) as LibraryRecord[]);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  const {
    groups: permissionGroups,
    total: permissionGroupTotal,
    refreshGroups,
    loadMoreGroups,
  } = usePermissionGroups();

  useEffect(() => {
    void refreshUsers();
    void refreshLibraries();
    void refreshGroups();
  }, [refreshGroups, refreshLibraries, refreshUsers]);

  const refreshGroupsAndUsers = useCallback(async () => {
    await Promise.all([refreshGroups(), refreshUsers()]);
  }, [refreshGroups, refreshUsers]);

  const setUserGroups = async (user: UserRecord, groupIds: string[]) => {
    if (!canManagePermissions) {
      setGlobalStatus(t("status.managePermissionsRequired"));
      return;
    }
    setMutatingUserId(user.id);
    try {
      const { error } = await client
        .mutation(setUserPermissionGroupsMutation, {
          input: { userId: user.id, groupIds },
        })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(
        t("settings.groups.userGroupsUpdated", { name: user.username }),
        { level: "SUCCESS" },
      );
      await refreshGroupsAndUsers();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingUserId(null);
    }
  };

  const loadPasswordMinLength = useCallback(async () => {
    try {
      const result = await client.query(securitySettingsQuery, {}).toPromise();
      if (result.error) throw result.error;
      const minLength = result.data?.securitySettings?.passwordMinLength;
      return typeof minLength === "number" && minLength > 0 ? minLength : null;
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
      return null;
    }
  }, [client, setGlobalStatus, t]);

  const createUser = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const createdUsername = newUsername.trim();
    if (!createdUsername || !newPassword.trim()) {
      setGlobalStatus(t("status.userRequired"), FORM_VALIDATION_STATUS);
      return;
    }
    try {
      const { error } = await client
        .mutation(createUserMutation, {
          input: {
            username: createdUsername,
            password: newPassword,
            appPermissions: canManagePermissions ? newAppPermissions : [],
            libraryPermissions: canManagePermissions
              ? Object.entries(newLibraryPermissionDrafts)
                  .map(([libraryId, permissions]) => ({
                    libraryId,
                    permissions:
                      normalizeLibraryPermissionsForStorage(permissions),
                  }))
                  .filter((grant) => grant.permissions.length > 0)
              : [],
          },
        })
        .toPromise();
      if (error) throw error;
      setNewUsername("");
      setNewPassword("");
      setNewAppPermissions([]);
      setNewLibraryPermissionDrafts({});
      setGlobalStatus(t("user.created", { name: createdUsername }), {
        level: "SUCCESS",
      });
      await refreshUsers();
      notifyExternalAccountInviteSourcesChanged();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToCreate"), t),
        passwordRefusalStatus(error),
      );
    }
  };

  const setUserPassword = async (
    userId: string,
    passwordMinLength: number | null,
  ) => {
    const password = userPasswordDrafts[userId]?.trim();
    if (!password) {
      setGlobalStatus(t("status.passwordRequired"), FORM_VALIDATION_STATUS);
      return false;
    }
    if (passwordMinLength !== null && password.length < passwordMinLength) {
      setGlobalStatus(
        t("settings.passwordMinLengthError", { min: passwordMinLength }),
        FORM_VALIDATION_STATUS,
      );
      return false;
    }
    const updatedUserName =
      settingsUsers.find((candidate) => candidate.id === userId)?.username ??
      userId;
    setMutatingUserId(userId);
    try {
      const { error } = await client
        .mutation(setUserPasswordMutation, {
          input: {
            userId,
            password,
          },
        })
        .toPromise();
      if (error) throw error;
      setUserPasswordDrafts((previous) => ({
        ...previous,
        [userId]: "",
      }));
      setGlobalStatus(t("user.passwordUpdated", { name: updatedUserName }), {
        level: "SUCCESS",
      });
      await refreshUsers();
      return true;
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        passwordRefusalStatus(error),
      );
      return false;
    } finally {
      setMutatingUserId(null);
    }
  };

  const setUserAppPermissions = async (
    userId: string,
    permissions?: string[],
  ) => {
    if (!canManagePermissions) {
      setGlobalStatus(t("status.managePermissionsRequired"));
      return;
    }
    const resolvedPermissions = normalizePermissions(
      permissions ?? userAppPermissionDrafts[userId],
    );
    const updatedUserName =
      settingsUsers.find((candidate) => candidate.id === userId)?.username ??
      userId;
    setMutatingUserId(userId);
    try {
      const { error } = await client
        .mutation(setUserAppPermissionsMutation, {
          input: {
            userId,
            permissions: resolvedPermissions,
          },
        })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("user.permissionsUpdated", { name: updatedUserName }), {
        level: "SUCCESS",
      });
      await refreshUsers();
    } catch (error) {
      setUserAppPermissionDrafts((previous) => {
        const { [userId]: _rejected, ...rest } = previous;
        return rest;
      });
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingUserId(null);
    }
  };

  const setUserLibraryPermissions = async (
    userId: string,
    changes?: LibraryGrantDrafts,
  ) => {
    if (!canManagePermissions) {
      setGlobalStatus(t("status.managePermissionsRequired"));
      return;
    }
    const user = settingsUsers.find((candidate) => candidate.id === userId);
    const currentDrafts = userLibraryPermissionDrafts[userId] ?? {};
    const nextDrafts = {
      ...currentDrafts,
      ...Object.fromEntries(
        Object.entries(changes ?? {}).map(([libraryId, permissions]) => [
          libraryId,
          normalizePermissions(permissions),
        ]),
      ),
    };
    const grants = Object.entries(nextDrafts)
      .map(([grantLibraryId, grantPermissions]) => ({
        libraryId: grantLibraryId,
        permissions: normalizeLibraryPermissionsForStorage(grantPermissions),
      }))
      .filter((grant) => grant.permissions.length > 0);
    setMutatingUserId(userId);
    try {
      const { error } = await client
        .mutation(setUserLibraryPermissionsMutation, {
          input: { userId, grants },
        })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(
        t("user.permissionsUpdated", { name: user?.username ?? userId }),
        { level: "SUCCESS" },
      );
      await refreshUsers();
    } catch (error) {
      setUserLibraryPermissionDrafts((previous) => {
        const { [userId]: _rejected, ...rest } = previous;
        return rest;
      });
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingUserId(null);
    }
  };

  const applyUserLoginStatus = async (user: UserRecord, enabled: boolean) => {
    setMutatingUserId(user.id);
    try {
      const { error } = await client
        .mutation(setUserLoginEnabledMutation, {
          input: { userId: user.id, enabled },
        })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(
        t(enabled ? "status.userLoginEnabled" : "status.userLoginDisabled", {
          name: user.username,
        }),
      );
      await refreshUsers();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingUserId(null);
    }
  };

  const setUserLoginEnabled = async (user: UserRecord) => {
    if (user.loginEnabled) {
      setPendingDisableUser(user);
      return;
    }
    await applyUserLoginStatus(user, true);
  };

  const confirmDisableUser = async () => {
    if (!pendingDisableUser) return;
    await applyUserLoginStatus(pendingDisableUser, false);
    setPendingDisableUser(null);
  };

  const deleteUser = async (user: UserRecord) => {
    setPendingDeleteUser(user);
  };

  const resetUserMfa = async (user: UserRecord) => {
    setPendingResetMfaUser(user);
  };

  const confirmDeleteUser = async () => {
    if (!pendingDeleteUser) {
      return;
    }
    const user = pendingDeleteUser;
    setMutatingUserId(user.id);
    try {
      const { error } = await client
        .mutation(deleteUserMutation, {
          id: user.id,
        })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("status.userDeleted", { name: user.username }), {
        level: "SUCCESS",
      });
      await refreshUsers();
      setUserPasswordDrafts((previous) => {
        const next = { ...previous };
        delete next[user.id];
        return next;
      });
      setUserAppPermissionDrafts((previous) => {
        const next = { ...previous };
        delete next[user.id];
        return next;
      });
      setUserLibraryPermissionDrafts((previous) => {
        const next = { ...previous };
        delete next[user.id];
        return next;
      });
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToDelete"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingUserId(null);
      setPendingDeleteUser(null);
    }
  };

  const confirmResetUserMfa = async () => {
    if (!pendingResetMfaUser) {
      return;
    }
    const user = pendingResetMfaUser;
    setMutatingUserId(user.id);
    try {
      const { error } = await client
        .mutation(resetUserMfaMutation, {
          id: user.id,
        })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("user.mfaReset", { name: user.username }));
      await refreshUsers();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingUserId(null);
      setPendingResetMfaUser(null);
    }
  };

  return (
    <>
      <SettingsUsersSection
        renderOidcClaimLink={
          singleSignOnConfigured
            ? (user) =>
                user.isDefaultAdmin ? null : (
                  <OidcClaimLinkControl
                    userId={user.id}
                    username={user.username}
                  />
                )
            : undefined
        }
        settingsUsers={settingsUsers}
        libraries={libraries}
        externalAccountInvitesPanel={
          <ExternalAccountInvitesContainer showMediaServersLink />
        }
        memberListPoliciesPanel={
          listsOffered && canManageLists ? (
            <MemberListPoliciesContainer />
          ) : null
        }
        permissionGroupsPanel={
          <PermissionGroupsContainer
            groups={permissionGroups}
            total={permissionGroupTotal}
            onLoadMoreGroups={() => void loadMoreGroups()}
            libraries={libraries}
            users={settingsUsers}
            canEdit={canManagePermissions}
            onChanged={refreshGroupsAndUsers}
          />
        }
        permissionGroups={permissionGroups}
        permissionGroupTotal={permissionGroupTotal}
        loadMoreGroups={() => void loadMoreGroups()}
        setUserGroups={setUserGroups}
        newUsername={newUsername}
        setNewUsername={setNewUsername}
        newPassword={newPassword}
        setNewPassword={setNewPassword}
        loadPasswordMinLength={loadPasswordMinLength}
        appPermissions={Object.values(APP_PERMISSIONS)}
        libraryPermissions={Object.values(LIBRARY_PERMISSIONS)}
        newAppPermissions={newAppPermissions}
        newLibraryPermissionDrafts={newLibraryPermissionDrafts}
        canManagePermissions={canManagePermissions}
        setNewAppPermissions={setNewAppPermissions}
        updateNewLibraryPermissions={updateNewLibraryPermissions}
        createUser={createUser}
        userPasswordDrafts={userPasswordDrafts}
        userAppPermissionDrafts={userAppPermissionDrafts}
        userLibraryPermissionDrafts={userLibraryPermissionDrafts}
        updateUserPasswordDraft={updateUserPasswordDraft}
        updateUserAppPermissionDraft={updateUserAppPermissionDraft}
        updateUserLibraryPermissionDrafts={updateUserLibraryPermissionDrafts}
        mutatingUserId={mutatingUserId}
        setUserPassword={setUserPassword}
        setUserAppPermissions={setUserAppPermissions}
        setUserLibraryPermissions={setUserLibraryPermissions}
        setUserLoginEnabled={setUserLoginEnabled}
        deleteUser={deleteUser}
        resetUserMfa={resetUserMfa}
        currentUserId={currentUser?.id ?? null}
      />
      <ConfirmDialog
        open={pendingDisableUser !== null}
        contentId="settings-user-disable-login-dialog"
        title={t("settings.disableLogin")}
        description={
          pendingDisableUser
            ? t("settings.disableLoginConfirm", {
                name: pendingDisableUser.username,
              })
            : ""
        }
        confirmLabel={t("settings.disableLogin")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-user-disable-login-confirm"
        cancelButtonId="settings-user-disable-login-cancel"
        isBusy={mutatingUserId !== null}
        onConfirm={confirmDisableUser}
        onCancel={() => setPendingDisableUser(null)}
      />
      <ConfirmDialog
        open={pendingDeleteUser !== null}
        contentId="settings-user-delete-dialog"
        title={t("label.delete")}
        description={
          pendingDeleteUser
            ? [
                t("status.deletingUser", { name: pendingDeleteUser.username }),
                // Lists go with the member who followed them.
                t("status.deletingUserListsWarning"),
              ].join(" ")
            : ""
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-user-delete-confirm"
        cancelButtonId="settings-user-delete-cancel"
        isBusy={mutatingUserId !== null}
        onConfirm={confirmDeleteUser}
        onCancel={() => setPendingDeleteUser(null)}
      />
      <ConfirmDialog
        open={pendingResetMfaUser !== null}
        title={t("settings.resetMfa")}
        description={
          pendingResetMfaUser
            ? t("settings.resetMfaConfirm", {
                name: pendingResetMfaUser.username,
              })
            : ""
        }
        confirmLabel={t("settings.resetMfa")}
        cancelLabel={t("label.cancel")}
        isBusy={mutatingUserId !== null}
        onConfirm={confirmResetUserMfa}
        onCancel={() => setPendingResetMfaUser(null)}
      />
    </>
  );
}
