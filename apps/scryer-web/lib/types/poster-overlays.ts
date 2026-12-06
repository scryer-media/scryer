export type PosterOverlaySettings = {
  reconcileIntervalSeconds: number;
  /** Titles a lifecycle rule is about to delete show a "leaving in N days" badge. */
  showDeletionDates: boolean;
  /** The custom template drawn as that badge; `null` draws `countdownStyle`. */
  countdownTemplateId: string | null;
  /** The built-in countdown drawn when no custom template is chosen. */
  countdownStyle: PosterCountdownStyle;
};

/** The built-in "leaving in N days" countdowns, as the server names them. */
export type PosterCountdownStyle =
  "CORNER_RIBBON" | "CORNER_RIBBON_LEFT" | "FLAG" | "BOOKMARK" | "BADGE";

/** What draws the countdown: a custom template, or a built-in style. */
export type PosterCountdownChoice =
  { templateId: string } | { style: PosterCountdownStyle };

/** A built-in countdown style and its SVG. */
export type PosterCountdownStyleOption = {
  style: PosterCountdownStyle;
  svg: string;
};

/** A media-server connection posters can be pushed to, with its switch and totals. */
export type PosterPushTarget = {
  connectionId: string;
  displayName: string;
  provider: "PLEX" | "JELLYFIN" | "EMBY";
  /** A Jellyfin connection detected as Silo. */
  silo: boolean;
  enabled: boolean;
  /** Scryer can push to it now. */
  available: boolean;
  pushed: number;
  changed: number;
  failed: number;
  /** Countdown badges on season posters and episode title cards. */
  itemBadges: PosterItemBadgeCounts[];
};

/** Countdown badge totals of one kind on one connection. */
export type PosterItemBadgeCounts = {
  kind: "SEASON" | "EPISODE";
  badged: number;
  unsupported: number;
  skipped: number;
  changed: number;
  failed: number;
};

export type PosterOverlayLibrary = {
  libraryId: string;
  libraryName: string;
  facet: string;
  enabled: boolean;
  /** Whether episode images in this library get overlays. */
  episodesEnabled: boolean;
  /** Whether the library can take episode overlays (series and anime). */
  episodesOffered: boolean;
  /** Null when the library uses the built-in template. */
  templateId: string | null;
  /** The episode template; null when the library uses the built-in one. */
  episodeTemplateId: string | null;
};

/** Items and the disk space they are estimated to take. */
export type PosterOverlayDiskUsage = {
  items: number;
  bytes: number;
};

/** Estimated disk space for one library's poster and episode overlays. */
export type PosterOverlayDiskEstimate = {
  posters?: PosterOverlayDiskUsage;
  /** Null when the library takes no episode overlays. */
  episodes?: PosterOverlayDiskUsage | null;
};

/** Episode stills that failed to fetch in one library. */
export type PosterOverlayEpisodeMasterFailures = {
  libraryId: string;
  failed: number;
  /** The reason code most failures carry; null when none failed. */
  topFailureReason: string | null;
};

/** Episode still counts in one library, read on the operator's request. */
export type PosterOverlayEpisodeMasterCounts = {
  libraryId: string;
  /** Episodes with a file. */
  withFile: number;
  /** Of those, episodes whose still is kept. */
  ready: number;
  /** Of those, episodes with a still not fetched yet. */
  pending: number;
};

/** Which of a library's overlay switches is being turned on. */
export type PosterOverlaySwitch = "posters" | "episodes";

/** What a template is drawn on: a portrait poster or a landscape episode image. */
export type PosterOverlayTemplateShape = "POSTER" | "EPISODE";

/** A custom template as the template list shows it; its SVG is read on edit. */
export type PosterOverlayTemplate = {
  id: string;
  name: string;
  /** Fixed when the template is created. */
  shape: PosterOverlayTemplateShape;
};

export type PosterOverlayCounts = {
  enabledTitles: number;
  rendered: number;
  failed: number;
  noArtwork: number;
};

/** A library-wide pass, such as a requested rebuild. */
export type PosterOverlayPass = {
  queued: boolean;
  running: boolean;
  total: number;
  processed: number;
  rendered: number;
  failed: number;
};

export type PosterOverlayOverview = {
  settings: PosterOverlaySettings;
  libraries: PosterOverlayLibrary[];
  templates: PosterOverlayTemplate[];
  counts: PosterOverlayCounts;
  pass: PosterOverlayPass;
  builtinTemplate: string;
  /** The built-in episode template. */
  builtinEpisodeTemplate: string;
  /** Every built-in countdown style, the default first, with its SVG. */
  countdownStyles: PosterCountdownStyleOption[];
  templateSpecVersion: number;
  templateFields: string[];
  sampleOptions: PosterOverlaySampleOptions;
};

/** One value of a badge field: the token conditions match, and its label. */
export type PosterOverlaySampleOption = {
  token: string;
  label: string;
};

export type PosterOverlaySampleOptions = {
  resolutions: PosterOverlaySampleOption[];
  hdr: PosterOverlaySampleOption[];
  audio: PosterOverlaySampleOption[];
  audioChannels: string[];
  seriesStatus: PosterOverlaySampleOption[];
  videoCodec: PosterOverlaySampleOption[];
  source: PosterOverlaySampleOption[];
};

/** Values the template preview shows. Empty strings leave a field unset. */
export type PosterOverlaySample = {
  resolution: string;
  hdr: string;
  audio: string;
  audioChannels: string;
  edition: string;
  seriesStatus: string;
  videoCodec: string;
  source: string;
  /** Days until a lifecycle rule deletes the title, as digits; empty for none. */
  lifecycleDaysLeft: string;
};

/** The kind of library the preview poster comes from. */
export type PosterOverlayPreviewFacet = "movie" | "series" | "anime";

export type PosterOverlayPreviewState = {
  /** `data:` URL of the last rendered preview. */
  image: string | null;
  /** The title poster to show under `image`, which is then the template
   *  alone on a transparent background. */
  backgroundUrl: string | null;
  /** True when drawn on a poster from the library. */
  libraryPoster: boolean;
  /** The library title the preview is drawn on. */
  posterTitleName: string | null;
  error: string | null;
  loading: boolean;
};

export type PosterOverlayTemplateDraft = {
  /** Empty for a new template. */
  id: string;
  name: string;
  svg: string;
  /** `POSTER` when unset. */
  shape?: PosterOverlayTemplateShape;
  /** What "start again" restores; the built-in poster template when unset. */
  startSvg?: string;
};

export type PosterOverlayTemplateValidation = {
  valid: boolean;
  error: string | null;
};
