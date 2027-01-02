import { useCallback, useState } from "react";
import { useClient } from "urql";
import {
  PermissionGroupsPanel,
  type PermissionGroupDraft,
  type PermissionGroupMembersView,
} from "@/components/views/settings/permission-groups-panel";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  addPermissionGroupMembersMutation,
  createPermissionGroupMutation,
  deletePermissionGroupMutation,
  removePermissionGroupMembersMutation,
  updatePermissionGroupMutation,
} from "@/lib/graphql/mutations";
import {
  permissionGroupMembersQuery,
  permissionGroupsQuery,
} from "@/lib/graphql/queries";
import type {
  LibraryRecord,
  PermissionGroupListEntry,
  PermissionGroupRecord,
  UserRecord,
} from "@/lib/types";
import { normalizeLibraryPermissionsForStorage } from "@/lib/utils/permissions";

/** The most groups and members one page shows; the server's own maximum. */
const GROUP_PAGE_SIZE = 200;

/** The groups list, page by page, kept by the users page so the user
 *  editor can offer the same groups. `refreshGroups` reloads the first
 *  page; `loadMoreGroups` appends the next one. */
export function usePermissionGroups() {
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const [groups, setGroups] = useState<PermissionGroupListEntry[]>([]);
  const [total, setTotal] = useState(0);
  const loadPage = useCallback(
    async (offset: number) => {
      try {
        const { data, error } = await client
          .query(
            permissionGroupsQuery,
            { limit: GROUP_PAGE_SIZE, offset },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        const page: PermissionGroupListEntry[] =
          data?.permissionGroups?.groups ?? [];
        setGroups((loaded) =>
          offset === 0 ? page : [...loaded.slice(0, offset), ...page],
        );
        setTotal(data?.permissionGroups?.total ?? 0);
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          { level: "ERROR" },
        );
      }
    },
    [client, setGlobalStatus, t],
  );
  const refreshGroups = useCallback(() => loadPage(0), [loadPage]);
  const loadMoreGroups = useCallback(
    () => loadPage(groups.length),
    [groups.length, loadPage],
  );
  return { groups, total, refreshGroups, loadMoreGroups };
}

function groupInput(draft: PermissionGroupDraft) {
  return {
    name: draft.name.trim(),
    description: draft.description.trim() || null,
    appPermissions: draft.appPermissions,
    allLibrariesPermissions: normalizeLibraryPermissionsForStorage(
      draft.allLibrariesPermissions,
    ),
    libraryPermissions: Object.entries(draft.libraryPermissions)
      .map(([libraryId, permissions]) => ({
        libraryId,
        permissions: normalizeLibraryPermissionsForStorage(permissions),
      }))
      .filter((grant) => grant.permissions.length > 0),
  };
}

export function PermissionGroupsContainer({
  groups,
  total,
  libraries,
  users,
  canEdit,
  onChanged,
  onLoadMoreGroups,
}: {
  groups: PermissionGroupListEntry[];
  total: number;
  onLoadMoreGroups: () => void;
  libraries: LibraryRecord[];
  users: UserRecord[];
  canEdit: boolean;
  /** Reloads the groups and the users after a change. */
  onChanged: () => Promise<void>;
}) {
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const [busy, setBusy] = useState(false);
  const [membersView, setMembersView] =
    useState<PermissionGroupMembersView | null>(null);

  const loadMembers = useCallback(
    async (group: PermissionGroupRecord, offset = 0) => {
      const { data, error } = await client
        .query(
          permissionGroupMembersQuery,
          { groupId: group.id, limit: GROUP_PAGE_SIZE, offset },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const page = data?.permissionGroupMembers?.members ?? [];
      const total = data?.permissionGroupMembers?.total ?? 0;
      setMembersView((view) => ({
        group,
        members:
          offset === 0 || view?.group.id !== group.id
            ? page
            : [...view.members.slice(0, offset), ...page],
        total,
      }));
    },
    [client],
  );

  const run = useCallback(
    async (
      work: () => Promise<void>,
      success: string | null,
      failureKey: string,
    ): Promise<boolean> => {
      setBusy(true);
      try {
        await work();
        if (success) {
          setGlobalStatus(success, { level: "SUCCESS" });
        }
        return true;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t(failureKey), t),
          { level: "ERROR" },
        );
        return false;
      } finally {
        setBusy(false);
      }
    },
    [setGlobalStatus, t],
  );

  const onSaveGroup = (groupId: string | null, draft: PermissionGroupDraft) =>
    run(
      async () => {
        const input = groupInput(draft);
        const { error } =
          groupId === null
            ? await client
                .mutation(createPermissionGroupMutation, { input })
                .toPromise()
            : await client
                .mutation(updatePermissionGroupMutation, {
                  input: { id: groupId, group: input },
                })
                .toPromise();
        if (error) throw error;
        await onChanged();
      },
      t(
        groupId === null
          ? "settings.groups.created"
          : "settings.groups.updated",
        { name: draft.name.trim() },
      ),
      groupId === null ? "status.failedToCreate" : "status.failedToUpdate",
    );

  const onDeleteGroup = async (entry: PermissionGroupListEntry) => {
    await run(
      async () => {
        const { error } = await client
          .mutation(deletePermissionGroupMutation, { id: entry.group.id })
          .toPromise();
        if (error) throw error;
        await onChanged();
      },
      t("settings.groups.deleted", { name: entry.group.name }),
      "status.failedToDelete",
    );
  };

  const onOpenMembers = async (group: PermissionGroupRecord) => {
    await run(() => loadMembers(group), null, "status.failedToLoad");
  };

  const changeMembers = async (
    groupId: string,
    userIds: string[],
    mutation: string,
  ) => {
    const group = membersView?.group;
    if (!group || group.id !== groupId) return;
    await run(
      async () => {
        const { error } = await client
          .mutation(mutation, { input: { groupId, userIds } })
          .toPromise();
        if (error) throw error;
        await loadMembers(group);
        await onChanged();
      },
      t("settings.groups.membersUpdated", { name: group.name }),
      "status.failedToUpdate",
    );
  };

  return (
    <PermissionGroupsPanel
      groups={groups}
      total={total}
      libraries={libraries}
      users={users}
      canEdit={canEdit}
      busy={busy}
      membersView={membersView}
      onSaveGroup={onSaveGroup}
      onDeleteGroup={onDeleteGroup}
      onOpenMembers={onOpenMembers}
      onCloseMembers={() => setMembersView(null)}
      onLoadMoreGroups={onLoadMoreGroups}
      onLoadMoreMembers={() => {
        const view = membersView;
        if (view) {
          void run(
            () => loadMembers(view.group, view.members.length),
            null,
            "status.failedToLoad",
          );
        }
      }}
      onAddMembers={(groupId, userIds) =>
        changeMembers(groupId, userIds, addPermissionGroupMembersMutation)
      }
      onRemoveMember={(groupId, userId) =>
        changeMembers(groupId, [userId], removePermissionGroupMembersMutation)
      }
    />
  );
}
