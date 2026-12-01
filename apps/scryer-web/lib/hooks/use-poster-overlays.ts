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
  posterOverlayPassQuery,
  posterOverlaysQuery,
  posterPushTargetsQuery,
  previewPosterOverlayTemplateQuery,
  validatePosterOverlayTemplateQuery,
} from "@/lib/graphql/queries";
import type {
  PosterOverlayOverview,
  PosterOverlayPass,
  PosterOverlayPreviewFacet,
  PosterOverlayPreviewState,
  PosterOverlaySample,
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
 * this hook loads the overview, sends each change, and reloads so the page
 * always shows what the server stored.
 */
export function usePosterOverlays() {
  const client = useClient();
  const t = useTranslate();
  const showStatus = useGlobalStatus();
  const [overview, setOverview] = React.useState<PosterOverlayOverview | null>(null);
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

  // Follow a queued or running pass, then reload once so the counts show
  // its result. The pass query reads no database, so polling it is cheap.
  // Polling pauses while the tab is hidden and checks once on return.
  const pass = overview?.pass ?? null;
  const passActive = Boolean(pass?.queued || pass?.running);
  React.useEffect(() => {
    if (!passActive) {
      return;
    }
    let cancelled = false;
    const check = async () => {
      if (document.hidden) {
        return;
      }
      const result = await client
        .query(posterOverlayPassQuery, {}, { requestPolicy: "network-only" })
        .toPromise();
      const next = result.data?.posterOverlayPass as PosterOverlayPass | undefined;
      if (cancelled || !next) {
        return;
      }
      if (next.queued || next.running) {
        setOverview((current) => (current ? { ...current, pass: next } : current));
      } else {
        void reload();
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
  }, [client, passActive, reload]);

  /** Runs a mutation, reports failure, and reloads on success. */
  const run = React.useCallback(
    async (
      document: string,
      variables: Record<string, unknown>,
      failureKey: string,
    ): Promise<Record<string, unknown> | null> => {
      setBusy(true);
      try {
        const result = await client.mutation(document, variables).toPromise();
        if (result.error || !result.data) {
          showStatus(overlayErrorMessage(result.error, t, t(failureKey)));
          return null;
        }
        await reload();
        return result.data as Record<string, unknown>;
      } finally {
        setBusy(false);
      }
    },
    [client, reload, showStatus, t],
  );

  const setLibrary = React.useCallback(
    (libraryId: string, enabled: boolean, templateId: string | null) =>
      run(
        setPosterOverlayLibraryMutation,
        { input: { libraryId, enabled, templateId } },
        "settings.posterOverlays.saveError",
      ),
    [run],
  );

  const saveSettings = React.useCallback(
    async (reconcileIntervalSeconds: number) => {
      const saved = await run(
        updatePosterOverlaySettingsMutation,
        { input: { reconcileIntervalSeconds } },
        "settings.posterOverlays.saveError",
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
      );
      return saved !== null;
    },
    [reconcileIntervalSeconds, run],
  );

  const saveTemplate = React.useCallback(
    async (draft: PosterOverlayTemplateDraft) => {
      const saved = await run(
        savePosterOverlayTemplateMutation,
        { input: { id: draft.id || null, name: draft.name, svg: draft.svg } },
        "settings.posterOverlays.saveError",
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
      )) !== null,
    [run],
  );

  const rebuild = React.useCallback(async () => {
    const result = await run(
      rebuildPosterOverlaysMutation,
      {},
      "settings.posterOverlays.saveError",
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

  const validateTemplate = React.useCallback(
    async (svg: string): Promise<PosterOverlayTemplateValidation> => {
      const result = await client
        .query(validatePosterOverlayTemplateQuery, { svg }, { requestPolicy: "network-only" })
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
    saveSettings,
    setShowDeletionDates,
    saveTemplate,
    deleteTemplate,
    rebuild,
    revertAll,
    validateTemplate,
  };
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
            overlayErrorMessage(result.error, t, t("settings.posterOverlays.saveError")),
          );
          return;
        }
        showStatus(
          t(enabled ? "settings.posterOverlays.pushOn" : "settings.posterOverlays.pushOff", {
            server: target.displayName,
          }),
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

/** How often the page checks on a running rebuild. */
const PASS_POLL_MS = 2000;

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
 */
export function usePosterOverlayPreview(
  svg: string | null,
  sample: PosterOverlaySample,
  facet: PosterOverlayPreviewFacet,
): { preview: PosterOverlayPreviewState; shuffle: () => void } {
  const client = useClient();
  const t = useTranslate();
  const [state, setState] = React.useState<PosterOverlayPreviewState>({
    image: null,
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
    const pinned = pinnedTitle.current?.facet === facet ? pinnedTitle.current.id : null;
    const timer = window.setTimeout(() => {
      void client
        .query(
          previewPosterOverlayTemplateQuery,
          {
            input: {
              svg,
              ...sample,
              lifecycleDaysLeft:
                sample.lifecycleDaysLeft === "" ? null : Number(sample.lifecycleDaysLeft),
              posterFacet: facet,
              posterTitleId: pinned,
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
          const error = overlayPayloadError(preview.errorReason, preview.error, t);
          if (preview.posterTitleId) {
            pinnedTitle.current = { facet, id: preview.posterTitleId };
          }
          setState((current) =>
            preview.image
              ? {
                  image: preview.image,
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
  }, [client, facet, sample, shuffles, svg, t]);

  return { preview: state, shuffle };
}
