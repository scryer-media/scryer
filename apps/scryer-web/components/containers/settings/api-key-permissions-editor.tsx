import {
  AllLibrariesPermissionDropdown,
  PermissionDropdowns,
} from "@/components/common/permission-checkboxes";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";
import type { LibraryRecord } from "@/lib/types";
import {
  everythingOffered,
  offeredAppPermissions,
  ownerLibraryIds,
  type ApiKeyPermissionDraft,
} from "@/lib/utils/api-key-permissions";
import type { PermissionUser } from "@/lib/utils/permissions";

/** Picks what an API key may do, from what its owner holds. */
export function ApiKeyPermissionsEditor({
  owner,
  libraries,
  draft,
  mcpAccess,
  disabled,
  idPrefix,
  onDraftChange,
  onMcpAccessChange,
}: {
  owner: PermissionUser;
  libraries: LibraryRecord[];
  draft: ApiKeyPermissionDraft;
  mcpAccess: boolean;
  disabled?: boolean;
  idPrefix: string;
  onDraftChange: (next: ApiKeyPermissionDraft) => void;
  onMcpAccessChange: (next: boolean) => void;
}) {
  const t = useTranslate();
  const held = ownerLibraryIds(owner);
  const ownedLibraries = libraries.filter((library) => held.has(library.id));
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Label htmlFor={`${idPrefix}-permissions-app-trigger`}>
          {t("settings.permissions")}
        </Label>
        <Button
          type="button"
          variant="outline"
          size="sm"
          id={`${idPrefix}-select-everything`}
          disabled={disabled}
          onClick={() => onDraftChange(everythingOffered(owner))}
        >
          {t("apiKeys.permissions.selectEverything")}
        </Button>
      </div>
      <p className="text-xs leading-5 text-[var(--scry-muted3)]">
        {t("apiKeys.permissions.description")}
      </p>
      <PermissionDropdowns
        libraries={ownedLibraries}
        appPermissions={offeredAppPermissions(owner)}
        selectedAppPermissions={draft.appPermissions}
        selectedLibraryPermissions={draft.libraryPermissions}
        disabled={disabled}
        idPrefix={`${idPrefix}-permissions`}
        onAppChange={(next) =>
          onDraftChange({ ...draft, appPermissions: next })
        }
        onLibraryChange={(changes) =>
          onDraftChange({
            ...draft,
            libraryPermissions: { ...draft.libraryPermissions, ...changes },
          })
        }
      />
      <div className="space-y-1">
        <Label htmlFor={`${idPrefix}-all-libraries-trigger`}>
          {t("settings.groups.allLibraries")}
        </Label>
        <AllLibrariesPermissionDropdown
          label={t("settings.groups.allLibraries")}
          selected={draft.allLibrariesPermissions}
          disabled={disabled}
          idPrefix={idPrefix}
          onChange={(next) =>
            onDraftChange({ ...draft, allLibrariesPermissions: next })
          }
        />
      </div>
      <CheckboxField
        id={`${idPrefix}-mcp-access`}
        label={t("apiKeys.permissions.mcpAccess")}
        description={t("apiKeys.permissions.mcpAccessDescription")}
        checked={mcpAccess}
        disabled={disabled}
        onCheckedChange={(checked) => onMcpAccessChange(checked === true)}
      />
    </div>
  );
}
