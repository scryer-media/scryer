/**
 * Visual editing model for poster overlay templates.
 *
 * The editor works on a list of badges, each a background box with one line
 * of text, and writes them out as an ordinary template SVG. Parsing only
 * accepts SVG in exactly that shape (which the built-in template uses), so a
 * hand-written template with other elements is never silently rewritten: it
 * stays editable as raw SVG instead.
 */

/** Template coordinate space; it scales to each poster. 2:3 like a poster. */
export const OVERLAY_CANVAS_WIDTH = 1000;
export const OVERLAY_CANVAS_HEIGHT = 1500;

/** What a template is drawn on, as the server names it. */
export type OverlayCanvasShape = "POSTER" | "EPISODE";

/** An episode template's coordinate space: 16:9 like an episode still. */
export const EPISODE_CANVAS_WIDTH = 1280;
export const EPISODE_CANVAS_HEIGHT = 720;

/** The coordinate space of a template of `shape`. */
export function canvasSize(shape: OverlayCanvasShape = "POSTER"): {
  width: number;
  height: number;
} {
  return shape === "EPISODE"
    ? { width: EPISODE_CANVAS_WIDTH, height: EPISODE_CANVAS_HEIGHT }
    : { width: OVERLAY_CANVAS_WIDTH, height: OVERLAY_CANVAS_HEIGHT };
}

export const MIN_FONT_SIZE = 6;
/** Most lines fitted text may wrap onto, matching the server. */
export const MAX_FIT_LINES = 4;
export const MAX_FONT_SIZE = 400;

export type OverlayTextAlign = "start" | "middle" | "end";

export type OverlayBadgeKind =
  | "resolution"
  | "hdr"
  | "codec"
  | "source"
  | "audio"
  | "edition"
  | "genre"
  | "contentRating"
  | "network"
  | "studio"
  | "streamingOriginal"
  | "aspectRatio"
  | "frameRate"
  | "bitDepth"
  | "status"
  | "ratings"
  | "custom";

/**
 * Rating sources a badge can show, in display order. `field` holds the
 * title's score as the web UI writes it; `logo` names the bundled logo the
 * server draws for `<use href="#scryer-logo-NAME"/>`.
 */
export const RATING_SOURCES = [
  { token: "imdb", label: "IMDb", logo: "imdb" },
  { token: "rottentomatoes", label: "Rotten Tomatoes", logo: "rottentomatoes" },
  { token: "popcornmeter", label: "Popcornmeter", logo: "popcornmeter" },
  { token: "metacritic", label: "Metacritic", logo: "metacritic" },
  { token: "metacritic_user", label: "Metacritic User", logo: "metacritic" },
  { token: "letterboxd", label: "Letterboxd", logo: "letterboxd" },
  { token: "tmdb", label: "TMDB", logo: "tmdb" },
  { token: "trakt", label: "Trakt", logo: "trakt" },
  { token: "mdblist", label: "MDBList", logo: "mdblist" },
] as const;

export type RatingSourceToken = (typeof RATING_SOURCES)[number]["token"];

export function ratingField(token: RatingSourceToken): string {
  return `rating_${token}`;
}

export type OverlayStackDirection = "down" | "up" | "right" | "left";

/** `above`: logo over the score, as Kometa draws them. `beside`: logo left. */
export type OverlayRatingLayout = "above" | "beside";

/**
 * A ratings badge: one tile per source, each a box with the source's logo and
 * score. Tiles for sources a title has no score from are left out and the
 * rest close up, so the first tile sits at the badge's position.
 */
export type OverlayRatings = {
  sources: RatingSourceToken[];
  direction: OverlayStackDirection;
  /** Space between tiles, in template units. */
  gap: number;
  layout: OverlayRatingLayout;
};

export type OverlayElement = {
  /** Client-side identity for React keys and selection; never serialised. */
  key: string;
  /** `data-scryer-if`; empty means always shown. */
  showWhen: string;
  /** `data-scryer-unless`; empty means never hidden. */
  hideWhen: string;
  /** Text with `{{field}}` placeholders. */
  text: string;
  x: number;
  y: number;
  width: number;
  height: number;
  fontSize: number;
  radius: number;
  /** `#rrggbb`. */
  textColor: string;
  /** `#rrggbb`. */
  background: string;
  /** 0 (no box) to 1 (solid). */
  backgroundOpacity: number;
  align: OverlayTextAlign;
  letterSpacing: number;
  /**
   * 0 keeps the font size. 1 shrinks the text to fit the box on one line;
   * 2 or more also lets it wrap onto that many lines.
   */
  fitLines: number;
  /**
   * `data-scryer-logos`: draw format logos (Dolby Atmos, DTS-HD, HDR10+,
   * IMAX, ...) in place of the labels they stand for, sized to the text.
   */
  logos: boolean;
  /** Set for a ratings badge; its box is then one tile. */
  ratings: OverlayRatings | null;
};

type BadgePreset = { showWhen: string; hideWhen: string; text: string };

export const BADGE_PRESETS: Record<
  Exclude<OverlayBadgeKind, "custom" | "ratings">,
  BadgePreset
> = {
  resolution: {
    showWhen: "resolution",
    hideWhen: "",
    text: "{{resolution_label}}",
  },
  hdr: { showWhen: "hdr", hideWhen: "hdr=sdr", text: "{{hdr_label}}" },
  codec: {
    showWhen: "video_codec",
    hideWhen: "",
    text: "{{video_codec_label}}",
  },
  source: { showWhen: "source", hideWhen: "", text: "{{source_label}}" },
  audio: {
    showWhen: "audio_codec",
    hideWhen: "audio_codec=other",
    text: "{{audio_label}} {{audio_channels}}",
  },
  edition: { showWhen: "edition", hideWhen: "", text: "{{edition_label}}" },
  genre: { showWhen: "genre", hideWhen: "", text: "{{genre_label}}" },
  contentRating: {
    showWhen: "content_rating_us",
    hideWhen: "",
    text: "{{content_rating_us}}",
  },
  network: { showWhen: "network", hideWhen: "", text: "{{network_label}}" },
  studio: { showWhen: "studio", hideWhen: "", text: "{{studio_label}}" },
  streamingOriginal: {
    showWhen: "streaming_original",
    hideWhen: "",
    text: "{{streaming_original_label}}",
  },
  aspectRatio: {
    showWhen: "aspect_ratio",
    hideWhen: "",
    text: "{{aspect_ratio_label}}",
  },
  frameRate: {
    showWhen: "frame_rate",
    hideWhen: "",
    text: "{{frame_rate}} fps",
  },
  bitDepth: { showWhen: "bit_depth", hideWhen: "", text: "{{bit_depth}}-bit" },
  status: {
    showWhen: "series_status",
    hideWhen: "",
    text: "{{series_status_label}}",
  },
};

/** Badge kinds whose labels have format logos the server can draw. */
export const LOGO_BADGE_KINDS: OverlayBadgeKind[] = ["hdr", "audio", "edition"];

export const BADGE_KINDS: OverlayBadgeKind[] = [
  "resolution",
  "hdr",
  "codec",
  "source",
  "audio",
  "edition",
  "genre",
  "contentRating",
  "network",
  "studio",
  "streamingOriginal",
  "aspectRatio",
  "frameRate",
  "bitDepth",
  "status",
  "ratings",
  "custom",
];

/** Badge kinds showing facts about the title, not its files. */
const TITLE_BADGE_KINDS: ReadonlySet<OverlayBadgeKind> = new Set([
  "status",
  "genre",
  "contentRating",
  "network",
  "studio",
  "streamingOriginal",
  "ratings",
]);

/**
 * Badge kinds an episode template offers: an episode has its file's facts,
 * but no series status, genres, ratings or other title facts of its own.
 */
export const EPISODE_BADGE_KINDS: OverlayBadgeKind[] = BADGE_KINDS.filter(
  (kind) => !TITLE_BADGE_KINDS.has(kind),
);

/** The badge kinds a template of `shape` offers. */
export function badgeKindsFor(shape: OverlayCanvasShape): OverlayBadgeKind[] {
  return shape === "EPISODE" ? EPISODE_BADGE_KINDS : BADGE_KINDS;
}

/**
 * Where a newly added badge of each kind lands. The title and video fact
 * badges keep clear of the built-in template's badges and of each other; its
 * edition band runs the full width from 1210 to 1300.
 */
const KIND_DEFAULT_BOX: Record<
  OverlayBadgeKind,
  Pick<OverlayElement, "x" | "y" | "width" | "height" | "fontSize">
> = {
  resolution: { x: 40, y: 40, width: 270, height: 110, fontSize: 62 },
  hdr: { x: 610, y: 40, width: 350, height: 110, fontSize: 48 },
  codec: { x: 40, y: 170, width: 270, height: 90, fontSize: 48 },
  source: { x: 690, y: 170, width: 270, height: 90, fontSize: 44 },
  audio: { x: 460, y: 1350, width: 500, height: 110, fontSize: 50 },
  edition: { x: 40, y: 180, width: 420, height: 72, fontSize: 32 },
  genre: { x: 40, y: 1000, width: 420, height: 90, fontSize: 40 },
  contentRating: { x: 810, y: 1000, width: 150, height: 90, fontSize: 44 },
  network: { x: 40, y: 1110, width: 380, height: 90, fontSize: 40 },
  studio: { x: 580, y: 1110, width: 380, height: 90, fontSize: 40 },
  streamingOriginal: { x: 580, y: 890, width: 380, height: 90, fontSize: 40 },
  aspectRatio: { x: 690, y: 280, width: 270, height: 90, fontSize: 44 },
  frameRate: { x: 690, y: 390, width: 270, height: 90, fontSize: 40 },
  bitDepth: { x: 690, y: 500, width: 270, height: 90, fontSize: 44 },
  status: { x: 40, y: 1350, width: 380, height: 90, fontSize: 40 },
  ratings: { x: 40, y: 300, width: 200, height: 200, fontSize: 54 },
  custom: { x: 350, y: 700, width: 300, height: 100, fontSize: 48 },
};

/**
 * Where a newly added badge lands on an episode image. Badges keep to the
 * top: the bottom band belongs to the lifecycle countdown.
 */
const EPISODE_KIND_DEFAULT_BOX: Partial<typeof KIND_DEFAULT_BOX> = {
  resolution: { x: 28, y: 28, width: 220, height: 84, fontSize: 52 },
  hdr: { x: 1032, y: 28, width: 220, height: 84, fontSize: 40 },
  codec: { x: 28, y: 128, width: 200, height: 70, fontSize: 38 },
  source: { x: 1052, y: 128, width: 200, height: 70, fontSize: 36 },
  audio: { x: 700, y: 28, width: 316, height: 84, fontSize: 40 },
  edition: { x: 28, y: 214, width: 360, height: 60, fontSize: 28 },
  aspectRatio: { x: 1052, y: 214, width: 200, height: 70, fontSize: 36 },
  frameRate: { x: 1032, y: 300, width: 220, height: 70, fontSize: 34 },
  bitDepth: { x: 1052, y: 386, width: 200, height: 70, fontSize: 36 },
  custom: { x: 490, y: 318, width: 300, height: 84, fontSize: 40 },
};

/** The field a badge's condition tests, used to label it in the editor. */
export function badgeKind(
  element: Pick<OverlayElement, "showWhen"> & {
    ratings?: OverlayRatings | null;
  },
): OverlayBadgeKind {
  if (element.ratings) {
    return "ratings";
  }
  const field = element.showWhen.split(/[=|]/, 1)[0]?.trim() ?? "";
  switch (field) {
    case "resolution":
      return "resolution";
    case "hdr":
      return "hdr";
    case "audio_codec":
      return "audio";
    case "edition":
      return "edition";
    case "genre":
      return "genre";
    case "network":
      return "network";
    case "studio":
      return "studio";
    case "streaming_original":
      return "streamingOriginal";
    case "aspect_ratio":
      return "aspectRatio";
    case "frame_rate":
      return "frameRate";
    case "bit_depth":
      return "bitDepth";
    case "series_status":
      return "status";
    case "video_codec":
      return "codec";
    case "source":
      return "source";
    default:
      return field.startsWith(CONTENT_RATING_FIELD_PREFIX)
        ? "contentRating"
        : "custom";
  }
}

/** Every `content_rating_<country>` field starts with this. */
export const CONTENT_RATING_FIELD_PREFIX = "content_rating_";

export function newElement(
  kind: OverlayBadgeKind,
  key: string,
  shape: OverlayCanvasShape = "POSTER",
): OverlayElement {
  const preset =
    kind === "custom"
      ? { showWhen: "", hideWhen: "", text: "TEXT" }
      : kind === "ratings"
        ? { showWhen: "", hideWhen: "", text: "" }
        : BADGE_PRESETS[kind];
  return {
    key,
    ...preset,
    ...((shape === "EPISODE" && EPISODE_KIND_DEFAULT_BOX[kind]) ||
      KIND_DEFAULT_BOX[kind]),
    radius: 22,
    textColor: kind === "hdr" ? "#f5c542" : "#ffffff",
    background: "#0b0d12",
    backgroundOpacity: 0.82,
    align: "middle",
    letterSpacing: 0,
    fitLines: kind === "ratings" ? 0 : kind === "edition" ? 2 : 1,
    logos: LOGO_BADGE_KINDS.includes(kind),
    ratings:
      kind === "ratings"
        ? {
            sources: ["rottentomatoes", "imdb", "tmdb"],
            direction: "down",
            gap: 20,
            layout: "above",
          }
        : null,
  };
}

/** Distance from one tile of a ratings badge to the next. */
function stackStep(element: OverlayElement, ratings: OverlayRatings): number {
  const along =
    ratings.direction === "down" || ratings.direction === "up"
      ? element.height
      : element.width;
  return along + ratings.gap;
}

/**
 * The area a badge covers: its box, or for a ratings badge every tile it
 * draws when the title has a score from every chosen source.
 */
export function elementBounds(element: OverlayElement): {
  x: number;
  y: number;
  width: number;
  height: number;
} {
  const ratings = element.ratings;
  if (!ratings || ratings.sources.length < 2) {
    return {
      x: element.x,
      y: element.y,
      width: element.width,
      height: element.height,
    };
  }
  const span = stackStep(element, ratings) * (ratings.sources.length - 1);
  switch (ratings.direction) {
    case "down":
      return {
        x: element.x,
        y: element.y,
        width: element.width,
        height: element.height + span,
      };
    case "up":
      return {
        x: element.x,
        y: element.y - span,
        width: element.width,
        height: element.height + span,
      };
    case "right":
      return {
        x: element.x,
        y: element.y,
        width: element.width + span,
        height: element.height,
      };
    case "left":
      return {
        x: element.x - span,
        y: element.y,
        width: element.width + span,
        height: element.height,
      };
  }
}

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) {
    return min;
  }
  return Math.min(max, Math.max(min, value));
}

/** Keep a badge inside the canvas of `shape` with usable dimensions. */
export function clampElement(
  element: OverlayElement,
  shape: OverlayCanvasShape = "POSTER",
): OverlayElement {
  const canvas = canvasSize(shape);
  const width = clamp(element.width, 1, canvas.width);
  const height = clamp(element.height, 1, canvas.height);
  return {
    ...element,
    width,
    height,
    x: clamp(element.x, 0, canvas.width - width),
    y: clamp(element.y, 0, canvas.height - height),
    fontSize: clamp(element.fontSize, MIN_FONT_SIZE, MAX_FONT_SIZE),
    radius: clamp(element.radius, 0, Math.min(width, height) / 2),
    backgroundOpacity: clamp(element.backgroundOpacity, 0, 1),
    letterSpacing: clamp(element.letterSpacing, -20, 100),
    fitLines: Math.round(clamp(element.fitLines, 0, MAX_FIT_LINES)),
    ratings: element.ratings
      ? {
          ...element.ratings,
          gap: clamp(element.ratings.gap, 0, canvas.height),
        }
      : null,
  };
}

/** Inter's cap height is about 0.73em; half of it centres capitals in the box. */
const CAP_CENTER_RATIO = 0.36;

function textPadding(element: OverlayElement): number {
  return Math.max(8, element.fontSize * 0.4);
}

/** `data-scryer-fit`: the box inside the padding the text must fit in. */
function fitBox(element: OverlayElement): string {
  const padding = textPadding(element);
  return [
    element.x + padding,
    element.y,
    Math.max(1, element.width - padding * 2),
    element.height,
  ]
    .map(formatNumber)
    .join(" ");
}

function textAnchorX(element: OverlayElement): number {
  const padding = textPadding(element);
  switch (element.align) {
    case "start":
      return element.x + padding;
    case "end":
      return element.x + element.width - padding;
    default:
      return element.x + element.width / 2;
  }
}

function formatNumber(value: number): string {
  return String(Math.round(value * 100) / 100);
}

function escapeText(value: string): string {
  return value
    .replace(/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[0-9a-fA-F]+);)/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function escapeAttribute(value: string): string {
  return escapeText(value).replace(/"/g, "&quot;");
}

function unescapeXml(value: string): string {
  return value
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&amp;/g, "&");
}

/** Logo box and score position inside one ratings tile. */
function ratingTileLayout(
  element: OverlayElement,
  layout: OverlayRatingLayout,
) {
  const padding = Math.round(Math.min(element.width, element.height) * 0.08);
  if (layout === "above") {
    const logoHeight = Math.round((element.height - padding * 2) * 0.55);
    const textTop = element.y + padding + logoHeight;
    return {
      logo: {
        x: element.x + padding,
        y: element.y + padding,
        width: element.width - padding * 2,
        height: logoHeight,
      },
      textX: element.x + element.width / 2,
      baseline:
        (textTop + element.y + element.height - padding) / 2 +
        element.fontSize * CAP_CENTER_RATIO,
    };
  }
  const logoWidth = Math.round((element.width - padding * 2) * 0.45);
  const textLeft = element.x + padding + logoWidth;
  return {
    logo: {
      x: element.x + padding,
      y: element.y + padding,
      width: logoWidth,
      height: element.height - padding * 2,
    },
    textX: (textLeft + element.x + element.width - padding) / 2,
    baseline:
      element.y + element.height / 2 + element.fontSize * CAP_CENTER_RATIO,
  };
}

function serializeRatings(
  element: OverlayElement,
  ratings: OverlayRatings,
): string {
  const tile = ratingTileLayout(element, ratings.layout);
  const rect = rectAttributes(element);
  const text = [
    `x="${formatNumber(tile.textX)}"`,
    `y="${formatNumber(tile.baseline)}"`,
    `font-family="Inter"`,
    `font-weight="700"`,
    `font-size="${formatNumber(element.fontSize)}"`,
    `fill="${element.textColor}"`,
    `text-anchor="middle"`,
    element.letterSpacing !== 0
      ? `letter-spacing="${formatNumber(element.letterSpacing)}"`
      : "",
  ]
    .filter(Boolean)
    .join(" ");
  const logoBox = [
    `x="${formatNumber(tile.logo.x)}"`,
    `y="${formatNumber(tile.logo.y)}"`,
    `width="${formatNumber(tile.logo.width)}"`,
    `height="${formatNumber(tile.logo.height)}"`,
  ].join(" ");
  const tiles = ratings.sources.map((token) => {
    const source = RATING_SOURCES.find(
      (candidate) => candidate.token === token,
    )!;
    const field = ratingField(token);
    return [
      `    <g data-scryer-if="${field}">`,
      `      <rect ${rect}/>`,
      `      <use href="#scryer-logo-${source.logo}" ${logoBox}/>`,
      `      <text ${text}>{{${field}}}</text>`,
      `    </g>`,
    ].join("\n");
  });
  return [
    `  <g data-scryer-stack="${ratings.direction}" data-scryer-step="${formatNumber(stackStep(element, ratings))}">`,
    ...tiles,
    `  </g>`,
  ].join("\n");
}

function rectAttributes(element: OverlayElement): string {
  return [
    `x="${formatNumber(element.x)}"`,
    `y="${formatNumber(element.y)}"`,
    `width="${formatNumber(element.width)}"`,
    `height="${formatNumber(element.height)}"`,
    element.radius > 0 ? `rx="${formatNumber(element.radius)}"` : "",
    `fill="${element.background}"`,
    `fill-opacity="${formatNumber(element.backgroundOpacity)}"`,
  ]
    .filter(Boolean)
    .join(" ");
}

function serializeElement(element: OverlayElement): string {
  if (element.ratings) {
    return serializeRatings(element, element.ratings);
  }
  const groupAttributes = [
    element.showWhen.trim()
      ? ` data-scryer-if="${escapeAttribute(element.showWhen.trim())}"`
      : "",
    element.hideWhen.trim()
      ? ` data-scryer-unless="${escapeAttribute(element.hideWhen.trim())}"`
      : "",
  ].join("");
  const rect = rectAttributes(element);
  const baseline =
    element.y + element.height / 2 + element.fontSize * CAP_CENTER_RATIO;
  const text = [
    `x="${formatNumber(textAnchorX(element))}"`,
    `y="${formatNumber(baseline)}"`,
    `font-family="Inter"`,
    `font-weight="700"`,
    `font-size="${formatNumber(element.fontSize)}"`,
    `fill="${element.textColor}"`,
    `text-anchor="${element.align}"`,
    element.letterSpacing !== 0
      ? `letter-spacing="${formatNumber(element.letterSpacing)}"`
      : "",
    element.logos ? `data-scryer-logos="true"` : "",
    element.fitLines > 0 ? `data-scryer-fit="${fitBox(element)}"` : "",
    element.fitLines > 1 ? `data-scryer-fit-lines="${element.fitLines}"` : "",
  ]
    .filter(Boolean)
    .join(" ");
  return [
    `  <g${groupAttributes}>`,
    `    <rect ${rect}/>`,
    `    <text ${text}>${escapeText(element.text)}</text>`,
    `  </g>`,
  ].join("\n");
}

export function serializeOverlay(
  elements: OverlayElement[],
  shape: OverlayCanvasShape = "POSTER",
): string {
  const canvas = canvasSize(shape);
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${canvas.width} ${canvas.height}" data-scryer-version="1">`,
    ...elements.map(serializeElement),
    `</svg>`,
    "",
  ].join("\n");
}

const ATTRIBUTE_PATTERN = /([\w:-]+)\s*=\s*"([^"]*)"/g;

/** Attributes of a start tag, or null if anything in it is not `name="value"`. */
function parseAttributes(source: string): Map<string, string> | null {
  const attributes = new Map<string, string>();
  const rest = source.replace(
    ATTRIBUTE_PATTERN,
    (_, name: string, value: string) => {
      attributes.set(name, unescapeXml(value));
      return "";
    },
  );
  return rest.trim() === "" ? attributes : null;
}

function onlyKnown(
  attributes: Map<string, string>,
  allowed: readonly string[],
): boolean {
  return [...attributes.keys()].every((name) => allowed.includes(name));
}

function parseNumber(
  value: string | undefined,
  fallback: number,
): number | null {
  if (value === undefined) {
    return fallback;
  }
  const parsed = Number(value.trim());
  return Number.isFinite(parsed) ? parsed : null;
}

/** `#rgb` or `#rrggbb` as lowercase `#rrggbb`; anything else is unsupported. */
function parseHexColor(
  value: string | undefined,
  fallback: string,
): string | null {
  if (value === undefined) {
    return fallback;
  }
  const trimmed = value.trim().toLowerCase();
  if (/^#[0-9a-f]{6}$/.test(trimmed)) {
    return trimmed;
  }
  if (/^#[0-9a-f]{3}$/.test(trimmed)) {
    return `#${[...trimmed.slice(1)].map((digit) => digit + digit).join("")}`;
  }
  return null;
}

const GROUP_ATTRIBUTES = ["data-scryer-if", "data-scryer-unless"] as const;
const RECT_ATTRIBUTES = [
  "x",
  "y",
  "width",
  "height",
  "rx",
  "fill",
  "fill-opacity",
] as const;
const TEXT_ATTRIBUTES = [
  "x",
  "y",
  "font-family",
  "font-weight",
  "font-size",
  "fill",
  "text-anchor",
  "letter-spacing",
  "data-scryer-logos",
  "data-scryer-fit",
  "data-scryer-fit-lines",
] as const;

const BADGE_PATTERN =
  /^<g\b([^>]*)>\s*<rect\b([^>]*?)\/>\s*<text\b([^>]*)>([^<]*)<\/text>\s*<\/g>/;

function parseBadge(
  match: RegExpExecArray,
  key: string,
): OverlayElement | null {
  const [, groupSource, rectSource, textSource, textContent] = match;
  return parseBadgeParts(
    groupSource ?? "",
    rectSource ?? "",
    textSource ?? "",
    textContent ?? "",
    key,
  );
}

function parseBadgeParts(
  groupSource: string,
  rectSource: string,
  textSource: string,
  textContent: string,
  key: string,
): OverlayElement | null {
  const group = parseAttributes(groupSource ?? "");
  const rect = parseAttributes(rectSource ?? "");
  const text = parseAttributes(textSource ?? "");
  if (!group || !rect || !text) {
    return null;
  }
  if (
    !onlyKnown(group, GROUP_ATTRIBUTES) ||
    !onlyKnown(rect, RECT_ATTRIBUTES) ||
    !onlyKnown(text, TEXT_ATTRIBUTES)
  ) {
    return null;
  }
  const anchor = text.get("text-anchor") ?? "start";
  if (anchor !== "start" && anchor !== "middle" && anchor !== "end") {
    return null;
  }
  const logos = text.get("data-scryer-logos")?.trim() ?? "false";
  if (logos !== "true" && logos !== "false") {
    return null;
  }
  const x = parseNumber(rect.get("x"), 0);
  const y = parseNumber(rect.get("y"), 0);
  const width = parseNumber(rect.get("width"), Number.NaN);
  const height = parseNumber(rect.get("height"), Number.NaN);
  const radius = parseNumber(rect.get("rx"), 0);
  const backgroundOpacity = parseNumber(rect.get("fill-opacity"), 1);
  const fontSize = parseNumber(text.get("font-size"), 16);
  const letterSpacing = parseNumber(text.get("letter-spacing"), 0);
  const background = parseHexColor(rect.get("fill"), "#000000");
  const textColor = parseHexColor(text.get("fill"), "#000000");
  const values = [
    x,
    y,
    width,
    height,
    radius,
    backgroundOpacity,
    fontSize,
    letterSpacing,
  ];
  if (
    values.some((value) => value === null || Number.isNaN(value)) ||
    !background ||
    !textColor
  ) {
    return null;
  }
  const element: OverlayElement = {
    key,
    showWhen: group.get("data-scryer-if") ?? "",
    hideWhen: group.get("data-scryer-unless") ?? "",
    text: unescapeXml((textContent ?? "").trim()),
    x: x as number,
    y: y as number,
    width: width as number,
    height: height as number,
    fontSize: fontSize as number,
    radius: radius as number,
    textColor,
    background,
    backgroundOpacity: backgroundOpacity as number,
    align: anchor,
    letterSpacing: letterSpacing as number,
    fitLines: 0,
    logos: logos === "true",
    ratings: null,
  };
  const fit = text.get("data-scryer-fit");
  const fitLines = text.get("data-scryer-fit-lines");
  if (fit === undefined) {
    return fitLines === undefined ? element : null;
  }
  const lines = fitLines === undefined ? 1 : Number(fitLines.trim());
  if (!Number.isInteger(lines) || lines < 1 || lines > MAX_FIT_LINES) {
    return null;
  }
  const fitted = { ...element, fitLines: lines };
  // A box the editor did not write stays with the SVG editor.
  return fit
    .trim()
    .split(/[\s,]+/)
    .join(" ") === fitBox(fitted)
    ? fitted
    : null;
}

const STACK_PATTERN =
  /^<g\s+data-scryer-stack="(down|up|right|left)"\s+data-scryer-step="([^"]*)"\s*>([\s\S]*?)<\/g>\s*<\/g>/;
const RATING_TILE_PATTERN =
  /<g data-scryer-if="rating_([a-z_]+)">\s*<rect\b([^>]*?)\/>\s*<use\b[^>]*?\/>\s*<text\b([^>]*)>/g;

function normalizeMarkup(markup: string): string {
  return markup.replace(/\s+/g, " ").replace(/>\s+</g, "><").trim();
}

/**
 * A ratings badge, accepted only when writing it back out reproduces the
 * markup exactly: anything hand-edited stays with the SVG editor.
 */
function parseRatings(
  match: RegExpExecArray,
  key: string,
): OverlayElement | null {
  const [source, direction, stepSource, inner] = match;
  const tiles = [...(inner ?? "").matchAll(RATING_TILE_PATTERN)];
  const first = tiles[0];
  if (!first) {
    return null;
  }
  const tile = parseBadgeParts("", first[2] ?? "", first[3] ?? "", "", key);
  const step = Number(stepSource);
  if (!tile || !Number.isFinite(step)) {
    return null;
  }
  const sources: RatingSourceToken[] = [];
  for (const [, token] of tiles) {
    const known = RATING_SOURCES.find((candidate) => candidate.token === token);
    if (!known) {
      return null;
    }
    sources.push(known.token);
  }
  const stackDirection = direction as OverlayStackDirection;
  const along =
    stackDirection === "down" || stackDirection === "up"
      ? tile.height
      : tile.width;
  for (const layout of ["above", "beside"] as const) {
    const ratings: OverlayRatings = {
      sources,
      direction: stackDirection,
      gap: step - along,
      layout,
    };
    const element: OverlayElement = {
      ...tile,
      text: "",
      align: "middle",
      ratings,
    };
    if (
      normalizeMarkup(serializeRatings(element, ratings)) ===
      normalizeMarkup(source ?? "")
    ) {
      return element;
    }
  }
  return null;
}

/**
 * `text` with its XML comments removed, or null when a comment is left
 * unterminated or the removal leaves a `<!--` behind.
 */
function withoutComments(text: string): string | null {
  let kept = "";
  let from = 0;
  for (;;) {
    const open = text.indexOf("<!--", from);
    if (open < 0) {
      kept += text.slice(from);
      break;
    }
    const close = text.indexOf("-->", open + 4);
    if (close < 0) {
      return null;
    }
    kept += text.slice(from, open);
    from = close + 3;
  }
  return kept.includes("<!--") ? null : kept;
}

const ROOT_PATTERN =
  /^\s*(?:<\?xml[^>]*\?>\s*)?<svg\b([^>]*)>([\s\S]*)<\/svg>\s*$/;

/**
 * Badges in a template, or null when the template uses anything the visual
 * editor cannot represent faithfully. `makeKey` supplies each badge's key.
 */
export function parseOverlay(
  svg: string,
  makeKey: () => string,
  shape: OverlayCanvasShape = "POSTER",
): OverlayElement[] | null {
  const canvas = canvasSize(shape);
  const root = ROOT_PATTERN.exec(svg);
  if (!root) {
    return null;
  }
  const rootAttributes = parseAttributes(root[1] ?? "");
  if (
    !rootAttributes ||
    rootAttributes
      .get("viewBox")
      ?.trim()
      .split(/[\s,]+/)
      .join(" ") !== `0 0 ${canvas.width} ${canvas.height}` ||
    rootAttributes.get("data-scryer-version")?.trim() !== "1" ||
    !onlyKnown(rootAttributes, ["xmlns", "viewBox", "data-scryer-version"])
  ) {
    return null;
  }
  const uncommented = withoutComments(root[2] ?? "");
  if (uncommented === null) {
    return null;
  }
  let body = uncommented.trim();
  const elements: OverlayElement[] = [];
  while (body.length > 0) {
    const stack = STACK_PATTERN.exec(body);
    if (stack) {
      const element = parseRatings(stack, makeKey());
      if (!element) {
        return null;
      }
      elements.push(element);
      body = body.slice(stack[0].length).trim();
      continue;
    }
    const match = BADGE_PATTERN.exec(body);
    if (!match) {
      return null;
    }
    const element = parseBadge(match, makeKey());
    if (!element) {
      return null;
    }
    elements.push(element);
    body = body.slice(match[0].length).trim();
  }
  return elements;
}

/** The content rating field of each country the server keeps ratings for. */
export const CONTENT_RATING_CONDITION_FIELDS = [
  "content_rating_us",
  "content_rating_gb",
  "content_rating_ca",
  "content_rating_au",
  "content_rating_nz",
  "content_rating_de",
  "content_rating_fr",
  "content_rating_nl",
  "content_rating_es",
  "content_rating_it",
  "content_rating_br",
  "content_rating_jp",
  "content_rating_kr",
] as const;
export type ContentRatingConditionField =
  (typeof CONTENT_RATING_CONDITION_FIELDS)[number];

/** Fields a badge's Show when / Hide when can be set from the editor. */
export const CONDITION_FIELDS = [
  "resolution",
  "hdr",
  "audio_codec",
  "audio_channels",
  "edition",
  "genre",
  ...CONTENT_RATING_CONDITION_FIELDS,
  "network",
  "studio",
  "streaming_original",
  "original_language",
  "country",
  "user_tag",
  "list",
  "series_status",
  "video_codec",
  "source",
  "bit_depth",
  "frame_rate",
  "aspect_ratio",
  "lifecycle_days_left",
] as const;
export type ConditionField = (typeof CONDITION_FIELDS)[number];

/** Condition fields holding facts about the title, not its files. */
const TITLE_CONDITION_FIELDS: ReadonlySet<ConditionField> = new Set([
  "series_status",
  "genre",
  ...CONTENT_RATING_CONDITION_FIELDS,
  "network",
  "studio",
  "streaming_original",
  "original_language",
  "country",
  "user_tag",
  "list",
  "lifecycle_days_left",
]);

/** Condition fields whose values are slugs of names, as `genreToken` makes. */
export const NAME_CONDITION_FIELDS: ReadonlySet<ConditionField> = new Set([
  "genre",
  "network",
  "studio",
  "user_tag",
  "list",
]);

/** Condition fields whose values are language or country codes. */
export const CODE_CONDITION_FIELDS: ReadonlySet<ConditionField> = new Set([
  "original_language",
  "country",
]);

/** The condition fields a template of `shape` can test. An episode has no
 *  series status, genres, other title facts or deletion countdown of its
 *  own. */
export function conditionFieldsFor(
  shape: OverlayCanvasShape,
): readonly ConditionField[] {
  return shape === "EPISODE"
    ? CONDITION_FIELDS.filter((field) => !TITLE_CONDITION_FIELDS.has(field))
    : CONDITION_FIELDS;
}

/** The condition value for a language or country code: `EN` becomes `en`. */
export function codeToken(code: string): string {
  const value = code.trim().toLowerCase();
  return /^[a-z]{2,3}$/.test(value) ? value : "";
}

export function isContentRatingField(
  field: string,
): field is ContentRatingConditionField {
  return (CONTENT_RATING_CONDITION_FIELDS as readonly string[]).includes(field);
}

/** The ISO 3166-1 code of the country a content rating field belongs to. */
export function contentRatingCountry(
  field: ContentRatingConditionField,
): string {
  return field.slice(CONTENT_RATING_FIELD_PREFIX.length).toUpperCase();
}

/** The longest content rating the server keeps. */
const MAX_CONTENT_RATING_CHARS = 16;

/**
 * The condition value for a content rating. The server compares ratings as the
 * country writes them, so `PG-13` stays `PG-13`; one that holds a character
 * with a meaning in a condition cannot be written there.
 */
export function contentRatingToken(rating: string): string {
  const value = rating.trim();
  return /[;|=]/.test(value) || [...value].length > MAX_CONTENT_RATING_CHARS
    ? ""
    : value;
}

/** Bit depths a condition offers. */
export const BIT_DEPTHS = ["8", "10", "12"] as const;

/**
 * A badge's conditions in the shape the editor offers: one field, shown for
 * all of its values or a chosen few, and hidden for some. Hide wins over show,
 * exactly as `data-scryer-unless` wins over `data-scryer-if`.
 */
export type BadgeCondition = {
  /** Null: the badge has no conditions and always shows. */
  field: ConditionField | null;
  /** `"all"`: any value of the field (the field is not empty). */
  show: "all" | string[];
  hide: string[];
};

function isConditionField(value: string): value is ConditionField {
  return (CONDITION_FIELDS as readonly string[]).includes(value);
}

/** One clause, `field` or `field=a|b`; null for anything richer. */
function parseClause(
  raw: string,
): { field: ConditionField; values: string[] | null } | null {
  const clause = raw.trim();
  if (clause.includes(";") || clause.includes("!=")) {
    return null;
  }
  const [field, options] = clause.includes("=")
    ? (clause.split("=", 2) as [string, string])
    : [clause, null];
  const name = field.trim();
  if (!isConditionField(name)) {
    return null;
  }
  if (options === null) {
    return { field: name, values: null };
  }
  const values = options
    .split("|")
    .map((value) => value.trim())
    .filter(Boolean);
  return values.length > 0 ? { field: name, values } : null;
}

/**
 * The editor's view of a badge's conditions, or null when they use syntax the
 * dropdowns cannot show (several clauses, `!=`, two different fields, or a
 * label field). Those stay editable as text.
 */
export function parseBadgeCondition(
  showWhen: string,
  hideWhen: string,
): BadgeCondition | null {
  const show = showWhen.trim();
  const hide = hideWhen.trim();
  if (!show && !hide) {
    return { field: null, show: "all", hide: [] };
  }
  // "Always show, but hide for X" has no dropdown form: "All" means the field
  // has a value, which would quietly hide the badge when it is empty.
  if (!show) {
    return null;
  }
  const showClause = show ? parseClause(show) : null;
  const hideClause = hide ? parseClause(hide) : null;
  if ((show && !showClause) || (hide && !hideClause)) {
    return null;
  }
  if (hideClause && hideClause.values === null) {
    return null;
  }
  const field = showClause?.field ?? hideClause?.field ?? null;
  if (showClause && hideClause && showClause.field !== hideClause.field) {
    return null;
  }
  return {
    field,
    show: showClause?.values ?? "all",
    hide: hideClause?.values ?? [],
  };
}

/**
 * The fields a Show when narrows to chosen values, one entry per clause, to
 * name them on the badge. Clauses that only ask for a value, exclude one, or
 * test a field the editor has no name for are left out.
 */
export function narrowedConditions(
  showWhen: string,
): { field: ConditionField; values: string[] }[] {
  return showWhen.split(";").flatMap((raw) => {
    const clause = parseClause(raw);
    return clause?.values
      ? [{ field: clause.field, values: clause.values }]
      : [];
  });
}

/** The `showWhen` / `hideWhen` strings for a condition chosen in the editor. */
export function formatBadgeCondition(condition: BadgeCondition): {
  showWhen: string;
  hideWhen: string;
} {
  if (condition.field === null) {
    return { showWhen: "", hideWhen: "" };
  }
  const showWhen =
    condition.show === "all" || condition.show.length === 0
      ? condition.field
      : `${condition.field}=${condition.show.join("|")}`;
  const hideWhen =
    condition.hide.length > 0
      ? `${condition.field}=${condition.hide.join("|")}`
      : "";
  return { showWhen, hideWhen };
}

/**
 * The condition value for an edition name, matching the server's
 * `edition_token`: `Director's Cut` becomes `directors_cut`.
 */
export function editionToken(edition: string): string {
  let out = "";
  let pendingSeparator = false;
  for (const ch of edition.trim()) {
    if (/^[A-Za-z0-9]$/.test(ch)) {
      if (pendingSeparator && out.length > 0) {
        out += "_";
      }
      pendingSeparator = false;
      out += ch.toLowerCase();
    } else if (ch === "'" || ch === "’") {
      continue;
    } else {
      pendingSeparator = true;
    }
  }
  return out;
}

/**
 * The condition value for a genre name, matching the server's
 * `genre_token`: `Science Fiction` becomes `science-fiction`.
 */
export function genreToken(genre: string): string {
  let out = "";
  let pendingSeparator = false;
  for (const ch of genre.trim()) {
    if (/^[A-Za-z0-9]$/.test(ch)) {
      if (pendingSeparator && out.length > 0) {
        out += "-";
      }
      pendingSeparator = false;
      out += ch.toLowerCase();
    } else if (ch === "'" || ch === "’") {
      continue;
    } else {
      pendingSeparator = true;
    }
  }
  return out;
}
