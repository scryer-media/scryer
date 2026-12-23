/**
 * An optical import's previews as the import form shows them: a menu page's
 * background, a disc title's chapter frames, and a short clip. Their files
 * and the menu's pictures are served by authenticated routes the GraphQL
 * payloads name; the page fetches them with the session's token in a header,
 * never in the URL.
 */

import type {
  OpticalDiscPlace,
  OpticalPreviewAvailability,
  OpticalReadPhase,
} from "@/lib/graphql/optical";
import type { OpticalRefusalReason } from "./optical-error-message.ts";

/** Why an import, or one title of it, has no previews to ask for. */
export type PreviewsUnavailable =
  | "NOT_READ_YET"
  /** The disc is being copied, and the title's files are not here yet. */
  | "TITLE_NOT_COPIED_YET"
  | "READ_FAILED"
  /** Only chosen titles are copied; previews come from the whole disc. */
  | "SELECTED_TITLES_ONLY"
  /** The disc's files stay on the worker that read them. */
  | "DISC_ON_WORKER";

/**
 * Why no title of the import can be previewed, or null when titles can be:
 * previews are made from Scryer's copy of the whole disc. While the disc is
 * copied each title answers for itself, in `titlePreviewsUnavailable`.
 */
export function previewsUnavailable(
  readPhase: OpticalReadPhase,
  selectedTitlesOnly: boolean,
  discPlace: OpticalDiscPlace,
): PreviewsUnavailable | null {
  // First, as waiting for the read or reading again would not help.
  if (selectedTitlesOnly) return "SELECTED_TITLES_ONLY";
  if (discPlace === "WORKER") return "DISC_ON_WORKER";
  switch (readPhase) {
    case "NONE":
    case "NAVIGATING":
    case "QUEUED":
    case "HELD_FOR_DISC":
    case "WAITING_FOR_WORKER":
      return "NOT_READ_YET";
    case "NAVIGATION_FAILED":
    case "FAILED":
    case "PAUSED":
      return "READ_FAILED";
    case "READING":
    case "READY":
      return null;
  }
}

/**
 * Why a title cannot be previewed, or null when it can. `importWide` is what
 * holds for every title. `availability` is what the application says of each
 * title while the disc is copied, and null once every title is here; a title
 * it has not answered for yet is not here.
 */
export function titlePreviewsUnavailable(
  importWide: PreviewsUnavailable | null,
  availability: ReadonlyMap<string, OpticalPreviewAvailability> | null,
  titleId: string,
): PreviewsUnavailable | null {
  if (importWide !== null || availability === null) return importWide;
  const answer = availability.get(titleId) ?? "NOT_COPIED_YET";
  switch (answer) {
    // An ended import says so itself, and offers nothing then.
    case "AVAILABLE":
    case "IMPORT_ENDED":
      return null;
    case "NOT_COPIED_YET":
      return "TITLE_NOT_COPIED_YET";
    case "READ_FAILED":
      return "READ_FAILED";
    case "SELECTED_TITLES_ONLY":
      return "SELECTED_TITLES_ONLY";
    case "DISC_ON_WORKER":
      return "DISC_ON_WORKER";
  }
}

/** The titles still to be asked about: those not known to be here. */
export function titlesToAskAbout(
  titleIds: readonly string[],
  availability: ReadonlyMap<string, OpticalPreviewAvailability>,
): string[] {
  return titleIds.filter((id) => availability.get(id) !== "AVAILABLE");
}

/** The sentence shown for each reason. */
export const PREVIEWS_UNAVAILABLE_KEYS: Record<PreviewsUnavailable, string> = {
  NOT_READ_YET: "optical.preview.notReadYet",
  TITLE_NOT_COPIED_YET: "optical.preview.titleNotCopiedYet",
  READ_FAILED: "optical.preview.readFailed",
  SELECTED_TITLES_ONLY: "optical.preview.selectedTitlesOnly",
  DISC_ON_WORKER: "optical.preview.discOnWorker",
};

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

/** The server ends a background this way when its menu is drawn again. */
const MENU_REPLACED: OpticalRefusalReason = "OPTICAL_IMPORT_NOT_READY";

/** Whether a page still wants its background asked for. */
export function backgroundWanted(
  previews: readonly OpticalPreviewView[],
  page: number,
): boolean {
  const made = backgroundPreview(previews, page);
  return (
    made === null ||
    (made.state === "FAILED" && made.reasonCode === MENU_REPLACED)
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

/**
 * Preview ends that asking again cannot undo: the import was cancelled or
 * removed, or its copy expired or is gone. Any other failed preview can be
 * made again.
 */
const PREVIEW_ENDS_FOR_GOOD: ReadonlySet<string> =
  new Set<OpticalRefusalReason>([
    "OPTICAL_IMPORT_ENDED",
    "OPTICAL_COPY_EXPIRED",
    "OPTICAL_PREVIEW_CANNOT_BE_REMADE",
  ]);

/** The host turned transcoding off, and previews with it. */
const PREVIEWS_SWITCHED_OFF: OpticalRefusalReason =
  "TRANSCODE_DISABLED_BY_ENVIRONMENT";

/** A preview found files missing from the disc's copy. */
export const PREVIEW_READ_INCOMPLETE: OpticalRefusalReason =
  "OPTICAL_READ_INCOMPLETE";

/**
 * Whether a refused request for a preview holds for every preview of the
 * import: it ended, its copy expired or is gone, or the host turned
 * transcoding off.
 * Asking again would be refused the same way, so nothing more is offered.
 */
export function previewRequestsBlocked(reason: string | null): boolean {
  return (
    reason !== null &&
    (PREVIEW_ENDS_FOR_GOOD.has(reason) || reason === PREVIEWS_SWITCHED_OFF)
  );
}

/** Whether a failed preview can be asked for again. */
export function previewCanRemake(
  preview: Pick<OpticalPreviewView, "state" | "reasonCode">,
): boolean {
  return (
    preview.state === "FAILED" &&
    !PREVIEW_ENDS_FOR_GOOD.has(preview.reasonCode ?? "")
  );
}

/**
 * A file route refused a file. `reason` is the code the route sends beside
 * its sentence; null when it sent none.
 */
export class OpticalFileError extends Error {
  readonly status: number;
  readonly reason: string | null;
  constructor(status: number, reason: string | null) {
    super("Failed to load the optical import's file");
    this.name = "OpticalFileError";
    this.status = status;
    this.reason = reason;
  }
}

/** A refusal only the file routes send, beside the import's own reasons. */
type OpticalFileRouteReason = "HTTP_OPTICAL_PREVIEW_NOT_FOUND";

/** The refusals of a file route that mean its file is gone. */
const FILE_GONE: ReadonlySet<string> = new Set<
  OpticalRefusalReason | OpticalFileRouteReason
>(["OPTICAL_PREVIEW_NOT_FOUND", "HTTP_OPTICAL_PREVIEW_NOT_FOUND"]);

/**
 * Whether a file route's refusal means the preview is no longer kept: it
 * was dropped to make room for newer ones, or its file is gone. Making it
 * again brings it back.
 */
export function opticalFileGone(reason: string | null): boolean {
  return reason !== null && FILE_GONE.has(reason);
}

/** A route the server names from its root, under the base path Scryer is served from. */
export function opticalFilePath(path: string, basePath = "/"): string {
  const prefix = basePath === "/" ? "" : basePath.replace(/\/+$/, "");
  return `${prefix}${path}`;
}

/**
 * A preview file's route opened with a ticket, for a player that sends no
 * session. The ticket is the only thing the query carries.
 */
export function opticalTicketUrl(
  path: string,
  ticket: string,
  basePath = "/",
): string {
  const separator = path.includes("?") ? "&" : "?";
  return `${opticalFilePath(path, basePath)}${separator}ticket=${encodeURIComponent(ticket)}`;
}

/** Whether a ticket lapsing at `expiresAt` (epoch ms) has lapsed at `now`. */
export function ticketLapsed(expiresAt: number, now: number): boolean {
  return !Number.isFinite(expiresAt) || now >= expiresAt;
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
    throw new OpticalFileError(response.status, await refusalReason(response));
  }
  return response.blob();
}

/** The `reason` of a route's JSON refusal; null for any other body. */
async function refusalReason(response: Response): Promise<string | null> {
  try {
    const body: unknown = await response.json();
    if (body && typeof body === "object" && "reason" in body) {
      const reason = (body as { reason: unknown }).reason;
      return typeof reason === "string" ? reason : null;
    }
  } catch {
    // Not JSON: the refusal carries no code.
  }
  return null;
}
