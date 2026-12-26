import * as React from "react";
import { useClient } from "urql";
import {
  Database,
  Folder,
  FolderInput,
  Folders,
  Languages,
  ListOrdered,
  Popcorn,
  RotateCcw,
  SlidersVertical,
  Tag,
} from "lucide-react";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { SearchLanguagePicker } from "@/components/common/search-language-picker";
import { InfoHelp } from "@/components/common/info-help";
import { Input } from "@/components/ui/input";
import { AudioLanguagePicker } from "@/components/common/audio-language-picker";
import { PreferredAudioLanguageList } from "@/components/common/preferred-audio-language-list";
import { TitleTagsEditor } from "@/components/common/title-tags-picker";
import { Button } from "@/components/ui/button";
import {
  formatAudioLanguageLabels,
  formatSearchLanguageLabels,
} from "@/lib/constants/audio-languages";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  setTitleRequiredAudioMutation,
  switchLibraryNumberingMutation,
} from "@/lib/graphql/mutations";
import { libraryNumberingSwitchPreviewQuery } from "@/lib/graphql/queries";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  MediaRenamePlanDetails,
  type MediaRenamePlan,
} from "@/components/common/media-rename-plan-panel";
import { METADATA_LANGUAGES, getLanguageLabel } from "@/lib/i18n";
import { selectorId } from "@/lib/utils/dom-ids";
import type { TitleOptionUpdates } from "@/lib/types/title-options";
import type {
  LibraryRootRecord,
  MovieAvailabilityRecord,
} from "@/lib/types/titles";
import {
  SETTINGS_GRID_CONTROL_CELL_CLASS,
  SETTINGS_GRID_NAME_CELL_CLASS,
  SETTINGS_GRID_ROW_CLASS,
  SETTINGS_GRID_TABLE_CLASS,
  SETTINGS_GRID_VALUE_CELL_CLASS,
  TABLE_FRAME_CLASS,
} from "@/lib/utils/panel-styles";
import { cn } from "@/lib/utils";

const INHERIT_VALUE = "__inherit__";

export type InlineTitleSettingsTitle = {
  id: string;
  facet: string;
  minAvailability?: string | null;
  movieAvailability?: MovieAvailabilityRecord | null;
  /** The title's labels. The picker patches them by difference. */
  tags?: string[] | null;
  /**
   * Languages the title's searches use instead of its library's; null
   * inherits, an empty list searches in none. Undefined means not loaded yet:
   * a catalog row does not carry it, so the row waits for the title's detail.
   */
  searchLanguages?: string[] | null;
  /**
   * Extra names the title is searched and matched by. Undefined means not
   * loaded yet, as for `searchLanguages`.
   */
  searchAliases?: string[] | null;
  metadataLanguage?: string | null;
  metadataLanguageOverride?: string | null;
  effectiveMetadataLanguage?: string | null;
  qualityProfileId?: string | null;
  qualityTier?: string | null;
  rootFolderId?: string | null;
  useSeasonFoldersOverride?: boolean | null;
  effectiveUseSeasonFolders?: boolean;
  requiredAudioLanguagesOverride?: string[] | null;
  effectiveRequiredAudioLanguages?: string[];
  inheritsRequiredAudioLanguages?: boolean;
  effectivePreferredAudioLanguages?: string[];
  inheritsPreferredAudioLanguages?: boolean;
  fillerPolicy?: string | null;
  recapPolicy?: string | null;
  /** Which episode numbering this title's releases are read in. */
  releaseNumbering?: string | null;
  /** How this title's episodes are laid out in the library. */
  libraryNumbering?: string | null;
  /** Whether the metadata offers a community season layout for this title. */
  communityLayoutAvailable?: boolean;
  effectiveFillerPolicy?: string | null;
  effectiveRecapPolicy?: string | null;
};

type Props = {
  title: InlineTitleSettingsTitle;
  qualityProfiles: { id: string; name: string }[];
  /** The profile the title uses when it has none of its own, when known. */
  inheritedQualityProfileId?: string | null;
  defaultRootFolder: string;
  rootFolders: LibraryRootRecord[];
  onUpdateTitleOptions: (options: TitleOptionUpdates) => Promise<void>;
  onTitleChanged?: () => Promise<void> | void;
  idPrefix: string;
  /**
   * The library this title lives in, shown beside its root wherever the two are
   * stated rather than edited (FR-010).
   */
  currentLibraryName?: string | null;
  /**
   * Where the title's files live is not an editable field: changing it is a
   * move, and a move is previewed and confirmed in the move workflow (FR-011,
   * and the replace-on-write retirement in FR-077). Callers that surface the
   * "Move To…" action pass `true` and the grid states the current library and
   * root instead of offering a dropdown that would rewrite them in place.
   */
  rootFolderReadOnly?: boolean;
  onOpenMove?: () => void;
  /** Rows shown above the title's options, such as its artwork. */
  leadingRows?: React.ReactNode;
  /** Rows shown after the audio languages, such as the subtitle profile. */
  subtitleRows?: React.ReactNode;
  /** Rows shown right under the main quality profile, for added ones. */
  qualityProfileRows?: React.ReactNode;
  footer?: React.ReactNode;
};

type SettingsRowProps = {
  icon: React.ElementType;
  label: string;
  help?: string;
  effective: React.ReactNode;
  children: React.ReactNode;
  id?: string;
  className?: string;
  rowRef?: React.Ref<HTMLTableRowElement>;
  /** `data-*` attributes for the row, such as the ones tests find it by. */
  rowAttributes?: Record<`data-${string}`, string>;
};

/** One row of the title settings table: what it is, what applies, the control. */
export function SettingsRow({
  icon: Icon,
  label,
  help,
  effective,
  children,
  id,
  className,
  rowRef,
  rowAttributes,
}: SettingsRowProps) {
  return (
    <tr
      {...rowAttributes}
      ref={rowRef}
      id={id}
      className={cn(SETTINGS_GRID_ROW_CLASS, className)}
    >
      <th scope="row" className={SETTINGS_GRID_NAME_CELL_CLASS}>
        <span className="flex items-center gap-2 text-sm font-medium text-muted-foreground">
          <Icon aria-hidden="true" className="size-4 shrink-0" />
          {label}
          {help ? <InfoHelp text={help} ariaLabel={label} /> : null}
        </span>
      </th>
      <td className={SETTINGS_GRID_VALUE_CELL_CLASS}>
        <div className="min-w-0 break-words">{effective}</div>
      </td>
      <td className={SETTINGS_GRID_CONTROL_CELL_CLASS}>
        <div className="min-w-40">{children}</div>
      </td>
    </tr>
  );
}

function MoveTitleButton({ id, onOpen }: { id: string; onOpen: () => void }) {
  const t = useTranslate();

  return (
    <div className="flex justify-end">
      <Button
        id={id}
        type="button"
        variant="primary"
        size="sm"
        title={t("move.actionButton")}
        onClick={onOpen}
      >
        <FolderInput aria-hidden="true" className="size-4" />
        {t("move.actionButton")}
      </Button>
    </div>
  );
}

export function TitleOptionsSettingsGrid({
  title,
  qualityProfiles,
  inheritedQualityProfileId,
  defaultRootFolder,
  rootFolders,
  onUpdateTitleOptions,
  onTitleChanged,
  idPrefix,
  currentLibraryName,
  rootFolderReadOnly = false,
  onOpenMove,
  leadingRows,
  subtitleRows,
  qualityProfileRows,
  footer,
}: Props) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [saving, setSaving] = React.useState(false);
  const [audioSaving, setAudioSaving] = React.useState(false);
  // A Library numbering change waits here, as the rename that would move the
  // title's files to it, until it is applied or cancelled.
  const [numberingSwitch, setNumberingSwitch] = React.useState<{
    numbering: string;
    plan: MediaRenamePlan;
  } | null>(null);
  const [numberingBusy, setNumberingBusy] = React.useState(false);
  const requiredAudioLanguages = title.effectiveRequiredAudioLanguages ?? [];
  const preferredAudioLanguages = title.effectivePreferredAudioLanguages ?? [];
  const inheritsPreferredAudioLanguages =
    title.inheritsPreferredAudioLanguages ?? true;
  const currentProfileId = title.qualityProfileId?.trim() || INHERIT_VALUE;
  const currentRootFolderId = title.rootFolderId?.trim() || "";
  const currentSeasonFolder =
    title.useSeasonFoldersOverride == null
      ? INHERIT_VALUE
      : title.useSeasonFoldersOverride
        ? "enabled"
        : "disabled";
  const effectiveUseSeasonFolders = title.effectiveUseSeasonFolders ?? true;
  // Saving either list replaces the stored one, so neither can be edited
  // until the stored one is here.
  const searchLanguagesLoaded = title.searchLanguages !== undefined;
  const searchAliasesLoaded = title.searchAliases !== undefined;
  const searchLanguages = title.searchLanguages ?? [];
  const inheritsSearchLanguages = title.searchLanguages == null;
  const searchAliases = title.searchAliases ?? [];
  const currentMetadataLanguage =
    title.metadataLanguageOverride?.trim() || INHERIT_VALUE;
  const effectiveMetadataLanguage =
    title.effectiveMetadataLanguage?.trim() ||
    title.metadataLanguage?.trim() ||
    "eng";
  const currentFillerPolicy = title.fillerPolicy?.trim() || INHERIT_VALUE;
  const currentRecapPolicy = title.recapPolicy?.trim() || INHERIT_VALUE;
  const currentReleaseNumbering = title.releaseNumbering?.trim() || "AUTO";
  const currentLibraryNumbering = title.libraryNumbering?.trim() || "OFFICIAL";
  // Community is offered only when the metadata numbers community seasons for
  // this title. A title already set to it keeps the choice so it can be undone.
  const communityLayoutOffered =
    title.communityLayoutAvailable === true ||
    currentLibraryNumbering === "COMMUNITY";
  // A movie with no threshold of its own follows the instance default, which
  // the availability projection reports; "released" is the built-in default.
  const currentMinAvailability =
    title.minAvailability?.trim() ||
    title.movieAvailability?.minimumAvailability?.trim() ||
    "released";
  const movieAvailabilityStatus = title.movieAvailability?.status ?? "unknown";
  const movieAvailabilityDate = title.movieAvailability?.effectiveDate;
  const movieAvailabilityReason = t(
    `settings.movieAvailability.reason.${title.movieAvailability?.reason ?? "release_dates_unknown"}`,
  );
  const movieAvailabilityDetails = movieAvailabilityDate
    ? `${t(`settings.movieAvailabilityStatus.${movieAvailabilityStatus}`)} · ${movieAvailabilityDate} · ${t(title.movieAvailability?.estimated ? "settings.movieAvailability.estimated" : "settings.movieAvailability.known")} · ${movieAvailabilityReason}`
    : movieAvailabilityReason;
  const sortedRootFolders = React.useMemo(
    () =>
      [...rootFolders].sort((left, right) => {
        if (left.isDefault !== right.isDefault) {
          return left.isDefault ? -1 : 1;
        }
        return left.path.localeCompare(right.path);
      }),
    [rootFolders],
  );
  const rootFolderById = React.useMemo(
    () => new Map(rootFolders.map((root) => [root.id, root])),
    [rootFolders],
  );
  const rootFolderSelectValue = rootFolderById.has(currentRootFolderId)
    ? currentRootFolderId
    : (sortedRootFolders[0]?.id ?? "");

  const saveTitleOptions = async (options: TitleOptionUpdates) => {
    setSaving(true);
    try {
      await onUpdateTitleOptions(options);
    } catch {
      setGlobalStatus(t("status.failedToUpdate"), { level: "ERROR" });
    } finally {
      setSaving(false);
    }
  };

  const applyNumberingSwitch = async (
    numbering: string,
    fingerprint: string,
  ) => {
    const { error } = await client
      .mutation(switchLibraryNumberingMutation, {
        input: {
          facet: title.facet,
          titleId: title.id,
          libraryNumbering: numbering,
          fingerprint,
        },
      })
      .toPromise();
    if (error) {
      throw error;
    }
    setNumberingSwitch(null);
    setGlobalStatus(t("settings.libraryNumberingSwitched"), {
      level: "SUCCESS",
    });
    await onTitleChanged?.();
  };

  // The setting is saved only together with the rename that moves the
  // title's files. A title without files has nothing to move, so its empty
  // plan is applied straight away.
  const handleLibraryNumberingChange = async (numbering: string) => {
    if (numbering === currentLibraryNumbering) {
      return;
    }
    setNumberingBusy(true);
    try {
      const { data, error } = await client
        .query<{ libraryNumberingSwitchPreview: MediaRenamePlan }>(
          libraryNumberingSwitchPreviewQuery,
          {
            input: {
              facet: title.facet,
              titleId: title.id,
              libraryNumbering: numbering,
            },
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      const plan = data?.libraryNumberingSwitchPreview;
      if (!plan) {
        throw new Error(t("status.apiError"));
      }
      if (plan.total === 0) {
        await applyNumberingSwitch(numbering, plan.fingerprint);
      } else {
        setNumberingSwitch({ numbering, plan });
      }
    } catch (error: unknown) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setNumberingBusy(false);
    }
  };

  const handleApplyNumberingSwitch = async () => {
    if (!numberingSwitch) {
      return;
    }
    setNumberingBusy(true);
    try {
      await applyNumberingSwitch(
        numberingSwitch.numbering,
        numberingSwitch.plan.fingerprint,
      );
    } catch (error: unknown) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
      // A refused or partly applied switch may have changed the title.
      setNumberingSwitch(null);
      await onTitleChanged?.();
    } finally {
      setNumberingBusy(false);
    }
  };

  const handleRequiredAudioChange = async (languages: string[]) => {
    setAudioSaving(true);
    try {
      const { error } = await client
        .mutation(setTitleRequiredAudioMutation, {
          input: { titleId: title.id, facet: title.facet, languages },
        })
        .toPromise();
      if (error) {
        throw error;
      }
      await onTitleChanged?.();
    } catch {
      setGlobalStatus(t("status.failedToUpdate"), { level: "ERROR" });
    } finally {
      setAudioSaving(false);
    }
  };

  const folderLabel = (path: string) =>
    path.split("/").filter(Boolean).pop() ?? path;

  // The read-only statement of where this title's files are. It names the full
  // path rather than the folder name, because that is what the move workflow's
  // destination list names and the two have to be readable against each other.
  const currentRoot =
    rootFolderById.get(currentRootFolderId) ?? sortedRootFolders[0] ?? null;
  const currentRootPath = currentRoot?.path.trim() || defaultRootFolder;
  const currentRootFolderLabel = currentRoot?.isDefault
    ? t("title.defaultRootFolder", { path: currentRootPath })
    : currentRootPath;
  const inheritedQualityProfileName = inheritedQualityProfileId
    ? qualityProfiles.find(
        (profile) => profile.id === inheritedQualityProfileId,
      )?.name
    : undefined;
  const effectiveQualityProfile =
    (currentProfileId === INHERIT_VALUE
      ? inheritedQualityProfileName
      : qualityProfiles.find((profile) => profile.id === currentProfileId)
          ?.name) ??
    title.qualityTier ??
    "—";
  const effectiveAudioLanguages =
    formatAudioLanguageLabels(
      requiredAudioLanguages,
      t("title.originalAudioLanguagePerTitle"),
    ) || t("label.none");
  const effectivePreferredAudioLanguages =
    formatAudioLanguageLabels(
      preferredAudioLanguages,
      t("title.originalAudioLanguagePerTitle"),
    ) || t("label.none");
  const effectiveFillerPolicy =
    title.effectiveFillerPolicy === "SKIP_FILLER"
      ? t("settings.fillerPolicySkipFiller")
      : t("settings.fillerPolicyDownloadAll");
  const releaseNumberingLabel = (value: string) => {
    switch (value) {
      case "OFFICIAL":
        return t("settings.releaseNumberingOfficial");
      case "ALTERNATE":
        return t("settings.releaseNumberingAlternate");
      case "DVD":
        return t("settings.releaseNumberingDvd");
      default:
        return t("settings.releaseNumberingAuto");
    }
  };
  const effectiveRecapPolicy =
    title.effectiveRecapPolicy === "SKIP_RECAP"
      ? t("settings.recapPolicySkipRecap")
      : t("settings.recapPolicyDownloadAll");

  return (
    <div className={`overflow-x-auto ${TABLE_FRAME_CLASS}`}>
      <table className={SETTINGS_GRID_TABLE_CLASS}>
        <colgroup className="max-sm:hidden">
          <col className="w-[24%]" />
          <col className="w-[38%]" />
          <col className="w-[38%]" />
        </colgroup>
        <tbody className="max-sm:block">
          {leadingRows}
          {title.facet === "MOVIE" ? (
            <SettingsRow
              icon={Popcorn}
              label={t("settings.minAvailabilityLabel")}
              effective={
                <div className="space-y-1">
                  <div>
                    {t(`settings.minAvailability.${currentMinAvailability}`)}
                  </div>
                  <div className="text-xs text-muted-foreground">
                    {movieAvailabilityDetails}
                  </div>
                </div>
              }
            >
              <Select
                value={currentMinAvailability}
                onValueChange={(minAvailability) =>
                  void saveTitleOptions({ minAvailability })
                }
                disabled={saving}
              >
                <SelectTrigger
                  id={`${idPrefix}-minimum-availability`}
                  className="ml-auto h-9 w-full max-w-72"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="announced">
                    {t("settings.minAvailability.announced")}
                  </SelectItem>
                  <SelectItem value="in_cinemas">
                    {t("settings.minAvailability.in_cinemas")}
                  </SelectItem>
                  <SelectItem value="released">
                    {t("settings.minAvailability.released")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </SettingsRow>
          ) : null}
          <SettingsRow
            icon={SlidersVertical}
            label={t("title.qualityProfile")}
            effective={effectiveQualityProfile}
          >
            <Select
              value={currentProfileId}
              onValueChange={(value) =>
                void saveTitleOptions({
                  qualityProfileId: value === INHERIT_VALUE ? null : value,
                })
              }
              disabled={saving || qualityProfiles.length === 0}
            >
              <SelectTrigger
                id={`${idPrefix}-quality-profile`}
                className="ml-auto h-9 w-full max-w-72"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={INHERIT_VALUE}>
                  {inheritedQualityProfileName
                    ? t("title.inheritQualityProfile", {
                        name: inheritedQualityProfileName,
                      })
                    : t("title.inheritDefault")}
                </SelectItem>
                {qualityProfiles.map((profile) => (
                  <SelectItem key={profile.id} value={profile.id}>
                    {profile.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </SettingsRow>
          {qualityProfileRows}

          {rootFolderReadOnly ? (
            <SettingsRow
              icon={Database}
              label={t("title.changeFolderLibrary")}
              effective={
                <span id={`${idPrefix}-library`}>
                  {currentLibraryName?.trim() || "—"}
                </span>
              }
            >
              {onOpenMove ? (
                <MoveTitleButton
                  id={`${idPrefix}-library-move-to`}
                  onOpen={onOpenMove}
                />
              ) : (
                <span className="text-sm text-muted-foreground">—</span>
              )}
            </SettingsRow>
          ) : null}

          <SettingsRow
            icon={Folder}
            label={t("title.rootFolder")}
            effective={
              <span
                id={rootFolderReadOnly ? `${idPrefix}-root-folder` : undefined}
                className="font-[family-name:var(--font-code)] text-xs"
              >
                {currentRootFolderLabel}
              </span>
            }
          >
            {rootFolderReadOnly ? (
              onOpenMove ? (
                <MoveTitleButton
                  id={`${idPrefix}-move-to`}
                  onOpen={onOpenMove}
                />
              ) : (
                <span className="text-sm text-muted-foreground">—</span>
              )
            ) : (
              <Select
                value={rootFolderSelectValue}
                onValueChange={(rootFolderId) =>
                  void saveTitleOptions({ rootFolderId })
                }
                disabled={saving || sortedRootFolders.length === 0}
              >
                <SelectTrigger
                  id={`${idPrefix}-root-folder`}
                  className="ml-auto h-9 w-full max-w-72 font-[family-name:var(--font-code)] text-sm"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {sortedRootFolders.map((rootFolder) => (
                    <SelectItem key={rootFolder.id} value={rootFolder.id}>
                      {rootFolder.isDefault
                        ? t("title.defaultRootFolder", {
                            path: folderLabel(
                              rootFolder.path || defaultRootFolder,
                            ),
                          })
                        : folderLabel(rootFolder.path)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          </SettingsRow>

          {title.facet !== "MOVIE" ? (
            <SettingsRow
              icon={Folders}
              label={t("search.addConfigSeasonFolder")}
              effective={
                effectiveUseSeasonFolders
                  ? t("search.seasonFolder.enabled")
                  : t("search.seasonFolder.disabled")
              }
            >
              <Select
                value={currentSeasonFolder}
                onValueChange={(value) =>
                  void saveTitleOptions({
                    useSeasonFolders:
                      value === INHERIT_VALUE ? null : value === "enabled",
                  })
                }
                disabled={saving}
              >
                <SelectTrigger
                  id={`${idPrefix}-season-folder`}
                  className="ml-auto h-9 w-full max-w-72"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={INHERIT_VALUE}>
                    {t("title.inheritDefault")}
                  </SelectItem>
                  <SelectItem value="enabled">
                    {t("search.seasonFolder.enabled")}
                  </SelectItem>
                  <SelectItem value="disabled">
                    {t("search.seasonFolder.disabled")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </SettingsRow>
          ) : null}

          <SettingsRow
            icon={Languages}
            label={t("title.requiredAudioLanguages")}
            effective={effectiveAudioLanguages}
          >
            <div
              id={`${idPrefix}-required-audio-languages`}
              className="flex justify-end"
            >
              <AudioLanguagePicker
                value={requiredAudioLanguages}
                onChange={(codes) => void handleRequiredAudioChange(codes)}
                compact
                disabled={audioSaving}
                className="!flex w-full justify-end"
                buttonClassName="w-full max-w-72"
              />
            </div>
          </SettingsRow>

          <SettingsRow
            icon={Languages}
            label={t("title.preferredAudioLanguages")}
            help={t("settings.audioPreferredLanguagesHint")}
            effective={
              inheritsPreferredAudioLanguages
                ? `${effectivePreferredAudioLanguages} (${t("title.inheritDefault")})`
                : effectivePreferredAudioLanguages
            }
          >
            <div className="ml-auto w-full max-w-72 space-y-1">
              <PreferredAudioLanguageList
                value={preferredAudioLanguages}
                onChange={(codes) =>
                  void saveTitleOptions({ preferredAudioLanguages: codes })
                }
                disabled={saving}
                triggerId={selectorId(idPrefix, "preferred-audio-languages")}
              />
              {/* Offered only while the title overrides the default. */}
              {inheritsPreferredAudioLanguages ? null : (
                <div className="flex justify-end">
                  <Button
                    id={selectorId(
                      idPrefix,
                      "preferred-audio-languages-inherit",
                    )}
                    variant="ghost"
                    size="sm"
                    disabled={saving}
                    onClick={() =>
                      void saveTitleOptions({ preferredAudioLanguages: null })
                    }
                  >
                    {t("title.inheritDefault")}
                  </Button>
                </div>
              )}
            </div>
          </SettingsRow>

          {subtitleRows}

          <SettingsRow
            icon={Languages}
            label={t("settings.searchLanguages")}
            help={t("settings.searchLanguagesHelp")}
            effective={
              !searchLanguagesLoaded
                ? t("label.loading")
                : inheritsSearchLanguages
                  ? t("title.inheritDefault")
                  : formatSearchLanguageLabels(searchLanguages)
            }
          >
            <div className="ml-auto w-full max-w-72 space-y-1">
              <SearchLanguagePicker
                value={searchLanguages}
                onChange={(codes) =>
                  void saveTitleOptions({ searchLanguages: codes })
                }
                disabled={saving || !searchLanguagesLoaded}
                triggerId={selectorId(idPrefix, "search-languages")}
              />
              {inheritsSearchLanguages ? null : (
                <div className="flex justify-end">
                  <Button
                    variant="ghost"
                    size="sm"
                    disabled={saving}
                    onClick={() =>
                      void saveTitleOptions({ searchLanguages: null })
                    }
                  >
                    {t("title.inheritDefault")}
                  </Button>
                </div>
              )}
            </div>
          </SettingsRow>
          <SettingsRow
            icon={Tag}
            label={t("settings.searchAliases")}
            effective={
              searchAliasesLoaded
                ? searchAliases.join("; ")
                : t("label.loading")
            }
          >
            <label className="touch-target ml-auto block w-full max-w-72">
              <Input
                key={searchAliases.join("\n")}
                defaultValue={searchAliases.join("; ")}
                id={selectorId(idPrefix, "search-aliases")}
                className="block h-9 w-full"
                disabled={saving || !searchAliasesLoaded}
                aria-label={t("settings.searchAliases")}
                placeholder={t("settings.searchAliasesHelp")}
                onBlur={(event) => {
                  if (!searchAliasesLoaded) return;
                  const aliases = event.target.value
                    .split(";")
                    .map((value) => value.trim())
                    .filter(Boolean);
                  if (aliases.join("\n") !== searchAliases.join("\n")) {
                    void saveTitleOptions({ searchAliases: aliases });
                  }
                }}
              />
            </label>
          </SettingsRow>

          <SettingsRow
            icon={Languages}
            label={t("settings.libraryMetadataLanguageLabel")}
            effective={getLanguageLabel(effectiveMetadataLanguage)}
          >
            <Select
              value={currentMetadataLanguage}
              onValueChange={(value) =>
                void saveTitleOptions({
                  metadataLanguage: value === INHERIT_VALUE ? null : value,
                })
              }
              disabled={saving}
            >
              <SelectTrigger
                id={`${idPrefix}-metadata-language`}
                className="ml-auto h-9 w-full max-w-72"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={INHERIT_VALUE}>
                  {t("title.inheritDefault")}
                </SelectItem>
                {METADATA_LANGUAGES.map((language) => (
                  <SelectItem key={language.code} value={language.code}>
                    {language.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </SettingsRow>

          {title.facet === "MOVIE" ? null : (
            <SettingsRow
              icon={ListOrdered}
              label={t("settings.releaseNumberingLabel")}
              effective={
                <div className="space-y-1">
                  <div>{releaseNumberingLabel(currentReleaseNumbering)}</div>
                  <div className="text-xs text-muted-foreground">
                    {t("settings.releaseNumberingHelper")}
                  </div>
                </div>
              }
            >
              <Select
                value={currentReleaseNumbering}
                onValueChange={(value) =>
                  void saveTitleOptions({ releaseNumbering: value })
                }
                disabled={saving}
              >
                <SelectTrigger
                  id={`${idPrefix}-release-numbering`}
                  className="ml-auto h-9 w-full max-w-72"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="AUTO">
                    {t("settings.releaseNumberingAuto")}
                  </SelectItem>
                  <SelectItem value="OFFICIAL">
                    {t("settings.releaseNumberingOfficial")}
                  </SelectItem>
                  <SelectItem value="ALTERNATE">
                    {t("settings.releaseNumberingAlternate")}
                  </SelectItem>
                  <SelectItem value="DVD">
                    {t("settings.releaseNumberingDvd")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </SettingsRow>
          )}

          {title.facet === "MOVIE" ? null : (
            <SettingsRow
              icon={Folders}
              label={t("settings.libraryNumberingLabel")}
              effective={
                communityLayoutOffered
                  ? currentLibraryNumbering === "COMMUNITY"
                    ? t("settings.libraryNumberingCommunity")
                    : t("settings.libraryNumberingOfficial")
                  : t("settings.libraryNumberingSameAsOfficial")
              }
            >
              <Select
                value={numberingSwitch?.numbering ?? currentLibraryNumbering}
                onValueChange={(value) =>
                  void handleLibraryNumberingChange(value)
                }
                disabled={
                  saving ||
                  numberingBusy ||
                  numberingSwitch !== null ||
                  !communityLayoutOffered
                }
              >
                <SelectTrigger
                  id={`${idPrefix}-library-numbering`}
                  className="ml-auto h-9 w-full max-w-72"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="OFFICIAL">
                    {communityLayoutOffered
                      ? t("settings.libraryNumberingOfficial")
                      : t("settings.libraryNumberingSameAsOfficial")}
                  </SelectItem>
                  {communityLayoutOffered ? (
                    <SelectItem value="COMMUNITY">
                      {t("settings.libraryNumberingCommunity")}
                    </SelectItem>
                  ) : null}
                </SelectContent>
              </Select>
            </SettingsRow>
          )}

          {title.facet === "ANIME" ? (
            <>
              <SettingsRow
                icon={Popcorn}
                label={t("settings.fillerPolicyLabel")}
                effective={effectiveFillerPolicy}
              >
                <Select
                  value={currentFillerPolicy}
                  onValueChange={(value) =>
                    void saveTitleOptions({
                      fillerPolicy: value === INHERIT_VALUE ? null : value,
                    })
                  }
                  disabled={saving}
                >
                  <SelectTrigger
                    id={`${idPrefix}-filler-policy`}
                    className="ml-auto h-9 w-full max-w-72"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value={INHERIT_VALUE}>
                      {t("title.inheritDefault")}
                    </SelectItem>
                    <SelectItem value="DOWNLOAD_ALL">
                      {t("settings.fillerPolicyDownloadAll")}
                    </SelectItem>
                    <SelectItem value="SKIP_FILLER">
                      {t("settings.fillerPolicySkipFiller")}
                    </SelectItem>
                  </SelectContent>
                </Select>
              </SettingsRow>

              <SettingsRow
                icon={RotateCcw}
                label={t("settings.recapPolicyLabel")}
                effective={effectiveRecapPolicy}
              >
                <Select
                  value={currentRecapPolicy}
                  onValueChange={(value) =>
                    void saveTitleOptions({
                      recapPolicy: value === INHERIT_VALUE ? null : value,
                    })
                  }
                  disabled={saving}
                >
                  <SelectTrigger
                    id={`${idPrefix}-recap-policy`}
                    className="ml-auto h-9 w-full max-w-72"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value={INHERIT_VALUE}>
                      {t("title.inheritDefault")}
                    </SelectItem>
                    <SelectItem value="DOWNLOAD_ALL">
                      {t("settings.recapPolicyDownloadAll")}
                    </SelectItem>
                    <SelectItem value="SKIP_RECAP">
                      {t("settings.recapPolicySkipRecap")}
                    </SelectItem>
                  </SelectContent>
                </Select>
              </SettingsRow>
            </>
          ) : null}

          <tr className={SETTINGS_GRID_ROW_CLASS}>
            <th scope="row" className={SETTINGS_GRID_NAME_CELL_CLASS}>
              <span className="flex items-center gap-2 text-sm font-medium text-muted-foreground">
                <Tag aria-hidden="true" className="size-4 shrink-0" />
                {t("title.tagsLabel")}
              </span>
            </th>
            <TitleTagsEditor
              titleId={title.id}
              tags={title.tags}
              idPrefix={idPrefix}
              onTitleChanged={onTitleChanged}
              disabled={saving}
              layout="table"
              showLabel={false}
            />
          </tr>
        </tbody>
      </table>
      {footer ? (
        <div className="border-t border-border/70">{footer}</div>
      ) : null}
      <ConfirmDialog
        open={numberingSwitch !== null}
        title={t("settings.libraryNumberingSwitchTitle")}
        description=""
        contentClassName="max-w-2xl"
        contentId={`${idPrefix}-library-numbering-switch-apply-plan`}
        confirmButtonId={`${idPrefix}-library-numbering-switch-apply`}
        cancelButtonId={`${idPrefix}-library-numbering-switch-apply-cancel`}
        confirmButtonVariant="default"
        confirmLabel={
          numberingBusy ? t("rename.applying") : t("rename.applyButton")
        }
        cancelLabel={t("label.cancel")}
        isBusy={numberingBusy}
        onConfirm={() => void handleApplyNumberingSwitch()}
        onCancel={() => {
          if (!numberingBusy) {
            setNumberingSwitch(null);
          }
        }}
      >
        {numberingSwitch ? (
          <MediaRenamePlanDetails plan={numberingSwitch.plan} changesOnly />
        ) : null}
      </ConfirmDialog>
    </div>
  );
}
