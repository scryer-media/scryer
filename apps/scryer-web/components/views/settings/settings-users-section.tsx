import * as React from "react";
import { Panel } from "@/components/common/panel";
import {
  KeyRound,
  Plus,
  Power,
  PowerOff,
  ShieldOff,
  Trash2,
  X,
  Save,
} from "lucide-react";
import { AddNewButton } from "@/components/common/add-new-button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { InfoHelp } from "@/components/common/info-help";
import {
  PermissionDropdowns,
  usePermissionLabel,
  type LibraryPermissionDrafts,
} from "@/components/common/permission-checkboxes";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  LibraryRecord,
  PermissionGroupGrants,
  PermissionGroupListEntry,
  PermissionSourceGrant,
  UserRecord,
} from "@/lib/types";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { permissionSources } from "@/lib/utils/permission-sources";
import { userAccountBadges } from "@/lib/utils/user-account-origin";
import { externalAccountProviderLabel } from "@/lib/constants/integration-providers";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  PANEL_INSET_CLASS,
  STACKED_BODY_CLASS,
  STACKED_CELL_CLASS,
  STACKED_HEADER_CLASS,
  STACKED_ROW_CLASS,
  STACKED_SPAN_CELL_CLASS,
  STACKED_TABLE_CLASS,
  STACKED_WIDE_CELL_CLASS,
} from "@/lib/utils/panel-styles";

const USERS_INSET_CLASS = `${PANEL_INSET_CLASS} p-3`;
/** Whether the element scrolls sideways, kept current as it resizes. */
function useOverflowsInline<T extends HTMLElement>() {
  const [element, setElement] = React.useState<T | null>(null);
  const [overflows, setOverflows] = React.useState(false);
  React.useEffect(() => {
    if (!element) return undefined;
    const measure = () =>
      setOverflows(element.scrollWidth > element.clientWidth + 1);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    const content = element.querySelector("table");
    if (content) observer.observe(content);
    return () => observer.disconnect();
  }, [element]);
  return [setElement, overflows] as const;
}

const USERS_TABLE_SHELL_CLASS = `${PANEL_INSET_CLASS} overflow-hidden`;
const USERS_TABLE_HEADER_ROW_CLASS =
  "border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]";
const USERS_TABLE_HEADER_CELL_CLASS = "font-semibold text-[var(--scry-muted2)]";
type SettingsUsersSectionProps = {
  settingsUsers: UserRecord[];
  libraries: LibraryRecord[];
  externalAccountInvitesPanel: React.ReactNode;
  memberListPoliciesPanel?: React.ReactNode;
  permissionGroupsPanel?: React.ReactNode;
  permissionGroups: PermissionGroupListEntry[];
  permissionGroupTotal: number;
  loadMoreGroups: () => void;
  setUserGroups: (user: UserRecord, groupIds: string[]) => Promise<void>;
  currentUserId?: string | null;
  appPermissions: string[];
  libraryPermissions: string[];
  newUsername: string;
  setNewUsername: (value: string) => void;
  newPassword: string;
  setNewPassword: (value: string) => void;
  loadPasswordMinLength: () => Promise<number | null>;
  newAppPermissions: string[];
  newLibraryPermissionDrafts: LibraryPermissionDrafts;
  canManagePermissions: boolean;
  setNewAppPermissions: (permissions: string[]) => void;
  updateNewLibraryPermissions: (changes: LibraryPermissionDrafts) => void;
  createUser: (event: React.FormEvent<HTMLFormElement>) => Promise<void> | void;
  userPasswordDrafts: Record<string, string>;
  userAppPermissionDrafts: Record<string, string[]>;
  userLibraryPermissionDrafts: Record<string, LibraryPermissionDrafts>;
  updateUserPasswordDraft: (userId: string, value: string) => void;
  updateUserAppPermissionDraft: (userId: string, permissions: string[]) => void;
  updateUserLibraryPermissionDrafts: (
    userId: string,
    changes: LibraryPermissionDrafts,
  ) => void;
  mutatingUserId: string | null;
  setUserPassword: (
    userId: string,
    passwordMinLength: number | null,
  ) => Promise<boolean> | boolean;
  setUserAppPermissions: (
    userId: string,
    permissions?: string[],
  ) => Promise<void> | void;
  setUserLibraryPermissions: (
    userId: string,
    changes?: LibraryPermissionDrafts,
  ) => Promise<void> | void;
  setUserLoginEnabled: (user: UserRecord) => Promise<void> | void;
  deleteUser: (user: UserRecord) => Promise<void> | void;
  resetUserMfa: (user: UserRecord) => Promise<void> | void;
  /** The single sign-on claim link control for a user, when single
   *  sign-on is set up. */
  renderOidcClaimLink?: (user: UserRecord) => React.ReactNode;
};

function CollapsiblePermissionSection({
  id,
  title,
  children,
}: {
  id?: string;
  title: string;
  children: React.ReactNode;
}) {
  return (
    <details
      id={id}
      className="group rounded-[10px] border border-[var(--scry-line2)] bg-[var(--scry-card2)] p-2.5"
    >
      <summary className="flex items-center text-sm font-medium text-[var(--scry-ink2)]">
        <span>{title}</span>
      </summary>
      <div className="mt-2">{children}</div>
    </details>
  );
}

/** A user's groups. Memberships from single sign-on show but cannot be
 *  removed here; the provider owns them. */
function UserGroupsEditor({
  user,
  groups,
  total,
  disabled,
  onLoadMore,
  onChange,
}: {
  user: UserRecord;
  groups: PermissionGroupListEntry[];
  total: number;
  disabled: boolean;
  onLoadMore: () => void;
  onChange: (groupIds: string[]) => void;
}) {
  const t = useTranslate();
  const memberships = user.groups ?? [];
  const manual = memberships
    .filter((membership) => membership.source.kind === "MANUAL")
    .map((membership) => membership.groupId);
  const fromSso = memberships.filter(
    (membership) => membership.source.kind === "OIDC",
  );
  const options = groups.map((entry) => ({
    value: entry.group.id,
    label: entry.group.name,
    id: selectorId("settings-user-groups", user.username, entry.group.name),
  }));
  // A group not loaded yet still shows when the user is in it.
  for (const membership of memberships) {
    if (
      membership.source.kind === "MANUAL" &&
      !options.some((option) => option.value === membership.groupId)
    ) {
      options.push({
        value: membership.groupId,
        label: membership.groupName,
        id: selectorId(
          "settings-user-groups",
          user.username,
          membership.groupName,
        ),
      });
    }
  }
  return (
    <div className="mt-2 space-y-1">
      <MultiSelectDropdown
        id={selectorId("settings-user-groups", user.username, "trigger")}
        options={options}
        selectedValues={manual}
        onSelectedValuesChange={onChange}
        triggerLabel={t("settings.groups.userGroups")}
        placeholder={t("settings.groups.userGroups")}
        disabled={disabled || options.length === 0}
      />
      {total > groups.length ? (
        <Button
          id={selectorId("settings-user-groups", user.username, "load-more")}
          type="button"
          variant="secondary"
          size="sm"
          disabled={disabled}
          onClick={onLoadMore}
        >
          {t("label.loadMore")}
        </Button>
      ) : null}
      {fromSso.length > 0 ? (
        <div className="flex flex-wrap gap-1">
          {fromSso.map((membership) => (
            <span
              key={membership.groupId}
              title={t("settings.groups.ssoManaged")}
              id={selectorId(
                "settings-user-sso-group",
                user.username,
                membership.groupName,
              )}
              data-ui="settings-user-sso-group"
              className="inline-flex items-center rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2 py-0.5 text-xs text-[var(--scry-muted2)]"
            >
              {membership.groupName} · {t("settings.groups.ssoBadge")}
            </span>
          ))}
        </div>
      ) : null}
    </div>
  );
}

/** Each group the user belongs to, once, with what it grants. A user can
 *  hold one group from several sources. */
function userGroupGrants(user: UserRecord): PermissionGroupGrants[] {
  const grants = new Map<string, PermissionGroupGrants>();
  for (const membership of user.groups ?? []) {
    if (membership.group) grants.set(membership.group.id, membership.group);
  }
  return [...grants.values()];
}

/** Where each of a user's permissions comes from, worked out when opened
 *  from what the account stores and what its groups grant, as the user's
 *  own memberships carry them. */
function UserPermissionSources({
  user,
  libraries,
}: {
  user: UserRecord;
  libraries: LibraryRecord[];
}) {
  const t = useTranslate();
  const label = usePermissionLabel();
  const [grants, setGrants] = React.useState<PermissionSourceGrant[] | null>(
    null,
  );
  const libraryNames = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library.name])),
    [libraries],
  );
  return (
    <details
      id={selectorId("settings-user-permission-sources", user.username)}
      className="mt-2"
      onToggle={(event) => {
        if ((event.currentTarget as HTMLDetailsElement).open) {
          setGrants(permissionSources(user, userGroupGrants(user)));
        }
      }}
    >
      <summary className="cursor-pointer text-xs text-[var(--scry-muted2)]">
        {t("settings.groups.sourcesTitle")}
      </summary>
      {grants === null ? null : grants.length === 0 ? (
        <p className="mt-1 text-xs text-[var(--scry-muted3)]">
          {t("settings.groups.sourcesEmpty")}
        </p>
      ) : (
        <ul className="mt-1 space-y-0.5 text-xs text-[var(--scry-muted2)]">
          {grants.map((grant) => {
            const permission = grant.appPermission ?? grant.libraryPermission;
            const scope =
              grant.libraryPermission === null
                ? null
                : grant.libraryId === null
                  ? t("settings.groups.allLibraries")
                  : (libraryNames.get(grant.libraryId) ?? null);
            const sources = grant.sources
              .map((source) =>
                source.groupId === null
                  ? t("settings.groups.sourceOwn")
                  : (source.groupName ?? ""),
              )
              .filter(Boolean)
              .join(", ");
            return (
              <li
                key={`${grant.appPermission ?? ""}:${grant.libraryPermission ?? ""}:${grant.libraryId ?? ""}`}
              >
                <span className="text-[var(--scry-ink2)]">
                  {permission ? label(permission) : ""}
                </span>
                {scope ? ` (${scope})` : null}
                {": "}
                {sources}
              </li>
            );
          })}
        </ul>
      )}
    </details>
  );
}

function AuthFactorStatusBadge({ enabled }: { enabled: boolean }) {
  const t = useTranslate();
  return (
    <span
      className={cn(
        "inline-flex min-w-24 items-center justify-center rounded-full border px-2 py-1 text-xs font-medium",
        enabled
          ? "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]"
          : "border-[var(--scry-border3)] bg-[var(--scry-inset)] text-[var(--scry-muted3)]",
      )}
    >
      {enabled ? t("settings.setUp") : t("settings.notSetUp")}
    </span>
  );
}

function UserLoginStatusBadge({ enabled }: { enabled: boolean }) {
  const t = useTranslate();
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-full border px-2 py-0.5 text-xs font-medium",
        enabled
          ? "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]"
          : "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
      )}
    >
      {t(enabled ? "settings.loginEnabled" : "settings.loginDisabled")}
    </span>
  );
}

const userRecordId = (user: UserRecord) => user.id;
const isRecoveryManagedUser = (user: UserRecord) =>
  user.username.toLowerCase() === "recovery-admin";
const canSetUserPassword = (user: UserRecord) =>
  user.accountKind !== "EXTERNAL_AUTO_PROVISIONED";

export function SettingsUsersSection({
  settingsUsers,
  libraries,
  currentUserId,
  appPermissions,
  libraryPermissions,
  newUsername,
  setNewUsername,
  newPassword,
  setNewPassword,
  loadPasswordMinLength,
  newAppPermissions,
  newLibraryPermissionDrafts,
  canManagePermissions,
  setNewAppPermissions,
  updateNewLibraryPermissions,
  createUser,
  userPasswordDrafts,
  userAppPermissionDrafts,
  userLibraryPermissionDrafts,
  updateUserPasswordDraft,
  updateUserAppPermissionDraft,
  updateUserLibraryPermissionDrafts,
  mutatingUserId,
  setUserPassword,
  setUserAppPermissions,
  setUserLibraryPermissions,
  setUserLoginEnabled,
  deleteUser,
  resetUserMfa,
  renderOidcClaimLink,
  externalAccountInvitesPanel,
  memberListPoliciesPanel,
  permissionGroupsPanel,
  permissionGroups,
  permissionGroupTotal,
  loadMoreGroups,
  setUserGroups,
}: SettingsUsersSectionProps) {
  const t = useTranslate();
  const [isCreateUserOpen, setIsCreateUserOpen] = React.useState(false);
  const [usersScrollRef, usersTableOverflows] =
    useOverflowsInline<HTMLDivElement>();
  const [passwordResetUser, setPasswordResetUser] =
    React.useState<UserRecord | null>(null);
  const [passwordResetEditorUserId, setPasswordResetEditorUserId] =
    React.useState<string | null>(null);
  const [passwordMinLength, setPasswordMinLength] = React.useState<
    number | null
  >(null);
  const isPasswordTooShort = (password: string) =>
    passwordMinLength !== null &&
    password.length > 0 &&
    password.length < passwordMinLength;
  const startPasswordReset = async (user: UserRecord) => {
    setPasswordMinLength(await loadPasswordMinLength());
    setPasswordResetEditorUserId(user.id);
  };

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: settingsUsers,
    recordId: userRecordId,
    contents: (user) => {
      const isOwnUser = currentUserId === user.id;
      const mutating = mutatingUserId === user.id;
      const actions: ItemMenuEntry[] = [];
      if (
        canSetUserPassword(user) &&
        !isOwnUser &&
        passwordResetEditorUserId !== user.id
      ) {
        actions.push({
          kind: "action",
          id: "reset-password",
          label: t("settings.resetPassword"),
          icon: KeyRound,
          disabled: mutating,
          onSelect: () => void startPasswordReset(user),
        });
      }
      if (!isOwnUser && (user.hasMfa || user.hasPasskey)) {
        actions.push({
          kind: "action",
          id: "reset-mfa",
          label: t("settings.resetMfa"),
          icon: ShieldOff,
          disabled: mutating,
          onSelect: () => void resetUserMfa(user),
        });
      }
      if (!isRecoveryManagedUser(user)) {
        actions.push({
          kind: "action",
          id: "login",
          label: t(
            user.loginEnabled
              ? "settings.disableLogin"
              : "settings.enableLogin",
          ),
          icon: user.loginEnabled ? PowerOff : Power,
          disabled: mutating || isOwnUser,
          onSelect: () => void setUserLoginEnabled(user),
        });
      }
      const remove: ItemMenuEntry[] = user.isDefaultAdmin
        ? []
        : [
            {
              kind: "action",
              id: "delete",
              label: t("label.delete"),
              icon: Trash2,
              tone: "danger",
              disabled: mutating || isOwnUser,
              onSelect: () => void deleteUser(user),
            },
          ];
      return {
        name: user.username,
        entries: joinMenuGroups([actions, remove]),
      };
    },
  });

  return (
    <div id="settings-users-section" className="space-y-4 text-sm">
      <Panel
        title={t("settings.knownUsers")}
        actions={
          isCreateUserOpen ? null : (
            <AddNewButton
              id="settings-user-create-open"
              size="header"
              icon={Plus}
              label={t("settings.createUser")}
              onClick={() => setIsCreateUserOpen(true)}
            />
          )
        }
      >
        <div className={USERS_TABLE_SHELL_CLASS}>
          <div
            ref={usersScrollRef}
            className="overflow-x-auto"
            data-users-pinned={usersTableOverflows ? "" : undefined}
          >
            <Table
              id="settings-users-table"
              {...menuGesture}
              overflow="visible"
              className={cn(
                STACKED_TABLE_CLASS,
                "table-fixed sm:min-w-[1180px]",
              )}
            >
              <TableHeader className={STACKED_HEADER_CLASS}>
                <TableRow className={USERS_TABLE_HEADER_ROW_CLASS}>
                  <TableHead
                    className={cn("w-44", USERS_TABLE_HEADER_CELL_CLASS)}
                  >
                    {t("settings.username")}
                  </TableHead>
                  <TableHead
                    className={cn("w-[32rem]", USERS_TABLE_HEADER_CELL_CLASS)}
                  >
                    {t("settings.permissions")}
                  </TableHead>
                  <TableHead
                    className={cn("w-28", USERS_TABLE_HEADER_CELL_CLASS)}
                  >
                    {t("settings.mfa")}
                  </TableHead>
                  <TableHead
                    className={cn("w-28", USERS_TABLE_HEADER_CELL_CLASS)}
                  >
                    {t("settings.passkey")}
                  </TableHead>
                  <TableHead
                    className={cn("w-72", USERS_TABLE_HEADER_CELL_CLASS)}
                  >
                    {t("settings.temporaryPassword")}
                  </TableHead>
                  <TableActionsHead
                    data-ui="settings-user-actions-head"
                    className={cn(
                      "w-44 text-right",
                      USERS_TABLE_HEADER_CELL_CLASS,
                    )}
                  >
                    {t("label.actions")}
                  </TableActionsHead>
                </TableRow>
              </TableHeader>
              <TableBody className={STACKED_BODY_CLASS}>
                {settingsUsers.length === 0 ? (
                  <TableRow className={STACKED_ROW_CLASS}>
                    <TableCell
                      colSpan={6}
                      className={cn(
                        STACKED_SPAN_CELL_CLASS,
                        "py-5 text-[var(--scry-muted3)]",
                      )}
                    >
                      {t("settings.noUsers")}
                    </TableCell>
                  </TableRow>
                ) : (
                  settingsUsers.map((user) => {
                    const isOwnUser = currentUserId === user.id;
                    const isRecoveryManaged = isRecoveryManagedUser(user);
                    const canSetPassword = canSetUserPassword(user);
                    const permissionControlsDisabled =
                      mutatingUserId === user.id || !canManagePermissions;
                    const appSelected =
                      userAppPermissionDrafts[user.id] ?? user.appPermissions;
                    const libraryDrafts =
                      userLibraryPermissionDrafts[user.id] ??
                      Object.fromEntries(
                        user.libraryPermissions.map((grant) => [
                          grant.libraryId,
                          grant.permissions,
                        ]),
                      );
                    return (
                      <TableRow
                        key={user.id}
                        id={selectorId("settings-user-row", user.username)}
                        data-ui="settings-user-table-row"
                        {...recordMenuItem(user.id)}
                        className={cn(STACKED_ROW_CLASS, RECORD_MENU_CLASS)}
                      >
                        <TableCell
                          data-label={t("settings.username")}
                          className={cn(STACKED_CELL_CLASS, "align-middle")}
                        >
                          <div className="text-lg font-semibold text-[var(--scry-ink2)]">
                            {user.username}
                          </div>
                          <div className="mt-1 flex flex-wrap gap-1">
                            <UserLoginStatusBadge enabled={user.loginEnabled} />
                            {userAccountBadges(
                              user,
                              t,
                              externalAccountProviderLabel,
                            ).map((badge) => (
                              <span
                                key={`${badge.kind}:${badge.label}`}
                                data-ui={
                                  badge.kind === "origin"
                                    ? "settings-user-account-origin"
                                    : "settings-user-linked-media-server"
                                }
                                className="inline-flex items-center rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2 py-0.5 text-xs font-medium text-[var(--scry-muted2)]"
                              >
                                {badge.label}
                              </span>
                            ))}
                          </div>
                          {user.passwordChangeRequired ? (
                            <div className="mt-1 text-xs text-[var(--scry-warning-text)]">
                              {t("settings.passwordChangeRequired")}
                            </div>
                          ) : null}
                        </TableCell>
                        <TableCell
                          data-label={t("settings.permissions")}
                          className={cn(
                            STACKED_WIDE_CELL_CLASS,
                            "align-middle",
                          )}
                        >
                          <CollapsiblePermissionSection
                            id={selectorId(
                              "settings-user-permissions",
                              user.username,
                              "section",
                            )}
                            title={t("uiAttr.Permissions")}
                          >
                            <PermissionDropdowns
                              libraries={libraries}
                              appPermissions={appPermissions}
                              libraryPermissions={libraryPermissions}
                              idPrefix={selectorId(
                                "settings-user-permissions",
                                user.username,
                              )}
                              selectedAppPermissions={appSelected}
                              selectedLibraryPermissions={libraryDrafts}
                              disabled={permissionControlsDisabled}
                              showSelectAll
                              onAppChange={(nextPermissions) => {
                                if (!canManagePermissions) return;
                                updateUserAppPermissionDraft(
                                  user.id,
                                  nextPermissions,
                                );
                                void setUserAppPermissions(
                                  user.id,
                                  nextPermissions,
                                );
                              }}
                              onLibraryChange={(changes) => {
                                if (!canManagePermissions) return;
                                updateUserLibraryPermissionDrafts(
                                  user.id,
                                  changes,
                                );
                                void setUserLibraryPermissions(
                                  user.id,
                                  changes,
                                );
                              }}
                            />
                            <UserGroupsEditor
                              user={user}
                              groups={permissionGroups}
                              total={permissionGroupTotal}
                              onLoadMore={loadMoreGroups}
                              disabled={permissionControlsDisabled}
                              onChange={(groupIds) =>
                                void setUserGroups(user, groupIds)
                              }
                            />
                            {renderOidcClaimLink?.(user)}
                            <UserPermissionSources
                              user={user}
                              libraries={libraries}
                            />
                          </CollapsiblePermissionSection>
                        </TableCell>
                        <TableCell
                          data-label={t("settings.mfa")}
                          className={cn(STACKED_CELL_CLASS, "align-middle")}
                        >
                          <AuthFactorStatusBadge enabled={user.hasMfa} />
                        </TableCell>
                        <TableCell
                          data-label={t("settings.passkey")}
                          className={cn(STACKED_CELL_CLASS, "align-middle")}
                        >
                          <AuthFactorStatusBadge enabled={user.hasPasskey} />
                        </TableCell>
                        <TableCell
                          data-label={t("settings.temporaryPassword")}
                          className={cn(
                            STACKED_WIDE_CELL_CLASS,
                            "align-middle",
                          )}
                        >
                          {canSetPassword && !isOwnUser ? (
                            passwordResetEditorUserId === user.id ? (
                              <div className="flex items-center gap-2">
                                <label
                                  className="sr-only"
                                  htmlFor={`new-password-${user.id}`}
                                >
                                  {t("settings.temporaryPassword")}
                                </label>
                                <div className="min-w-0 flex-1">
                                  <Input
                                    id={`new-password-${user.id}`}
                                    value={userPasswordDrafts[user.id] ?? ""}
                                    onChange={(event) =>
                                      updateUserPasswordDraft(
                                        user.id,
                                        event.target.value,
                                      )
                                    }
                                    placeholder={t(
                                      "form.newPasswordPlaceholder",
                                    )}
                                    type="password"
                                    autoComplete="new-password"
                                    ignorePasswordManagers
                                    minLength={passwordMinLength ?? undefined}
                                    aria-label={t("settings.temporaryPassword")}
                                    aria-invalid={isPasswordTooShort(
                                      userPasswordDrafts[user.id] ?? "",
                                    )}
                                    aria-describedby={
                                      isPasswordTooShort(
                                        userPasswordDrafts[user.id] ?? "",
                                      )
                                        ? `new-password-${user.id}-error`
                                        : undefined
                                    }
                                    disabled={mutatingUserId === user.id}
                                  />
                                  {isPasswordTooShort(
                                    userPasswordDrafts[user.id] ?? "",
                                  ) ? (
                                    <p
                                      id={`new-password-${user.id}-error`}
                                      className="mt-1 text-xs text-[var(--scry-danger-text)]"
                                    >
                                      {t("settings.passwordMinLengthError", {
                                        min: passwordMinLength,
                                      })}
                                    </p>
                                  ) : null}
                                </div>
                                <IconButton
                                  id={selectorId(
                                    "settings-user-update-password",
                                    user.username,
                                  )}
                                  label={t("label.save")}
                                  tone="enabled"
                                  onClick={() => setPasswordResetUser(user)}
                                  disabled={
                                    mutatingUserId === user.id ||
                                    !userPasswordDrafts[user.id]?.trim() ||
                                    isPasswordTooShort(
                                      userPasswordDrafts[user.id] ?? "",
                                    )
                                  }
                                >
                                  {mutatingUserId === user.id ? (
                                    <LoadingMark className="h-4 w-4" />
                                  ) : (
                                    <Save className="h-4 w-4" />
                                  )}
                                </IconButton>
                                <IconButton
                                  id={selectorId(
                                    "settings-user-cancel-password-reset",
                                    user.username,
                                  )}
                                  label={t("label.cancel")}
                                  tone="delete"
                                  onClick={() => {
                                    updateUserPasswordDraft(user.id, "");
                                    setPasswordResetEditorUserId(null);
                                  }}
                                  disabled={mutatingUserId === user.id}
                                >
                                  <X className="h-4 w-4" />
                                </IconButton>
                              </div>
                            ) : (
                              <Button
                                id={selectorId(
                                  "settings-user-reset-password",
                                  user.username,
                                )}
                                variant="primary"
                                size="sm"
                                onClick={() => void startPasswordReset(user)}
                                disabled={mutatingUserId === user.id}
                              >
                                <KeyRound className="h-3.5 w-3.5" />
                                {t("settings.resetPassword")}
                              </Button>
                            )
                          ) : (
                            <span className="text-sm text-[var(--scry-muted3)]">
                              N/A
                            </span>
                          )}
                        </TableCell>
                        <TableActionsCell
                          data-label={t("label.actions")}
                          data-ui="settings-user-actions-cell"
                          className={cn(
                            STACKED_CELL_CLASS,
                            "w-44 align-middle text-right",
                          )}
                        >
                          <div className="flex gap-2 sm:justify-end">
                            {!isOwnUser && (user.hasMfa || user.hasPasskey) ? (
                              <IconButton
                                id={selectorId(
                                  "settings-user-reset-mfa",
                                  user.username,
                                )}
                                label={t("settings.resetMfa")}
                                tone={
                                  user.loginEnabled ? "disabled" : "enabled"
                                }
                                onClick={() => void resetUserMfa(user)}
                                disabled={mutatingUserId === user.id}
                              >
                                <ShieldOff className="h-4 w-4" />
                              </IconButton>
                            ) : null}
                            {!isRecoveryManaged ? (
                              <IconButton
                                id={selectorId(
                                  "settings-user-login-status",
                                  user.username,
                                )}
                                label={t(
                                  user.loginEnabled
                                    ? "settings.disableLogin"
                                    : "settings.enableLogin",
                                )}
                                tone={
                                  user.loginEnabled ? "disabled" : "enabled"
                                }
                                onClick={() => void setUserLoginEnabled(user)}
                                disabled={
                                  mutatingUserId === user.id || isOwnUser
                                }
                              >
                                {user.loginEnabled ? (
                                  <PowerOff className="h-4 w-4" />
                                ) : (
                                  <Power className="h-4 w-4" />
                                )}
                              </IconButton>
                            ) : null}
                            {!user.isDefaultAdmin ? (
                              <IconButton
                                id={selectorId(
                                  "settings-user-delete",
                                  user.username,
                                )}
                                label={t("label.delete")}
                                tone="delete"
                                onClick={() => void deleteUser(user)}
                                disabled={
                                  mutatingUserId === user.id || isOwnUser
                                }
                              >
                                <Trash2 className="h-4 w-4" />
                              </IconButton>
                            ) : null}
                          </div>
                        </TableActionsCell>
                      </TableRow>
                    );
                  })
                )}
              </TableBody>
            </Table>
          </div>
        </div>
      </Panel>

      {isCreateUserOpen ? (
        <Panel title={t("settings.createUser")}>
          <form
            id="settings-user-create-form"
            className="space-y-4"
            onSubmit={createUser}
          >
            <div className="grid gap-3 md:grid-cols-2">
              <div>
                <Label
                  htmlFor="settings-user-username"
                  className="mb-2 flex min-h-5 items-center"
                >
                  {t("settings.username")}
                </Label>
                <Input
                  id="settings-user-username"
                  value={newUsername}
                  onChange={(event) => setNewUsername(event.target.value)}
                  placeholder={t("form.usernamePlaceholder")}
                  autoComplete="off"
                  required
                />
              </div>
              <div>
                <Label
                  htmlFor="settings-user-password"
                  className="mb-2 flex min-h-5 items-center gap-1.5"
                >
                  {t("settings.temporaryPassword")}
                  <InfoHelp
                    ariaLabel={t("settings.temporaryPassword")}
                    text={t("settings.temporaryPasswordHelp")}
                  />
                </Label>
                <Input
                  id="settings-user-password"
                  value={newPassword}
                  onChange={(event) => setNewPassword(event.target.value)}
                  placeholder={t("form.passwordPlaceholder")}
                  type="password"
                  autoComplete="new-password"
                  ignorePasswordManagers
                  required
                />
              </div>
            </div>
            {canManagePermissions ? (
              <div className={USERS_INSET_CLASS}>
                <Label className="mb-2 block text-[var(--scry-ink2)]">
                  {t("settings.permissions")}
                </Label>
                <PermissionDropdowns
                  libraries={libraries}
                  appPermissions={appPermissions}
                  libraryPermissions={libraryPermissions}
                  selectedAppPermissions={newAppPermissions}
                  selectedLibraryPermissions={newLibraryPermissionDrafts}
                  showSelectAll
                  onAppChange={setNewAppPermissions}
                  onLibraryChange={updateNewLibraryPermissions}
                />
              </div>
            ) : null}
            <div className="flex flex-wrap gap-2">
              <Button id="settings-user-create" type="submit">
                <Plus className="h-4 w-4" />
                {t("settings.createUser")}
              </Button>
              <Button
                type="button"
                variant="secondary"
                onClick={() => setIsCreateUserOpen(false)}
              >
                {t("label.cancel")}
              </Button>
            </div>
          </form>
        </Panel>
      ) : null}

      <ConfirmDialog
        open={passwordResetUser !== null}
        contentId="settings-user-temporary-password-dialog"
        title={t("settings.temporaryPasswordResetTitle")}
        description={t("settings.temporaryPasswordResetDescription", {
          name: passwordResetUser?.username ?? "",
        })}
        confirmLabel={t("settings.setTemporaryPassword")}
        cancelLabel={t("label.cancel")}
        confirmButtonVariant="destructive"
        isBusy={
          passwordResetUser !== null && mutatingUserId === passwordResetUser.id
        }
        onConfirm={async () => {
          if (!passwordResetUser) return;
          const saved = await setUserPassword(
            passwordResetUser.id,
            passwordMinLength,
          );
          if (saved) {
            setPasswordResetEditorUserId(null);
            setPasswordResetUser(null);
          }
        }}
        onCancel={() => setPasswordResetUser(null)}
      />

      {permissionGroupsPanel}
      {externalAccountInvitesPanel}
      {memberListPoliciesPanel}
      {itemMenu.element}
    </div>
  );
}
