/**
 * An optical import's previews as the import form shows them: a menu page's
 * background, a disc title's chapter frames, and a short clip. Their files
 * and the menu's pictures are served by authenticated routes the GraphQL
 * payloads name; the page fetches them with the session's token in a header,
 * never in the URL.
 */

export type OpticalPreviewView = {
  kind: "BACKGROUND" | "CHAPTER_FRAMES" | "SCRUB_STRIP" | "CLIP";
  page: number | null;
  titleId: string | null;
  state: "WAITING" | "RUNNING" | "READY" | "FAILED";
  reasonCode: string | null;
  files: readonly { index: number; url: string }[];
};

/** The import's preview of a menu page's background, latest first. */
export function backgroundPreview<P extends OpticalPreviewView>(
  previews: readonly P[],
  page: number,
): P | null {
  return (
    previews.findLast(
      (preview) => preview.kind === "BACKGROUND" && preview.page === page,
    ) ?? null
  );
}

/** The import's latest preview of `kind` for a disc title. */
export function titlePreview<P extends OpticalPreviewView>(
  previews: readonly P[],
  kind: "CHAPTER_FRAMES" | "SCRUB_STRIP" | "CLIP",
  titleId: string,
): P | null {
  return (
    previews.findLast(
      (preview) => preview.kind === kind && preview.titleId === titleId,
    ) ?? null
  );
}

/** Whether any preview is still waiting or being made, so worth reading again. */
export function previewsPending(
  previews: readonly Pick<OpticalPreviewView, "state">[],
): boolean {
  return previews.some(
    (preview) => preview.state === "WAITING" || preview.state === "RUNNING",
  );
}

/**
 * Where a title's clip starts: a third of the way in, past opening titles
 * and recaps, on a whole second; the start when the length is unknown.
 */
export function clipStartMs(durationSeconds: number | null): number {
  if (durationSeconds === null || !Number.isFinite(durationSeconds)) return 0;
  if (durationSeconds <= 0) return 0;
  return Math.floor(durationSeconds / 3) * 1000;
}

/** A route the server names from its root, under the base path Scryer is served from. */
export function opticalFilePath(path: string, basePath = "/"): string {
  const prefix = basePath === "/" ? "" : basePath.replace(/\/+$/, "");
  return `${prefix}${path}`;
}

/**
 * Fetch a menu picture or preview file as a Blob the page shows from an
 * object URL. An authless local session has no token, and `fetchFile`
 * answers for it.
 */
export async function fetchOpticalFile(
  path: string,
  token: string | null,
  signal: AbortSignal,
  fetchFile: typeof fetch,
  basePath = "/",
): Promise<Blob> {
  const response = await fetchFile(opticalFilePath(path, basePath), {
    headers: token ? { Authorization: `Bearer ${token}` } : {},
    signal,
  });
  if (!response.ok) {
    throw new TypeError("Failed to load the optical import's file");
  }
  return response.blob();
}
