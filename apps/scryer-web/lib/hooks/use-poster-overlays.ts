import * as React from "react";
import { useClient } from "urql";

import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  deletePosterOverlayTemplateMutation,
  rebuildPosterOverlaysMutation,
  revertAllPosterOverlaysMutation,
  savePosterOverlayTemplateMutation,
  setPosterOverlayLibraryMutation,
  setPosterPushConnectionMutation,
  updatePosterOverlaySettingsMutation,
} from "@/lib/graphql/mutations";
import {
  posterOverlayEpisodeDiskEstimateQuery,
  posterOverlayEpisodeMasterCountsQuery,
  posterOverlayEpisodeMasterFailuresQuery,
  posterOverlayPassQuery,
  posterOverlayPosterDiskEstimateQuery,
  posterOverlayProgressQuery,
  posterOverlaysQuery,
  posterOverlayTemplateQuery,
  posterPushTargetsQuery,
  previewPosterOverlayTemplateQuery,
  validatePosterOverlayTemplateQuery,
} from "@/lib/graphql/queries";
import type {
  PosterCountdownChoice,
  PosterOverlayCounts,
  PosterOverlayDiskUsage,
  PosterOverlayDiskEstimate,
  PosterOverlayEpisodeMasterCounts,
  PosterOverlayEpisodeMasterFailures,
  PosterOverlayOverview,
  PosterOverlayPass,
  PosterOverlaySettings,
  PosterOverlayTemplate,
  PosterOverlayTemplateShape,
  PosterOverlayPreviewFacet,
  PosterOverlayPreviewState,
  PosterOverlaySample,
  PosterOverlaySwitch,
  PosterOverlayTemplateDraft,
  PosterOverlayTemplateValidation,
  PosterPushTarget,
} from "@/lib/types/poster-overlays";
import {
  overlayErrorMessage,
  overlayPayloadError,
} from "@/lib/utils/overlay-error-message";

/**
 * Network side of Settings > Poster overlays. The backend owns every rule;
 * this hook loads the overview once, sends each change, and applies what the
 * change's answer says. A change that moves the counts or starts a pass
 * reads only the counts and the pass again.
 */
export function usePosterOverlays() {
  const client = useClient();
  const t = useTranslate();
  const showStatus = useGlobalStatus();
  const [overview, setOverview] = React.useState<PosterOverlayOverview | null>(
    null,
  );
  const [loading, setLoading] = React.useState(true);
  const [loadError, setLoadError] = React.useState(false);
  const [busy, setBusy] = React.useState(false);

  const reload = React.useCallback(async () => {
    const result = await client
      .query(posterOverlaysQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    if (result.error || !result.data?.posterOverlays) {
      setLoadError(true);
    } else {
      setOverview(result.data.posterOverlays as PosterOverlayOverview);
      setLoadError(false);
    }
    setLoading(false);
  }, [client]);

  React.useEffect(() => {
    void reload();
  }, [reload]);

  /** Read the counts and the pass again, and nothing else. */
  const refreshProgress = React.useCallback(async () => {
    const result = await client
      .query(posterOverlayProgressQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    const progress = result.data?.posterOverlays as
      { counts: PosterOverlayCounts; pass: PosterOverlayPass } | undefined;
    if (progress) {
      setOverview((current) =>
        current
          ? { ...current, counts: progress.counts, pass: progress.pass }
          : current,
      );
    }
  }, [client]);

  // Follow a queued or running pass, then read the counts once so they show
  // its result. The pass query reads no database, so polling it is cheap.
  // While the pass renders, the counts are read again at most once per
  // COUNTS_REFRESH_MS, so the counts line moves with the pass.
  // Polling pauses while the tab is hidden and checks once on return.
  const pass = overview?.pass ?? null;
  const passActive = Boolean(pass?.queued || pass?.running);
  React.useEffect(() => {
    if (!passActive) {
      return;
    }
    let cancelled = false;
    let countsReadAt = Date.now();
    let countsRendered = -1;
    const check = async () => {
      if (document.hidden) {
        return;
      }
      const result = await client
        .query(posterOverlayPassQuery, {}, { requestPolicy: "network-only" })
        .toPromise();
      const next = result.data?.posterOverlayPass as
        PosterOverlayPass | undefined;
      if (cancelled || !next) {
        return;
      }
      if (next.queued || next.running) {
        const now = Date.now();
        if (
          next.rendered !== countsRendered &&
          now - countsReadAt >= COUNTS_REFRESH_MS
        ) {
          countsReadAt = now;
          countsRendered = next.rendered;
          void refreshProgress();
        } else {
          setOverview((current) =>
            current ? { ...current, pass: next } : current,
          );
        }
      } else {
        void refreshProgress();
      }
    };
    const timer = window.setInterval(() => void check(), PASS_POLL_MS);
    const onVisible = () => {
      if (!document.hidden) {
        void check();
      }
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [client, passActive, refreshProgress]);

  /**
   * Runs a mutation and reports failure. On success `apply` updates the
   * page from the answer, and `progress` reads the counts and pass again.
   */
  const run = React.useCallback(
    async (
      document: string,
      variables: Record<string, unknown>,
      failureKey: string,
      apply: (
        data: Record<string, unknown>,
        current: PosterOverlayOverview,
      ) => PosterOverlayOverview,
      progress: boolean,
    ): Promise<Record<string, unknown> | null> => {
      setBusy(true);
      try {
        const result = await client.mutation(document, variables).toPromise();
        if (result.error || !result.data) {
          showStatus(overlayErrorMessage(result.error, t, t(failureKey)));
          return null;
        }
        const data = result.data as Record<string, unknown>;
        setOverview((current) => (current ? apply(data, current) : current));
        if (progress) {
          await refreshProgress();
        }
        return data;
      } finally {
        setBusy(false);
      }
    },
    [client, refreshProgress, showStatus, t],
  );

  /**
   * Saves a library's poster switch and template, its episode switch when
   * `episodesEnabled` is given and its episode template when
   * `episodeTemplateId` is given (left out, the stored ones are kept).
   */
  const setLibrary = React.useCallback(
    (
      libraryId: string,
      enabled: boolean,
      templateId: string | null,
      episodesEnabled?: boolean,
      episodeTemplateId?: string | null,
    ) =>
      run(
        setPosterOverlayLibraryMutation,
        {
          input: {
            libraryId,
            enabled,
            templateId,
            ...(episodesEnabled === undefined ? {} : { episodesEnabled }),
            ...(episodeTemplateId === undefined ? {} : { episodeTemplateId }),
          },
        },
        "settings.posterOverlays.saveError",
        (_, current) => ({
          ...current,
          libraries: current.libraries.map((library) =>
            library.libraryId === libraryId
              ? {
                  ...library,
                  enabled,
                  templateId,
                  episodesEnabled: episodesEnabled ?? library.episodesEnabled,
                  episodeTemplateId:
                    episodeTemplateId === undefined
                      ? library.episodeTemplateId
                      : episodeTemplateId,
                }
              : library,
          ),
        }),
        true,
      ),
    [run],
  );

  /**
   * The disk space one switch of a library is estimated to take, read just
   * before it is turned on. Null when it could not be read.
   */
  const estimateDisk = React.useCallback(
    async (
      libraryId: string,
      which: PosterOverlaySwitch,
    ): Promise<PosterOverlayDiskUsage | null> => {
      const result = await client
        .query(
          which === "episodes"
            ? posterOverlayEpisodeDiskEstimateQuery
            : posterOverlayPosterDiskEstimateQuery,
          { libraryId },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const estimate = result.data?.posterOverlayDiskEstimate as
        PosterOverlayDiskEstimate | undefined;
      if (result.error || !estimate) {
        return null;
      }
      return (
        (which === "episodes" ? estimate.episodes : estimate.posters) ?? null
      );
    },
    [client],
  );

  const saveSettings = React.useCallback(
    async (reconcileIntervalSeconds: number) => {
      const saved = await run(
        updatePosterOverlaySettingsMutation,
        { input: { reconcileIntervalSeconds } },
        "settings.posterOverlays.saveError",
        (data, current) => ({
          ...current,
          settings: {
            ...current.settings,
            ...(data.updatePosterOverlaySettings as Partial<PosterOverlaySettings>),
          },
        }),
        false,
      );
      if (saved) {
        showStatus(t("settings.posterOverlays.settingsSaved"));
      }
      return saved !== null;
    },
    [run, showStatus, t],
  );

  /** Saved as soon as it is switched, keeping the stored interval. */
  const reconcileIntervalSeconds = overview?.settings.reconcileIntervalSeconds;
  const setShowDeletionDates = React.useCallback(
    async (showDeletionDates: boolean) => {
      if (reconcileIntervalSeconds === undefined) {
        return false;
      }
      const saved = await run(
        updatePosterOverlaySettingsMutation,
        { input: { reconcileIntervalSeconds, showDeletionDates } },
        "settings.posterOverlays.saveError",
        (data, current) => ({
          ...current,
          settings: {
            ...current.settings,
            showDeletionDates,
            ...(data.updatePosterOverlaySettings as Partial<PosterOverlaySettings>),
          },
        }),
        true,
      );
      return saved !== null;
    },
    [reconcileIntervalSeconds, run],
  );

  /**
   * The countdown, saved as soon as it is chosen: a custom template, or a
   * built-in style and no template.
   */
  const setCountdown = React.useCallback(
    async (choice: PosterCountdownChoice) => {
      if (reconcileIntervalSeconds === undefined) {
        return false;
      }
      const chosen =
        "templateId" in choice
          ? { countdownTemplateId: choice.templateId }
          : { countdownTemplateId: null, countdownStyle: choice.style };
      const saved = await run(
        updatePosterOverlaySettingsMutation,
        { input: { reconcileIntervalSeconds, ...chosen } },
        "settings.posterOverlays.saveError",
        (data, current) => ({
          ...current,
          settings: {
            ...current.settings,
            ...chosen,
            ...(data.updatePosterOverlaySettings as Partial<PosterOverlaySettings>),
          },
        }),
        false,
      );
      return saved !== null;
    },
    [reconcileIntervalSeconds, run],
  );

  const saveTemplate = React.useCallback(
    async (draft: PosterOverlayTemplateDraft) => {
      const saved = await run(
        savePosterOverlayTemplateMutation,
        {
          input: {
            id: draft.id || null,
            name: draft.name,
            svg: draft.svg,
            shape: draft.shape ?? "POSTER",
          },
        },
        "settings.posterOverlays.saveError",
        (data, current) => {
          const template =
            data.savePosterOverlayTemplate as PosterOverlayTemplate;
          return {
            ...current,
            templates: [
              ...current.templates.filter(
                (candidate) => candidate.id !== template.id,
              ),
              template,
            ].sort(byNameThenId),
          };
        },
        // Posters or episode images drawn with the template are redrawn.
        true,
      );
      return saved !== null;
    },
    [run],
  );

  const deleteTemplate = React.useCallback(
    async (id: string) =>
      (await run(
        deletePosterOverlayTemplateMutation,
        { id },
        "settings.posterOverlays.saveError",
        (data, current) =>
          data.deletePosterOverlayTemplate
            ? {
                ...current,
                templates: current.templates.filter(
                  (template) => template.id !== id,
                ),
                // Libraries using it fall back to the built-in template.
                libraries: current.libraries.map((library) =>
                  library.templateId === id ||
                  library.episodeTemplateId === id
                    ? {
                        ...library,
                        templateId:
                          library.templateId === id ? null : library.templateId,
                        episodeTemplateId:
                          library.episodeTemplateId === id
                            ? null
                            : library.episodeTemplateId,
                      }
                    : library,
                ),
                // So does the countdown.
                settings:
                  current.settings.countdownTemplateId === id
                    ? { ...current.settings, countdownTemplateId: null }
                    : current.settings,
              }
            : current,
        true,
      )) !== null,
    [run],
  );

  const rebuild = React.useCallback(async () => {
    const result = await run(
      rebuildPosterOverlaysMutation,
      {},
      "settings.posterOverlays.saveError",
      (_, current) => current,
      true,
    );
    if (result) {
      showStatus(t("settings.posterOverlays.rebuildQueued"));
    }
  }, [run, showStatus, t]);

  const revertAll = React.useCallback(async () => {
    const result = await run(
      revertAllPosterOverlaysMutation,
      {},
      "settings.posterOverlays.revertError",
      // Poster and episode overlays are off in every library now.
      (_, current) => ({
        ...current,
        libraries: current.libraries.map((library) => ({
          ...library,
          enabled: false,
          episodesEnabled: false,
        })),
      }),
      true,
    );
    if (result) {
      showStatus(
        t("settings.posterOverlays.reverted", {
          count: Number(result.revertAllPosterOverlays ?? 0),
        }),
      );
    }
    return result !== null;
  }, [run, showStatus, t]);

  /** One template with its SVG, read when it is opened for editing. */
  const loadTemplate = React.useCallback(
    async (id: string): Promise<PosterOverlayTemplateDraft | null> => {
      const result = await client
        .query(
          posterOverlayTemplateQuery,
          { id },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const template = result.data
        ?.posterOverlayTemplate as PosterOverlayTemplateDraft | null;
      if (result.error || !template) {
        showStatus(
          overlayErrorMessage(
            result.error,
            t,
            t("settings.posterOverlays.loadError"),
          ),
        );
        return null;
      }
      return {
        id: template.id,
        name: template.name,
        svg: template.svg,
        shape: template.shape,
      };
    },
    [client, showStatus, t],
  );

  const validateTemplate = React.useCallback(
    async (svg: string): Promise<PosterOverlayTemplateValidation> => {
      const result = await client
        .query(
          validatePosterOverlayTemplateQuery,
          { svg },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (result.error || !result.data?.validatePosterOverlayTemplate) {
        return {
          valid: false,
          error: overlayErrorMessage(
            result.error,
            t,
            t("settings.posterOverlays.validateError"),
          ),
        };
      }
      const validation = result.data.validatePosterOverlayTemplate as {
        valid: boolean;
        error: string | null;
        errorReason: string | null;
      };
      return {
        valid: validation.valid,
        error: overlayPayloadError(validation.errorReason, validation.error, t),
      };
    },
    [client, t],
  );

  return {
    overview,
    loading,
    loadError,
    busy,
    reload,
    setLibrary,
    estimateDisk,
    saveSettings,
    setShowDeletionDates,
    setCountdown,
    saveTemplate,
    deleteTemplate,
    rebuild,
    revertAll,
    validateTemplate,
    loadTemplate,
  };
}

/** The server's template order: by name, then id. */
function byNameThenId(
  a: PosterOverlayTemplate,
  b: PosterOverlayTemplate,
): number {
  if (a.name !== b.name) {
    return a.name < b.name ? -1 : 1;
  }
  return a.id < b.id ? -1 : a.id > b.id ? 1 : 0;
}

/**
 * The media servers posters can be pushed to, loaded only while `active`
 * (the page showing them is open). Each switch is saved on its own and the
 * list reloaded, so it always shows what the server stored.
 */
export function usePosterPushTargets(active: boolean) {
  const client = useClient();
  const t = useTranslate();
  const showStatus = useGlobalStatus();
  const [targets, setTargets] = React.useState<PosterPushTarget[] | null>(null);
  const [loadError, setLoadError] = React.useState(false);
  const [busy, setBusy] = React.useState(false);

  const reload = React.useCallback(async () => {
    const result = await client
      .query(posterPushTargetsQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    if (result.error || !result.data?.posterPushTargets) {
      setLoadError(true);
      return;
    }
    setTargets(result.data.posterPushTargets as PosterPushTarget[]);
    setLoadError(false);
  }, [client]);

  React.useEffect(() => {
    if (active) {
      void reload();
    }
  }, [active, reload]);

  const setPush = React.useCallback(
    async (target: PosterPushTarget, enabled: boolean) => {
      setBusy(true);
      try {
        const result = await client
          .mutation(setPosterPushConnectionMutation, {
            connectionId: target.connectionId,
            enabled,
          })
          .toPromise();
        if (result.error || !result.data) {
          showStatus(
            overlayErrorMessage(
              result.error,
              t,
              t("settings.posterOverlays.saveError"),
            ),
          );
          return;
        }
        showStatus(
          t(
            enabled
              ? "settings.posterOverlays.pushOn"
              : "settings.posterOverlays.pushOff",
            {
              server: target.displayName,
            },
          ),
        );
        await reload();
      } finally {
        setBusy(false);
      }
    },
    [client, reload, showStatus, t],
  );

  return { targets, loadError, busy, reload, setPush };
}

/**
 * Episode still progress for the libraries in `libraryIds` (those with
 * episode overlays on). The failures are read when the list is first given
 * or changes; the counts per library walk every episode on the server, so
 * they are read only when `count` is called, once per call, and kept until
 * the next call. Nothing polls.
 */
export function usePosterOverlayEpisodeMasters(libraryIds: readonly string[]) {
  const client = useClient();
  const [failures, setFailures] = React.useState<
    ReadonlyMap<string, PosterOverlayEpisodeMasterFailures>
  >(new Map());
  const [failuresError, setFailuresError] = React.useState(false);
  const [counts, setCounts] = React.useState<ReadonlyMap<
    string,
    PosterOverlayEpisodeMasterCounts
  > | null>(null);
  const [counting, setCounting] = React.useState(false);
  const [countsError, setCountsError] = React.useState(false);
  const countingRef = React.useRef(false);
  const librariesKey = libraryIds.join("\n");

  React.useEffect(() => {
    if (librariesKey === "") {
      return;
    }
    let cancelled = false;
    void client
      .query(
        posterOverlayEpisodeMasterFailuresQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) => {
        if (cancelled) {
          return;
        }
        const rows = result.data?.posterOverlayEpisodeMasters as
          PosterOverlayEpisodeMasterFailures[] | undefined;
        if (result.error || !rows) {
          setFailuresError(true);
          return;
        }
        setFailures(new Map(rows.map((row) => [row.libraryId, row])));
        setFailuresError(false);
      });
    return () => {
      cancelled = true;
    };
  }, [client, librariesKey]);

  const count = React.useCallback(async () => {
    if (countingRef.current) {
      return;
    }
    countingRef.current = true;
    setCounting(true);
    try {
      const result = await client
        .query(
          posterOverlayEpisodeMasterCountsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const rows = result.data?.posterOverlayEpisodeMasters as
        PosterOverlayEpisodeMasterCounts[] | undefined;
      if (result.error || !rows) {
        setCountsError(true);
        return;
      }
      setCounts(new Map(rows.map((row) => [row.libraryId, row])));
      setCountsError(false);
    } finally {
      countingRef.current = false;
      setCounting(false);
    }
  }, [client]);

  return { failures, failuresError, counts, counting, countsError, count };
}

/** How often the page checks on a running rebuild. */
const PASS_POLL_MS = 2000;
const COUNTS_REFRESH_MS = 10_000;

/** Pause after the last edit before rendering, so typing does not queue renders. */
const PREVIEW_DEBOUNCE_MS = 250;

/**
 * Live preview of a draft template. Renders on the server after edits settle;
 * a response that arrives after a newer request was sent is dropped, so the
 * preview always matches the latest draft. The last good image stays on
 * screen while a new one renders or when the draft is invalid.
 *
 * The first preview draws on a random poster from `facet`'s libraries; that
 * title is then kept so the poster does not change between edits, until
 * `shuffle` asks for another or the facet changes.
 *
 * An episode template draws on a random episode still the same way. The
 * still arrives once, with the first preview of that episode; later
 * previews send only the template layer, drawn over the kept still.
 */
export function usePosterOverlayPreview(
  svg: string | null,
  sample: PosterOverlaySample,
  facet: PosterOverlayPreviewFacet,
  shape: PosterOverlayTemplateShape = "POSTER",
): { preview: PosterOverlayPreviewState; shuffle: () => void } {
  const client = useClient();
  const t = useTranslate();
  const [state, setState] = React.useState<PosterOverlayPreviewState>({
    image: null,
    backgroundUrl: null,
    libraryPoster: false,
    posterTitleName: null,
    error: null,
    loading: false,
  });
  const latestRequest = React.useRef(0);
  const pinnedTitle = React.useRef<{
    facet: PosterOverlayPreviewFacet;
    id: string;
  } | null>(null);
  /** The episode still the browser holds, by episode id. */
  const keptStill = React.useRef<{ id: string; url: string } | null>(null);
  const [shuffles, setShuffles] = React.useState(0);
  const shuffle = React.useCallback(() => {
    pinnedTitle.current = null;
    setShuffles((count) => count + 1);
  }, []);

  React.useEffect(() => {
    if (svg === null) {
      return;
    }
    const request = ++latestRequest.current;
    setState((current) => ({ ...current, loading: true }));
    const pinned =
      pinnedTitle.current?.facet === facet ? pinnedTitle.current.id : null;
    const episode = shape === "EPISODE";
    const stillShown =
      episode && pinned !== null && keptStill.current?.id === pinned;
    const timer = window.setTimeout(() => {
      void client
        .query(
          previewPosterOverlayTemplateQuery,
          {
            input: {
              svg,
              ...sample,
              lifecycleDaysLeft:
                sample.lifecycleDaysLeft === ""
                  ? null
                  : Number(sample.lifecycleDaysLeft),
              posterFacet: facet,
              posterTitleId: pinned,
              ...(episode ? { shape, stillShown } : {}),
            },
          },
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then((result) => {
          if (request !== latestRequest.current) {
            return;
          }
          const preview = result.data?.previewPosterOverlayTemplate as
            | {
                image: string | null;
                backgroundUrl: string | null;
                libraryPoster: boolean;
                posterTitleId: string | null;
                posterTitleName: string | null;
                error: string | null;
                errorReason: string | null;
              }
            | undefined;
          if (result.error || !preview) {
            setState((current) => ({
              ...current,
              loading: false,
              error: overlayErrorMessage(
                result.error,
                t,
                t("settings.posterOverlays.previewError"),
              ),
            }));
            return;
          }
          const error = overlayPayloadError(
            preview.errorReason,
            preview.error,
            t,
          );
          if (preview.posterTitleId) {
            pinnedTitle.current = { facet, id: preview.posterTitleId };
          }
          let backgroundUrl = preview.backgroundUrl;
          if (episode && preview.posterTitleId && preview.libraryPoster) {
            if (backgroundUrl) {
              keptStill.current = {
                id: preview.posterTitleId,
                url: backgroundUrl,
              };
            } else if (keptStill.current?.id === preview.posterTitleId) {
              backgroundUrl = keptStill.current.url;
            }
          }
          setState((current) =>
            preview.image
              ? {
                  image: preview.image,
                  backgroundUrl,
                  libraryPoster: preview.libraryPoster,
                  posterTitleName: preview.posterTitleName,
                  error,
                  loading: false,
                }
              : { ...current, error, loading: false },
          );
        });
    }, PREVIEW_DEBOUNCE_MS);
    return () => window.clearTimeout(timer);
  }, [client, facet, sample, shape, shuffles, svg, t]);

  return { preview: state, shuffle };
}
