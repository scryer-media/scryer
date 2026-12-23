import * as React from "react";
import { Plus } from "lucide-react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogFooter } from "@/components/ui/dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { useTranslate } from "@/lib/context/translate-context";
import { rootFolderFreeSpaceLabel } from "@/lib/utils/root-folder-free-space";
import { defaultMonitorTypeForFacet } from "@/lib/facets/helpers";
import { useFacets } from "@/lib/facets/use-facets";
import { CatalogActionDialogSummary } from "@/components/root/catalog-action-dialog-summary";
import { MonitorSelectionPicker } from "@/components/common/monitor-selection-picker";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import type { Facet } from "@/lib/types";
import type {
  CatalogQualityProfileOption,
  MetadataCatalogAddOptions,
  MetadataCatalogMonitorType,
  MonitorSpecialsByFacet,
} from "@/lib/hooks/use-global-search";
import type { LibraryRecord, RootFolderOption } from "@/lib/types/titles";
import {
  EMPTY_MONITOR_SELECTION,
  isMonitorSelectionEmpty,
} from "@/lib/utils/monitor-selection";
import {
  canSubmitCatalogAdd,
  catalogAddDraftResetKey,
  catalogAddOptionsForSubmit,
  catalogQualityProfileSelectValue,
  defaultCatalogRootFolderId,
  draftForCatalogLibrary,
  effectiveCatalogQualityProfileId,
  inheritedCatalogQualityProfileLabel,
  INHERIT_CATALOG_QUALITY_PROFILE_VALUE,
} from "@/lib/utils/catalog-add-quality-profile";
import { LoadingMark } from "@/components/common/loading-mark";
import { NewTitleQualityProfilesFields } from "@/components/common/new-title-quality-profiles-fields";
import {
  libraryMonitorSpecialsQuery,
  libraryDefaultMovieAvailabilityQuery,
  filmLinkAddCandidatesQuery,
  seriesMoviesTrackingFilmQuery,
} from "@/lib/graphql/queries";
import {
  SAME_FILM_TITLES_SLOT,
  SameFilmNotice,
} from "@/components/common/same-film-notice";
import type { SameFilmPairing } from "@/lib/types/titles";

type FilmLinkAddCandidate = {
  seriesMovieLinkId: string;
  seriesTitleId: string;
  seriesTitleName: string;
  seriesFacet: Facet;
  sharesVolume: boolean;
};
import { filmTmdbIdForAdd, seriesMoviePlaces } from "@/lib/utils/same-film";
import { advancedSpecialsDefault } from "@/lib/utils/anime-add-options";
import { CatalogAudioLanguageFields } from "@/components/common/catalog-audio-language-fields";
import {
  catalogAudioLanguagesForSubmit,
  INHERIT_CATALOG_AUDIO_LANGUAGES,
  type CatalogAudioLanguageDraft,
} from "@/lib/utils/catalog-audio-languages";
import {
  MOVIE_AVAILABILITY_VALUES,
  isMovieAvailabilityValue,
} from "@/lib/types/settings";

type AddToCatalogDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  result: MetadataTvdbSearchItem;
  facet: Facet;
  catalogQualityProfileOptions: CatalogQualityProfileOption[];
  catalogConfigLoading: boolean;
  defaultQualityProfileId: string;
  manageableLibraries: LibraryRecord[];
  rootFolderOptions: RootFolderOption[];
  onAdd: (
    result: MetadataTvdbSearchItem,
    facet: Facet,
    options: MetadataCatalogAddOptions,
  ) => Promise<string | null>;
  /**
   * The Series and Anime facets' "Monitor specials" settings, null while
   * unread. Advanced seeds from the chosen library's resolved value and uses
   * these only when that cannot be read.
   */
  monitorSpecialsByFacet?: MonitorSpecialsByFacet;
};

/** Sentinel used by callers when the dialog is closed so they don't need to pass null. */
export const EMPTY_SEARCH_RESULT: MetadataTvdbSearchItem = {
  tvdbId: "",
  name: "",
  imdbId: null,
  slug: null,
  type: null,
  year: null,
  status: null,
  overview: null,
  popularity: null,
  posterUrl: null,
  language: null,
  runtimeMinutes: null,
  sortTitle: null,
};

function buildDefaultDraft(
  facet: Facet,
  defaultLibraryId?: string,
  defaultRootFolderId?: string,
  savedMonitorType?: string | null,
): MetadataCatalogAddOptions {
  return {
    libraryId: defaultLibraryId,
    rootFolderId: defaultRootFolderId,
    seasonFolder: facet !== "MOVIE",
    monitorType: defaultMonitorTypeForFacet(facet, savedMonitorType),
    // Specials and inter-season movies are left unset so the add follows the
    // anime settings of the chosen library.
  };
}

/** Select value standing for the library default when it cannot be read. */
const LIBRARY_DEFAULT_AVAILABILITY_VALUE = "default";

function resultTvdbId(result: MetadataTvdbSearchItem): string {
  return String(result.tvdbId ?? "").trim();
}

function defaultLibrary(libraries: LibraryRecord[]): LibraryRecord | null {
  return libraries.find((library) => library.isDefault) || libraries[0] || null;
}

function defaultRootFolderId(
  rootFolders: Array<{ id?: string; isDefault: boolean }>,
): string | undefined {
  return defaultCatalogRootFolderId(rootFolders);
}

export function AddToCatalogDialog({
  open,
  onOpenChange,
  result,
  facet,
  catalogQualityProfileOptions,
  catalogConfigLoading,
  defaultQualityProfileId,
  manageableLibraries,
  rootFolderOptions,
  onAdd,
  monitorSpecialsByFacet,
}: AddToCatalogDialogProps) {
  const t = useTranslate();
  const client = useClient();
  const libraries = manageableLibraries;
  const fallbackRootFolders = rootFolderOptions;
  const [draft, setDraft] = React.useState<MetadataCatalogAddOptions>(() =>
    buildDefaultDraft(
      facet,
      defaultLibrary(libraries)?.id,
      defaultRootFolderId(
        defaultLibrary(libraries)?.roots ?? fallbackRootFolders,
      ),
      defaultLibrary(libraries)?.defaultMonitorType,
    ),
  );
  const [audioLanguages, setAudioLanguages] =
    React.useState<CatalogAudioLanguageDraft>(INHERIT_CATALOG_AUDIO_LANGUAGES);
  const [isSubmitting, setIsSubmitting] = React.useState(false);
  const [monitorSelectionLoading, setMonitorSelectionLoading] =
    React.useState(false);
  const draftResetKeyRef = React.useRef<string | null>(null);
  const nextDefaultLibrary = defaultLibrary(libraries);
  const nextDefaultLibraryId = nextDefaultLibrary?.id;
  const nextDefaultRootFolderId = defaultRootFolderId(
    nextDefaultLibrary?.roots ?? fallbackRootFolders,
  );
  const draftResetKey = catalogAddDraftResetKey(
    facet,
    String(result.smgId ?? result.tvdbId ?? result.name),
    nextDefaultLibraryId,
    nextDefaultRootFolderId,
  );

  // Reset draft when dialog opens
  React.useEffect(() => {
    if (!open) {
      draftResetKeyRef.current = null;
      return;
    }
    if (draftResetKeyRef.current === draftResetKey) {
      return;
    }
    draftResetKeyRef.current = draftResetKey;
    setDraft(
      buildDefaultDraft(
        facet,
        nextDefaultLibraryId,
        nextDefaultRootFolderId,
        nextDefaultLibrary?.defaultMonitorType,
      ),
    );
    setAudioLanguages(INHERIT_CATALOG_AUDIO_LANGUAGES);
    setSwitchedOffProfiles(null);
    setIsSubmitting(false);
    setMonitorSelectionLoading(false);
  }, [
    draftResetKey,
    facet,
    nextDefaultLibraryId,
    nextDefaultRootFolderId,
    nextDefaultLibrary?.defaultMonitorType,
    open,
  ]);

  const selectedLibrary =
    libraries.find((library) => library.id === draft.libraryId) ||
    defaultLibrary(libraries) ||
    null;

  // The library's effective threshold is read only to preselect it. Reading
  // it needs permission to manage the library; without it the select offers
  // "use library default" instead, and the server applies the same default
  // on add.
  const selectedLibraryId = selectedLibrary?.id ?? null;
  const [loadedDefaultAvailability, setLoadedDefaultAvailability] =
    React.useState<{
      libraryId: string;
      value: string | null;
    } | null>(null);
  React.useEffect(() => {
    if (!open || facet !== "MOVIE" || !selectedLibraryId) return;
    let current = true;
    void client
      .query<{
        librarySettings?: { defaultMovieAvailability?: string | null } | null;
      }>(libraryDefaultMovieAvailabilityQuery, { libraryId: selectedLibraryId })
      .toPromise()
      .then(({ data }) => {
        const value = data?.librarySettings?.defaultMovieAvailability;
        if (current) {
          setLoadedDefaultAvailability({
            libraryId: selectedLibraryId,
            value: isMovieAvailabilityValue(value) ? value : null,
          });
        }
      });
    return () => {
      current = false;
    };
  }, [client, facet, open, selectedLibraryId]);
  // The chosen library's resolved specials setting seeds Advanced, as the
  // server resolves it for the add. Reading it needs permission to manage the
  // library; without it, or on an error, the instance's setting stands in.
  const [loadedLibrarySpecials, setLoadedLibrarySpecials] = React.useState<{
    libraryId: string;
    value: boolean | null;
  } | null>(null);
  React.useEffect(() => {
    if (!open || facet === "MOVIE" || !selectedLibraryId) return;
    let current = true;
    void client
      .query<{
        librarySettings?: { monitorSpecials?: boolean | null } | null;
      }>(libraryMonitorSpecialsQuery, { libraryId: selectedLibraryId })
      .toPromise()
      .then(({ data }) => {
        const value = data?.librarySettings?.monitorSpecials;
        if (current) {
          setLoadedLibrarySpecials({
            libraryId: selectedLibraryId,
            value: typeof value === "boolean" ? value : null,
          });
        }
      });
    return () => {
      current = false;
    };
  }, [client, facet, open, selectedLibraryId]);
  const includeSpecialsByDefault = advancedSpecialsDefault({
    facet,
    libraryId: selectedLibraryId,
    librarySpecials:
      loadedLibrarySpecials?.libraryId === selectedLibraryId
        ? loadedLibrarySpecials.value
        : undefined,
    instanceSpecials:
      facet === "MOVIE" ? null : (monitorSpecialsByFacet?.[facet] ?? null),
  });
  // A film another show already holds as a series movie is named before the
  // add, so the user knows it would be tracked twice.
  const filmTmdbId = filmTmdbIdForAdd(result, facet);
  const [trackingSeriesMovies, setTrackingSeriesMovies] = React.useState<{
    tmdbId: string;
    pairings: SameFilmPairing[];
  } | null>(null);
  React.useEffect(() => {
    if (!open || !filmTmdbId) return;
    let current = true;
    void client
      .query<{ seriesMoviesTrackingFilm?: SameFilmPairing[] | null }>(
        seriesMoviesTrackingFilmQuery,
        { tmdbId: filmTmdbId },
      )
      .toPromise()
      .then(({ data }) => {
        if (current) {
          setTrackingSeriesMovies({
            tmdbId: filmTmdbId,
            pairings: data?.seriesMoviesTrackingFilm ?? [],
          });
        }
      });
    return () => {
      current = false;
    };
  }, [client, filmTmdbId, open]);
  const trackingSeriesMoviePlaces = seriesMoviePlaces(
    trackingSeriesMovies?.tmdbId === filmTmdbId
      ? trackingSeriesMovies?.pairings
      : [],
  );
  const libraryDefaultAvailability =
    loadedDefaultAvailability?.libraryId === selectedLibraryId
      ? loadedDefaultAvailability.value
      : null;
  const minAvailabilityValue =
    draft.minAvailability ??
    libraryDefaultAvailability ??
    LIBRARY_DEFAULT_AVAILABILITY_VALUE;
  const showNoReleaseDateHint =
    facet === "MOVIE" && !result.year && minAvailabilityValue !== "announced";
  const qualityProfileValue = catalogQualityProfileSelectValue(
    draft.qualityProfileId,
  );
  const inheritedQualityProfileLabel = inheritedCatalogQualityProfileLabel(
    selectedLibrary,
    defaultQualityProfileId,
    catalogQualityProfileOptions,
    t("search.addConfigInheritLibrary"),
  );
  // The main quality profile the title is added with, named in the list of
  // quality profiles it keeps files for.
  const mainQualityProfileId =
    draft.qualityProfileId?.trim() ||
    effectiveCatalogQualityProfileId(selectedLibrary, defaultQualityProfileId);
  const mainQualityProfileName =
    catalogQualityProfileOptions.find(
      (profile) => profile.id === mainQualityProfileId,
    )?.name ?? null;
  // Added quality profiles switched off, for the library they belong to; a
  // change of library starts again with all of them on.
  const [switchedOffProfiles, setSwitchedOffProfiles] = React.useState<{
    libraryId: string;
    keys: string[];
  } | null>(null);
  const switchedOffProfileKeys = React.useMemo(
    () =>
      switchedOffProfiles?.libraryId === selectedLibraryId
        ? switchedOffProfiles.keys
        : [],
    [selectedLibraryId, switchedOffProfiles],
  );
  const selectedRootFolders = selectedLibrary?.roots ?? fallbackRootFolders;
  const selectableRootFolders = selectedRootFolders.flatMap((rootFolder) => {
    const id = rootFolder.id?.trim();
    return id ? [{ ...rootFolder, id }] : [];
  });
  const draftRootFolderId = draft.rootFolderId?.trim();
  const effectiveRootFolderId =
    draftRootFolderId &&
    selectableRootFolders.some(
      (rootFolder) => rootFolder.id === draftRootFolderId,
    )
      ? draftRootFolderId
      : defaultRootFolderId(selectableRootFolders) || "";
  const effectiveRootPath =
    selectableRootFolders.find(
      (rootFolder) => rootFolder.id === effectiveRootFolderId,
    )?.path ?? "";
  // A new movie can share the file a series movie of the same film already
  // holds, when the two sit on one volume. Asked only for a film being added
  // as a Movie with a chosen library and root.
  const filmLinkLookupKey =
    open &&
    facet === "MOVIE" &&
    filmTmdbId &&
    selectedLibrary?.id &&
    effectiveRootPath
      ? JSON.stringify([filmTmdbId, selectedLibrary.id, effectiveRootPath])
      : null;
  const [filmLinkCandidates, setFilmLinkCandidates] = React.useState<{
    key: string;
    candidates: FilmLinkAddCandidate[];
  } | null>(null);
  const [linkSameFilm, setLinkSameFilm] = React.useState<string>("");
  React.useEffect(() => {
    if (!filmLinkLookupKey) return;
    const [tmdbId, libraryId, rootPath] = JSON.parse(filmLinkLookupKey) as [
      string,
      string,
      string,
    ];
    let current = true;
    void client
      .query<{ filmLinkAddCandidates?: FilmLinkAddCandidate[] | null }>(
        filmLinkAddCandidatesQuery,
        { tmdbId, libraryId, rootPath },
      )
      .toPromise()
      .then(({ data }) => {
        if (!current) return;
        setFilmLinkCandidates({
          key: filmLinkLookupKey,
          candidates: data?.filmLinkAddCandidates ?? [],
        });
        setLinkSameFilm("");
      });
    return () => {
      current = false;
    };
  }, [client, filmLinkLookupKey]);
  const facetVisibility = useFacets();
  const visibleFilmLinkCandidates =
    filmLinkCandidates && filmLinkCandidates.key === filmLinkLookupKey
      ? facetVisibility.filter(
          filmLinkCandidates.candidates,
          (candidate) => candidate.seriesFacet,
        )
      : [];
  const linkSameFilmForSubmit = visibleFilmLinkCandidates.some(
    (candidate) =>
      candidate.seriesMovieLinkId === linkSameFilm && candidate.sharesVolume,
  )
    ? linkSameFilm
    : undefined;
  const libraryRequired = libraries.length > 0;
  const hasCatalogDestination =
    libraries.length > 0 || selectableRootFolders.length > 0;
  const qualityProfileSelectionDisabled =
    isSubmitting ||
    catalogConfigLoading ||
    catalogQualityProfileOptions.length === 0;
  const submitAllowed = canSubmitCatalogAdd({
    catalogConfigLoading,
    qualityProfileCount: catalogQualityProfileOptions.length,
    hasCatalogDestination,
    libraryRequired,
    hasSelectedLibrary: selectedLibrary !== null,
  });

  const handleSubmit = React.useCallback(async () => {
    const libraryId = selectedLibrary?.id?.trim();
    if (!submitAllowed || (libraryRequired && !libraryId)) return;

    const audio = catalogAudioLanguagesForSubmit(audioLanguages);
    setIsSubmitting(true);
    try {
      const titleId = await onAdd(
        result,
        facet,
        catalogAddOptionsForSubmit({
          ...draft,
          libraryId,
          rootFolderId: effectiveRootFolderId || undefined,
          requiredAudioLanguages: audio.required,
          preferredAudioLanguages: audio.preferred,
          linkSameFilm: linkSameFilmForSubmit,
          // Sent only when one is off: an empty list changes nothing.
          disabledQualityProfileKeys:
            switchedOffProfileKeys.length > 0
              ? switchedOffProfileKeys
              : undefined,
        }),
      );
      if (titleId) {
        onOpenChange(false);
      }
    } finally {
      setIsSubmitting(false);
    }
  }, [
    audioLanguages,
    draft,
    facet,
    libraryRequired,
    onAdd,
    onOpenChange,
    result,
    effectiveRootFolderId,
    linkSameFilmForSubmit,
    selectedLibrary,
    submitAllowed,
    switchedOffProfileKeys,
  ]);

  const update = React.useCallback(
    (patch: Partial<MetadataCatalogAddOptions>) => {
      setDraft((prev) => ({ ...prev, ...patch }));
    },
    [],
  );

  const monitorOptions: Array<{
    value: MetadataCatalogMonitorType;
    label: string;
  }> =
    facet === "MOVIE"
      ? [
          { value: "MONITORED", label: t("search.monitorType.monitored") },
          { value: "UNMONITORED", label: t("search.monitorType.unmonitored") },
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
          { value: "ALL_EPISODES", label: t("search.monitorType.allEpisodes") },
          { value: "FIRST_SEASON", label: t("search.monitorType.firstSeason") },
          { value: "PILOT", label: t("search.monitorType.pilot") },
          {
            value: "ALL_SEASON_PILOTS",
            label: t("search.monitorType.allSeasonPilots"),
          },
          { value: "NONE", label: t("search.monitorType.none") },
          { value: "ADVANCED", label: t("search.monitorType.advanced") },
        ];

  // Season metadata is fetched only while ADVANCED is the live choice: the
  // picker is mounted by this condition and nothing prefetches behind it.
  const advancedSelected =
    facet !== "MOVIE" && draft.monitorType === "ADVANCED";
  const advancedTvdbId = resultTvdbId(result);
  const advancedSmgId = result.smgId ?? null;
  const advancedBlocksSubmit =
    advancedSelected &&
    ((!advancedTvdbId && !advancedSmgId) ||
      monitorSelectionLoading ||
      isMonitorSelectionEmpty(draft.monitorSelection));

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        id="add-to-catalog-dialog"
        className="max-h-[90vh] gap-0 overflow-y-auto p-0 sm:max-w-5xl"
      >
        <CatalogActionDialogSummary result={result} facet={facet} mode="add" />

        <div className="space-y-6 p-5 sm:p-7">
          <SameFilmNotice
            places={trackingSeriesMoviePlaces}
            sentence={t("title.sameFilmBeforeAdd", {
              titles: SAME_FILM_TITLES_SLOT,
            })}
            className="rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-inset)] px-3 py-2.5 text-[12.5px] leading-5"
          />
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            {libraries.length >= 1 ? (
              <label className="space-y-1 sm:col-span-2">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("search.addConfigLibrary")}
                </span>
                <Select
                  value={selectedLibrary?.id || ""}
                  onValueChange={(v) => {
                    const library = libraries.find(
                      (candidate) => candidate.id === v,
                    );
                    setDraft((previous) =>
                      draftForCatalogLibrary(
                        {
                          ...previous,
                          monitorType: defaultMonitorTypeForFacet(
                            facet,
                            library?.defaultMonitorType,
                          ),
                          monitorSelection: undefined,
                        },
                        v,
                        library?.roots ?? fallbackRootFolders,
                      ),
                    );
                  }}
                  disabled={isSubmitting || libraries.length === 1}
                >
                  <SelectTrigger
                    id="add-to-catalog-library"
                    className="h-12 w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {libraries.map((library) => (
                      <SelectItem key={library.id} value={library.id}>
                        {library.name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </label>
            ) : null}

            {
              <label className="space-y-1">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("search.addConfigQualityProfile")}
                </span>
                <Select
                  value={
                    catalogQualityProfileOptions.length > 0
                      ? qualityProfileValue
                      : ""
                  }
                  onValueChange={(v) =>
                    update({
                      qualityProfileId:
                        v === INHERIT_CATALOG_QUALITY_PROFILE_VALUE
                          ? undefined
                          : v,
                    })
                  }
                  disabled={qualityProfileSelectionDisabled}
                >
                  <SelectTrigger
                    id="add-to-catalog-quality-profile"
                    className="h-12 w-full"
                    aria-busy={catalogConfigLoading}
                  >
                    <SelectValue
                      placeholder={
                        catalogConfigLoading ? t("label.loading") : undefined
                      }
                    />
                  </SelectTrigger>
                  <SelectContent>
                    {catalogQualityProfileOptions.length === 0 ? (
                      <SelectItem value="__none" disabled>
                        {t("search.addConfigNoQualityProfiles")}
                      </SelectItem>
                    ) : (
                      <>
                        <SelectItem
                          value={INHERIT_CATALOG_QUALITY_PROFILE_VALUE}
                        >
                          {inheritedQualityProfileLabel}
                        </SelectItem>
                        {catalogQualityProfileOptions.map((profile) => (
                          <SelectItem key={profile.id} value={profile.id}>
                            {profile.name}
                          </SelectItem>
                        ))}
                      </>
                    )}
                  </SelectContent>
                </Select>
              </label>
            }

            {selectedLibrary?.id ? (
              <div className="sm:col-span-2">
                <NewTitleQualityProfilesFields
                  key={selectedLibrary.id}
                  idPrefix="add-to-catalog"
                  libraryId={selectedLibrary.id}
                  mainQualityProfileName={mainQualityProfileName}
                  value={switchedOffProfileKeys}
                  onChange={(keys) =>
                    setSwitchedOffProfiles({
                      libraryId: selectedLibrary.id,
                      keys,
                    })
                  }
                  disabled={isSubmitting}
                />
              </div>
            ) : null}

            {/* Root Folder */}
            {selectableRootFolders.length >= 1 ? (
              <label className="space-y-1">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("search.addConfigRootFolder")}
                </span>
                <Select
                  value={effectiveRootFolderId}
                  onValueChange={(v) => update({ rootFolderId: v })}
                  disabled={isSubmitting}
                >
                  <SelectTrigger
                    id="add-to-catalog-root-folder"
                    className="h-12 w-full font-[family-name:var(--font-code)]"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {selectableRootFolders.map((rf) => {
                      const freeSpace = rootFolderFreeSpaceLabel(rf, t);
                      return (
                        <SelectItem key={rf.id} value={rf.id}>
                          <span className="font-[family-name:var(--font-code)]">
                            {rf.path}
                          </span>
                          {freeSpace ? (
                            <span className="ml-2 text-xs text-muted-foreground">
                              {freeSpace}
                            </span>
                          ) : null}
                        </SelectItem>
                      );
                    })}
                  </SelectContent>
                </Select>
              </label>
            ) : null}

            {visibleFilmLinkCandidates.length > 0 ? (
              <div className="space-y-2 sm:col-span-2">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("title.filmLink.addHeading")}
                </span>
                <RadioGroup
                  value={linkSameFilm}
                  onValueChange={setLinkSameFilm}
                  className="space-y-2"
                  disabled={isSubmitting}
                >
                  <label
                    className="flex items-start gap-2 text-xs"
                    htmlFor="add-to-catalog-film-link-none"
                  >
                    <RadioGroupItem
                      id="add-to-catalog-film-link-none"
                      value=""
                      className="mt-0.5"
                    />
                    <span className="text-foreground">
                      {t("title.filmLink.addNone")}
                    </span>
                  </label>
                  {visibleFilmLinkCandidates.map((candidate) => (
                    <label
                      key={candidate.seriesMovieLinkId}
                      className="flex items-start gap-2 text-xs"
                      htmlFor={`add-to-catalog-film-link-${candidate.seriesMovieLinkId}`}
                    >
                      <RadioGroupItem
                        id={`add-to-catalog-film-link-${candidate.seriesMovieLinkId}`}
                        value={candidate.seriesMovieLinkId}
                        className="mt-0.5"
                        disabled={!candidate.sharesVolume}
                      />
                      <span>
                        <span className="block text-foreground">
                          {t("title.filmLink.addShareWith", {
                            name: candidate.seriesTitleName,
                          })}
                        </span>
                        <span className="block text-muted-foreground">
                          {candidate.sharesVolume
                            ? t("title.filmLink.addShareHint")
                            : t("error.reason.FILM_LINK_CROSS_VOLUME")}
                        </span>
                      </span>
                    </label>
                  ))}
                </RadioGroup>
              </div>
            ) : null}

            {/* Season Folder — series + anime */}
            {facet !== "MOVIE" ? (
              <label className="space-y-1">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("search.addConfigSeasonFolder")}
                </span>
                <Select
                  value={draft.seasonFolder ? "enabled" : "disabled"}
                  onValueChange={(v) =>
                    update({ seasonFolder: v === "enabled" })
                  }
                  disabled={isSubmitting}
                >
                  <SelectTrigger
                    id="add-to-catalog-season-folder"
                    className="h-12 w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="enabled">
                      {t("search.seasonFolder.enabled")}
                    </SelectItem>
                    <SelectItem value="disabled">
                      {t("search.seasonFolder.disabled")}
                    </SelectItem>
                  </SelectContent>
                </Select>
              </label>
            ) : null}

            {/* Minimum availability — movie only */}
            {facet === "MOVIE" ? (
              <label className="space-y-1">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("settings.minAvailabilityLabel")}
                </span>
                <Select
                  value={minAvailabilityValue}
                  onValueChange={(v) =>
                    update({
                      minAvailability: isMovieAvailabilityValue(v)
                        ? v
                        : undefined,
                    })
                  }
                  disabled={isSubmitting}
                >
                  <SelectTrigger
                    id="add-to-catalog-min-availability"
                    className="h-12 w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {libraryDefaultAvailability ? null : (
                      <SelectItem value={LIBRARY_DEFAULT_AVAILABILITY_VALUE}>
                        {t("settings.minAvailability.default")}
                      </SelectItem>
                    )}
                    {MOVIE_AVAILABILITY_VALUES.map((value) => (
                      <SelectItem key={value} value={value}>
                        {t(`settings.minAvailability.${value}`)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                {showNoReleaseDateHint ? (
                  <span
                    id="add-to-catalog-min-availability-hint"
                    className="block text-xs text-muted-foreground"
                  >
                    {t("search.addConfigMinAvailabilityNoReleaseDate")}
                  </span>
                ) : null}
              </label>
            ) : null}

            {/* Monitored checkbox — movie only */}
            {facet === "MOVIE" ? (
              <label className="flex items-center gap-4 rounded-xl border border-primary/30 bg-primary/10 p-4 sm:col-span-2">
                <Switch
                  id="add-to-catalog-monitored"
                  checked={draft.monitorType === "MONITORED"}
                  onCheckedChange={(v) =>
                    update({
                      monitorType: v === true ? "MONITORED" : "UNMONITORED",
                    })
                  }
                  disabled={isSubmitting}
                  size="lg"
                />
                <span className="min-w-0">
                  <span className="block text-base font-semibold text-card-foreground">
                    {t("title.monitored")}
                  </span>
                  <span className="block text-sm text-muted-foreground">
                    {t("search.monitorType.monitored")}
                  </span>
                </span>
              </label>
            ) : (
              /* Monitor Type — series + anime */
              <label className="space-y-1">
                <span className="block text-xs font-medium text-card-foreground">
                  {t("search.addConfigMonitorType")}
                </span>
                <Select
                  value={draft.monitorType}
                  onValueChange={(v) => {
                    const monitorType = v as MetadataCatalogMonitorType;
                    update({
                      monitorType,
                      // A stale selection must never ride along with another type.
                      monitorSelection:
                        monitorType === "ADVANCED"
                          ? draft.monitorSelection
                          : undefined,
                    });
                  }}
                  disabled={isSubmitting}
                >
                  <SelectTrigger
                    id="add-to-catalog-monitor-type"
                    className="h-12 w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {monitorOptions.map((option) => (
                      <SelectItem key={option.value} value={option.value}>
                        {option.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </label>
            )}

            <CatalogAudioLanguageFields
              idPrefix="add-to-catalog"
              value={audioLanguages}
              onChange={setAudioLanguages}
              inheritedRequired={
                selectedLibrary?.inheritedRequiredAudioLanguages ?? null
              }
              inheritedPreferred={
                selectedLibrary?.inheritedPreferredAudioLanguages ?? null
              }
              disabled={isSubmitting}
            />
          </div>

          {advancedSelected ? (
            <MonitorSelectionPicker
              facet={facet}
              smgId={advancedSmgId}
              tvdbId={advancedTvdbId}
              value={draft.monitorSelection ?? EMPTY_MONITOR_SELECTION}
              onChange={(monitorSelection) => update({ monitorSelection })}
              onLoadingChange={setMonitorSelectionLoading}
              disabled={isSubmitting}
              idPrefix="add-to-catalog"
              includeSpecialsByDefault={includeSpecialsByDefault}
            />
          ) : null}

          {catalogConfigLoading ? (
            <div
              id="add-to-catalog-config-loading"
              className="flex items-center gap-2 rounded-md border border-dashed border-border/80 bg-muted/30 px-3 py-2 text-sm text-muted-foreground"
            >
              <LoadingMark className="h-4 w-4 text-primary" />
              <span>{t("label.loading")}</span>
            </div>
          ) : null}

          <DialogFooter className="items-stretch gap-3 sm:items-center">
            <Button
              id="add-to-catalog-cancel"
              type="button"
              variant="outline"
              onClick={() => onOpenChange(false)}
              disabled={isSubmitting}
              className="h-12 px-8"
            >
              {t("label.cancel")}
            </Button>
            <Button
              id="add-to-catalog-submit"
              type="button"
              onClick={() => void handleSubmit()}
              disabled={
                isSubmitting ||
                !qualityProfileValue ||
                !submitAllowed ||
                advancedBlocksSubmit
              }
              className="h-12 gap-2 bg-primary px-8 text-primary-foreground hover:bg-primary/90"
            >
              {isSubmitting ? (
                <LoadingMark className="h-4 w-4" />
              ) : (
                <Plus className="h-5 w-5" />
              )}
              {isSubmitting ? t("search.adding") : t("title.addToCatalog")}
            </Button>
          </DialogFooter>
        </div>
      </DialogContent>
    </Dialog>
  );
}
