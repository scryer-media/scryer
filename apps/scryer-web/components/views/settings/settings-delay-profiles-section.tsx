import * as React from "react";
import { Panel } from "@/components/common/panel";
import { Edit, Plus, Trash2 } from "lucide-react";
import { AddNewButton } from "@/components/common/add-new-button";
import { InfoHelp } from "@/components/common/info-help";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { RenderBooleanIcon } from "@/components/common/boolean-icon";
import { FacetSelect, FacetTags } from "@/components/common/facet-select";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import { CheckboxField } from "@/components/ui/checkbox";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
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
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import type { LibraryRecord } from "@/lib/types";
import type {
  DelayProfileDraft,
  ParsedDelayProfile,
} from "@/lib/types/delay-profiles";
import {
  applyDelayProfileProtocolMode,
  DELAY_PROFILE_PROTOCOL_MODES,
  delayProfileNeedsFacets,
  delayProfileProtocolMode,
  FACET_OPTIONS,
  type DelayProfileProtocolMode,
} from "@/lib/utils/delay-profiles";
import { selectorId } from "@/lib/utils/dom-ids";
import { PANEL_BODY_CLASS } from "@/lib/utils/panel-styles";

type SettingsDelayProfilesSectionProps = {
  loading: boolean;
  saving: boolean;
  profiles: ParsedDelayProfile[];
  libraries: LibraryRecord[];
  parseError: string;
  draft: DelayProfileDraft;
  setDraft: React.Dispatch<React.SetStateAction<DelayProfileDraft>>;
  saveProfile: (event?: React.FormEvent<HTMLFormElement>) => void;
  deleteProfile: (profileId: string) => void;
  loadProfileById: (profileId: string) => void;
  resetDraft: () => void;
  isEditorOpen: boolean;
  editorMode: "create" | "edit";
  startCreateProfile: () => void;
};

const delayProfileId = (profile: ParsedDelayProfile) => profile.id;

const DELAY_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";
const DELAY_TABLE_HEADER_CELL_CLASS =
  "text-center font-semibold text-[var(--scry-muted3)]";

function protocolModeLabelKey(mode: DelayProfileProtocolMode) {
  return `settings.delayProfileProtocolMode.${mode}`;
}

type DelayProfileHelpLabelProps = {
  htmlFor?: string;
  label: string;
  help: string;
};

function DelayProfileHelpLabel({
  htmlFor,
  label,
  help,
}: DelayProfileHelpLabelProps) {
  return (
    <div className="flex items-center gap-1.5">
      <Label className="text-[var(--scry-ink2)]" htmlFor={htmlFor}>
        {label}
      </Label>
      <InfoHelp text={help} ariaLabel={help} />
    </div>
  );
}

export function SettingsDelayProfilesSection({
  loading,
  saving,
  profiles,
  libraries,
  parseError,
  draft,
  setDraft,
  saveProfile,
  deleteProfile,
  loadProfileById,
  resetDraft,
  isEditorOpen,
  editorMode,
  startCreateProfile,
}: SettingsDelayProfilesSectionProps) {
  const t = useTranslate();

  const isEditing = editorMode === "edit";
  const libraryNameById = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library.name])),
    [libraries],
  );
  // Only libraries the profile's facets can reach are offered.
  const pickableLibraries = React.useMemo(
    () =>
      draft.applies_to_facets.length === 0
        ? libraries
        : libraries.filter((library) =>
            draft.applies_to_facets.includes(library.facet),
          ),
    [draft.applies_to_facets, libraries],
  );
  const libraryLabel = (libraryIds: string[]) =>
    libraryIds.length === 0
      ? t("libraryFilter.all")
      : libraryIds
          .map(
            (libraryId) =>
              libraryNameById.get(libraryId) ??
              t("settings.delayProfileUnknownLibrary"),
          )
          .join(", ");

  function updateField<K extends keyof DelayProfileDraft>(
    field: K,
    value: DelayProfileDraft[K],
  ) {
    setDraft((prev) => ({ ...prev, [field]: value }));
  }

  function parseIntegerInput(raw: string) {
    const nextValue = sanitizeDigits(raw);
    return nextValue === "" ? 0 : Number(nextValue);
  }

  function updateProtocolMode(mode: DelayProfileProtocolMode) {
    setDraft((prev) => applyDelayProfileProtocolMode(prev, mode));
  }

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: profiles,
    recordId: delayProfileId,
    contents: (profile) => ({
      name: profile.name,
      entries: [
        {
          kind: "action",
          id: "edit",
          label: t("label.edit"),
          icon: Edit,
          onSelect: () => loadProfileById(profile.id),
        },
        { kind: "separator" },
        {
          kind: "action",
          id: "delete",
          label: t("label.delete"),
          icon: Trash2,
          tone: "danger",
          disabled: saving,
          onSelect: () => deleteProfile(profile.id),
        },
      ],
    }),
  });

  return (
    <div id="settings-delay-profiles-section" className="space-y-4 text-sm">
      {parseError && (
        <div className="rounded-[12px] border border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] p-3 text-sm text-[var(--scry-danger-text)]">
          {parseError}
        </div>
      )}

      <Panel
        actions={
          !isEditorOpen || editorMode === "edit" ? (
            <AddNewButton
              id="settings-delay-profile-create"
              size="header"
              icon={Plus}
              label={t("settings.delayProfileCreateNew")}
              onClick={startCreateProfile}
              disabled={saving}
            />
          ) : null
        }
        title={t("settings.delayProfileExisting")}
        flush
      >
        <div>
          {loading ? (
            <p
              className={`${PANEL_BODY_CLASS} text-sm ${DELAY_MUTED_TEXT_CLASS}`}
            >
              {t("label.loading")}
            </p>
          ) : profiles.length === 0 ? (
            <p
              className={`${PANEL_BODY_CLASS} text-sm ${DELAY_MUTED_TEXT_CLASS}`}
            >
              {t("settings.delayProfileNone")}
            </p>
          ) : (
            <div className="overflow-hidden">
              <Table
                stacked
                overflow="clip"
                layout="fixed"
                density="dense"
                {...menuGesture}
              >
                <TableHeader>
                  <TableRow className="border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]">
                    <TableHead
                      className={`w-[14%] font-semibold ${DELAY_MUTED_TEXT_CLASS}`}
                    >
                      {t("settings.delayProfileNameLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-28 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileUsenetDelay")}
                    </TableHead>
                    <TableHead
                      className={`w-28 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileTorrentDelay")}
                    </TableHead>
                    <TableHead
                      className={`w-32 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileProtocolModeLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-24 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileMinAge")}
                    </TableHead>
                    <TableHead
                      className={`w-32 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileBypassLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-[14%] ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileFacetsLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-[14%] ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileLibrariesLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-24 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfilePriorityLabel")}
                    </TableHead>
                    <TableHead
                      className={`w-24 ${DELAY_TABLE_HEADER_CELL_CLASS}`}
                    >
                      {t("settings.delayProfileEnabledLabel")}
                    </TableHead>
                    <TableActionsHead className="w-24">
                      {t("label.actions")}
                    </TableActionsHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {profiles.map((profile) => (
                    <TableRow
                      data-ui="settings-table-row"
                      key={profile.id}
                      id={selectorId("settings-delay-profile-row", profile.id)}
                      {...recordMenuItem(profile.id)}
                      className={cn(
                        "border-[var(--scry-border3)] hover:bg-[var(--scry-rowHover)]",
                        RECORD_MENU_CLASS,
                      )}
                    >
                      <TableCell className="truncate font-medium text-[var(--scry-ink2)]">
                        {profile.name}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileUsenetDelay")}
                        className={`text-center ${DELAY_MUTED_TEXT_CLASS}`}
                      >
                        {t("wanted.timeMinutes", {
                          minutes: profile.usenet_delay_minutes,
                        })}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileTorrentDelay")}
                        className={`text-center ${DELAY_MUTED_TEXT_CLASS}`}
                      >
                        {t("wanted.timeMinutes", {
                          minutes: profile.torrent_delay_minutes,
                        })}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileProtocolModeLabel")}
                        className="text-center text-[var(--scry-ink2)]"
                      >
                        {t(
                          protocolModeLabelKey(
                            delayProfileProtocolMode(profile),
                          ),
                        )}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileMinAge")}
                        className="text-center"
                      >
                        {profile.min_age_minutes > 0
                          ? t("wanted.timeMinutes", {
                              minutes: profile.min_age_minutes,
                            })
                          : "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileBypassLabel")}
                        className="text-center"
                      >
                        {profile.bypass_score_threshold != null
                          ? `≥ ${profile.bypass_score_threshold}`
                          : "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileFacetsLabel")}
                        className="text-center"
                      >
                        <FacetTags
                          className="justify-center max-sm:justify-start"
                          values={profile.applies_to_facets}
                          emptyLabel={
                            profile.facets_unreadable
                              ? "—"
                              : t("settings.delayProfileAllFacets")
                          }
                        />
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileLibrariesLabel")}
                        className={`truncate text-center ${DELAY_MUTED_TEXT_CLASS}`}
                        title={libraryLabel(profile.library_ids)}
                      >
                        {libraryLabel(profile.library_ids)}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfilePriorityLabel")}
                        className="text-center"
                      >
                        {profile.priority}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.delayProfileEnabledLabel")}
                        className="text-center"
                      >
                        <RenderBooleanIcon
                          value={profile.enabled}
                          label={`${t("settings.delayProfileEnabledLabel")}: ${profile.name}`}
                        />
                      </TableCell>
                      <TableActionsCell className="w-24">
                        <div className="flex items-center justify-center gap-1">
                          <IconButton
                            id={selectorId(
                              "settings-delay-profile-edit",
                              profile.id,
                            )}
                            label={t("label.edit")}
                            tone="edit"
                            onClick={() => loadProfileById(profile.id)}
                            title={t("label.load")}
                          >
                            <Edit className="h-4 w-4" />
                          </IconButton>
                          <IconButton
                            id={selectorId(
                              "settings-delay-profile-delete",
                              profile.id,
                            )}
                            label={t("label.delete")}
                            tone="delete"
                            onClick={() => deleteProfile(profile.id)}
                            disabled={saving}
                          >
                            <Trash2 className="h-4 w-4" />
                          </IconButton>
                        </div>
                      </TableActionsCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </div>
          )}
        </div>
      </Panel>

      {isEditorOpen ? (
        <>
          <Panel
            title={
              isEditing
                ? t("settings.delayProfileEdit")
                : t("settings.delayProfileCreate")
            }
          >
            <form onSubmit={saveProfile} className="space-y-4">
              {/* Name */}
              <div className="space-y-1.5">
                <Label className="text-[var(--scry-ink2)]" htmlFor="dp-name">
                  {t("settings.delayProfileNameLabel")}
                </Label>
                <Input
                  id="dp-name"
                  value={draft.name}
                  onChange={(e) => updateField("name", e.target.value)}
                  placeholder={t("settings.delayProfileNamePlaceholder")}
                />
              </div>

              {/* Protocol delays */}
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                {draft.enable_usenet ? (
                  <div className="space-y-1.5">
                    <DelayProfileHelpLabel
                      htmlFor="dp-usenet-delay"
                      label={t("settings.delayProfileUsenetDelay")}
                      help={t("settings.delayProfileUsenetDelayHelp")}
                    />
                    <Input
                      id="dp-usenet-delay"
                      {...integerInputProps}
                      value={draft.usenet_delay_minutes}
                      onChange={(e) =>
                        updateField(
                          "usenet_delay_minutes",
                          parseIntegerInput(e.target.value),
                        )
                      }
                    />
                  </div>
                ) : null}
                {draft.enable_torrent ? (
                  <div className="space-y-1.5">
                    <DelayProfileHelpLabel
                      htmlFor="dp-torrent-delay"
                      label={t("settings.delayProfileTorrentDelay")}
                      help={t("settings.delayProfileTorrentDelayHelp")}
                    />
                    <Input
                      id="dp-torrent-delay"
                      {...integerInputProps}
                      value={draft.torrent_delay_minutes}
                      onChange={(e) =>
                        updateField(
                          "torrent_delay_minutes",
                          parseIntegerInput(e.target.value),
                        )
                      }
                    />
                  </div>
                ) : null}
              </div>

              {/* Protocol mode */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  label={t("settings.delayProfileProtocolModeLabel")}
                  help={t("settings.delayProfileProtocolModeHelp")}
                />
                <RadioGroup
                  className="flex flex-wrap gap-4"
                  value={delayProfileProtocolMode(draft)}
                  onValueChange={(value) =>
                    updateProtocolMode(value as DelayProfileProtocolMode)
                  }
                >
                  {DELAY_PROFILE_PROTOCOL_MODES.map((mode) => (
                    <label
                      key={mode}
                      htmlFor={selectorId(
                        "settings-delay-profile-preferred",
                        mode,
                      )}
                      className="flex items-center gap-2 text-sm text-[var(--scry-ink2)]"
                    >
                      <RadioGroupItem
                        id={selectorId(
                          "settings-delay-profile-preferred",
                          mode,
                        )}
                        value={mode}
                      />
                      {t(protocolModeLabelKey(mode))}
                    </label>
                  ))}
                </RadioGroup>
              </div>

              {/* Minimum age (usenet) */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  htmlFor="dp-min-age"
                  label={t("settings.delayProfileMinAge")}
                  help={t("settings.delayProfileMinAgeHelp")}
                />
                <Input
                  id="dp-min-age"
                  {...integerInputProps}
                  value={draft.min_age_minutes}
                  onChange={(e) =>
                    updateField(
                      "min_age_minutes",
                      parseIntegerInput(e.target.value),
                    )
                  }
                />
              </div>

              <CheckboxField
                id="settings-delay-profile-bypass-highest-quality"
                checked={draft.bypass_if_highest_quality}
                onCheckedChange={(checked) =>
                  updateField("bypass_if_highest_quality", checked === true)
                }
                label={t("settings.delayProfileBypassHighestQualityLabel")}
                labelAccessory={
                  <InfoHelp
                    text={t("settings.delayProfileBypassHighestQualityHelp")}
                    ariaLabel={t(
                      "settings.delayProfileBypassHighestQualityHelp",
                    )}
                  />
                }
                className="items-start text-[var(--scry-ink2)]"
                checkboxClassName="mt-0.5"
              />

              {/* Bypass score threshold */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  htmlFor="dp-bypass"
                  label={t("settings.delayProfileBypassLabel")}
                  help={t("settings.delayProfileBypassHelp")}
                />
                <Input
                  id="dp-bypass"
                  {...integerInputProps}
                  value={draft.bypass_score_threshold ?? ""}
                  onChange={(e) => {
                    const val = sanitizeDigits(e.target.value);
                    updateField(
                      "bypass_score_threshold",
                      val === "" ? null : Number(val),
                    );
                  }}
                  placeholder={t("settings.delayProfileBypassPlaceholder")}
                />
              </div>

              {/* Applies to facets */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  label={t("settings.delayProfileFacetsLabel")}
                  help={t("settings.delayProfileFacetsHelp")}
                />
                <FacetSelect
                  idPrefix="settings-delay-profile-facet"
                  values={FACET_OPTIONS}
                  selected={draft.applies_to_facets}
                  onChange={(next) => {
                    setDraft((prev) => ({
                      ...prev,
                      applies_to_facets: next,
                      library_ids:
                        next.length === 0
                          ? prev.library_ids
                          : prev.library_ids.filter((libraryId) => {
                              const library = libraries.find(
                                (entry) => entry.id === libraryId,
                              );
                              return library
                                ? next.includes(library.facet)
                                : false;
                            }),
                    }));
                  }}
                />
                {delayProfileNeedsFacets(draft) ? (
                  <p
                    id="settings-delay-profile-facets-unreadable"
                    role="status"
                    className="text-sm text-amber-400"
                  >
                    {t("error.reason.SETTINGS_DELAY_PROFILE_FACETS_UNREADABLE")}
                  </p>
                ) : null}
              </div>

              {/* Libraries */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  htmlFor="dp-libraries"
                  label={t("settings.delayProfileLibrariesLabel")}
                  help={t("settings.delayProfileLibrariesHelp")}
                />
                <LibraryMultiSelect
                  triggerId="dp-libraries"
                  allLibrariesButtonId="dp-libraries-all"
                  // No libraries is saved as every library, so the boxes
                  // never show nothing checked.
                  allowUncheckAll={false}
                  libraries={pickableLibraries}
                  selectedLibraryIds={draft.library_ids}
                  onSelectedLibraryIdsChange={(next) => {
                    setDraft((prev) => ({ ...prev, library_ids: next }));
                  }}
                  triggerClassName="w-full justify-between"
                />
              </div>

              {/* Tags */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  htmlFor="dp-tags"
                  label={t("settings.delayProfileTagsLabel")}
                  help={t("settings.delayProfileTagsHelp")}
                />
                <Input
                  id="dp-tags"
                  value={draft.tags.join(", ")}
                  onChange={(e) =>
                    updateField(
                      "tags",
                      e.target.value
                        .split(",")
                        .map((s) => s.trim())
                        .filter(Boolean),
                    )
                  }
                  placeholder={t("settings.delayProfileTagsPlaceholder")}
                />
              </div>

              {/* Priority */}
              <div className="space-y-1.5">
                <DelayProfileHelpLabel
                  htmlFor="dp-priority"
                  label={t("settings.delayProfilePriorityLabel")}
                  help={t("settings.delayProfilePriorityHelp")}
                />
                <Input
                  id="dp-priority"
                  {...integerInputProps}
                  value={draft.priority}
                  onChange={(e) =>
                    updateField("priority", parseIntegerInput(e.target.value))
                  }
                />
              </div>

              {/* Enabled */}
              <CheckboxField
                id="settings-delay-profile-enabled"
                checked={draft.enabled}
                onCheckedChange={(checked) =>
                  updateField("enabled", checked === true)
                }
                label={t("settings.delayProfileEnabledLabel")}
                className="items-center text-[var(--scry-ink2)]"
                checkboxClassName="mt-0"
              />

              {/* Actions */}
              <div className="flex flex-wrap gap-2 pt-2">
                <Button
                  id="settings-delay-profile-save"
                  type="submit"
                  disabled={saving}
                >
                  {saving
                    ? t("label.saving")
                    : isEditing
                      ? t("label.save")
                      : t("settings.delayProfileCreate")}
                </Button>
                <Button
                  id="settings-delay-profile-cancel"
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
