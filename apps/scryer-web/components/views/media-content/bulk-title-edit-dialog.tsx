import * as React from "react";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import type { TitleRecord } from "@/lib/types";
import type { ParsedQualityProfile } from "@/lib/types/quality-profiles";
import { METADATA_LANGUAGES } from "@/lib/i18n";
import type { TitleOptionUpdates } from "@/lib/types/title-options";
import {
  DISABLED_TITLE_EDIT_VALUE,
  ENABLED_TITLE_EDIT_VALUE,
  INHERIT_TITLE_EDIT_VALUE,
  UNCHANGED_TITLE_EDIT_VALUE,
  buildTitleEditChanges,
  hasTitleEditChanges,
  initialTitleEditDraft,
  type TitleEditDraft,
} from "@/lib/utils/title-edit-dialog";
import { TitleTagsPicker } from "@/components/common/title-tags-picker";
import { useTitleTagDefinitions } from "@/lib/hooks/use-title-tag-definitions";
import type {
  BulkTitleTagsDraft,
  TitleTagsDelta,
} from "@/lib/types/title-tags";
import {
  buildBulkTitleTagsDelta,
  emptyBulkTitleTagsDraft,
  hasBulkTitleTagsChanges,
} from "@/lib/utils/title-tags";
import { useClient } from "urql";
import { bulkAddedQualityProfilesQuery } from "@/lib/graphql/queries";
import { useSessionUser } from "@/lib/hooks/use-auth";
import {
  canManageCatalogSettingsPages,
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import {
  mergeBulkAddedQualityProfiles,
  qualityProfileDisplayName,
  type BulkAddedQualityProfileOption,
  type BulkAddedQualityProfileRow,
  type BulkQualityProfileSwitch,
} from "@/lib/types/title-quality-profiles";

const UNCHANGED_VALUE = UNCHANGED_TITLE_EDIT_VALUE;
const INHERIT_VALUE = INHERIT_TITLE_EDIT_VALUE;
const ENABLED_VALUE = ENABLED_TITLE_EDIT_VALUE;
const DISABLED_VALUE = DISABLED_TITLE_EDIT_VALUE;

type BulkTitleEditDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  view: string;
  selectedTitles: TitleRecord[];
  qualityProfiles: ParsedQualityProfile[];
  busy: boolean;
  /**
   * Applies the staged edits. Option changes go out as the per-title batch they
   * always did; the tag delta goes out as one `updateTitleTags` call carrying
   * every selected id, and is empty whenever both tag pickers are. Each
   * added quality profile switch goes out as one call carrying every
   * selected id.
   */
  onSubmit: (
    changes: TitleOptionUpdates,
    tagChanges: TitleTagsDelta,
    qualityProfileSwitches: BulkQualityProfileSwitch[],
  ) => Promise<void> | void;
};

type BulkAddedQualityProfilesResult = {
  libraryAddedQualityProfiles?: BulkAddedQualityProfileRow[] | null;
};

/**
 * The added quality profiles of the selection's libraries the user may
 * manage, loaded once per library while the dialog is open. A library the
 * user cannot manage, or whose read fails, offers none.
 */
function useBulkAddedQualityProfiles(
  open: boolean,
  selectedTitles: TitleRecord[],
): BulkAddedQualityProfileOption[] {
  const client = useClient();
  const user = useSessionUser();
  const [options, setOptions] = React.useState<BulkAddedQualityProfileOption[]>(
    [],
  );
  const libraryIdsKey = React.useMemo(
    () =>
      [...new Set(selectedTitles.map((title) => title.libraryId))]
        .filter(
          (libraryId) =>
            canManageCatalogSettingsPages(user) ||
            hasLibraryPermission(
              user,
              libraryId,
              LIBRARY_PERMISSIONS.manageLibrary,
            ),
        )
        .sort()
        .join("\n"),
    [selectedTitles, user],
  );

  React.useEffect(() => {
    setOptions([]);
    if (!open || libraryIdsKey === "") return;
    let current = true;
    void Promise.all(
      libraryIdsKey.split("\n").map((libraryId) =>
        client
          .query<BulkAddedQualityProfilesResult>(
            bulkAddedQualityProfilesQuery,
            { libraryId },
            { requestPolicy: "network-only" },
          )
          .toPromise()
          .then(({ data, error }) => ({
            libraryId,
            rows: error ? [] : (data?.libraryAddedQualityProfiles ?? []),
          })),
      ),
    ).then((perLibrary) => {
      if (current) setOptions(mergeBulkAddedQualityProfiles(perLibrary));
    });
    return () => {
      current = false;
    };
  }, [client, libraryIdsKey, open]);

  return options;
}

function initialDraftState(): TitleEditDraft {
  return initialTitleEditDraft();
}

export function BulkTitleEditDialog({
  open,
  onOpenChange,
  view,
  selectedTitles,
  qualityProfiles,
  busy,
  onSubmit,
}: BulkTitleEditDialogProps) {
  const t = useTranslate();
  const initialDraft = React.useMemo(() => initialDraftState(), []);
  const [draft, setDraft] = React.useState<TitleEditDraft>(initialDraft);
  const [tagDraft, setTagDraft] = React.useState<BulkTitleTagsDraft>(
    emptyBulkTitleTagsDraft,
  );
  // Deferred until the dialog is open: this component is mounted with the media
  // page, and the vocabulary is only ever needed once someone opens it.
  const { definitions: tagDefinitions, loading: tagDefinitionsLoading } =
    useTitleTagDefinitions({ enabled: open });
  const addedQualityProfiles = useBulkAddedQualityProfiles(
    open,
    selectedTitles,
  );
  // Each added quality profile's staged switch, by quality profile id; an
  // absent entry leaves it unchanged.
  const [qualityProfileDraft, setQualityProfileDraft] = React.useState<
    Record<string, string>
  >({});

  const isMovieView = view === "movies";
  const isAnimeView = view === "anime";
  const qualityProfileSwitches = React.useMemo<BulkQualityProfileSwitch[]>(
    () =>
      addedQualityProfiles.flatMap((profile) => {
        const value = qualityProfileDraft[profile.qualityProfileId];
        if (value !== ENABLED_VALUE && value !== DISABLED_VALUE) return [];
        return [
          {
            qualityProfileId: profile.qualityProfileId,
            enabled: value === ENABLED_VALUE,
            libraryIds: profile.libraryIds,
          },
        ];
      }),
    [addedQualityProfiles, qualityProfileDraft],
  );
  const hasPendingChange =
    hasTitleEditChanges(draft, initialDraft) ||
    hasBulkTitleTagsChanges(tagDraft) ||
    qualityProfileSwitches.length > 0;

  React.useEffect(() => {
    if (!open) {
      return;
    }
    setDraft(initialDraft);
    setTagDraft(emptyBulkTitleTagsDraft());
    setQualityProfileDraft({});
  }, [initialDraft, open]);

  const monitorOptions = React.useMemo(
    () =>
      isMovieView
        ? [
            {
              value: "MONITORED",
              label: t("search.monitorType.monitored"),
            },
            {
              value: "UNMONITORED",
              label: t("search.monitorType.unmonitored"),
            },
          ]
        : [
            {
              value: "FUTURE_EPISODES",
              label: t("search.monitorType.futureEpisodes"),
            },
            {
              value: "MISSING_AND_FUTURE_EPISODES",
              label: t("search.monitorType.missingAndFutureEpisodes"),
            },
            {
              value: "ALL_EPISODES",
              label: t("search.monitorType.allEpisodes"),
            },
            {
              value: "FIRST_SEASON",
              label: t("search.monitorType.firstSeason"),
            },
            {
              value: "PILOT",
              label: t("search.monitorType.pilot"),
            },
            {
              value: "ALL_SEASON_PILOTS",
              label: t("search.monitorType.allSeasonPilots"),
            },
            {
              value: "NONE",
              label: t("search.monitorType.none"),
            },
          ],
    [isMovieView, t],
  );

  const buildChanges = React.useCallback(
    () => buildTitleEditChanges(draft, initialDraft),
    [draft, initialDraft],
  );

  const buildTagChanges = React.useCallback(
    () => buildBulkTitleTagsDelta(tagDraft),
    [tagDraft],
  );

  const handleSubmit = React.useCallback(() => {
    if (!hasPendingChange || busy) {
      return;
    }
    void Promise.resolve(
      onSubmit(buildChanges(), buildTagChanges(), qualityProfileSwitches),
    );
  }, [
    buildChanges,
    buildTagChanges,
    busy,
    hasPendingChange,
    onSubmit,
    qualityProfileSwitches,
  ]);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("title.bulkEditTitle")}</DialogTitle>
          <DialogDescription>
            {t("title.bulkEditDescription", { count: selectedTitles.length })}
          </DialogDescription>
        </DialogHeader>

        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <EditableField label={t("settings.qualityProfileSection")}>
            <Select
              value={draft.qualityProfileId}
              onValueChange={(value) =>
                setDraft((previous) => ({
                  ...previous,
                  qualityProfileId: value,
                }))
              }
              disabled={busy}
            >
              <SelectTrigger className="h-9 w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={UNCHANGED_VALUE}>
                  {t("label.unchanged")}
                </SelectItem>
                <SelectItem value={INHERIT_VALUE}>
                  {t("title.inheritDefault")}
                </SelectItem>
                {qualityProfiles.map((profile) => (
                  <SelectItem key={profile.id} value={profile.id}>
                    {profile.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </EditableField>

          <EditableField label={t("search.addConfigMonitorType")}>
            <Select
              value={draft.monitorType}
              onValueChange={(value) =>
                setDraft((previous) => ({ ...previous, monitorType: value }))
              }
              disabled={busy}
            >
              <SelectTrigger className="h-9 w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={UNCHANGED_VALUE}>
                  {t("label.unchanged")}
                </SelectItem>
                {monitorOptions.map((option) => (
                  <SelectItem key={option.value} value={option.value}>
                    {option.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </EditableField>

          <EditableField label={t("settings.libraryMetadataLanguageLabel")}>
            <Select
              value={draft.metadataLanguage}
              onValueChange={(value) =>
                setDraft((previous) => ({
                  ...previous,
                  metadataLanguage: value,
                }))
              }
              disabled={busy}
            >
              <SelectTrigger className="h-9 w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={UNCHANGED_VALUE}>
                  {t("label.unchanged")}
                </SelectItem>
                {METADATA_LANGUAGES.map((language) => (
                  <SelectItem key={language.code} value={language.code}>
                    {language.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </EditableField>

          {!isMovieView ? (
            <EditableField label={t("search.addConfigSeasonFolder")}>
              <Select
                value={draft.useSeasonFolders}
                onValueChange={(value) =>
                  setDraft((previous) => ({
                    ...previous,
                    useSeasonFolders: value,
                  }))
                }
                disabled={busy}
              >
                <SelectTrigger className="h-9 w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={UNCHANGED_VALUE}>
                    {t("label.unchanged")}
                  </SelectItem>
                  <SelectItem value={ENABLED_VALUE}>
                    {t("search.seasonFolder.enabled")}
                  </SelectItem>
                  <SelectItem value={DISABLED_VALUE}>
                    {t("search.seasonFolder.disabled")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </EditableField>
          ) : null}

          {!isMovieView ? (
            <EditableField
              label={t(
                isAnimeView
                  ? "settings.monitorSpecialsLabel"
                  : "settings.monitorSpecialsSeriesLabel",
              )}
            >
              <Select
                value={draft.monitorSpecials}
                onValueChange={(value) =>
                  setDraft((previous) => ({
                    ...previous,
                    monitorSpecials: value,
                  }))
                }
                disabled={busy}
              >
                <SelectTrigger className="h-9 w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={UNCHANGED_VALUE}>
                    {t("label.unchanged")}
                  </SelectItem>
                  <SelectItem value={ENABLED_VALUE}>
                    {t("label.enabled")}
                  </SelectItem>
                  <SelectItem value={DISABLED_VALUE}>
                    {t("label.disabled")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </EditableField>
          ) : null}

          {isAnimeView ? (
            <EditableField label={t("settings.interSeasonMoviesLabel")}>
              <Select
                value={draft.interSeasonMovies}
                onValueChange={(value) =>
                  setDraft((previous) => ({
                    ...previous,
                    interSeasonMovies: value,
                  }))
                }
                disabled={busy}
              >
                <SelectTrigger className="h-9 w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={UNCHANGED_VALUE}>
                    {t("label.unchanged")}
                  </SelectItem>
                  <SelectItem value={ENABLED_VALUE}>
                    {t("label.enabled")}
                  </SelectItem>
                  <SelectItem value={DISABLED_VALUE}>
                    {t("label.disabled")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </EditableField>
          ) : null}

          {isAnimeView ? (
            <EditableField label={t("settings.fillerPolicyLabel")}>
              <Select
                value={draft.fillerPolicy}
                onValueChange={(value) =>
                  setDraft((previous) => ({ ...previous, fillerPolicy: value }))
                }
                disabled={busy}
              >
                <SelectTrigger className="h-9 w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={UNCHANGED_VALUE}>
                    {t("label.unchanged")}
                  </SelectItem>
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
            </EditableField>
          ) : null}

          {isAnimeView ? (
            <EditableField label={t("settings.recapPolicyLabel")}>
              <Select
                value={draft.recapPolicy}
                onValueChange={(value) =>
                  setDraft((previous) => ({ ...previous, recapPolicy: value }))
                }
                disabled={busy}
              >
                <SelectTrigger className="h-9 w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={UNCHANGED_VALUE}>
                    {t("label.unchanged")}
                  </SelectItem>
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
            </EditableField>
          ) : null}

          {/* Both pickers are registry-backed and additive: they patch the
              selection rather than replacing each title's bag, so a title
              already carrying a queued label is simply left alone. A label held
              by one picker is hidden from the other, because adding and
              removing the same label in one submit is not an intent. */}
          <EditableField label={t("title.bulkAddTags")}>
            <TitleTagsPicker
              value={tagDraft.add}
              onChange={(labels) =>
                setTagDraft((previous) => ({ ...previous, add: labels }))
              }
              definitions={tagDefinitions}
              loading={tagDefinitionsLoading}
              disabled={busy}
              idPrefix="bulk-title-edit-add"
              excludedLabels={tagDraft.remove}
              emptyValueText={t("label.unchanged")}
            />
          </EditableField>

          <EditableField label={t("title.bulkRemoveTags")}>
            <TitleTagsPicker
              value={tagDraft.remove}
              onChange={(labels) =>
                setTagDraft((previous) => ({ ...previous, remove: labels }))
              }
              definitions={tagDefinitions}
              loading={tagDefinitionsLoading}
              disabled={busy}
              idPrefix="bulk-title-edit-remove"
              excludedLabels={tagDraft.add}
              emptyValueText={t("label.unchanged")}
            />
          </EditableField>

          {addedQualityProfiles.length > 0 ? (
            <div className="md:col-span-2">
              <EditableField label={t("title.bulkAddedQualityProfiles")}>
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                  {addedQualityProfiles.map((profile) => (
                    <div
                      key={profile.qualityProfileId}
                      className="flex items-center justify-between gap-3"
                    >
                      <span className="min-w-0 truncate text-sm">
                        {qualityProfileDisplayName(
                          { ...profile, isMain: false },
                          t,
                        )}
                      </span>
                      <Select
                        value={
                          qualityProfileDraft[profile.qualityProfileId] ??
                          UNCHANGED_VALUE
                        }
                        onValueChange={(value) =>
                          setQualityProfileDraft((previous) => ({
                            ...previous,
                            [profile.qualityProfileId]: value,
                          }))
                        }
                        disabled={busy}
                      >
                        <SelectTrigger className="h-9 w-40 shrink-0">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          <SelectItem value={UNCHANGED_VALUE}>
                            {t("label.unchanged")}
                          </SelectItem>
                          <SelectItem value={ENABLED_VALUE}>
                            {t("label.enabled")}
                          </SelectItem>
                          <SelectItem value={DISABLED_VALUE}>
                            {t("label.disabled")}
                          </SelectItem>
                        </SelectContent>
                      </Select>
                    </div>
                  ))}
                </div>
              </EditableField>
            </div>
          ) : null}
        </div>

        <DialogFooter>
          <Button
            type="button"
            variant="outline"
            onClick={() => onOpenChange(false)}
            disabled={busy}
          >
            {t("label.cancel")}
          </Button>
          <Button
            type="button"
            variant="primary"
            onClick={handleSubmit}
            disabled={busy || !hasPendingChange}
          >
            {busy ? t("label.saving") : t("label.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function EditableField({
  label,
  children,
}: {
  label: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <div className="space-y-2 rounded-lg border border-border/70 bg-muted/20 p-3">
      <p className="flex flex-wrap items-center gap-2 text-sm font-medium text-card-foreground">
        {label}
      </p>
      {children}
    </div>
  );
}
