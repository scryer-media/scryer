import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import { useTranslate } from "@/lib/context/translate-context";
import {
  type OpticalPreview,
  type OpticalPreviewAvailability,
  type OpticalPreviewRequestInput,
  type OpticalPreviewTicket,
  type OpticalTitlePreviewAvailability,
  PREVIEW_AVAILABILITY_TITLES,
  opticalDiscMenuQuery,
  opticalPreviewAvailabilityQuery,
  opticalPreviewsQuery,
  requestOpticalPreviewMutation,
  requestOpticalPreviewTicketMutation,
} from "@/lib/graphql/optical";
import { useBackoffPoller } from "@/lib/hooks/use-backoff-poller";
import {
  opticalErrorMessage,
  opticalRefusalReason,
  type OpticalRefusalReason,
} from "@/lib/utils/optical-error-message";
import {
  type DiscMenu,
  type DiscMenuStop,
  type MenuPage,
  menuMayChange,
} from "@/lib/utils/optical-menu";
import {
  backgroundPreview,
  backgroundWanted,
  previewRequestsBlocked,
  previewsPending,
  titlesToAskAbout,
} from "@/lib/utils/optical-previews";

/** Waits between reads of previews still being made; the last repeats. */
const PREVIEW_POLL_DELAYS_MS = [2_000, 4_000, 8_000, 15_000] as const;

export type OpticalDiscMenuState = {
  /** Null until the first read answers. */
  menu: DiscMenu | null;
  /**
   * The read is ready and the menu is asked for: the server draws it when
   * the read ends and answers once it is drawn, so the wait is the drawing.
   */
  drawing: boolean;
  /**
   * The last read was refused. A menu read before stays shown: a draw that
   * stopped at its deadline keeps the pages drawn until then.
   */
  stopped: DiscMenuStop | null;
};

/**
 * An import's disc menu, read when the disc's titles are known and again
 * once its read is ready, when the menu is drawn. It can be here before
 * that, fetched from the disc ahead of the read or drawn as soon as its
 * files are copied, so it is read again on each change of `arrivals` until
 * the read's own files drew it. While the server fetches or runs it, which
 * can outlast the copy, it is read again on each of the import's `changes`.
 * It is read once more when the text of its buttons is, which says where on
 * the page a button's words are.
 */
export function useOpticalDiscMenu(
  importId: string | null,
  readReady: boolean,
  arrivals = 0,
  textRead = false,
  changes = 0,
): OpticalDiscMenuState {
  const client = useClient();
  const t = useTranslate();
  const [menu, setMenu] = useState<DiscMenu | null>(null);
  const [drawing, setDrawing] = useState(false);
  const [stopped, setStopped] = useState<DiscMenuStop | null>(null);

  // The import whose menu cannot change before its read ends, or, once it
  // has, at all, and whether with its text.
  const known = useRef<string | null>(null);
  const awaited = menu?.fetchingAhead ? changes : 0;

  useEffect(() => {
    known.current = null;
    setMenu(null);
    setStopped(null);
  }, [importId]);

  useEffect(() => {
    if (!importId) return;
    const asked = `${importId}:${textRead}:${readReady}`;
    if (known.current === asked) return;
    let current = true;
    // A menu whose text is read is drawn, and one being run has no pages.
    setDrawing(readReady && !textRead && awaited === 0);
    void client
      .query<{ opticalDiscMenu?: DiscMenu | null }>(
        opticalDiscMenuQuery,
        { importId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        setDrawing(false);
        if (error) {
          // Said in the panel, where the menu would be.
          setStopped({
            reason: opticalRefusalReason(error),
            message: opticalErrorMessage(error, t, t("status.failedToLoad")),
          });
          return;
        }
        setStopped(null);
        const next = data?.opticalDiscMenu ?? null;
        const settled = readReady ? !next?.fetchingAhead : !menuMayChange(next);
        if (settled) known.current = asked;
        setMenu(next);
      });
    return () => {
      current = false;
    };
  }, [client, importId, readReady, arrivals, awaited, textRead, t]);

  return useMemo(() => ({ menu, drawing, stopped }), [menu, drawing, stopped]);
}

/**
 * Which of an import's titles can be previewed while its disc is copied, by
 * title id; null without an import to ask about. Read again on each change
 * of `arrivals`, and only for titles not here yet.
 */
export function useOpticalPreviewAvailability(
  importId: string | null,
  titleIds: readonly string[],
  arrivals: number,
): ReadonlyMap<string, OpticalPreviewAvailability> | null {
  const client = useClient();
  const [availability, setAvailability] = useState<
    ReadonlyMap<string, OpticalPreviewAvailability>
  >(() => new Map());
  const latest = useRef(availability);
  const keep = useCallback(
    (next: ReadonlyMap<string, OpticalPreviewAvailability>) => {
      latest.current = next;
      setAvailability(next);
    },
    [],
  );

  useEffect(() => {
    keep(new Map());
  }, [importId, keep]);

  useEffect(() => {
    if (!importId) return;
    let current = true;
    const ids = titlesToAskAbout(titleIds, latest.current);
    const chunks: string[][] = [];
    for (let at = 0; at < ids.length; at += PREVIEW_AVAILABILITY_TITLES) {
      chunks.push(ids.slice(at, at + PREVIEW_AVAILABILITY_TITLES));
    }
    for (const chunk of chunks) {
      void client
        .query<{
          opticalPreviewAvailability?: OpticalTitlePreviewAvailability[] | null;
        }>(
          opticalPreviewAvailabilityQuery,
          { importId, ids: chunk },
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then(({ data, error }) => {
          // A refused read leaves the titles as they were; the next arrival
          // asks again.
          if (!current || error) return;
          const next = new Map(latest.current);
          for (const title of data?.opticalPreviewAvailability ?? []) {
            next.set(title.titleId, title.availability);
          }
          keep(next);
        });
    }
    return () => {
      current = false;
    };
  }, [client, importId, titleIds, arrivals, keep]);

  return importId ? availability : null;
}

/** A refused request for a title's preview, said beside that title. */
export type OpticalPreviewRefusal = {
  /** The title asked for; null for a page background. */
  titleId: string | null;
  reason: OpticalRefusalReason | null;
  message: string;
  /** The refusal holds for every preview of the import. */
  blocked: boolean;
};

function requestTitleId(request: OpticalPreviewRequestInput): string | null {
  if ("chapterFrames" in request) return request.chapterFrames.titleId;
  if ("scrubStrip" in request) return request.scrubStrip.titleId;
  if ("clip" in request) return request.clip.titleId;
  return null;
}

export type OpticalPreviews = {
  previews: readonly OpticalPreview[];
  /** Ask for a preview; a refusal is kept in `refusal`. */
  request: (request: OpticalPreviewRequestInput) => void;
  /**
   * The last refused request. One that holds for the whole import stops
   * every title's requests; any other is said beside its title until the
   * next request.
   */
  refusal: OpticalPreviewRefusal | null;
  /** The background still of a menu page, once its preview is ready. */
  backgroundPath: (page: MenuPage) => string | null;
  /** Ask once for a shown page's background, when it has one. */
  requestBackground: (page: MenuPage) => void;
  /**
   * A shown page's background is no longer kept: it was dropped to make
   * room. The page falls back to its own picture and the background is
   * asked for again, once.
   */
  backgroundGone: (page: MenuPage) => void;
  /**
   * A short-lived ticket for file `index` of the ready preview `number`, so
   * a player can stream it; the refusal's code when it is refused.
   */
  ticket: (
    number: number,
    index: number,
  ) => Promise<OpticalPreviewTicket | { reason: string | null }>;
};

/**
 * An import's previews, read again while any is waiting or being made, and
 * how to ask for more. Nothing is read until titles can be previewed, which
 * they can one by one while the disc is copied. `menuDrawn` tells one
 * drawing of the menu from another: a new one drops the backgrounds made
 * for the pages before it, so they are read and asked for again.
 */
export function useOpticalPreviews(
  importId: string | null,
  enabled: boolean,
  menuDrawn: string | null = null,
): OpticalPreviews {
  const client = useClient();
  const t = useTranslate();
  const [previews, setPreviews] = useState<readonly OpticalPreview[]>([]);
  const [refusal, setRefusal] = useState<OpticalPreviewRefusal | null>(null);
  const target = enabled ? importId : null;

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
    setRefusal(null);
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
      const titleId = requestTitleId(input);
      void client
        .mutation<{ requestOpticalPreview?: OpticalPreview | null }>(
          requestOpticalPreviewMutation,
          { importId: target, request: input },
        )
        .toPromise()
        .then(({ error }) => {
          if (error) {
            const reason = opticalRefusalReason(error);
            const blocked = previewRequestsBlocked(reason);
            // A page background is asked for on its own; its refusal is
            // said only when it holds for every preview.
            if (titleId !== null || blocked) {
              setRefusal({
                titleId,
                reason,
                message: opticalErrorMessage(
                  error,
                  t,
                  t("status.failedToUpdate"),
                ),
                blocked,
              });
            }
            return;
          }
          setRefusal((current) => (current?.blocked ? current : null));
          void read().then((pending) => {
            if (pending) poller.restart();
          });
        });
    },
    [client, target, read, poller, t],
  );

  // Each page's background is asked for at most once per import here, so a
  // failed one is not asked for again on every visit.
  const askedBackgrounds = useRef(new Set<string>());
  const requestBackground = useCallback(
    (page: MenuPage) => {
      if (!target || !page.hasBackground || refusal?.blocked) return;
      const key = `${target}:${page.number}`;
      if (askedBackgrounds.current.has(key)) return;
      if (!backgroundWanted(previews, page.number)) return;
      askedBackgrounds.current.add(key);
      request({ background: { page: page.number } });
    },
    [target, previews, request, refusal],
  );

  // Background files found gone, so the page stops drawing them; each
  // page's background is asked for again at most once.
  const [goneFiles, setGoneFiles] = useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const remadeBackgrounds = useRef(new Set<string>());
  useEffect(() => {
    setGoneFiles(new Set());
  }, [target]);

  const lastDrawn = useRef<string | null>(null);
  useEffect(() => {
    const before = lastDrawn.current;
    lastDrawn.current = menuDrawn;
    if (before === null || menuDrawn === null || before === menuDrawn) return;
    askedBackgrounds.current.clear();
    remadeBackgrounds.current.clear();
    void read().then((pending) => {
      if (pending) poller.restart();
    });
  }, [menuDrawn, read, poller]);

  const backgroundPath = useCallback(
    (page: MenuPage) => {
      const preview = backgroundPreview(previews, page.number);
      const url =
        preview?.state === "READY" ? (preview.files[0]?.url ?? null) : null;
      return url && !goneFiles.has(url) ? url : null;
    },
    [previews, goneFiles],
  );

  const backgroundGone = useCallback(
    (page: MenuPage) => {
      const url = backgroundPath(page);
      if (!target || !url) return;
      setGoneFiles((current) => new Set(current).add(url));
      const key = `${target}:${page.number}`;
      if (remadeBackgrounds.current.has(key)) return;
      remadeBackgrounds.current.add(key);
      request({ background: { page: page.number } });
    },
    [target, backgroundPath, request],
  );

  const ticket = useCallback(
    async (
      number: number,
      index: number,
    ): Promise<OpticalPreviewTicket | { reason: string | null }> => {
      if (!target) return { reason: null };
      const { data, error } = await client
        .mutation<{
          requestOpticalPreviewTicket?: OpticalPreviewTicket | null;
        }>(requestOpticalPreviewTicketMutation, {
          importId: target,
          number,
          index,
        })
        .toPromise();
      const issued = data?.requestOpticalPreviewTicket;
      if (error || !issued) return { reason: opticalRefusalReason(error) };
      return issued;
    },
    [client, target],
  );

  return useMemo(
    () => ({
      previews,
      request,
      refusal,
      backgroundPath,
      requestBackground,
      backgroundGone,
      ticket,
    }),
    [
      previews,
      request,
      refusal,
      backgroundPath,
      requestBackground,
      backgroundGone,
      ticket,
    ],
  );
}
