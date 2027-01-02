import * as React from "react";
import { Check, Plus, SlidersHorizontal } from "lucide-react";
import { useNavigate } from "react-router";
import { useClient, useQuery } from "urql";

import { Choice, TvButton } from "@/components/setup/tv/tv-kit";
import { useStorageName } from "@/components/setup/tv/tv-setup-library";
import { useListTitleMetadata } from "@/components/views/lists/use-list-title-metadata";
import { formatRuntimeFromMinutes } from "@/components/views/series-overview/helpers";
import {
  audioLanguageOptions,
  canonicalAudioLanguageCode,
  formatAudioLanguageLabels,
  ORIGINAL_AUDIO_LANGUAGE_CODE,
} from "@/lib/constants/audio-languages";
import { useTranslate } from "@/lib/context/translate-context";
import { defaultMonitorTypeForFacet } from "@/lib/facets/helpers";
import { facetById } from "@/lib/facets/registry";
import { useFacets } from "@/lib/facets/use-facets";
import {
  approvalAddedQualityProfilesQuery,
  filmLinkAddCandidatesQuery,
  libraryDefaultMovieAvailabilityQuery,
  libraryMonitorSpecialsQuery,
  seriesMoviesTrackingFilmQuery,
  storageLocationsQuery,
  tvAddConfigQuery,
} from "@/lib/graphql/queries";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import { getGraphqlLanguage } from "@/lib/graphql/urql-client";
import { metadataLanguageForUi } from "@/lib/i18n";
import type { AuthUser } from "@/lib/hooks/use-auth";
import type {
  MetadataCatalogAddOptions,
  MetadataCatalogMonitorType,
} from "@/lib/hooks/use-global-search";
import type { Facet } from "@/lib/types";
import type { ViewCategoryId } from "@/lib/types/quality-profiles";
import {
  MOVIE_AVAILABILITY_VALUES,
  isMovieAvailabilityValue,
} from "@/lib/types/settings";
import { qualityProfileDisplayName } from "@/lib/types/title-quality-profiles";
import type {
  LibraryRecord,
  MonitorSelectionDraft,
  SameFilmPairing,
} from "@/lib/types/titles";
import { advancedSpecialsDefault } from "@/lib/utils/anime-add-options";
import {
  canSubmitCatalogAdd,
  catalogAddOptionsForSubmit,
  defaultCatalogRootFolderId,
  effectiveCatalogQualityProfileId,
  inheritedCatalogQualityProfileLabel,
} from "@/lib/utils/catalog-add-quality-profile";
import {
  catalogAudioLanguagesForSubmit,
  inheritedAudioLanguagesLabel,
  INHERIT_CATALOG_AUDIO_LANGUAGES,
  type CatalogAudioLanguageDraft,
} from "@/lib/utils/catalog-audio-languages";
import {
  defaultMonitorTypesForFacet,
  MONITOR_TYPE_LABEL_KEYS,
} from "@/lib/utils/default-monitor-type";
import { metadataResultTvdbId } from "@/lib/utils/metadata-result-identity";
import {
  EMPTY_MONITOR_SELECTION,
  isMonitorSelectionEmpty,
  monitorSelectionMovieKey,
  normalizeMonitorSelection,
} from "@/lib/utils/monitor-selection";
import {
  canManageCatalogSettingsPages,
  canViewQualityProfiles,
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { rootFolderFreeSpaceLabel } from "@/lib/utils/root-folder-free-space";
import { filmTmdbIdForAdd, seriesMoviePlaces } from "@/lib/utils/same-film";
import {
  defaultMonitorSelection,
  loadSeriesMonitorChoices,
  seriesMonitorChoicesKey,
  seriesMonitorIdentityKey,
  type SeasonChoice,
  type SeriesMonitorChoices,
  type SeriesMovieChoice,
} from "@/lib/utils/series-monitor-choices";
import {
  tvDefaultQualityProfileId,
  tvLikelyFirst,
  tvPreferredAudioTicked,
  tvRatingOfTen,
  tvRequiredAudioTicked,
  tvToggled,
  type TvAddStep,
} from "@/lib/utils/tv-add";
import { TV_SEARCH_PATH } from "@/lib/utils/tv-search";
import { storageLocations } from "@/lib/utils/tv-setup";
import { tvStoragePlace } from "@/lib/utils/tv-settings";

import { Backdrop, Meta, ScreenState } from "./tv-parts";
import "./tv-add.css";

type TvAddLibrary = Pick<
  LibraryRecord,
  | "id"
  | "name"
  | "isDefault"
  | "qualityProfileId"
  | "defaultMonitorType"
  | "inheritedRequiredAudioLanguages"
  | "inheritedPreferredAudioLanguages"
  | "roots"
>;

type TvAddConfigData = {
  qualityProfileSettings?: {
    globalProfileId?: string | null;
    profiles?: Array<{ id: string; name: string }> | null;
    categorySelections?: Array<{
      scope: ViewCategoryId;
      effectiveProfileId?: string | null;
    }> | null;
  } | null;
  libraries?: TvAddLibrary[] | null;
};

type FilmLinkCandidate = {
  seriesMovieLinkId: string;
  seriesTitleName: string;
  seriesFacet: Facet;
  sharesVolume: boolean;
};

/** What the person changed from what the library would do by itself. */
type Picked = {
  libraryId?: string;
  qualityProfileId?: string;
  rootFolderId?: string;
  seasonFolder?: boolean;
  monitorType?: MetadataCatalogMonitorType;
  minAvailability?: string;
  monitorSelection?: MonitorSelectionDraft;
};

/**
 * One option, or one choice of an option. One with nothing to press is a
 * fact: it is drawn in its place, and the remote passes over it.
 */
function Opt({
  name,
  note,
  value,
  ticked,
  first,
  onClick,
}: {
  name: string;
  note?: string | null;
  value?: string | null;
  ticked?: boolean;
  first?: boolean;
  onClick?: () => void;
}) {
  const content = (
    <>
      <span className="tva-act-text">
        <span className="tva-act-name">{name}</span>
        {note ? <span className="tva-act-sub">{note}</span> : null}
      </span>
      <span className="tva-act-end tva-opt-end">
        {value ? <span className="tva-act-state">{value}</span> : null}
        {ticked ? <Check size={34} aria-hidden="true" /> : null}
      </span>
    </>
  );
  return onClick ? (
    <Choice
      className="tva-act tva-opt tva-focus"
      aria-pressed={ticked}
      first={first}
      onClick={onClick}
    >
      {content}
    </Choice>
  ) : (
    <div className="tva-act tva-opt tva-opt-fact">{content}</div>
  );
}

/**
 * A found title and everything about adding it. Add alone adds it the way
 * its library would; More options holds every choice the full app offers.
 */
export function TvAdd({
  pickId,
  step,
  facet,
  item,
  user,
  busy,
  onAdd,
}: {
  pickId: string;
  /** The screen the history is on; null is the title itself. */
  step: TvAddStep | null;
  facet: Facet;
  item: MetadataTvdbSearchItem;
  user: AuthUser;
  busy: boolean;
  onAdd: (options: MetadataCatalogAddOptions) => void;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const client = useClient();
  const definition = facetById(facet);
  const film = facet === "MOVIE";

  const [picked, setPicked] = React.useState<Picked>({});
  const [audio, setAudio] = React.useState<CatalogAudioLanguageDraft>(
    INHERIT_CATALOG_AUDIO_LANGUAGES,
  );
  const [switchedOff, setSwitchedOff] = React.useState<{
    libraryId: string;
    keys: string[];
  } | null>(null);
  const [linkSameFilm, setLinkSameFilm] = React.useState("");

  // The screen before this one, so coming back lands on what opened it.
  const [seen, setSeen] = React.useState<{
    step: TvAddStep | null;
    before: TvAddStep | null;
  }>({ step, before: null });
  if (seen.step !== step) setSeen({ step, before: seen.step });
  const cameFrom = seen.step !== step ? seen.step : seen.before;

  const open = (next: TvAddStep) =>
    navigate(TV_SEARCH_PATH, { state: { tvPick: pickId, tvAdd: next } });
  const back = () => navigate(-1);

  // The languages ticked when a language list opened lead it, and stay put
  // while more are ticked, so no row moves under the remote.
  const tickedAudio = (at: TvAddStep | null) =>
    at === "requiredAudio"
      ? audio.required
      : at === "preferredAudio"
        ? audio.preferred
        : [];
  const [audioTop, setAudioTop] = React.useState<{
    step: TvAddStep | null;
    codes: readonly string[];
  }>(() => ({ step, codes: tickedAudio(step) }));
  if (audioTop.step !== step) setAudioTop({ step, codes: tickedAudio(step) });

  // ── What there is to choose from ──────────────────────────
  const mayConfigure = canViewQualityProfiles(user);
  const [config, reloadConfig] = useQuery<TvAddConfigData>({
    query: tvAddConfigQuery,
    variables: { facet },
    pause: !mayConfigure,
    requestPolicy: "cache-and-network",
  });
  const settings = config.data?.qualityProfileSettings ?? null;
  const profiles = React.useMemo(
    () =>
      (settings?.profiles ?? []).map((profile) => ({
        id: profile.id.trim(),
        name: profile.name.trim() || profile.id.trim(),
      })),
    [settings],
  );
  const libraries = React.useMemo(
    () => config.data?.libraries ?? [],
    [config.data],
  );
  const library =
    libraries.find((candidate) => candidate.id === picked.libraryId) ??
    libraries.find((candidate) => candidate.isDefault) ??
    libraries[0] ??
    null;
  const libraryId = library?.id ?? null;
  const roots = (library?.roots ?? []).flatMap((root) => {
    const id = root.id?.trim();
    return id ? [{ ...root, id }] : [];
  });
  const pickedRootId = picked.rootFolderId?.trim();
  const rootId =
    pickedRootId && roots.some((root) => root.id === pickedRootId)
      ? pickedRootId
      : defaultCatalogRootFolderId(roots) || "";
  const rootPath = roots.find((root) => root.id === rootId)?.path ?? "";
  const configLoading = mayConfigure && !config.data && config.fetching;
  const configured =
    library !== null &&
    canSubmitCatalogAdd({
      catalogConfigLoading: configLoading,
      qualityProfileCount: profiles.length,
      hasCatalogDestination: true,
      libraryRequired: true,
      hasSelectedLibrary: true,
    });

  const defaultProfileId = tvDefaultQualityProfileId(
    definition?.scopeId ?? facet,
    settings,
  );
  const inheritedProfileLabel = inheritedCatalogQualityProfileLabel(
    library,
    defaultProfileId,
    profiles,
    t("search.addConfigInheritLibrary"),
  );
  const pickedProfileId = picked.qualityProfileId?.trim() || "";
  const mainProfileId =
    pickedProfileId ||
    effectiveCatalogQualityProfileId(library, defaultProfileId);
  const mainProfileName =
    profiles.find((profile) => profile.id === mainProfileId)?.name ?? null;

  const monitorType =
    picked.monitorType ??
    defaultMonitorTypeForFacet(facet, library?.defaultMonitorType);
  const seasonFolder = picked.seasonFolder ?? !film;
  const advanced = !film && monitorType === "ADVANCED";

  // The library's own threshold is read only to show it as the choice.
  const [availability] = useQuery<{
    librarySettings?: { defaultMovieAvailability?: string | null } | null;
  }>({
    query: libraryDefaultMovieAvailabilityQuery,
    variables: { libraryId },
    pause: !film || !libraryId || step == null,
  });
  const libraryAvailability = isMovieAvailabilityValue(
    availability.data?.librarySettings?.defaultMovieAvailability,
  )
    ? (availability.data?.librarySettings?.defaultMovieAvailability ?? null)
    : null;
  const availabilityValue =
    picked.minAvailability ?? libraryAvailability ?? null;
  const availabilityLabel = availabilityValue
    ? t(`settings.minAvailability.${availabilityValue}`)
    : t("settings.minAvailability.default");

  // Added quality profiles, for someone who may read the library's.
  const mayReadProfiles =
    canManageCatalogSettingsPages(user) ||
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.manageLibrary);
  const [extra] = useQuery<{
    libraryAddedQualityProfiles?: Array<{
      key: string;
      qualityProfileName: string | null;
    }> | null;
  }>({
    query: approvalAddedQualityProfilesQuery,
    variables: { libraryId },
    pause: !mayReadProfiles || !libraryId || step == null,
  });
  const extraProfiles = extra.data?.libraryAddedQualityProfiles ?? [];
  const offKeys = React.useMemo(
    () => (switchedOff?.libraryId === libraryId ? switchedOff.keys : []),
    [libraryId, switchedOff],
  );

  // A film another show already holds as a series movie.
  const filmTmdbId = filmTmdbIdForAdd(item, facet);
  const [tracking] = useQuery<{
    seriesMoviesTrackingFilm?: SameFilmPairing[] | null;
  }>({
    query: seriesMoviesTrackingFilmQuery,
    variables: { tmdbId: filmTmdbId },
    pause: !filmTmdbId,
  });
  const trackedIn = seriesMoviePlaces(tracking.data?.seriesMoviesTrackingFilm);
  const [shareable] = useQuery<{
    filmLinkAddCandidates?: FilmLinkCandidate[] | null;
  }>({
    query: filmLinkAddCandidatesQuery,
    variables: { tmdbId: filmTmdbId, libraryId, rootPath },
    pause: !film || !filmTmdbId || !libraryId || !rootPath || step == null,
  });
  const facetVisibility = useFacets();
  const shareCandidates = facetVisibility.filter(
    shareable.data?.filmLinkAddCandidates ?? [],
    (candidate) => candidate.seriesFacet,
  );
  const shareWith = shareCandidates.find(
    (candidate) =>
      candidate.seriesMovieLinkId === linkSameFilm && candidate.sharesVolume,
  );

  // What the device calls its storage, so a folder reads as setup named it.
  const [places] = useQuery<{
    browsePath?: Parameters<typeof storageLocations>[0] | null;
  }>({
    query: storageLocationsQuery,
    variables: { path: "/" },
    pause: step == null,
  });
  const storageName = useStorageName();
  const locations = React.useMemo(
    () => storageLocations(places.data?.browsePath ?? []),
    [places.data],
  );
  const folderName = (path: string) => {
    const place = tvStoragePlace(path, locations);
    return place
      ? [storageName(place.location), ...place.below].join(" / ")
      : path;
  };

  // ── Advanced: the seasons and series movies to pick from ──
  const tvdbId = metadataResultTvdbId(item);
  const smgId = item.smgId != null && item.smgId > 0 ? item.smgId : null;
  const seriesKey = seriesMonitorIdentityKey(smgId, tvdbId);

  // Artwork and a rating, which a search does not bring.
  const [described, describe] = useListTitleMetadata(
    smgId !== null
      ? { movie: film, input: { smgId } }
      : Number(tvdbId) > 0
        ? { movie: film, input: { tvdbId } }
        : null,
  );
  // Asked once however often this runs.
  React.useEffect(describe);
  const [seasons, setSeasons] = React.useState<{
    key: string;
    choices: SeriesMonitorChoices | null;
  } | null>(null);
  const [seasonsTry, setSeasonsTry] = React.useState(0);
  React.useEffect(() => {
    if (!advanced || !seriesKey) return;
    let live = true;
    const language = getGraphqlLanguage();
    const key = seriesMonitorChoicesKey(seriesKey, language);
    loadSeriesMonitorChoices(client, { smgId, tvdbId, language }).then(
      (choices) => {
        if (live) setSeasons({ key, choices });
      },
      () => {
        if (live) setSeasons({ key, choices: null });
      },
    );
    return () => {
      live = false;
    };
  }, [advanced, client, seasonsTry, seriesKey, smgId, tvdbId]);
  const seasonsLoading = advanced && seriesKey !== "" && seasons === null;
  const seasonChoices = seasons?.choices ?? null;

  // The chosen library's specials setting seeds the selection, as the server
  // resolves it for the add. Unread, specials start unticked.
  const [specials] = useQuery<{
    librarySettings?: { monitorSpecials?: boolean | null } | null;
  }>({
    query: libraryMonitorSpecialsQuery,
    variables: { libraryId },
    pause: !advanced || !libraryId,
  });
  const includeSpecials = advancedSpecialsDefault({
    facet,
    libraryId,
    librarySpecials:
      specials.fetching && !specials.data
        ? undefined
        : (specials.data?.librarySettings?.monitorSpecials ?? null),
    instanceSpecials: null,
  });
  const [seededFor, setSeededFor] = React.useState<string | null>(null);
  React.useEffect(() => {
    if (!advanced) {
      setSeededFor(null);
      return;
    }
    if (!seasons?.choices || includeSpecials == null) return;
    if (seededFor === seasons.key) return;
    setSeededFor(seasons.key);
    const choices = seasons.choices;
    setPicked((held) =>
      isMonitorSelectionEmpty(held.monitorSelection)
        ? {
            ...held,
            monitorSelection: defaultMonitorSelection(choices, includeSpecials),
          }
        : held,
    );
  }, [advanced, includeSpecials, seasons, seededFor]);
  const selection = picked.monitorSelection ?? EMPTY_MONITOR_SELECTION;
  const advancedBlocksAdd =
    advanced &&
    (!seriesKey || seasonsLoading || isMonitorSelectionEmpty(selection));

  const add = () => {
    if (busy || seasonsLoading) return;
    if (advancedBlocksAdd) {
      // Picking seasons by hand with none picked: that comes first.
      open(seriesKey ? "seasons" : "monitor");
      return;
    }
    if (!configured || !library) {
      // Nothing to choose from could be read: the server's own defaults.
      onAdd({
        seasonFolder: !film,
        monitorType: defaultMonitorTypeForFacet(facet),
      });
      return;
    }
    const chosenAudio = catalogAudioLanguagesForSubmit(audio);
    onAdd(
      catalogAddOptionsForSubmit({
        libraryId: library.id,
        qualityProfileId: pickedProfileId || undefined,
        rootFolderId: rootId || undefined,
        seasonFolder,
        monitorType,
        minAvailability: picked.minAvailability,
        monitorSelection: advanced ? selection : undefined,
        requiredAudioLanguages: chosenAudio.required,
        preferredAudioLanguages: chosenAudio.preferred,
        linkSameFilm: shareWith?.seriesMovieLinkId,
        // Sent only when one is off: an empty list changes nothing.
        disabledQualityProfileKeys: offKeys.length > 0 ? offKeys : undefined,
      }),
    );
  };

  const addLabel = t("tvApp.addTo", {
    library: library?.name ?? (definition ? t(definition.navLabelKey) : facet),
  });
  const originalLabel = t("title.originalAudioLanguagePerTitle");
  const languages = tvLikelyFirst(audioLanguageOptions(originalLabel), [
    ...audioTop.codes,
    ORIGINAL_AUDIO_LANGUAGE_CODE,
    canonicalAudioLanguageCode(metadataLanguageForUi(getGraphqlLanguage())),
    "eng",
  ]);
  const formatLanguages = (codes: string[]) =>
    formatAudioLanguageLabels(codes, originalLabel);
  const inheritLabel = t("search.addConfigInheritLibrary");
  const requiredInherit = inheritedAudioLanguagesLabel(
    inheritLabel,
    library?.inheritedRequiredAudioLanguages ?? null,
    formatLanguages,
    t("label.none"),
  );
  const preferredInherit = inheritedAudioLanguagesLabel(
    inheritLabel,
    library?.inheritedPreferredAudioLanguages ?? null,
    formatLanguages,
    t("label.none"),
  );
  const requiredLabel =
    audio.requiredMode === "none"
      ? t("search.addConfigAudioRequireNone")
      : audio.requiredMode === "choose" && audio.required.length > 0
        ? formatLanguages(audio.required)
        : requiredInherit;
  const preferredLabel =
    audio.preferredMode === "choose" && audio.preferred.length > 0
      ? formatLanguages(audio.preferred)
      : preferredInherit;
  const seasonName = (season: SeasonChoice) =>
    season.number === 0
      ? t("monitorSelection.specials")
      : season.label
        ? t("monitorSelection.seasonNamed", {
            number: season.number,
            name: season.label,
          })
        : t("monitorSelection.season", { number: season.number });
  const monitorTypes: readonly MetadataCatalogMonitorType[] = [
    ...defaultMonitorTypesForFacet(facet),
    "ADVANCED",
  ];

  // ── The title itself ──────────────────────────────────────
  const poster =
    selectPosterVariantUrl(item.posterUrl ?? described?.posterUrl, "w250") ??
    null;
  const art = (
    <div className="tva-find-art">
      {poster ? <img src={poster} alt="" /> : <span>{item.name}</span>}
    </div>
  );
  const waiting = busy || seasonsLoading;
  if (step == null) {
    const overview = item.overview || described?.overview;
    return (
      <>
        <Backdrop url={item.backgroundUrl ?? described?.backgroundUrl} />
        <div className="tva-find-pick tva-add-pick">
          {art}
          <div className="tva-find-text">
            <h1
              className={`tva-name${item.name.length > 28 ? " is-long" : ""}`}
            >
              {item.name}
            </h1>
            <Meta
              facts={[
                item.year ? String(item.year) : null,
                formatRuntimeFromMinutes(
                  item.runtimeMinutes ?? described?.runtimeMinutes ?? null,
                ),
              ]}
              rating={
                item.rating ?? tvRatingOfTen(described?.externalRatings ?? [])
              }
            />
            {described && described.genresAndThemes.length > 0 ? (
              <p className="tva-add-genres">
                {described.genresAndThemes.slice(0, 4).join(" · ")}
              </p>
            ) : null}
            {overview ? <p className="tva-overview">{overview}</p> : null}
            {trackedIn.length > 0 ? (
              <p className="tva-add-note" role="status">
                {t("title.sameFilmBeforeAdd", {
                  titles: trackedIn.map((place) => place.name).join(", "),
                })}
              </p>
            ) : null}
            <div className="tva-actions">
              <TvButton
                kind="primary"
                className="tva-focus"
                icon={Plus}
                first={cameFrom == null}
                unavailable={waiting}
                onClick={add}
              >
                {addLabel}
              </TvButton>
              {configured ? (
                <TvButton
                  className="tva-focus"
                  icon={SlidersHorizontal}
                  first={cameFrom != null}
                  onClick={() => open("options")}
                >
                  {t("tvApp.moreOptions")}
                </TvButton>
              ) : null}
            </div>
            {advancedBlocksAdd ? (
              <p className="tva-add-note">{t("monitorSelection.emptyHint")}</p>
            ) : null}
          </div>
        </div>
      </>
    );
  }

  // Every other screen needs the choices; without them there are none.
  if (!configured || !library) {
    return configLoading ? (
      <ScreenState centred title={t("label.loading")} />
    ) : (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        onRetry={() => reloadConfig({ requestPolicy: "network-only" })}
      />
    );
  }

  const screen = (heading: string, rows: React.ReactNode) => (
    <>
      <div className="tva-lib-head">
        <h1>{heading}</h1>
        <span>{item.name}</span>
      </div>
      <div className="tva-act-list tva-add-list" data-tvf-scroll="">
        {rows}
      </div>
    </>
  );
  const choose = (change: Picked) => {
    setPicked((held) => ({ ...held, ...change }));
    back();
  };

  switch (step) {
    case "options":
      return (
        <>
          <div className="tva-lib-head">
            <h1>{t("tvApp.addOptions")}</h1>
            <span>{item.name}</span>
          </div>
          <div className="tva-add-split">
            <div
              className="tva-act-list tva-add-list tva-add-options"
              data-tvf-scroll=""
            >
              <Opt
                name={t("search.addConfigLibrary")}
                value={library.name}
                first={cameFrom === "library" || cameFrom == null}
                onClick={
                  libraries.length > 1 ? () => open("library") : undefined
                }
              />
              <Opt
                name={t("search.addConfigQualityProfile")}
                value={
                  pickedProfileId
                    ? (mainProfileName ?? pickedProfileId)
                    : inheritedProfileLabel
                }
                first={
                  cameFrom === "profile" ||
                  (cameFrom == null && libraries.length < 2)
                }
                onClick={() => open("profile")}
              />
              {extraProfiles.length > 0 ? (
                <Opt
                  name={t("qualityProfiles.newTitle.heading")}
                  value={`${1 + extraProfiles.length - offKeys.length} / ${1 + extraProfiles.length}`}
                  first={cameFrom === "extraProfiles"}
                  onClick={() => open("extraProfiles")}
                />
              ) : null}
              {roots.length > 0 ? (
                <Opt
                  name={t("search.addConfigRootFolder")}
                  value={folderName(rootPath)}
                  first={cameFrom === "folder"}
                  onClick={roots.length > 1 ? () => open("folder") : undefined}
                />
              ) : null}
              {shareCandidates.length > 0 ? (
                <Opt
                  name={t("title.filmLink.addHeading")}
                  value={
                    shareWith
                      ? shareWith.seriesTitleName
                      : t("title.filmLink.addNone")
                  }
                  first={cameFrom === "fileShare"}
                  onClick={() => open("fileShare")}
                />
              ) : null}
              {film ? (
                <>
                  <Opt
                    name={t("settings.minAvailabilityLabel")}
                    value={availabilityLabel}
                    note={
                      !item.year && availabilityValue !== "announced"
                        ? t("search.addConfigMinAvailabilityNoReleaseDate")
                        : null
                    }
                    first={cameFrom === "availability"}
                    onClick={() => open("availability")}
                  />
                  <Opt
                    name={t("title.monitored")}
                    value={t(
                      monitorType === "MONITORED" ? "label.yes" : "label.no",
                    )}
                    onClick={() =>
                      setPicked((held) => ({
                        ...held,
                        monitorType:
                          monitorType === "MONITORED"
                            ? "UNMONITORED"
                            : "MONITORED",
                      }))
                    }
                  />
                </>
              ) : (
                <>
                  <Opt
                    name={t("search.addConfigSeasonFolder")}
                    value={t(
                      seasonFolder
                        ? "search.seasonFolder.enabled"
                        : "search.seasonFolder.disabled",
                    )}
                    onClick={() =>
                      setPicked((held) => ({
                        ...held,
                        seasonFolder: !seasonFolder,
                      }))
                    }
                  />
                  <Opt
                    name={t("search.addConfigMonitorType")}
                    value={t(MONITOR_TYPE_LABEL_KEYS[monitorType])}
                    first={cameFrom === "monitor"}
                    onClick={() => open("monitor")}
                  />
                  {advanced ? (
                    <Opt
                      name={t("monitorSelection.seasons")}
                      note={
                        !seriesKey
                          ? t("monitorSelection.unavailable")
                          : isMonitorSelectionEmpty(selection) &&
                              !seasonsLoading
                            ? t("monitorSelection.emptyHint")
                            : null
                      }
                      value={
                        seasonsLoading
                          ? t("label.loading")
                          : String(
                              selection.seasonNumbers.length +
                                selection.seriesMovies.length,
                            )
                      }
                      first={cameFrom === "seasons"}
                      onClick={seriesKey ? () => open("seasons") : undefined}
                    />
                  ) : null}
                </>
              )}
              <Opt
                name={t("search.addConfigRequiredAudio")}
                value={requiredLabel}
                first={cameFrom === "requiredAudio"}
                onClick={() => open("requiredAudio")}
              />
              <Opt
                name={t("search.addConfigPreferredAudio")}
                value={preferredLabel}
                first={cameFrom === "preferredAudio"}
                onClick={() => open("preferredAudio")}
              />
            </div>
            <aside className="tva-add-aside">
              {art}
              <TvButton
                kind="primary"
                className="tva-focus"
                icon={Plus}
                unavailable={waiting}
                onClick={add}
              >
                {addLabel}
              </TvButton>
              {advancedBlocksAdd ? (
                <p className="tva-add-note">
                  {t("monitorSelection.emptyHint")}
                </p>
              ) : null}
            </aside>
          </div>
        </>
      );

    case "library":
      return screen(
        t("search.addConfigLibrary"),
        libraries.map((candidate) => (
          <Opt
            key={candidate.id}
            name={candidate.name}
            ticked={candidate.id === library.id}
            first={candidate.id === library.id}
            onClick={() =>
              // Another library has its own folders and its own way to
              // monitor, so those start again from its defaults.
              choose({
                libraryId: candidate.id,
                rootFolderId: undefined,
                monitorType: undefined,
                monitorSelection: undefined,
              })
            }
          />
        )),
      );

    case "profile":
      return screen(
        t("search.addConfigQualityProfile"),
        <>
          <Opt
            name={inheritedProfileLabel}
            ticked={!pickedProfileId}
            first={!pickedProfileId}
            onClick={() => choose({ qualityProfileId: undefined })}
          />
          {profiles.map((profile) => (
            <Opt
              key={profile.id}
              name={profile.name}
              ticked={profile.id === pickedProfileId}
              first={profile.id === pickedProfileId}
              onClick={() => choose({ qualityProfileId: profile.id })}
            />
          ))}
        </>,
      );

    case "extraProfiles":
      return screen(
        t("qualityProfiles.newTitle.heading"),
        <>
          <Opt
            name={qualityProfileDisplayName(
              { isMain: true, qualityProfileName: mainProfileName },
              t,
            )}
            note={t("qualityProfiles.mainBadge")}
            value={t("qualityProfiles.newTitle.mainAlwaysOn")}
            ticked
          />
          {extraProfiles.map((row, index) => (
            <Opt
              key={row.key}
              name={qualityProfileDisplayName(
                { isMain: false, qualityProfileName: row.qualityProfileName },
                t,
              )}
              ticked={!offKeys.includes(row.key)}
              first={index === 0}
              onClick={() =>
                setSwitchedOff({
                  libraryId: library.id,
                  keys: tvToggled(offKeys, row.key),
                })
              }
            />
          ))}
        </>,
      );

    case "folder":
      return screen(
        t("search.addConfigRootFolder"),
        roots.map((root) => (
          <Opt
            key={root.id}
            name={folderName(root.path)}
            note={rootFolderFreeSpaceLabel(root, t)}
            ticked={root.id === rootId}
            first={root.id === rootId}
            onClick={() => choose({ rootFolderId: root.id })}
          />
        )),
      );

    case "fileShare":
      return screen(
        t("title.filmLink.addHeading"),
        <>
          <Opt
            name={t("title.filmLink.addNone")}
            ticked={!shareWith}
            first={!shareWith}
            onClick={() => {
              setLinkSameFilm("");
              back();
            }}
          />
          {shareCandidates.map((candidate) => (
            <Opt
              key={candidate.seriesMovieLinkId}
              name={t("title.filmLink.addShareWith", {
                name: candidate.seriesTitleName,
              })}
              note={
                candidate.sharesVolume
                  ? t("title.filmLink.addShareHint")
                  : t("error.reason.FILM_LINK_CROSS_VOLUME")
              }
              ticked={
                candidate.seriesMovieLinkId === shareWith?.seriesMovieLinkId
              }
              first={
                candidate.seriesMovieLinkId === shareWith?.seriesMovieLinkId
              }
              onClick={
                candidate.sharesVolume
                  ? () => {
                      setLinkSameFilm(candidate.seriesMovieLinkId);
                      back();
                    }
                  : undefined
              }
            />
          ))}
        </>,
      );

    case "availability":
      return screen(
        t("settings.minAvailabilityLabel"),
        <>
          {libraryAvailability ? null : (
            <Opt
              name={t("settings.minAvailability.default")}
              ticked={!picked.minAvailability}
              first={!picked.minAvailability}
              onClick={() => choose({ minAvailability: undefined })}
            />
          )}
          {MOVIE_AVAILABILITY_VALUES.map((value) => (
            <Opt
              key={value}
              name={t(`settings.minAvailability.${value}`)}
              ticked={value === availabilityValue}
              first={value === availabilityValue}
              onClick={() => choose({ minAvailability: value })}
            />
          ))}
        </>,
      );

    case "monitor":
      return screen(
        t("search.addConfigMonitorType"),
        monitorTypes.map((value) => (
          <Opt
            key={value}
            name={t(MONITOR_TYPE_LABEL_KEYS[value])}
            ticked={value === monitorType}
            first={value === monitorType}
            onClick={() =>
              choose({
                monitorType: value,
                // A stale selection must never ride along with another type.
                monitorSelection:
                  value === "ADVANCED" ? picked.monitorSelection : undefined,
              })
            }
          />
        )),
      );

    case "seasons": {
      if (!seriesKey) {
        return (
          <ScreenState centred title={t("monitorSelection.unavailable")} />
        );
      }
      if (seasonsLoading) {
        return <ScreenState centred title={t("monitorSelection.loading")} />;
      }
      if (!seasonChoices) {
        return (
          <ScreenState
            centred
            title={t("monitorSelection.loadFailed")}
            onRetry={() => {
              setSeasons(null);
              setSeasonsTry((count) => count + 1);
            }}
          />
        );
      }
      if (
        seasonChoices.seasons.length === 0 &&
        seasonChoices.seriesMovies.length === 0
      ) {
        return <ScreenState centred title={t("monitorSelection.noSeasons")} />;
      }
      const tickedMovies = new Set(
        selection.seriesMovies.map((movie) => monitorSelectionMovieKey(movie)),
      );
      const toggleMovie = (movie: SeriesMovieChoice) => {
        const without = selection.seriesMovies.filter(
          (held) => monitorSelectionMovieKey(held) !== movie.key,
        );
        setPicked((held) => ({
          ...held,
          monitorSelection: normalizeMonitorSelection({
            ...selection,
            seriesMovies: tickedMovies.has(movie.key)
              ? without
              : [
                  ...without,
                  { name: movie.name, externalIds: movie.externalIds },
                ],
          }),
        }));
      };
      return screen(
        t("monitorSelection.seasons"),
        <>
          {seasonChoices.seasons.map((season, index) => (
            <Opt
              key={season.number}
              name={seasonName(season)}
              ticked={selection.seasonNumbers.includes(season.number)}
              first={index === 0}
              onClick={() =>
                setPicked((held) => ({
                  ...held,
                  monitorSelection: normalizeMonitorSelection({
                    ...selection,
                    seasonNumbers: tvToggled(
                      selection.seasonNumbers,
                      season.number,
                    ),
                  }),
                }))
              }
            />
          ))}
          {seasonChoices.seriesMovies.map((movie, index) => (
            <Opt
              key={movie.key}
              name={movie.year ? `${movie.name} (${movie.year})` : movie.name}
              note={t("monitorSelection.seriesMovies")}
              ticked={tickedMovies.has(movie.key)}
              first={seasonChoices.seasons.length === 0 && index === 0}
              onClick={() => toggleMovie(movie)}
            />
          ))}
        </>,
      );
    }

    case "requiredAudio":
      return screen(
        t("search.addConfigRequiredAudio"),
        <>
          <Opt
            name={requiredInherit}
            ticked={
              audio.requiredMode === "inherit" ||
              (audio.requiredMode === "choose" && audio.required.length === 0)
            }
            first
            onClick={() =>
              setAudio({ ...audio, requiredMode: "inherit", required: [] })
            }
          />
          <Opt
            name={t("search.addConfigAudioRequireNone")}
            ticked={audio.requiredMode === "none"}
            onClick={() =>
              setAudio({ ...audio, requiredMode: "none", required: [] })
            }
          />
          {languages.map((language) => (
            <Opt
              key={language.code}
              name={language.name}
              ticked={
                audio.requiredMode === "choose" &&
                audio.required.includes(language.code)
              }
              onClick={() =>
                setAudio(tvRequiredAudioTicked(audio, language.code))
              }
            />
          ))}
        </>,
      );

    case "preferredAudio":
      return screen(
        t("search.addConfigPreferredAudio"),
        <>
          <Opt
            name={preferredInherit}
            ticked={
              audio.preferredMode === "inherit" || audio.preferred.length === 0
            }
            first
            onClick={() =>
              setAudio({ ...audio, preferredMode: "inherit", preferred: [] })
            }
          />
          {languages.map((language) => {
            const place =
              audio.preferredMode === "choose"
                ? audio.preferred.indexOf(language.code)
                : -1;
            return (
              <Opt
                key={language.code}
                name={language.name}
                value={place >= 0 ? String(place + 1) : null}
                ticked={place >= 0}
                onClick={() =>
                  setAudio(tvPreferredAudioTicked(audio, language.code))
                }
              />
            );
          })}
        </>,
      );

    default: {
      const unknown: never = step;
      throw new Error(`unsupported add step: ${String(unknown)}`);
    }
  }
}
