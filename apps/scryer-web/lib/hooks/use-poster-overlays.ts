import * as React from "react";
import { useClient } from "urql";

import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  deleteOverlayTemplateMutation,
  rebuildOverlaysMutation,
  revertAllOverlaysMutation,
  saveOverlayTemplateMutation,
  setOverlayLibraryMutation,
  setPosterPushConnectionMutation,
  updateOverlaySettingsMutation,
} from "@/lib/graphql/mutations";
import {
  overlayEpisodeDiskEstimateQuery,
  overlayEpisodeMasterCountsQuery,
  overlayEpisodeMasterFailuresQuery,
  overlayPassQuery,
  overlayPosterDiskEstimateQuery,
  overlayProgressQuery,
  overlaysQuery,
  overlayShippedTemplateQuery,
  overlayTemplateQuery,
  overlayTemplateThumbnailsQuery,
  posterPushTargetsQuery,
  previewOverlayTemplateQuery,
  validateOverlayTemplateQuery,
} from "@/lib/graphql/queries";
import type {
  PosterCountdownStyle,
  OverlayCounts,
  OverlayDiskUsage,
  OverlayDiskEstimate,
  OverlayEpisodeMasterCounts,
  OverlayEpisodeMasterFailures,
  OverlayOverview,
  OverlayPass,
  OverlaySettings,
  OverlayShippedTemplate,
  OverlayTemplate,
  OverlayTemplateShape,
  OverlayPreviewFacet,
  OverlayPreviewState,
  OverlaySample,
  OverlaySwitch,
  OverlayTemplateDraft,
  OverlayTemplateValidation,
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
  const [overview, setOverview] = React.useState<OverlayOverview | null>(null);
  const [loading, setLoading] = React.useState(true);
  const [loadError, setLoadError] = React.useState(false);
  const [busy, setBusy] = React.useState(false);

  const reload = React.useCallback(async () => {
    const result = await client
      .query(overlaysQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    if (result.error || !result.data?.overlays) {
      setLoadError(true);
    } else {
      setOverview(result.data.overlays as OverlayOverview);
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
      .query(overlayProgressQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    const progress = result.data?.overlays as
      { counts: OverlayCounts; pass: OverlayPass } | undefined;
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
        .query(overlayPassQuery, {}, { requestPolicy: "network-only" })
        .toPromise();
      const next = result.data?.overlayPass as OverlayPass | undefined;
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
        current: OverlayOverview,
      ) => OverlayOverview,
      progress: boolean,
    ): Promise<Record<string, unknown> | null> => {
      setBusy(true);
      try {
        const result = await client.mutation(document, variables).toPromise();
        if (result.error || !result.data) {
          showStatus(overlayErrorMessage(result.error, t, t(failureKey)), {
            level: "ERROR",
          });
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
        setOverlayLibraryMutation,
        {
          input: {
            libraryId,
            enabled,
            templateId,
            ...(episodesEnabled === undefined ? {} : { episodesEnabled }),
            ...(episodeTemplateId === undefined ? {} : { episodeTemplateId }),
          },
        },
        "settings.overlays.saveError",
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
      which: OverlaySwitch,
    ): Promise<OverlayDiskUsage | null> => {
      const result = await client
        .query(
          which === "episodes"
            ? overlayEpisodeDiskEstimateQuery
            : overlayPosterDiskEstimateQuery,
          { libraryId },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const estimate = result.data?.overlayDiskEstimate as
        OverlayDiskEstimate | undefined;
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
        updateOverlaySettingsMutation,
        { input: { reconcileIntervalSeconds } },
        "settings.overlays.saveError",
        (data, current) => ({
          ...current,
          settings: {
            ...current.settings,
            ...(data.updateOverlaySettings as Partial<OverlaySettings>),
          },
        }),
        false,
      );
      if (saved) {
        showStatus(t("settings.overlays.settingsSaved"), { level: "SUCCESS" });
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
        updateOverlaySettingsMutation,
        { input: { reconcileIntervalSeconds, showDeletionDates } },
        "settings.overlays.saveError",
        (data, current) => ({
          ...current,
          settings: {
            ...current.settings,
            showDeletionDates,
            ...(data.updateOverlaySettings as Partial<OverlaySettings>),
          },
        }),
        true,
      );
      return saved !== null;
    },
    [reconcileIntervalSeconds, run],
  );

  const saveTemplate = React.useCallback(
    async (draft: OverlayTemplateDraft) => {
      const saved = await run(
        saveOverlayTemplateMutation,
        {
          input: {
            id: draft.id || null,
            name: draft.name,
            svg: draft.svg,
            shape: draft.shape ?? "POSTER",
            countdownStyle: draft.countdownStyle ?? null,
          },
        },
        "settings.overlays.saveError",
        (data, current) => {
          const template = data.saveOverlayTemplate as OverlayTemplate;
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
        deleteOverlayTemplateMutation,
        { id },
        "settings.overlays.saveError",
        (data, current) =>
          data.deleteOverlayTemplate
            ? {
                ...current,
                templates: current.templates.filter(
                  (template) => template.id !== id,
                ),
                // Libraries using it fall back to the built-in poster
                // template or the default episode template.
                libraries: current.libraries.map((library) =>
                  library.templateId === id || library.episodeTemplateId === id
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
              }
            : current,
        true,
      )) !== null,
    [run],
  );

  const rebuild = React.useCallback(async () => {
    const result = await run(
      rebuildOverlaysMutation,
      {},
      "settings.overlays.saveError",
      (_, current) => current,
      true,
    );
    if (result) {
      showStatus(t("settings.overlays.rebuildQueued"), { level: "SUCCESS" });
    }
  }, [run, showStatus, t]);

  const revertAll = React.useCallback(async () => {
    const result = await run(
      revertAllOverlaysMutation,
      {},
      "settings.overlays.revertError",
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
        t("settings.overlays.reverted", {
          count: Number(result.revertAllOverlays ?? 0),
        }),
        { level: "SUCCESS" },
      );
    }
    return result !== null;
  }, [run, showStatus, t]);

  /** One template with its SVG, read when it is opened for editing. */
  const loadTemplate = React.useCallback(
    async (id: string): Promise<OverlayTemplateDraft | null> => {
      const result = await client
        .query(overlayTemplateQuery, { id }, { requestPolicy: "network-only" })
        .toPromise();
      const template = result.data
        ?.overlayTemplate as OverlayTemplateDraft | null;
      if (result.error || !template) {
        showStatus(
          overlayErrorMessage(
            result.error,
            t,
            t("settings.overlays.loadError"),
          ),
          { level: "ERROR" },
        );
        return null;
      }
      return {
        id: template.id,
        name: template.name,
        svg: template.svg,
        shape: template.shape,
        countdownStyle: template.countdownStyle ?? undefined,
        isDefault: template.isDefault ?? false,
      };
    },
    [client, showStatus, t],
  );

  /** A shape's default template as it ships, read when it is needed. */
  const loadShippedTemplate = React.useCallback(
    async (
      shape: OverlayTemplateShape,
    ): Promise<OverlayShippedTemplate | null> => {
      const result = await client
        .query(
          overlayShippedTemplateQuery,
          { shape },
          { requestPolicy: "cache-first" },
        )
        .toPromise();
      const shipped = result.data?.overlayShippedTemplate as
        OverlayShippedTemplate | null | undefined;
      if (result.error || !shipped) {
        showStatus(
          overlayErrorMessage(
            result.error,
            t,
            t("settings.overlays.loadError"),
          ),
          { level: "ERROR" },
        );
        return null;
      }
      return shipped;
    },
    [client, showStatus, t],
  );

  const validateTemplate = React.useCallback(
    async (svg: string): Promise<OverlayTemplateValidation> => {
      const result = await client
        .query(
          validateOverlayTemplateQuery,
          { svg },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (result.error || !result.data?.validateOverlayTemplate) {
        return {
          valid: false,
          error: overlayErrorMessage(
            result.error,
            t,
            t("settings.overlays.validateError"),
          ),
        };
      }
      const validation = result.data.validateOverlayTemplate as {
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
    saveTemplate,
    deleteTemplate,
    rebuild,
    revertAll,
    validateTemplate,
    loadTemplate,
    loadShippedTemplate,
  };
}

/** The server's template order: by name, then id. */
function byNameThenId(a: OverlayTemplate, b: OverlayTemplate): number {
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
              t("settings.overlays.saveError"),
            ),
            { level: "ERROR" },
          );
          return;
        }
        showStatus(
          t(
            enabled ? "settings.overlays.pushOn" : "settings.overlays.pushOff",
            {
              server: target.displayName,
            },
          ),
          { level: "SUCCESS" },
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
    ReadonlyMap<string, OverlayEpisodeMasterFailures>
  >(new Map());
  const [failuresError, setFailuresError] = React.useState(false);
  const [counts, setCounts] = React.useState<ReadonlyMap<
    string,
    OverlayEpisodeMasterCounts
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
        overlayEpisodeMasterFailuresQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) => {
        if (cancelled) {
          return;
        }
        const rows = result.data?.overlayEpisodeMasters as
          OverlayEpisodeMasterFailures[] | undefined;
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
          overlayEpisodeMasterCountsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const rows = result.data?.overlayEpisodeMasters as
        OverlayEpisodeMasterCounts[] | undefined;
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
  sample: OverlaySample,
  facet: OverlayPreviewFacet,
  shape: OverlayTemplateShape = "POSTER",
  countdownStyle?: PosterCountdownStyle,
): { preview: OverlayPreviewState; shuffle: () => void } {
  const client = useClient();
  const t = useTranslate();
  const [state, setState] = React.useState<OverlayPreviewState>({
    image: null,
    backgroundUrl: null,
    libraryPoster: false,
    posterTitleName: null,
    error: null,
    loading: false,
  });
  const latestRequest = React.useRef(0);
  const pinnedTitle = React.useRef<{
    facet: OverlayPreviewFacet;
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
          previewOverlayTemplateQuery,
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
              countdownStyle: countdownStyle ?? null,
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
          const preview = result.data?.previewOverlayTemplate as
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
                t("settings.overlays.previewError"),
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
  }, [client, countdownStyle, facet, sample, shape, shuffles, svg, t]);

  return { preview: state, shuffle };
}

/**
 * Every saved template drawn small with `sample`, by template id, for the
 * template lists. Read once per change to a template or the sample; a
 * template that could not be drawn has no entry.
 */
export function useOverlayTemplateThumbnails(
  templates: readonly OverlayTemplate[] | undefined,
  sample: OverlaySample | null,
): ReadonlyMap<string, string> {
  const client = useClient();
  const [thumbnails, setThumbnails] = React.useState<
    ReadonlyMap<string, string>
  >(() => new Map());
  const templatesKey = (templates ?? [])
    .map((template) => `${template.id}:${template.contentHash}`)
    .join("|");
  const input = React.useMemo(
    () =>
      sample && {
        resolution: sample.resolution,
        hdr: sample.hdr,
        audio: sample.audio,
        audioChannels: sample.audioChannels,
        edition: sample.edition,
        genre: sample.genre,
        seriesStatus: sample.seriesStatus,
        videoCodec: sample.videoCodec,
        source: sample.source,
      },
    [sample],
  );
  React.useEffect(() => {
    if (!templatesKey || !input) {
      setThumbnails(new Map());
      return;
    }
    let current = true;
    void client
      .query(
        overlayTemplateThumbnailsQuery,
        { input },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) => {
        if (!current) {
          return;
        }
        const drawn = new Map<string, string>();
        for (const thumbnail of (result.data?.overlayTemplateThumbnails ??
          []) as { templateId: string; image: string | null }[]) {
          if (thumbnail.image) {
            drawn.set(thumbnail.templateId, thumbnail.image);
          }
        }
        setThumbnails(drawn);
      });
    return () => {
      current = false;
    };
  }, [client, input, templatesKey]);
  return thumbnails;
}
