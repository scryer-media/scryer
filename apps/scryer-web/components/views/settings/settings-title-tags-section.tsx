import * as React from "react";
import { Panel } from "@/components/common/panel";
import { AlertTriangle, Edit, Plus, Trash2 } from "lucide-react";

import { AddNewButton } from "@/components/common/add-new-button";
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
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { cn } from "@/lib/utils";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  TitleTagDefinition,
  TitleTagDefinitionDraft,
} from "@/lib/types/title-tags";
import { selectorId } from "@/lib/utils/dom-ids";
import { PANEL_BODY_CLASS } from "@/lib/utils/panel-styles";

type SettingsTitleTagsSectionProps = {
  loading: boolean;
  loadError: boolean;
  saving: boolean;
  definitions: TitleTagDefinition[];
  draft: TitleTagDefinitionDraft;
  setDraft: React.Dispatch<React.SetStateAction<TitleTagDefinitionDraft>>;
  renameWarning: string | null;
  onDismissRenameWarning: () => void;
  saveDefinition: (event?: React.FormEvent<HTMLFormElement>) => void;
  deleteDefinition: (definitionId: string) => void;
  loadDefinitionById: (definitionId: string) => void;
  resetDraft: () => void;
  isEditorOpen: boolean;
  editorMode: "create" | "edit";
  startCreateDefinition: () => void;
  /**
   * Whether this viewer may change the vocabulary. Deciding which tags exist is
   * catalog configuration, exactly like a delay profile; deciding which titles
   * carry them is title management and is checked per library elsewhere. A
   * viewer without the permission still reads the list.
   */
  canManageCatalogSettings: boolean;
};

const TAG_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";

const definitionId = (definition: TitleTagDefinition) => definition.id;

export function SettingsTitleTagsSection({
  loading,
  loadError,
  saving,
  definitions,
  draft,
  setDraft,
  renameWarning,
  onDismissRenameWarning,
  saveDefinition,
  deleteDefinition,
  loadDefinitionById,
  resetDraft,
  isEditorOpen,
  editorMode,
  startCreateDefinition,
  canManageCatalogSettings,
}: SettingsTitleTagsSectionProps) {
  const t = useTranslate();
  const isEditing = editorMode === "edit";

  function updateField<K extends keyof TitleTagDefinitionDraft>(
    field: K,
    value: TitleTagDefinitionDraft[K],
  ) {
    setDraft((previous) => ({ ...previous, [field]: value }));
  }

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: definitions,
    recordId: definitionId,
    contents: (definition) => ({
      name: definition.label,
      entries: [
        {
          kind: "action",
          id: "edit",
          label: t("label.edit"),
          icon: Edit,
          onSelect: () => loadDefinitionById(definition.id),
        },
        { kind: "separator" },
        {
          kind: "action",
          id: "delete",
          label: t("label.delete"),
          icon: Trash2,
          tone: "danger",
          disabled: saving,
          onSelect: () => deleteDefinition(definition.id),
        },
      ],
    }),
  });

  return (
    <div id="settings-title-tags-section" className="space-y-4 text-sm">
      {loadError ? (
        <div className="rounded-[12px] border border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] p-3 text-sm text-[var(--scry-danger-text)]">
          {t("settings.titleTagsLoadError")}
        </div>
      ) : null}

      {/* A rename rewrites titles and delay profiles inside one transaction, but
          rule revisions are immutable. The counts name what still points at the
          old label so the operator can go and fix those rules by hand. */}
      {renameWarning ? (
        <div
          role="alert"
          className="flex items-start gap-2 rounded-[12px] border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3 text-sm text-[var(--scry-warning-text)]"
        >
          <AlertTriangle
            className="mt-0.5 h-4 w-4 shrink-0"
            aria-hidden="true"
          />
          <span className="min-w-0 flex-1">{renameWarning}</span>
          <button
            id="settings-title-tag-rename-warning-dismiss"
            type="button"
            onClick={onDismissRenameWarning}
            className="touch-target shrink-0 text-xs font-semibold underline"
          >
            {t("label.dismiss")}
          </button>
        </div>
      ) : null}

      <Panel
        actions={
          canManageCatalogSettings && (!isEditorOpen || isEditing) ? (
            <AddNewButton
              id="settings-title-tag-create"
              size="header"
              icon={Plus}
              label={t("settings.titleTagCreateNew")}
              onClick={startCreateDefinition}
              disabled={saving}
            />
          ) : null
        }
        title={t("settings.titleTagsExisting")}
        description={t("settings.titleTagsHelp")}
        flush
      >
        <div>
          {loading ? (
            <p
              className={`${PANEL_BODY_CLASS} text-sm ${TAG_MUTED_TEXT_CLASS}`}
            >
              {t("label.loading")}
            </p>
          ) : definitions.length === 0 ? (
            <p
              className={`${PANEL_BODY_CLASS} text-sm ${TAG_MUTED_TEXT_CLASS}`}
            >
              {t("settings.titleTagsNone")}
            </p>
          ) : (
            <div className="overflow-hidden">
              <Table
                stacked
                overflow="clip"
                layout="fixed"
                density="dense"
                {...(canManageCatalogSettings ? menuGesture : undefined)}
              >
                <TableHeader>
                  <TableRow className="border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]">
                    <TableHead
                      className={`w-[26%] font-semibold ${TAG_MUTED_TEXT_CLASS}`}
                    >
                      {t("settings.titleTagLabelLabel")}
                    </TableHead>
                    <TableHead
                      className={`font-semibold ${TAG_MUTED_TEXT_CLASS}`}
                    >
                      {t("settings.titleTagDescriptionLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-28 text-center font-semibold ${TAG_MUTED_TEXT_CLASS}`}
                    >
                      {t("settings.titleTagTitleCount")}
                    </TableHead>
                    <TableHead
                      className={`w-32 text-center font-semibold ${TAG_MUTED_TEXT_CLASS}`}
                    >
                      {t("settings.titleTagSeriesMovieCount")}
                    </TableHead>
                    {canManageCatalogSettings ? (
                      <TableActionsHead className="w-24">
                        {t("label.actions")}
                      </TableActionsHead>
                    ) : null}
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {definitions.map((definition) => (
                    <TableRow
                      data-ui="settings-table-row"
                      key={definition.id}
                      id={selectorId("settings-title-tag-row", definition.id)}
                      {...recordMenuItem(definition.id)}
                      className={cn(
                        "border-[var(--scry-border3)] hover:bg-[var(--scry-rowHover)]",
                        canManageCatalogSettings && RECORD_MENU_CLASS,
                      )}
                    >
                      <TableCell className="truncate font-medium text-[var(--scry-ink2)]">
                        {definition.label}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.titleTagDescriptionLabel")}
                        className={`truncate ${TAG_MUTED_TEXT_CLASS}`}
                      >
                        {definition.description?.trim() || "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.titleTagTitleCount")}
                        className="text-center tabular-nums text-[var(--scry-ink2)]"
                      >
                        {definition.titleCount}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.titleTagSeriesMovieCount")}
                        className="text-center tabular-nums text-[var(--scry-ink2)]"
                      >
                        {definition.seriesMovieCount}
                      </TableCell>
                      {canManageCatalogSettings ? (
                        <TableActionsCell className="w-24">
                          <div className="flex items-center justify-center gap-1">
                            <IconButton
                              id={selectorId(
                                "settings-title-tag-edit",
                                definition.id,
                              )}
                              label={t("label.edit")}
                              tone="edit"
                              onClick={() => loadDefinitionById(definition.id)}
                              title={t("label.edit")}
                            >
                              <Edit className="h-4 w-4" />
                            </IconButton>
                            <IconButton
                              id={selectorId(
                                "settings-title-tag-delete",
                                definition.id,
                              )}
                              label={t("label.delete")}
                              tone="delete"
                              onClick={() => deleteDefinition(definition.id)}
                              disabled={saving}
                            >
                              <Trash2 className="h-4 w-4" />
                            </IconButton>
                          </div>
                        </TableActionsCell>
                      ) : null}
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </div>
          )}
        </div>
      </Panel>

      {!canManageCatalogSettings ? null : isEditorOpen ? (
        <>
          <Panel
            title={
              isEditing
                ? t("settings.titleTagEdit")
                : t("settings.titleTagCreate")
            }
          >
            <form onSubmit={saveDefinition} className="space-y-4">
              <div className="space-y-1.5">
                <Label
                  className="text-[var(--scry-ink2)]"
                  htmlFor="title-tag-label"
                >
                  {t("settings.titleTagLabelLabel")}
                </Label>
                <Input
                  id="title-tag-label"
                  value={draft.label}
                  onChange={(event) => updateField("label", event.target.value)}
                  placeholder={t("settings.titleTagLabelPlaceholder")}
                  maxLength={64}
                />
                <p className={`text-xs ${TAG_MUTED_TEXT_CLASS}`}>
                  {t("settings.titleTagLabelHelp")}
                </p>
              </div>

              <div className="space-y-1.5">
                <Label
                  className="text-[var(--scry-ink2)]"
                  htmlFor="title-tag-description"
                >
                  {t("settings.titleTagDescriptionLabel")}
                </Label>
                <Input
                  id="title-tag-description"
                  value={draft.description}
                  onChange={(event) =>
                    updateField("description", event.target.value)
                  }
                  placeholder={t("settings.titleTagDescriptionPlaceholder")}
                />
              </div>

              <div className="flex flex-wrap gap-2 pt-2">
                <Button
                  id="settings-title-tag-save"
                  type="submit"
                  disabled={saving}
                >
                  {saving
                    ? t("label.saving")
                    : isEditing
                      ? t("label.save")
                      : t("settings.titleTagCreate")}
                </Button>
                <Button
                  id="settings-title-tag-cancel"
                  type="button"
                  variant="outline"
                  onClick={resetDraft}
                >
                  {t("label.cancel")}
                </Button>
              </div>
            </form>
          </Panel>
        </>
      ) : null}
      {itemMenu.element}
    </div>
  );
}
