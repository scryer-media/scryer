import type { SetupMediaPathField } from "./setup-media-paths.ts";

/**
 * Setup on a TV: the pure parts. The screens are driven with a remote, so
 * nothing in the flow asks for typing, and whatever does need a keyboard is
 * handed to a phone or laptop.
 */

/** The Android app marks its web view; `TV` follows on a television. */
const APP_MARK = /\bScryerAndroid\/\S+( TV)?(?:\s|$)/;

/** Whether the page runs in the Scryer app on an Android device. */
export function isAndroidApp(userAgent: string): boolean {
  return APP_MARK.test(userAgent);
}

/**
 * The address a "watch in" button opens. The Android app hands an address
 * that is not Scryer's own to whichever app opens it, so there the media
 * server's own app is preferred; a browser has no such app to hand it to.
 */
export function watchAddress(
  link: { href: string; appHref?: string | null },
  userAgent: string,
): string {
  return isAndroidApp(userAgent) && link.appHref ? link.appHref : link.href;
}

/** Whether the page runs in the Scryer app on a television. */
export function isTvShell(userAgent: string): boolean {
  return APP_MARK.exec(userAgent)?.[1] === " TV";
}

export const TV_SETUP_STEPS = [
  "welcome",
  "phone",
  "look",
  "privacy",
  "collect",
  "storage",
  "share",
  "folders",
  "quality",
  "downloader",
  "indexer",
  "ready",
] as const;
export type TvSetupStep = (typeof TV_SETUP_STEPS)[number];

/** The URL parameter the step lives in, so the remote's Back key walks it. */
export const TV_SETUP_STEP_PARAM = "tv";

export function tvSetupStepFromParam(value: string | null): TvSetupStep {
  return TV_SETUP_STEPS.find((step) => step === value) ?? "welcome";
}

/**
 * Whether this address opens the TV flow part-way through: the app loaded the
 * page again mid-setup, so the opening animation has already been seen.
 */
export function resumesTvSetup(search: string): boolean {
  const param = new URLSearchParams(search).get(TV_SETUP_STEP_PARAM);
  return param != null && tvSetupStepFromParam(param) !== "welcome";
}

/** The five numbered steps the progress track shows. */
export const TV_SETUP_PROGRESS = [
  "collect",
  "storage",
  "quality",
  "downloader",
  "indexer",
] as const;
export type TvSetupProgressStep = (typeof TV_SETUP_PROGRESS)[number];

export const TV_SETUP_PROGRESS_KEYS: Record<TvSetupProgressStep, string> = {
  collect: "tvSetup.progressCollect",
  storage: "tvSetup.progressStorage",
  quality: "tvSetup.progressQuality",
  downloader: "tvSetup.progressDownloader",
  indexer: "tvSetup.progressIndexer",
};

/** Where a step sits on the track: its index, or null for a step off it. */
export function tvSetupProgressIndex(step: TvSetupStep): number | null {
  switch (step) {
    case "collect":
      return 0;
    case "storage":
    case "share":
    case "folders":
      return 1;
    case "quality":
      return 2;
    case "downloader":
      return 3;
    case "indexer":
      return 4;
    case "welcome":
    case "phone":
    case "look":
    case "privacy":
    case "ready":
      return null;
  }
}

// ── Storage ─────────────────────────────────────────────────────────────

export const STORAGE_LOCATION_KINDS = [
  "OWN_FOLDER",
  "INTERNAL",
  "ATTACHED",
  "NETWORK_SHARE",
] as const;
export type StorageLocationKind = (typeof STORAGE_LOCATION_KINDS)[number];

/** A place the folder browser starts from, as the server describes it. */
export type StorageLocation = {
  path: string;
  kind: StorageLocationKind;
  availableBytes: number | null;
  totalBytes: number | null;
};

type BrowseEntry = {
  path: string;
  storageKind?: string | null;
  availableBytes?: number | null;
  totalBytes?: number | null;
};

/** The entries that are storage; one with a kind this page does not know is left out. */
export function storageLocations(
  entries: readonly BrowseEntry[],
): StorageLocation[] {
  return entries.flatMap((entry) => {
    const kind = STORAGE_LOCATION_KINDS.find(
      (known) => known === entry.storageKind,
    );
    return kind
      ? [
          {
            path: entry.path,
            kind,
            availableBytes: entry.availableBytes ?? null,
            totalBytes: entry.totalBytes ?? null,
          },
        ]
      : [];
  });
}

/** The last name in a path, which is how a volume or folder is shown. */
export function pathLeaf(path: string): string {
  const parts = path.split("/").filter((part) => part.length > 0);
  return parts[parts.length - 1] ?? path;
}

/** A path as a trail of names, the way the screens write one. */
export function pathTrail(path: string, keep?: number): string {
  const parts = path.split("/").filter((part) => part.length > 0);
  if (keep == null || parts.length <= keep) return parts.join(" / ");
  return ["…", ...parts.slice(parts.length - keep)].join(" / ");
}

/** The folder above `path`, or null at the top. */
export function parentPath(path: string): string | null {
  const trimmed = path.replace(/\/+$/, "");
  const cut = trimmed.lastIndexOf("/");
  if (cut <= 0) return null;
  return trimmed.slice(0, cut);
}

/** Below this much free room a location is called too small for a library. */
export const SMALL_STORAGE_BYTES = 64 * 1024 ** 3;

export function isSmallStorage(location: StorageLocation): boolean {
  return (
    location.availableBytes != null &&
    location.availableBytes < SMALL_STORAGE_BYTES
  );
}

/**
 * The location setup points at first: the roomiest attached volume, then the
 * roomiest of the rest. A location whose room is unknown counts as empty.
 */
export function recommendedStorage(
  locations: readonly StorageLocation[],
): StorageLocation | null {
  const room = (location: StorageLocation) => location.availableBytes ?? 0;
  const roomiest = (candidates: readonly StorageLocation[]) =>
    candidates.reduce<StorageLocation | null>(
      (best, next) => (best == null || room(next) > room(best) ? next : best),
      null,
    );
  return (
    roomiest(
      locations.filter(
        (location) => location.kind === "ATTACHED" && !isSmallStorage(location),
      ),
    ) ?? roomiest(locations)
  );
}

/** The folder Scryer makes on a volume that is not its own. */
export const LIBRARY_FOLDER_NAME = "Scryer";

/** The folder each kind of title gets inside the library folder. */
export const LIBRARY_FOLDER_NAMES: Record<SetupMediaPathField, string> = {
  movies: "Movies",
  series: "Series",
  anime: "Anime",
};

export type PlannedFolder = {
  field: SetupMediaPathField;
  /** Folders to make, outermost first, as parent and name. */
  create: { parent: string; name: string }[];
  path: string;
};

/**
 * The folders a new library on `location` uses. Scryer's own folder is used
 * as it is; on any other volume everything goes under one `Scryer` folder.
 */
export function plannedLibraryFolders(
  location: Pick<StorageLocation, "path" | "kind">,
  fields: readonly SetupMediaPathField[],
): PlannedFolder[] {
  const root = location.path.replace(/\/+$/, "");
  const shared = location.kind !== "OWN_FOLDER";
  const base = shared ? `${root}/${LIBRARY_FOLDER_NAME}` : root;
  return fields.map((field) => {
    const name = LIBRARY_FOLDER_NAMES[field];
    return {
      field,
      create: [
        ...(shared ? [{ parent: root, name: LIBRARY_FOLDER_NAME }] : []),
        { parent: base, name },
      ],
      path: `${base}/${name}`,
    };
  });
}

// ── Quality ─────────────────────────────────────────────────────────────

export const TV_QUALITY_CHOICES = ["1080p", "4k"] as const;
export type TvQualityChoice = (typeof TV_QUALITY_CHOICES)[number];

/** A typical film at each quality, for the "how many fit" figure only. */
const FILM_BYTES: Record<TvQualityChoice, number> = {
  "1080p": 8 * 1024 ** 3,
  "4k": 45 * 1024 ** 3,
};

export function typicalFilmBytes(quality: TvQualityChoice): number {
  return FILM_BYTES[quality];
}

/**
 * About how many films fit in `availableBytes`, rounded down to a figure
 * that does not pretend to precision; null when the room is unknown.
 */
export function filmsThatFit(
  availableBytes: number | null,
  quality: TvQualityChoice,
): number | null {
  if (availableBytes == null || availableBytes < 0) return null;
  const exact = Math.floor(availableBytes / FILM_BYTES[quality]);
  const step = exact >= 1000 ? 100 : exact >= 100 ? 10 : exact >= 20 ? 5 : 1;
  return Math.floor(exact / step) * step;
}

// ── Weaver on this device ───────────────────────────────────────────────

/** The address the app answers when the page asks where Weaver runs. */
export const WEAVER_ADDRESS_REQUEST_PATH = "/device/weaver-address";
export const WEAVER_ORIGIN_PARAM = "weaver_origin";
export const WEAVER_PROBLEM_PARAM = "weaver_problem";

export const WEAVER_ADDRESS_PROBLEMS = [
  "NOT_INSTALLED",
  "NOT_STARTED",
  "NOT_RECOGNISED",
  "NO_ADDRESS",
] as const;
export type WeaverAddressProblem = (typeof WEAVER_ADDRESS_PROBLEMS)[number];

export const WEAVER_ADDRESS_PROBLEM_KEYS: Record<WeaverAddressProblem, string> =
  {
    NOT_INSTALLED: "tvSetup.weaverNotInstalled",
    NOT_STARTED: "tvSetup.weaverNotStarted",
    NOT_RECOGNISED: "tvSetup.weaverNotRecognised",
    NO_ADDRESS: "tvSetup.weaverNoAddress",
  };

/** The problem the app named; one this page does not know reads as no address. */
export function weaverAddressProblemFromParam(
  value: string | null,
): WeaverAddressProblem | null {
  if (value == null) return null;
  return (
    WEAVER_ADDRESS_PROBLEMS.find((problem) => problem === value) ?? "NO_ADDRESS"
  );
}

export type WeaverAddress = { host: string; port: string; useSsl: boolean };

/** Weaver's origin as the fields of a download client; null when it is not a plain http origin. */
export function weaverAddressFromOrigin(
  origin: string | null,
): WeaverAddress | null {
  if (!origin) return null;
  let url: URL;
  try {
    url = new URL(origin);
  } catch {
    return null;
  }
  const useSsl = url.protocol === "https:";
  if (!useSsl && url.protocol !== "http:") return null;
  if (url.username || url.password || url.search || url.hash) return null;
  if (url.pathname !== "/" && url.pathname !== "") return null;
  if (!url.hostname) return null;
  return {
    host: url.hostname,
    port: url.port || (useSsl ? "443" : "80"),
    useSsl,
  };
}

/** Set before the page leaves for Weaver's approval, so the answer returns to setup. */
export const TV_SETUP_RESUME_KEY = "scryer.tvSetup.weaverLink";

// ── Moving with the remote ──────────────────────────────────────────────

export type FocusDirection = "up" | "down" | "left" | "right";
export type FocusBox = {
  left: number;
  top: number;
  right: number;
  bottom: number;
  /** The strip or grid it is part of; boxes with the same number share one. */
  strip?: number;
  /** An extra beside a strip's own items, such as its "See all". */
  aside?: boolean;
  /** Part of the menu down the side, which is entered from any height. */
  edge?: boolean;
};

/** The stage every TV screen is drawn on, scaled to the window. */
export const TV_STAGE_WIDTH = 1920;
export const TV_STAGE_HEIGHT = 1080;
/** Clear space kept between a field being typed in and the keyboard. */
const TV_FIELD_CLEARANCE = 24;

export type TvWindow = { width: number; height: number };
export type TvStagePlacement = { scale: number; x: number; y: number };

/**
 * The window with no keyboard up: the tallest it has been at this width. An
 * on-screen keyboard only ever makes the window shorter.
 */
export function tvFullWindow(seen: TvWindow | null, now: TvWindow): TvWindow {
  if (!seen || seen.width !== now.width) return now;
  return seen.height >= now.height ? seen : now;
}

/**
 * Where the stage sits in the window. A keyboard is drawn over the bottom of
 * the stage and never shrinks it; the stage moves up only as far as the
 * field being typed in (`fieldBottom`, in stage units) needs to stay clear.
 */
export function tvStagePlacement(
  now: TvWindow,
  full: TvWindow,
  fieldBottom: number | null,
): TvStagePlacement {
  const scale = Math.min(
    full.width / TV_STAGE_WIDTH,
    full.height / TV_STAGE_HEIGHT,
  );
  const x = (full.width - TV_STAGE_WIDTH * scale) / 2;
  const y = (full.height - TV_STAGE_HEIGHT * scale) / 2;
  if (fieldBottom == null || now.height >= full.height) return { scale, x, y };
  const hidden = y + fieldBottom * scale + TV_FIELD_CLEARANCE - now.height;
  return { scale, x, y: y - Math.max(0, hidden) };
}

const centre = (box: FocusBox) => ({
  x: (box.left + box.right) / 2,
  y: (box.top + box.bottom) / 2,
});

const sharesColumn = (a: FocusBox, b: FocusBox) =>
  a.left < b.right && a.right > b.left;
const sharesRow = (a: FocusBox, b: FocusBox) =>
  a.top < b.bottom && a.bottom > b.top;

/**
 * How far to the side `box` is from `start`: nothing while they share a
 * column. The second figure settles boxes that do: the nearest middle, or
 * for a start as wide as all of them, the leftmost.
 */
function sidewaysGap(start: FocusBox, box: FocusBox): [number, number] {
  const gap = Math.max(0, box.left - start.right, start.left - box.right);
  const holds = start.left <= box.left && start.right >= box.right;
  const off = holds
    ? box.left - start.left
    : Math.abs(centre(box).x - centre(start).x);
  return [gap, off];
}

/**
 * Up or down from `start`: into the nearest row, onto its item nearest to
 * where the remote is. A strip's row counts wherever its items are, so a
 * short row is never skipped; other boxes count only in the same column.
 * Null when neither lies that way.
 */
function nextRowIndex(
  boxes: readonly FocusBox[],
  ahead: readonly number[],
  start: FocusBox,
  direction: "up" | "down",
): number | null {
  const gapTo = (box: FocusBox) =>
    direction === "up" ? start.top - box.bottom : box.top - start.bottom;
  const open = ahead.filter(
    (index) =>
      boxes[index].strip !== undefined || sharesColumn(boxes[index], start),
  );
  if (open.length === 0) return null;
  const nearest = open.reduce((best, index) =>
    gapTo(boxes[index]) < gapTo(boxes[best]) ? index : best,
  );
  const row = open.filter((index) => sharesRow(boxes[index], boxes[nearest]));
  const own = row.filter((index) => !boxes[index].aside);
  let best: number | null = null;
  let bestRank: [number, number, number] | null = null;
  for (const index of own.length > 0 ? own : row) {
    const box = boxes[index];
    const rank: [number, number, number] = [
      ...sidewaysGap(start, box),
      gapTo(box),
    ];
    const at = bestRank
      ? rank.findIndex((figure, i) => figure !== bestRank?.[i])
      : 0;
    if (!bestRank || (at >= 0 && rank[at] < bestRank[at])) {
      bestRank = rank;
      best = index;
    }
  }
  return best;
}

/**
 * The box the remote moves to from `from`. Up and down go row by row (see
 * `nextRowIndex`). Sideways, a strip is walked along itself and left only for
 * what stands beside it or the side menu. Anywhere else the nearest box that
 * way is taken, one in line before a diagonal one, whose distance across the
 * direction is counted double. Null when nothing lies that way.
 */
export function nextFocusIndex(
  boxes: readonly FocusBox[],
  from: number,
  direction: FocusDirection,
): number | null {
  const start = boxes[from];
  if (!start) return boxes.length > 0 ? 0 : null;
  const origin = centre(start);
  const sideways = direction === "left" || direction === "right";
  // Within a row or column the edges decide, so a wide neighbour counts.
  const ahead: number[] = [];
  boxes.forEach((box, index) => {
    const target = centre(box);
    const lies =
      direction === "left"
        ? target.x < origin.x && box.right <= start.left + 1
        : direction === "right"
          ? target.x > origin.x && box.left >= start.right - 1
          : direction === "up"
            ? target.y < origin.y && box.bottom <= start.top + 1
            : target.y > origin.y && box.top >= start.bottom - 1;
    if (index !== from && lies) ahead.push(index);
  });
  if (direction === "up" || direction === "down") {
    const inRow = nextRowIndex(boxes, ahead, start, direction);
    if (inRow != null) return inRow;
  }
  let best: number | null = null;
  let bestCost = Infinity;
  for (const index of ahead) {
    const box = boxes[index];
    const target = centre(box);
    const dx = Math.abs(target.x - origin.x);
    const dy = Math.abs(target.y - origin.y);
    // A box that lies squarely that way (it shares some of the start's width
    // or height) is in line however wide it is; only the rest count sideways.
    const inLine = sideways ? sharesRow(box, start) : sharesColumn(box, start);
    if (sideways && start.strip !== undefined && !inLine && !box.edge) continue;
    const across = inLine ? 0 : sideways ? dy : dx;
    const cost = (sideways ? dx : dy) + across * 2;
    if (cost < bestCost) {
      bestCost = cost;
      best = index;
    }
  }
  return best;
}

// ── Saving the library's place ──────────────────────────────────────────

type RootDraft = { id?: string; path: string; isDefault: boolean };

/**
 * A library's roots once `path` is where new titles go. A root already
 * there becomes the default. The root a fresh install starts with is moved
 * to `path`. A library the operator set up keeps every root it has and gains
 * `path` as its default: setup never takes a root away.
 */
export function rootsWithLibraryFolder(
  roots: readonly RootDraft[],
  untouched: boolean,
  path: string,
): RootDraft[] {
  if (roots.some((root) => root.path === path)) {
    return roots.map((root) => ({ ...root, isDefault: root.path === path }));
  }
  if (roots.length === 0) return [{ path, isDefault: true }];
  if (untouched) {
    const moved = roots.findIndex((root) => root.isDefault);
    return roots.map((root, index) =>
      index === Math.max(moved, 0) ? { ...root, path, isDefault: true } : root,
    );
  }
  return [
    ...roots.map((root) => ({ ...root, isDefault: false })),
    { path, isDefault: true },
  ];
}

/** The storage location `path` lies on: the deepest one that holds it. */
export function storageForPath(
  locations: readonly StorageLocation[],
  path: string | null,
): StorageLocation | null {
  if (!path) return null;
  let best: StorageLocation | null = null;
  for (const location of locations) {
    const root = location.path.replace(/\/+$/, "");
    if (path !== root && !path.startsWith(`${root}/`)) continue;
    if (best == null || root.length > best.path.replace(/\/+$/, "").length) {
      best = location;
    }
  }
  return best;
}

// ── What the flow remembers across a reload ─────────────────────────────

/**
 * The app answers the page by loading it again, so the few things that are
 * not on the server yet are kept for the session.
 */
export type TvSetupMemo = {
  quality?: TvQualityChoice;
  weaverOrigin?: string;
  weaverProblem?: WeaverAddressProblem;
  /** The app was asked where Weaver runs, so it is not asked in a loop. */
  asked?: boolean;
};

export const TV_SETUP_MEMO_KEY = "scryer.tvSetup";

/** The memo in `text`; anything not understood is left out. */
export function parseTvSetupMemo(text: string | null): TvSetupMemo {
  if (!text) return {};
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return {};
  }
  if (typeof raw !== "object" || raw === null) return {};
  const record = raw as Record<string, unknown>;
  const memo: TvSetupMemo = {};
  const quality = TV_QUALITY_CHOICES.find(
    (choice) => choice === record.quality,
  );
  if (quality) memo.quality = quality;
  if (
    typeof record.weaverOrigin === "string" &&
    weaverAddressFromOrigin(record.weaverOrigin)
  ) {
    memo.weaverOrigin = record.weaverOrigin;
  }
  const problem = WEAVER_ADDRESS_PROBLEMS.find(
    (known) => known === record.weaverProblem,
  );
  if (problem) memo.weaverProblem = problem;
  if (record.asked === true) memo.asked = true;
  return memo;
}

/**
 * Where the app's shell sends the page when Weaver's answer comes back to a
 * setup that is waiting for it: the downloader step, with the answer. Null
 * when setup is not waiting or the address carries no answer.
 */
export function tvSetupResumePath(
  waiting: boolean,
  search: string,
): string | null {
  if (!waiting) return null;
  const query = new URLSearchParams(search);
  const carried = new URLSearchParams({ [TV_SETUP_STEP_PARAM]: "downloader" });
  for (const name of [
    "weaver_link",
    "weaver_link_error",
    "weaver_link_client",
  ]) {
    const value = query.get(name);
    if (value != null) carried.set(name, value);
  }
  if (!carried.has("weaver_link") && !carried.has("weaver_link_error")) {
    return null;
  }
  return `/setup?${carried.toString()}`;
}
