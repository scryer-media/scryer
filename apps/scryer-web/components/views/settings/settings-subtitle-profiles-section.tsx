import {
  ArrowDown,
  ArrowUp,
  CircleMinus,
  Edit,
  Plus,
  Trash2,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SingleSelectField } from "@/components/ui/select";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import {
  HEARING_IMPAIRED_MODE_KEYS,
  HEARING_IMPAIRED_MODES,
} from "@/components/views/settings/settings-subtitles-section";
import { getSubtitleLanguage } from "@/lib/constants/subtitle-languages";
import { useItemMenu } from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { cn } from "@/lib/utils";
import { useTranslate } from "@/lib/context/translate-context";
import { useFacets } from "@/lib/facets/use-facets";
import type {
  LibrarySubtitleLanguageProfile,
  SubtitleAudioCondition,
  SubtitleHearingImpairedMode,
  SubtitleLanguageProfile,
  SubtitleProfileCutoff,
  SubtitleProfileItem,
} from "@/lib/types/settings";
import { selectorId } from "@/lib/utils/dom-ids";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import {
  moveSubtitleProfileItem,
  subtitleProfileItemKeys,
} from "@/lib/utils/subtitle-profile-items";

const ROW_CLASS =
  "flex flex-col gap-2 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2 sm:flex-row sm:items-center sm:justify-between";
const LABEL_CLASS = "text-[var(--scry-ink2)]";
const MUTED_CLASS = "text-[var(--scry-muted3)]";

const AUDIO_CONDITIONS: readonly SubtitleAudioCondition[] = [
  "ANY",
  "SKIP_WHEN_AUDIO_MATCHES",
  "ONLY_WHEN_AUDIO_MATCHES",
];

const AUDIO_CONDITION_KEYS: Record<SubtitleAudioCondition, string> = {
  ANY: "settings.sub.profileAudioAny",
  SKIP_WHEN_AUDIO_MATCHES: "settings.sub.profileAudioSkip",
  ONLY_WHEN_AUDIO_MATCHES: "settings.sub.profileAudioOnly",
};

/** A profile as the editor holds it. `id` is null for a new profile. */
export type SubtitleProfileDraft = {
  id: string | null;
  name: string;
  isDefault: boolean;
  items: SubtitleProfileItem[];
  cutoff: SubtitleProfileCutoff;
  cutoffPosition: number | null;
};

export type ProfileLibrary = { id: string; name: string; facet: string };

function languageLabel(code: string): string {
  return getSubtitleLanguage(code)?.name ?? code;
}

function itemLabel(item: SubtitleProfileItem, forcedLabel: string): string {
  const name = languageLabel(item.language.code);
  return item.language.forced ? `${name} · ${forcedLabel}` : name;
}

/** Whether a profile's own name already says what a badge would. */
function isSameName(name: string, badge: string): boolean {
  return name.trim().toLowerCase() === badge.trim().toLowerCase();
}

type SectionProps = {
  /** The pages loaded so far, the default profile first. */
  profiles: SubtitleLanguageProfile[];
  hasMore: boolean;
  onLoadMore: () => void;
  libraries: ProfileLibrary[];
  /** The profile each library names, loaded or not. */
  libraryProfiles: LibrarySubtitleLanguageProfile[];
  busy: boolean;
  onCreate: () => void;
  onEdit: (profile: SubtitleLanguageProfile) => void;
  onDelete: (profile: SubtitleLanguageProfile) => void;
  onAssignLibrary: (libraryId: string, profileId: string | null) => void;
};

/** The language profiles, and the profile each library uses. */
const subtitleProfileId = (profile: SubtitleLanguageProfile) => profile.id;

export function SettingsSubtitleProfilesSection({
  profiles,
  hasMore,
  onLoadMore,
  libraries,
  libraryProfiles,
  busy,
  onCreate,
  onEdit,
  onDelete,
  onAssignLibrary,
}: SectionProps) {
  const t = useTranslate();
  const { filter } = useFacets();
  const defaultProfile = profiles.find((profile) => profile.isDefault);
  const namedByLibrary = new Map(
    libraryProfiles.map((entry) => [entry.libraryId, entry]),
  );
  const loadedProfileIds = new Set(profiles.map((profile) => profile.id));
  const profileOptions = profiles.map((profile) => ({
    value: profile.id,
    label: profile.name,
  }));
  // A library keeps showing the profile it names when that profile is on a
  // page not loaded yet.
  const optionsFor = (named: LibrarySubtitleLanguageProfile | undefined) =>
    named && !loadedProfileIds.has(named.profileId)
      ? [
          ...profileOptions,
          { value: named.profileId, label: named.profileName },
        ]
      : profileOptions;
  // A library is a choice offered here: those of a facet the user hides or
  // the instance turns off are left out, as `useFacets()` merges both.
  const visibleLibraries = filter(libraries, (library) => library.facet);

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: profiles,
    recordId: subtitleProfileId,
    contents: (profile) => ({
      name: profile.name,
      entries: joinMenuGroups([
        [
          {
            kind: "action",
            id: "edit",
            label: t("label.edit"),
            icon: Edit,
            disabled: busy,
            onSelect: () => onEdit(profile),
          },
        ],
        profile.isDefault
          ? []
          : [
              {
                kind: "action",
                id: "delete",
                label: t("label.delete"),
                icon: Trash2,
                tone: "danger",
                disabled: busy,
                onSelect: () => onDelete(profile),
              },
            ],
      ]),
    }),
  });

  return (
    <div className={`${PANEL_INSET_CLASS} space-y-3 p-4 text-sm`}>
      <div className="flex items-start justify-between gap-3">
        <div className="space-y-1">
          <Label className={LABEL_CLASS}>
            {t("settings.sub.profilesTitle")}
          </Label>
          <p className={`text-xs ${MUTED_CLASS}`}>
            {t("settings.sub.profilesDescription")}
          </p>
        </div>
        <Button
          id="settings-subtitle-profiles-new"
          type="button"
          variant="secondary"
          size="sm"
          disabled={busy}
          onClick={onCreate}
        >
          <Plus className="h-4 w-4" />
          {t("settings.sub.profileNew")}
        </Button>
      </div>
      <div className="space-y-2" {...menuGesture}>
        {profiles.map((profile) => (
          <div
            key={profile.id}
            {...recordMenuItem(profile.id)}
            className={cn(ROW_CLASS, RECORD_MENU_CLASS)}
          >
            <div className="min-w-0">
              <p className="text-sm font-medium text-[var(--scry-ink2)]">
                {profile.name}
                {profile.isDefault &&
                !isSameName(profile.name, t("settings.sub.profileDefaultBadge"))
                  ? ` · ${t("settings.sub.profileDefaultBadge")}`
                  : null}
              </p>
              <p className={`truncate text-xs ${MUTED_CLASS}`}>
                {profile.items.length > 0
                  ? profile.items
                      .map((item) =>
                        itemLabel(item, t("settings.sub.forcedRow")),
                      )
                      .join(", ")
                  : t("settings.sub.profileNoLanguages")}
              </p>
            </div>
            <div className="flex items-center gap-2">
              <Button
                id={selectorId("settings-subtitle-profile", profile.id, "edit")}
                type="button"
                variant="ghost"
                size="sm"
                disabled={busy}
                aria-label={t("label.edit")}
                title={t("label.edit")}
                onClick={() => onEdit(profile)}
              >
                <Edit className="h-4 w-4" />
              </Button>
              {profile.isDefault ? null : (
                <Button
                  id={selectorId(
                    "settings-subtitle-profile",
                    profile.id,
                    "delete",
                  )}
                  type="button"
                  variant="ghost"
                  size="sm"
                  disabled={busy}
                  aria-label={t("label.delete")}
                  title={t("label.delete")}
                  onClick={() => onDelete(profile)}
                >
                  <Trash2 className="h-4 w-4" />
                </Button>
              )}
            </div>
          </div>
        ))}
        {hasMore ? (
          <Button
            id="settings-subtitle-profiles-load-more"
            type="button"
            variant="secondary"
            size="sm"
            disabled={busy}
            onClick={onLoadMore}
          >
            {t("label.loadMore")}
          </Button>
        ) : null}
      </div>
      {visibleLibraries.length > 0 && profiles.length > 1 ? (
        <div className="space-y-2 pt-2">
          <Label className={LABEL_CLASS}>
            {t("settings.sub.libraryProfiles")}
          </Label>
          {visibleLibraries.map((library) => (
            <div key={library.id} className={ROW_CLASS}>
              <p className="text-sm text-[var(--scry-ink2)]">{library.name}</p>
              <SingleSelectField
                id={selectorId("settings-subtitle-library-profile", library.id)}
                size="compact"
                label={t("settings.sub.libraryProfileLabel", {
                  library: library.name,
                })}
                labelClassName="sr-only"
                value={
                  namedByLibrary.get(library.id)?.profileId ??
                  defaultProfile?.id ??
                  "default"
                }
                disabled={busy}
                onValueChange={(value) =>
                  onAssignLibrary(
                    library.id,
                    value === defaultProfile?.id ? null : value,
                  )
                }
                options={optionsFor(namedByLibrary.get(library.id))}
              />
            </div>
          ))}
        </div>
      ) : null}
      {itemMenu.element}
    </div>
  );
}

type EditorProps = {
  draft: SubtitleProfileDraft | null;
  saving: boolean;
  onChange: (draft: SubtitleProfileDraft) => void;
  onSave: () => void;
  onClose: () => void;
};

/** Edits one profile's name, languages, audio conditions and cutoff. */
export function SubtitleProfileEditorDialog({
  draft,
  saving,
  onChange,
  onSave,
  onClose,
}: EditorProps) {
  const t = useTranslate();
  if (!draft) {
    return null;
  }
  const update = (patch: Partial<SubtitleProfileDraft>) =>
    onChange({ ...draft, ...patch });
  const codes = Array.from(
    new Set(draft.items.map((item) => item.language.code)),
  );
  // The picker adds and removes languages; a kept language keeps its rows.
  const updateCodes = (next: string[]) => {
    const items = next.flatMap((code) => {
      const rows = draft.items.filter((item) => item.language.code === code);
      return rows.length > 0
        ? rows
        : [
            {
              language: {
                code,
                hearingImpairedMode: "EXCLUDE" as const,
                forced: false,
              },
              audioCondition: "ANY" as const,
            },
          ];
    });
    const cutoffItem =
      draft.cutoff === "ITEM" && draft.cutoffPosition !== null
        ? draft.items[draft.cutoffPosition]
        : undefined;
    const cutoffPosition = cutoffItem ? items.indexOf(cutoffItem) : -1;
    update({
      items,
      ...(draft.cutoff === "ITEM"
        ? cutoffPosition >= 0
          ? { cutoffPosition }
          : { cutoff: "NONE" as const, cutoffPosition: null }
        : {}),
    });
  };
  const updateItem = (index: number, patch: Partial<SubtitleProfileItem>) =>
    update({
      items: draft.items.map((item, at) =>
        at === index ? { ...item, ...patch } : item,
      ),
    });
  const removeItem = (index: number) => {
    const items = draft.items.filter((_, at) => at !== index);
    let { cutoff, cutoffPosition } = draft;
    if (cutoff === "ITEM" && cutoffPosition !== null) {
      if (cutoffPosition === index) {
        cutoff = "NONE";
        cutoffPosition = null;
      } else if (cutoffPosition > index) {
        cutoffPosition -= 1;
      }
    }
    update({ items, cutoff, cutoffPosition });
  };
  const itemKeys = subtitleProfileItemKeys(draft.items);
  const cutoffValue =
    draft.cutoff === "ITEM" && draft.cutoffPosition !== null
      ? `item:${draft.cutoffPosition}`
      : draft.cutoff.toLowerCase();

  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())}>
      <DialogContent
        id="settings-subtitle-profile-dialog"
        className="sm:max-h-[90dvh] sm:max-w-3xl"
      >
        <DialogHeader>
          <DialogTitle>
            {draft.id
              ? t("settings.sub.profileEdit")
              : t("settings.sub.profileNew")}
          </DialogTitle>
          <DialogDescription className="sr-only">
            {t("settings.sub.profilesDescription")}
          </DialogDescription>
        </DialogHeader>
        <div className="min-w-0 space-y-4 text-sm">
          <div className="space-y-1">
            <Label
              htmlFor="settings-subtitle-profile-name"
              className={LABEL_CLASS}
            >
              {t("label.name")}
            </Label>
            <Input
              id="settings-subtitle-profile-name"
              value={draft.name}
              maxLength={100}
              onChange={(event) => update({ name: event.target.value })}
            />
          </div>
          <div className="space-y-2">
            <Label className={LABEL_CLASS}>{t("settings.sub.languages")}</Label>
            <SubtitleLanguagePicker
              value={codes}
              onChange={updateCodes}
              modal
              triggerId="settings-subtitle-profile-languages"
            />
            {draft.items.length === 0 ? (
              <p
                id="settings-subtitle-profile-no-languages"
                className={cn("text-xs", MUTED_CLASS)}
              >
                {t("settings.sub.profileNoLanguagesHelp")}
              </p>
            ) : null}
            {draft.items.map((item, index) => (
              <div
                key={itemKeys[index]}
                className="space-y-2 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2"
              >
                <div className="flex items-center justify-between gap-3">
                  <p className="min-w-0 text-sm font-medium text-[var(--scry-ink2)]">
                    {itemLabel(item, t("settings.sub.forcedRow"))}
                  </p>
                  <div className="flex shrink-0 items-center gap-1">
                    <div className="flex shrink-0 gap-1">
                      <IconButton
                        id={selectorId(
                          "settings-subtitle-profile-item",
                          String(index),
                          "move-up",
                        )}
                        label={`${t("label.moveUp")}: ${itemLabel(item, t("settings.sub.forcedRow"))}`}
                        disabled={index === 0}
                        onClick={() =>
                          update(
                            moveSubtitleProfileItem(draft, index, index - 1),
                          )
                        }
                      >
                        <ArrowUp className="h-3.5 w-3.5" />
                      </IconButton>
                      <IconButton
                        id={selectorId(
                          "settings-subtitle-profile-item",
                          String(index),
                          "move-down",
                        )}
                        label={`${t("label.moveDown")}: ${itemLabel(item, t("settings.sub.forcedRow"))}`}
                        disabled={index === draft.items.length - 1}
                        onClick={() =>
                          update(
                            moveSubtitleProfileItem(draft, index, index + 1),
                          )
                        }
                      >
                        <ArrowDown className="h-3.5 w-3.5" />
                      </IconButton>
                    </div>
                    <Button
                      id={selectorId(
                        "settings-subtitle-profile-item",
                        String(index),
                        "remove",
                      )}
                      type="button"
                      variant="ghost"
                      size="sm"
                      aria-label={t("settings.sub.removeLanguageRow")}
                      title={t("settings.sub.removeLanguageRow")}
                      onClick={() => removeItem(index)}
                    >
                      <CircleMinus className="h-4 w-4" />
                    </Button>
                  </div>
                </div>
                <div className="grid gap-3 sm:grid-cols-[minmax(0,2fr)_minmax(0,3fr)_auto] sm:items-end">
                  <SingleSelectField
                    id={selectorId(
                      "settings-subtitle-profile-item",
                      String(index),
                      "hearing-impaired",
                    )}
                    size="compact"
                    label={t("settings.sub.hiPreference")}
                    value={item.language.hearingImpairedMode}
                    onValueChange={(value) =>
                      updateItem(index, {
                        language: {
                          ...item.language,
                          hearingImpairedMode:
                            value as SubtitleHearingImpairedMode,
                        },
                      })
                    }
                    options={HEARING_IMPAIRED_MODES.map((mode) => ({
                      value: mode,
                      label: t(HEARING_IMPAIRED_MODE_KEYS[mode]),
                    }))}
                  />
                  <SingleSelectField
                    id={selectorId(
                      "settings-subtitle-profile-item",
                      String(index),
                      "audio",
                    )}
                    size="compact"
                    label={t("settings.sub.profileAudioCondition")}
                    value={item.audioCondition}
                    onValueChange={(value) =>
                      updateItem(index, {
                        audioCondition: value as SubtitleAudioCondition,
                      })
                    }
                    options={AUDIO_CONDITIONS.map((condition) => ({
                      value: condition,
                      label: t(AUDIO_CONDITION_KEYS[condition]),
                    }))}
                  />
                  <div className="flex items-center gap-2 sm:h-8">
                    <Label
                      htmlFor={selectorId(
                        "settings-subtitle-profile-item",
                        String(index),
                        "forced",
                      )}
                      className={LABEL_CLASS}
                    >
                      {t("settings.sub.forcedOnly")}
                    </Label>
                    <SettingsToggleSwitch
                      id={selectorId(
                        "settings-subtitle-profile-item",
                        String(index),
                        "forced",
                      )}
                      checked={item.language.forced}
                      ariaLabel={t("settings.sub.forcedOnly")}
                      onChange={(forced) =>
                        updateItem(index, {
                          language: { ...item.language, forced },
                        })
                      }
                    />
                  </div>
                </div>
              </div>
            ))}
          </div>
          <SingleSelectField
            id="settings-subtitle-profile-cutoff"
            label={t("settings.sub.profileCutoff")}
            description={t("settings.sub.profileCutoffHelp")}
            value={cutoffValue}
            onValueChange={(value) => {
              if (value === "none") {
                update({ cutoff: "NONE", cutoffPosition: null });
              } else if (value === "any") {
                update({ cutoff: "ANY", cutoffPosition: null });
              } else {
                update({
                  cutoff: "ITEM",
                  cutoffPosition: Number(value.slice("item:".length)),
                });
              }
            }}
            options={[
              { value: "none", label: t("settings.sub.profileCutoffNone") },
              { value: "any", label: t("settings.sub.profileCutoffAny") },
              ...draft.items.map((item, index) => ({
                value: `item:${index}`,
                label: itemLabel(item, t("settings.sub.forcedRow")),
              })),
            ]}
          />
        </div>
        <DialogFooter>
          <Button
            id="settings-subtitle-profile-cancel"
            type="button"
            variant="ghost"
            onClick={onClose}
            disabled={saving}
          >
            {t("label.cancel")}
          </Button>
          <Button
            id="settings-subtitle-profile-save"
            type="button"
            onClick={onSave}
            disabled={saving || draft.name.trim().length === 0}
          >
            {saving ? t("label.saving") : t("label.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
