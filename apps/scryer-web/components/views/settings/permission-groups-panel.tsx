import * as React from "react";
import { Plus, Trash2, Users, Edit, CircleMinus } from "lucide-react";
import { AddNewButton } from "@/components/common/add-new-button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { Panel } from "@/components/common/panel";
import {
  AllLibrariesPermissionDropdown,
  PermissionDropdowns,
  usePermissionLabel,
  type LibraryPermissionDrafts,
} from "@/components/common/permission-checkboxes";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { IconButton } from "@/components/ui/icon-button";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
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
import { Textarea } from "@/components/ui/textarea";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  LibraryRecord,
  PermissionGroupListEntry,
  PermissionGroupMember,
  PermissionGroupRecord,
  UserRecord,
} from "@/lib/types";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";

/** What the group editor saves. */
export type PermissionGroupDraft = {
  name: string;
  description: string;
  appPermissions: string[];
  allLibrariesPermissions: string[];
  libraryPermissions: LibraryPermissionDrafts;
};

export function emptyPermissionGroupDraft(): PermissionGroupDraft {
  return {
    name: "",
    description: "",
    appPermissions: [],
    allLibrariesPermissions: [],
    libraryPermissions: {},
  };
}

export function permissionGroupDraftFrom(
  group: PermissionGroupRecord,
): PermissionGroupDraft {
  return {
    name: group.name,
    description: group.description,
    appPermissions: [...group.appPermissions],
    allLibrariesPermissions: [...group.allLibrariesPermissions],
    libraryPermissions: Object.fromEntries(
      group.libraryPermissions.map((grant) => [
        grant.libraryId,
        [...grant.permissions],
      ]),
    ),
  };
}

/** The members dialog: the members loaded so far, page by page, and the
 *  users who can be added. */
export type PermissionGroupMembersView = {
  group: PermissionGroupRecord;
  members: PermissionGroupMember[];
  total: number;
};

type PermissionGroupsPanelProps = {
  groups: PermissionGroupListEntry[];
  total: number;
  libraries: LibraryRecord[];
  users: UserRecord[];
  canEdit: boolean;
  busy: boolean;
  membersView: PermissionGroupMembersView | null;
  onSaveGroup: (
    groupId: string | null,
    draft: PermissionGroupDraft,
  ) => Promise<boolean>;
  onDeleteGroup: (entry: PermissionGroupListEntry) => Promise<void>;
  onOpenMembers: (group: PermissionGroupRecord) => Promise<void>;
  onCloseMembers: () => void;
  onLoadMoreGroups: () => void;
  onLoadMoreMembers: () => void;
  onAddMembers: (groupId: string, userIds: string[]) => Promise<void>;
  onRemoveMember: (groupId: string, userId: string) => Promise<void>;
};

function GroupPermissionSummary({ group }: { group: PermissionGroupRecord }) {
  const t = useTranslate();
  const label = usePermissionLabel();
  const lines: string[] = [];
  if (group.appPermissions.length > 0) {
    lines.push(
      t("settings.groups.summaryApp", {
        permissions: group.appPermissions.map(label).join(", "),
      }),
    );
  }
  if (group.allLibrariesPermissions.length > 0) {
    lines.push(
      t("settings.groups.summaryAllLibraries", {
        permissions: group.allLibrariesPermissions.map(label).join(", "),
      }),
    );
  }
  if (group.libraryPermissions.length > 0) {
    lines.push(
      t("settings.groups.summaryLibraries", {
        count: group.libraryPermissions.length,
      }),
    );
  }
  if (lines.length === 0) {
    lines.push(t("settings.groups.summaryNone"));
  }
  return (
    <div className="space-y-0.5 text-xs text-[var(--scry-muted2)]">
      {lines.map((line) => (
        <div key={line}>{line}</div>
      ))}
    </div>
  );
}

function PermissionGroupEditorDialog({
  open,
  groupId,
  initial,
  libraries,
  busy,
  onSave,
  onClose,
}: {
  open: boolean;
  groupId: string | null;
  initial: PermissionGroupDraft;
  libraries: LibraryRecord[];
  busy: boolean;
  onSave: (draft: PermissionGroupDraft) => Promise<boolean>;
  onClose: () => void;
}) {
  const t = useTranslate();
  const [draft, setDraft] = React.useState(initial);
  React.useEffect(() => {
    setDraft(initial);
  }, [initial]);
  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (await onSave(draft)) {
      onClose();
    }
  };
  return (
    <Dialog open={open} onOpenChange={(next) => (next ? null : onClose())}>
      <DialogContent
        id="settings-group-editor-dialog"
        className="sm:max-h-[90dvh] sm:max-w-3xl"
      >
        <form className="space-y-4" onSubmit={(event) => void submit(event)}>
          <DialogHeader>
            <DialogTitle>
              {groupId === null
                ? t("settings.groups.create")
                : t("settings.groups.edit")}
            </DialogTitle>
            <DialogDescription>
              {t("settings.groups.description")}
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-1">
            <Label htmlFor="settings-group-name">{t("label.name")}</Label>
            <Input
              id="settings-group-name"
              value={draft.name}
              maxLength={100}
              required
              disabled={busy}
              onChange={(event) =>
                setDraft((previous) => ({
                  ...previous,
                  name: event.target.value,
                }))
              }
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-group-description">
              {t("settings.groups.descriptionLabel")}
            </Label>
            <Textarea
              id="settings-group-description"
              value={draft.description}
              maxLength={500}
              rows={2}
              disabled={busy}
              onChange={(event) =>
                setDraft((previous) => ({
                  ...previous,
                  description: event.target.value,
                }))
              }
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-group-all-libraries-trigger">
              {t("settings.groups.allLibraries")}
            </Label>
            <AllLibrariesPermissionDropdown
              label={t("settings.groups.allLibraries")}
              selected={draft.allLibrariesPermissions}
              disabled={busy}
              idPrefix="settings-group"
              onChange={(next) =>
                setDraft((previous) => ({
                  ...previous,
                  allLibrariesPermissions: next,
                }))
              }
            />
          </div>
          <div className="space-y-1">
            <Label>{t("settings.permissions")}</Label>
            <PermissionDropdowns
              libraries={libraries}
              selectedAppPermissions={draft.appPermissions}
              selectedLibraryPermissions={draft.libraryPermissions}
              disabled={busy}
              showSelectAll
              idPrefix="settings-group-permissions"
              onAppChange={(next) =>
                setDraft((previous) => ({ ...previous, appPermissions: next }))
              }
              onLibraryChange={(changes) =>
                setDraft((previous) => ({
                  ...previous,
                  libraryPermissions: {
                    ...previous.libraryPermissions,
                    ...changes,
                  },
                }))
              }
            />
          </div>
          <DialogFooter>
            <Button
              id="settings-group-editor-cancel"
              type="button"
              variant="secondary"
              disabled={busy}
              onClick={onClose}
            >
              {t("label.cancel")}
            </Button>
            <Button
              id="settings-group-editor-save"
              type="submit"
              disabled={busy || draft.name.trim().length === 0}
            >
              {t("label.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

const groupEntryId = (entry: PermissionGroupListEntry) => entry.group.id;
const memberId = (member: PermissionGroupMember) => member.userId;
const NO_MEMBERS: readonly PermissionGroupMember[] = [];

function PermissionGroupMembersDialog({
  view,
  users,
  canEdit,
  busy,
  onAddMembers,
  onRemoveMember,
  onLoadMore,
  onClose,
}: {
  view: PermissionGroupMembersView | null;
  users: UserRecord[];
  canEdit: boolean;
  busy: boolean;
  onAddMembers: (groupId: string, userIds: string[]) => Promise<void>;
  onRemoveMember: (groupId: string, userId: string) => Promise<void>;
  onLoadMore: () => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const [toAdd, setToAdd] = React.useState<string[]>([]);
  const groupId = view?.group.id ?? null;
  React.useEffect(() => {
    setToAdd([]);
  }, [groupId]);
  const memberIds = new Set(view?.members.map((member) => member.userId));
  const candidates = users.filter((user) => !memberIds.has(user.id));
  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: view?.members ?? NO_MEMBERS,
    recordId: memberId,
    contents: (member) => ({
      name: member.username,
      entries: view
        ? [
            {
              kind: "action",
              id: "remove-member",
              label: t("settings.groups.removeMember"),
              icon: CircleMinus,
              tone: "danger",
              disabled: busy,
              onSelect: () => void onRemoveMember(view.group.id, member.userId),
            },
          ]
        : [],
    }),
  });
  return (
    <Dialog
      open={view !== null}
      onOpenChange={(next) => (next ? null : onClose())}
    >
      <DialogContent
        id="settings-group-members-dialog"
        className="sm:max-h-[90dvh] sm:max-w-xl"
      >
        <DialogHeader>
          <DialogTitle>
            {view
              ? t("settings.groups.membersTitle", { name: view.group.name })
              : ""}
          </DialogTitle>
          <DialogDescription className="sr-only">
            {t("settings.groups.members")}
          </DialogDescription>
        </DialogHeader>
        {view ? (
          <div className="space-y-3">
            {canEdit ? (
              <div className="flex items-center gap-2">
                <MultiSelectDropdown
                  id="settings-group-members-add-select"
                  className="min-w-0 flex-1"
                  options={candidates.map((user) => ({
                    value: user.id,
                    label: user.username,
                    id: selectorId("settings-group-members-add", user.username),
                  }))}
                  selectedValues={toAdd}
                  onSelectedValuesChange={setToAdd}
                  triggerLabel={t("settings.groups.addMembers")}
                  placeholder={t("settings.groups.addMembers")}
                  disabled={busy || candidates.length === 0}
                />
                <Button
                  id="settings-group-members-add"
                  type="button"
                  disabled={busy || toAdd.length === 0}
                  onClick={() => {
                    const userIds = toAdd;
                    setToAdd([]);
                    void onAddMembers(view.group.id, userIds);
                  }}
                >
                  {t("label.add")}
                </Button>
              </div>
            ) : null}
            {view.members.length === 0 ? (
              <p className="text-[var(--scry-muted3)]">
                {t("settings.groups.noMembers")}
              </p>
            ) : (
              <ul
                id="settings-group-members-list"
                className="divide-y divide-[var(--scry-line2)]"
                {...menuGesture}
              >
                {view.members.map((member) => {
                  const fromSso = member.sources.some(
                    (source) => source.kind === "OIDC",
                  );
                  const manual = member.sources.some(
                    (source) => source.kind === "MANUAL",
                  );
                  const removable = canEdit && manual;
                  return (
                    <li
                      key={member.userId}
                      id={selectorId("settings-group-member", member.username)}
                      {...(removable
                        ? recordMenuItem(member.userId)
                        : undefined)}
                      className={cn(
                        "flex items-center justify-between gap-2 py-1.5",
                        removable && RECORD_MENU_CLASS,
                      )}
                    >
                      <span className="flex min-w-0 items-center gap-2">
                        <span className="min-w-0 truncate">
                          {member.username}
                        </span>
                        {fromSso ? (
                          <span
                            className="inline-flex items-center rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2 py-0.5 text-xs text-[var(--scry-muted2)]"
                            title={t("settings.groups.ssoManaged")}
                          >
                            {t("settings.groups.ssoBadge")}
                          </span>
                        ) : null}
                      </span>
                      {removable ? (
                        <IconButton
                          id={selectorId(
                            "settings-group-member-remove",
                            member.username,
                          )}
                          type="button"
                          label={t("settings.groups.removeMember")}
                          disabled={busy}
                          onClick={() =>
                            void onRemoveMember(view.group.id, member.userId)
                          }
                        >
                          <CircleMinus className="h-4 w-4" />
                        </IconButton>
                      ) : null}
                    </li>
                  );
                })}
              </ul>
            )}
            {view.total > view.members.length ? (
              <div className="flex items-center gap-2">
                <p className="text-xs text-[var(--scry-muted3)]">
                  {t("settings.groups.membersMore", {
                    shown: view.members.length,
                    total: view.total,
                  })}
                </p>
                <Button
                  id="settings-group-members-load-more"
                  type="button"
                  variant="secondary"
                  size="sm"
                  disabled={busy}
                  onClick={onLoadMore}
                >
                  {t("label.loadMore")}
                </Button>
              </div>
            ) : null}
          </div>
        ) : null}
        {itemMenu.element}
      </DialogContent>
    </Dialog>
  );
}

export function PermissionGroupsPanel({
  groups,
  total,
  libraries,
  users,
  canEdit,
  busy,
  membersView,
  onSaveGroup,
  onDeleteGroup,
  onOpenMembers,
  onCloseMembers,
  onLoadMoreGroups,
  onLoadMoreMembers,
  onAddMembers,
  onRemoveMember,
}: PermissionGroupsPanelProps) {
  const t = useTranslate();
  const [editor, setEditor] = React.useState<{
    groupId: string | null;
    initial: PermissionGroupDraft;
  } | null>(null);
  const [pendingDelete, setPendingDelete] =
    React.useState<PermissionGroupListEntry | null>(null);
  const startEdit = (group: PermissionGroupRecord) =>
    setEditor({ groupId: group.id, initial: permissionGroupDraftFrom(group) });
  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: groups,
    recordId: groupEntryId,
    contents: (entry) => {
      const actions: ItemMenuEntry[] = [
        {
          kind: "action",
          id: "members",
          label: t("settings.groups.members"),
          icon: Users,
          disabled: busy,
          onSelect: () => void onOpenMembers(entry.group),
        },
      ];
      const remove: ItemMenuEntry[] = [];
      if (canEdit) {
        actions.push({
          kind: "action",
          id: "edit",
          label: t("settings.groups.edit"),
          icon: Edit,
          disabled: busy,
          onSelect: () => startEdit(entry.group),
        });
        remove.push({
          kind: "action",
          id: "delete",
          label: t("settings.groups.delete"),
          icon: Trash2,
          tone: "danger",
          disabled: busy,
          onSelect: () => setPendingDelete(entry),
        });
      }
      return {
        name: entry.group.name,
        entries: joinMenuGroups([actions, remove]),
      };
    },
  });
  return (
    <Panel
      id="settings-groups-panel"
      title={t("settings.groups.title")}
      description={t("settings.groups.description")}
      actions={
        canEdit ? (
          <AddNewButton
            id="settings-group-create-open"
            size="header"
            icon={Plus}
            label={t("settings.groups.create")}
            onClick={() =>
              setEditor({ groupId: null, initial: emptyPermissionGroupDraft() })
            }
          />
        ) : null
      }
    >
      <Table stacked id="settings-groups-table" {...menuGesture}>
        <TableHeader>
          <TableRow>
            <TableHead className="w-56">{t("label.name")}</TableHead>
            <TableHead>{t("settings.permissions")}</TableHead>
            <TableHead className="w-28">
              {t("settings.groups.members")}
            </TableHead>
            <TableActionsHead className="w-36 text-right">
              {t("label.actions")}
            </TableActionsHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {groups.length === 0 ? (
            <TableRow>
              <TableCell colSpan={4} className="py-5 text-[var(--scry-muted3)]">
                {t("settings.groups.empty")}
              </TableCell>
            </TableRow>
          ) : (
            groups.map((entry) => (
              <TableRow
                key={entry.group.id}
                id={selectorId("settings-group-row", entry.group.name)}
                data-ui="settings-group-table-row"
                {...recordMenuItem(entry.group.id)}
                className={RECORD_MENU_CLASS}
              >
                <TableCell className="align-middle">
                  <div className="font-semibold text-[var(--scry-ink2)]">
                    {entry.group.name}
                  </div>
                  {entry.group.description ? (
                    <div className="mt-0.5 text-xs text-[var(--scry-muted2)]">
                      {entry.group.description}
                    </div>
                  ) : null}
                </TableCell>
                <TableCell
                  data-label={t("settings.permissions")}
                  className="align-middle"
                >
                  <GroupPermissionSummary group={entry.group} />
                </TableCell>
                <TableCell
                  data-label={t("settings.groups.members")}
                  className="align-middle"
                >
                  {t("settings.groups.memberCount", {
                    count: entry.memberCount,
                  })}
                </TableCell>
                <TableActionsCell className="text-right">
                  <div className="flex justify-end gap-1">
                    <IconButton
                      id={selectorId(
                        "settings-group-members",
                        entry.group.name,
                      )}
                      type="button"
                      label={t("settings.groups.members")}
                      disabled={busy}
                      onClick={() => void onOpenMembers(entry.group)}
                    >
                      <Users className="h-4 w-4" />
                    </IconButton>
                    {canEdit ? (
                      <>
                        <IconButton
                          id={selectorId(
                            "settings-group-edit",
                            entry.group.name,
                          )}
                          type="button"
                          label={t("settings.groups.edit")}
                          disabled={busy}
                          onClick={() => startEdit(entry.group)}
                        >
                          <Edit className="h-4 w-4" />
                        </IconButton>
                        <IconButton
                          id={selectorId(
                            "settings-group-delete",
                            entry.group.name,
                          )}
                          type="button"
                          label={t("settings.groups.delete")}
                          disabled={busy}
                          onClick={() => setPendingDelete(entry)}
                        >
                          <Trash2 className="h-4 w-4" />
                        </IconButton>
                      </>
                    ) : null}
                  </div>
                </TableActionsCell>
              </TableRow>
            ))
          )}
        </TableBody>
      </Table>
      {total > groups.length ? (
        <div className="mt-2 flex items-center gap-2">
          <p className="text-xs text-[var(--scry-muted3)]">
            {t("settings.groups.groupsMore", {
              shown: groups.length,
              total,
            })}
          </p>
          <Button
            id="settings-groups-load-more"
            type="button"
            variant="secondary"
            size="sm"
            disabled={busy}
            onClick={onLoadMoreGroups}
          >
            {t("label.loadMore")}
          </Button>
        </div>
      ) : null}
      <PermissionGroupEditorDialog
        open={editor !== null}
        groupId={editor?.groupId ?? null}
        initial={editor?.initial ?? emptyPermissionGroupDraft()}
        libraries={libraries}
        busy={busy}
        onSave={(draft) => onSaveGroup(editor?.groupId ?? null, draft)}
        onClose={() => setEditor(null)}
      />
      <PermissionGroupMembersDialog
        view={membersView}
        users={users}
        canEdit={canEdit}
        busy={busy}
        onAddMembers={onAddMembers}
        onRemoveMember={onRemoveMember}
        onLoadMore={onLoadMoreMembers}
        onClose={onCloseMembers}
      />
      <ConfirmDialog
        open={pendingDelete !== null}
        contentId="settings-group-delete-dialog"
        title={t("settings.groups.delete")}
        description={
          pendingDelete
            ? t("settings.groups.deleteConfirm", {
                name: pendingDelete.group.name,
                count: pendingDelete.memberCount,
              })
            : ""
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-group-delete-confirm"
        cancelButtonId="settings-group-delete-cancel"
        isBusy={busy}
        onConfirm={async () => {
          if (pendingDelete) {
            await onDeleteGroup(pendingDelete);
          }
          setPendingDelete(null);
        }}
        onCancel={() => setPendingDelete(null)}
      />
      {itemMenu.element}
    </Panel>
  );
}
