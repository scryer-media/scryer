import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  type OpticalPreview,
  type OpticalPreviewRequestInput,
  opticalDiscMenuQuery,
  opticalPreviewsQuery,
  requestOpticalPreviewMutation,
} from "@/lib/graphql/optical";
import { useBackoffPoller } from "@/lib/hooks/use-backoff-poller";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import type { DiscMenu, MenuPage } from "@/lib/utils/optical-menu";
import {
  backgroundPreview,
  previewsPending,
} from "@/lib/utils/optical-previews";

/** Waits between reads of previews still being made; the last repeats. */
const PREVIEW_POLL_DELAYS_MS = [2_000, 4_000, 8_000, 15_000] as const;

/**
 * An import's disc menu, read when the disc's titles are known and again
 * once its read is ready, when the menu is drawn. Null until the first read
 * answers.
 */
export function useOpticalDiscMenu(
  importId: string | null,
  readReady: boolean,
): DiscMenu | null {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [menu, setMenu] = useState<DiscMenu | null>(null);

  useEffect(() => {
    setMenu(null);
  }, [importId]);

  useEffect(() => {
    if (!importId) return;
    let current = true;
    void client
      .query<{ opticalDiscMenu?: DiscMenu | null }>(
        opticalDiscMenuQuery,
        { importId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        if (error) {
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
          return;
        }
        setMenu(data?.opticalDiscMenu ?? null);
      });
    return () => {
      current = false;
    };
  }, [client, importId, readReady, setGlobalStatus, t]);

  return menu;
}

export type OpticalPreviews = {
  previews: readonly OpticalPreview[];
  /** Ask for a preview; refusals are reported in the status line. */
  request: (request: OpticalPreviewRequestInput) => void;
  /** The background still of a menu page, once its preview is ready. */
  backgroundPath: (page: MenuPage) => string | null;
  /** Ask once for a shown page's background, when it has one. */
  requestBackground: (page: MenuPage) => void;
};

/**
 * An import's previews, read again while any is waiting or being made, and
 * how to ask for more. Nothing is read until the import's read is ready.
 */
export function useOpticalPreviews(
  importId: string | null,
  readReady: boolean,
): OpticalPreviews {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [previews, setPreviews] = useState<readonly OpticalPreview[]>([]);
  const target = readReady ? importId : null;

  const read = useCallback(async (): Promise<boolean> => {
    if (!target) return false;
    const { data, error } = await client
      .query<{ opticalPreviews?: OpticalPreview[] | null }>(
        opticalPreviewsQuery,
        { importId: target },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) return false;
    const next = data?.opticalPreviews ?? [];
    setPreviews(next);
    return previewsPending(next);
  }, [client, target]);

  const poller = useBackoffPoller(PREVIEW_POLL_DELAYS_MS, read);

  useEffect(() => {
    setPreviews([]);
    if (target) {
      void read().then((pending) => {
        if (pending) poller.restart();
      });
    } else {
      poller.stop();
    }
  }, [target, read, poller]);

  const request = useCallback(
    (input: OpticalPreviewRequestInput) => {
      if (!target) return;
      void client
        .mutation<{ requestOpticalPreview?: OpticalPreview | null }>(
          requestOpticalPreviewMutation,
          { importId: target, request: input },
        )
        .toPromise()
        .then(({ error }) => {
          if (error) {
            setGlobalStatus(
              opticalErrorMessage(error, t, t("status.failedToUpdate")),
              { level: "ERROR" },
            );
            return;
          }
          void read().then((pending) => {
            if (pending) poller.restart();
          });
        });
    },
    [client, target, read, poller, setGlobalStatus, t],
  );

  // Each page's background is asked for at most once per import here, so a
  // failed one is not asked for again on every visit.
  const askedBackgrounds = useRef(new Set<string>());
  const requestBackground = useCallback(
    (page: MenuPage) => {
      if (!target || !page.hasBackground) return;
      const key = `${target}:${page.number}`;
      if (askedBackgrounds.current.has(key)) return;
      askedBackgrounds.current.add(key);
      if (backgroundPreview(previews, page.number)) return;
      request({ background: { page: page.number } });
    },
    [target, previews, request],
  );

  const backgroundPath = useCallback(
    (page: MenuPage) => {
      const preview = backgroundPreview(previews, page.number);
      return preview?.state === "READY"
        ? (preview.files[0]?.url ?? null)
        : null;
    },
    [previews],
  );

  return useMemo(
    () => ({ previews, request, backgroundPath, requestBackground }),
    [previews, request, backgroundPath, requestBackground],
  );
}
