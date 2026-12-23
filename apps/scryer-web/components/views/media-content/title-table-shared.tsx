import { useTranslate } from "@/lib/context/translate-context";
import * as React from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Link } from "react-router";
import { Eye, EyeOff } from "lucide-react";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { Progress } from "@/components/ui/progress";
import { TableBody, TableCell, TableRow } from "@/components/ui/table";
import type { ViewId, Translate } from "@/components/root/types";
import type { TitleRecord } from "@/lib/types";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDate } from "@/lib/utils/date-format";
import {
  type EpisodeProgressCounts,
  episodeProgressCounts,
  episodeProgressPercent,
  episodeProgressText,
} from "@/lib/utils/episode-progress";
import {
  compactRatingNumber,
  externalRatingLabelForAliases,
} from "@/lib/utils/title-ratings";
import { cn } from "@/lib/utils";
import type { BoxedActionButtonTone } from "@/lib/utils/action-button-styles";
import { LoadingMark } from "@/components/common/loading-mark";

export type TitleTableSortKey =
  | "name"
  | "library"
  | "monitored"
  | "quality"
  | "profile"
  | "episodes"
  | "status"
  | "size"
  | "added"
  | "year"
  | "runtime"
  | "root"
  | "popularity"
  | "resolution"
  | "hdr"
  | "audioCodec"
  | "ratingScryer"
  | "ratingImdb"
  | "ratingRottenTomatoes"
  | "ratingPopcornmeter"
  | "ratingMetacritic"
  | "ratingMetacriticUser"
  | "ratingLetterboxd"
  | "ratingTmdb"
  | "ratingTrakt"
  | "ratingMyanimelist"
  | "ratingAnilist"
  | "ratingAnidb"
  | "ratingMdblist";

export type TitleTableColumnKey =
  | "library"
  | "monitored"
  | "quality"
  | "profile"
  | "episodes"
  | "size"
  | "added"
  | "year"
  | "runtime"
  | "status"
  | "root"
  | "popularity"
  | "resolution"
  | "hdr"
  | "audioCodec"
  | "ratingScryer"
  | "ratingImdb"
  | "ratingRottenTomatoes"
  | "ratingPopcornmeter"
  | "ratingMetacritic"
  | "ratingMetacriticUser"
  | "ratingLetterboxd"
  | "ratingTmdb"
  | "ratingTrakt"
  | "ratingMyanimelist"
  | "ratingAnilist"
  | "ratingAnidb"
  | "ratingMdblist"
  | "actions";

export type TitleTableVisibleColumns = Record<TitleTableColumnKey, boolean>;

export const DEFAULT_TITLE_TABLE_VISIBLE_COLUMNS: TitleTableVisibleColumns = {
  library: true,
  monitored: true,
  quality: true,
  profile: false,
  episodes: true,
  size: true,
  added: false,
  year: false,
  runtime: false,
  status: false,
  root: false,
  popularity: false,
  resolution: false,
  hdr: false,
  audioCodec: false,
  ratingScryer: false,
  ratingImdb: false,
  ratingRottenTomatoes: false,
  ratingPopcornmeter: false,
  ratingMetacritic: false,
  ratingMetacriticUser: false,
  ratingLetterboxd: false,
  ratingTmdb: false,
  ratingTrakt: false,
  ratingMyanimelist: false,
  ratingAnilist: false,
  ratingAnidb: false,
  ratingMdblist: false,
  actions: true,
};

export const TITLE_TABLE_COLUMN_KEYS: readonly TitleTableColumnKey[] = [
  "library",
  "monitored",
  "quality",
  "profile",
  "episodes",
  "size",
  "added",
  "year",
  "runtime",
  "status",
  "root",
  "popularity",
  "resolution",
  "hdr",
  "audioCodec",
  "ratingScryer",
  "ratingImdb",
  "ratingRottenTomatoes",
  "ratingPopcornmeter",
  "ratingMetacritic",
  "ratingMetacriticUser",
  "ratingLetterboxd",
  "ratingTmdb",
  "ratingTrakt",
  "ratingMyanimelist",
  "ratingAnilist",
  "ratingAnidb",
  "ratingMdblist",
  "actions",
];

export function isTitleTableSortKey(key: string): key is TitleTableSortKey {
  return (
    key === "name" ||
    (key !== "actions" &&
      (TITLE_TABLE_COLUMN_KEYS as readonly string[]).includes(key))
  );
}

export const MOVIE_TITLE_TABLE_ONLY_COLUMNS = new Set<TitleTableColumnKey>([
  "quality",
  "year",
  "resolution",
  "hdr",
  "audioCodec",
  "popularity",
]);

export const SERIES_TITLE_TABLE_ONLY_COLUMNS = new Set<TitleTableColumnKey>([
  "status",
]);

export const ANIME_TITLE_TABLE_RATING_COLUMNS: readonly TitleTableColumnKey[] =
  [
    "ratingImdb",
    "ratingTmdb",
    "ratingTrakt",
    "ratingMyanimelist",
    "ratingAnilist",
    "ratingAnidb",
    "ratingMdblist",
  ];

export const MOVIE_TITLE_TABLE_RATING_COLUMNS: readonly TitleTableColumnKey[] =
  [
    "ratingImdb",
    "ratingRottenTomatoes",
    "ratingPopcornmeter",
    "ratingMetacritic",
    "ratingMetacriticUser",
    "ratingLetterboxd",
    "ratingTmdb",
    "ratingTrakt",
    "ratingMdblist",
  ];

export const SHARED_TITLE_TABLE_RATING_COLUMNS: readonly TitleTableColumnKey[] =
  MOVIE_TITLE_TABLE_RATING_COLUMNS.filter((key) => key !== "ratingLetterboxd");

export function titleTableSupportedRatingColumnsForView(
  view: ViewId,
): readonly TitleTableColumnKey[] {
  if (view === "anime") {
    return ANIME_TITLE_TABLE_RATING_COLUMNS;
  }
  return view === "movies"
    ? MOVIE_TITLE_TABLE_RATING_COLUMNS
    : SHARED_TITLE_TABLE_RATING_COLUMNS;
}

/** A phone has no room for columns: the chosen ones follow each name instead. */
export const NO_TITLE_TABLE_COLUMNS = Object.fromEntries(
  TITLE_TABLE_COLUMN_KEYS.map((key) => [key, false]),
) as TitleTableVisibleColumns;

/**
 * Movies show the quality of their file up front and the profile on request;
 * a series or anime title spans many files, so it shows its profile instead.
 */
export function defaultTitleTableVisibleColumnsForView(
  view: string,
): TitleTableVisibleColumns {
  return {
    ...DEFAULT_TITLE_TABLE_VISIBLE_COLUMNS,
    profile: view !== "movies",
  };
}

export function isTitleTableColumnSupportedForView(
  key: TitleTableColumnKey,
  view: ViewId,
): boolean {
  if (isTitleTableRatingColumn(key)) {
    return titleTableSupportedRatingColumnsForView(view).includes(key);
  }
  if (view !== "movies" && MOVIE_TITLE_TABLE_ONLY_COLUMNS.has(key)) {
    return false;
  }
  if (view === "movies" && SERIES_TITLE_TABLE_ONLY_COLUMNS.has(key)) {
    return false;
  }
  if (key === "episodes" && view === "movies") {
    return false;
  }
  return true;
}

export const TITLE_TABLE_HEADER_ROW_CLASS =
  "sticky top-0 z-10 h-11 border-b border-[var(--scry-border)] bg-[var(--scry-surfD)]";

export const TITLE_TABLE_HEADER_CELL_CLASS =
  "text-[11px] font-bold uppercase tracking-[0.05em] text-[var(--scry-faint2)]";

export const TITLE_TABLE_ROW_CLASS =
  "border-b border-[var(--scry-line2)] transition-colors hover:bg-[var(--scry-rowHover)]";

export const TITLE_TABLE_ACTION_BUTTON_CLASS = "h-9 w-9 rounded-[8px]";

export const COMPACT_TITLE_TABLE_ACTION_BUTTON_CLASS = "size-7 rounded-[7px]";

export const TITLE_TABLE_INTERACTIVE_PANEL_ESTIMATED_HEIGHT = 448;

export const TITLE_TABLE_INTERACTIVE_PANEL_BODY_CLASS =
  "max-h-[min(28rem,calc(100dvh-14rem))] overflow-y-auto overscroll-contain px-4 py-3";

export type TitleTableSortDirection = "asc" | "desc";

type TitleTableVirtualizer = {
  getTotalSize: () => number;
  measure: () => void;
  scrollOffset?: number | null;
  scrollToOffset: (offset: number) => void;
};

export function useTitleTableVirtualizerRebuild<TElement extends HTMLElement>({
  itemCount,
  loading,
  rebuildKey,
  scrollRef,
  titleVirtualizer,
}: {
  itemCount: number;
  loading: boolean;
  rebuildKey?: React.Key;
  scrollRef: React.RefObject<TElement | null>;
  titleVirtualizer: TitleTableVirtualizer;
}) {
  const getMaxScrollTop = React.useCallback(
    (element: HTMLElement) => {
      const totalSize = titleVirtualizer.getTotalSize();
      if (totalSize <= 0 || element.clientHeight <= 0) {
        return Math.max(0, element.scrollHeight - element.clientHeight);
      }

      return Math.max(totalSize - element.clientHeight, 0);
    },
    [titleVirtualizer],
  );

  React.useLayoutEffect(() => {
    if (typeof window === "undefined") {
      return;
    }

    let secondFrameId: number | undefined;
    const rebuildVirtualTable = () => {
      titleVirtualizer.measure();

      const element = scrollRef.current;
      if (!element) {
        return;
      }

      const maxScrollTop = getMaxScrollTop(element);
      const virtualOffset = titleVirtualizer.scrollOffset;
      const currentOffset =
        typeof virtualOffset === "number" ? virtualOffset : element.scrollTop;
      if (currentOffset > maxScrollTop || element.scrollTop > maxScrollTop) {
        const scrollTopBefore = element.scrollTop;
        titleVirtualizer.scrollToOffset(maxScrollTop);
        // The virtualizer only reads its offset back on a scroll event. When
        // the element already sits at the clamped position, as a restored
        // offset past the end of a table that no longer scrolls does, none
        // follows, and the virtualizer keeps rendering the rows for its stale
        // offset below an empty spacer.
        if (element.scrollTop === scrollTopBefore) {
          element.dispatchEvent(new Event("scroll"));
        }
      }
    };
    rebuildVirtualTable();
    const firstFrameId = window.requestAnimationFrame(() => {
      rebuildVirtualTable();
      secondFrameId = window.requestAnimationFrame(rebuildVirtualTable);
    });
    const timeoutId = window.setTimeout(rebuildVirtualTable, 80);
    const resizeObserver =
      typeof ResizeObserver !== "undefined"
        ? new ResizeObserver(rebuildVirtualTable)
        : null;

    const element = scrollRef.current;
    if (element) {
      resizeObserver?.observe(element);
    }

    return () => {
      window.cancelAnimationFrame(firstFrameId);
      if (secondFrameId !== undefined) {
        window.cancelAnimationFrame(secondFrameId);
      }
      window.clearTimeout(timeoutId);
      resizeObserver?.disconnect();
    };
  }, [
    getMaxScrollTop,
    itemCount,
    loading,
    rebuildKey,
    scrollRef,
    titleVirtualizer,
  ]);

  return getMaxScrollTop;
}

export type VirtualizedTitleTableBodyHandle = {
  getMaxScrollTop: (element: HTMLElement) => number;
  scrollToOffset: (offset: number) => void;
};

type VirtualizedTitleTableBodyProps = {
  titles: readonly TitleRecord[];
  scrollRef: React.RefObject<HTMLDivElement | null>;
  initialScrollOffset: number;
  estimateSize: (index: number) => number;
  overscan: number;
  rebuildKey?: React.Key;
  selectedTitleId?: string | null;
  selectedTitleScrollKey?: string | null;
  catalogPagingEnabled?: boolean;
  catalogHasMoreTitles?: boolean;
  catalogLoadingMoreTitles?: boolean;
  onCatalogEndReached?: () => Promise<void> | void;
  columnCount: number;
  renderRow: (title: TitleRecord) => React.ReactNode;
  emptyContent: React.ReactNode;
};

const VirtualizedTitleTableRow = React.memo(function VirtualizedTitleTableRow({
  title,
  renderRow,
}: {
  title: TitleRecord;
  renderRow: (title: TitleRecord) => React.ReactNode;
}) {
  return <>{renderRow(title)}</>;
});

/**
 * Owns TanStack Virtual's mutable scroll state. Its parent remains eligible for
 * React Compiler, while retained rows can bail out as this controller updates
 * its rendered range during a scroll.
 */
export const VirtualizedTitleTableBody = React.forwardRef<
  VirtualizedTitleTableBodyHandle,
  VirtualizedTitleTableBodyProps
>(function VirtualizedTitleTableBody(
  {
    titles,
    scrollRef,
    initialScrollOffset,
    estimateSize,
    overscan,
    rebuildKey,
    selectedTitleId,
    selectedTitleScrollKey,
    catalogPagingEnabled = true,
    catalogHasMoreTitles,
    catalogLoadingMoreTitles,
    onCatalogEndReached,
    columnCount,
    renderRow,
    emptyContent,
  },
  ref,
) {
  const titleVirtualizer = useVirtualizer({
    count: titles.length,
    getScrollElement: () => scrollRef.current,
    getItemKey: (index) => titles[index]?.id ?? index,
    estimateSize,
    initialOffset: initialScrollOffset,
    overscan,
    useFlushSync: false,
  });
  const getMaxScrollTop = useTitleTableVirtualizerRebuild({
    itemCount: titles.length,
    loading: false,
    rebuildKey,
    scrollRef,
    titleVirtualizer,
  });

  React.useImperativeHandle(
    ref,
    () => ({
      getMaxScrollTop,
      scrollToOffset: (offset) => titleVirtualizer.scrollToOffset(offset),
    }),
    [getMaxScrollTop, titleVirtualizer],
  );

  const autoScrolledSelectedTitleKeyRef = React.useRef<string | null>(null);
  React.useEffect(() => {
    if (!selectedTitleId || !selectedTitleScrollKey) {
      autoScrolledSelectedTitleKeyRef.current = null;
      return;
    }
    if (
      autoScrolledSelectedTitleKeyRef.current === selectedTitleScrollKey ||
      titles.length === 0
    ) {
      return;
    }

    const selectedIndex = titles.findIndex(
      (title) => title.id === selectedTitleId,
    );
    if (selectedIndex < 0) {
      return;
    }

    autoScrolledSelectedTitleKeyRef.current = selectedTitleScrollKey;
    const frameId = window.requestAnimationFrame(() => {
      titleVirtualizer.scrollToIndex(selectedIndex, { align: "center" });
    });
    return () => window.cancelAnimationFrame(frameId);
  }, [selectedTitleId, selectedTitleScrollKey, titleVirtualizer, titles]);

  React.useEffect(() => {
    const element = scrollRef.current;
    if (
      !element ||
      !catalogPagingEnabled ||
      !catalogHasMoreTitles ||
      catalogLoadingMoreTitles ||
      !onCatalogEndReached
    ) {
      return;
    }

    const maybeLoadNextPage = () => {
      if (element.clientHeight <= 0) {
        return;
      }
      const remaining =
        element.scrollHeight - (element.scrollTop + element.clientHeight);
      if (remaining <= 1200) {
        void onCatalogEndReached();
      }
    };

    element.addEventListener("scroll", maybeLoadNextPage, { passive: true });
    return () => element.removeEventListener("scroll", maybeLoadNextPage);
  }, [
    catalogHasMoreTitles,
    catalogLoadingMoreTitles,
    catalogPagingEnabled,
    onCatalogEndReached,
    scrollRef,
    titles.length,
  ]);

  if (titles.length === 0) {
    return <TableBody>{emptyContent}</TableBody>;
  }

  const virtualItems = titleVirtualizer.getVirtualItems();
  const totalVirtualSize = titleVirtualizer.getTotalSize();
  const firstVirtualItem = virtualItems[0];
  const lastVirtualItem = virtualItems[virtualItems.length - 1];
  const topSpacerHeight = firstVirtualItem?.start ?? 0;
  const bottomSpacerHeight = lastVirtualItem
    ? Math.max(totalVirtualSize - lastVirtualItem.end, 0)
    : 0;

  return (
    <TableBody className="[&_tr:last-child]:border-0">
      {topSpacerHeight > 0 ? (
        <tr aria-hidden>
          <td
            colSpan={columnCount}
            style={{ height: topSpacerHeight, padding: 0 }}
          />
        </tr>
      ) : null}
      {virtualItems.map((virtualRow) => {
        const title = titles[virtualRow.index];
        return title ? (
          <VirtualizedTitleTableRow
            key={virtualRow.key}
            title={title}
            renderRow={renderRow}
          />
        ) : null;
      })}
      {bottomSpacerHeight > 0 ? (
        <tr aria-hidden>
          <td
            colSpan={columnCount}
            style={{ height: bottomSpacerHeight, padding: 0 }}
          />
        </tr>
      ) : null}
    </TableBody>
  );
});

export function resolveOverviewTargetView(view: string): ViewId {
  if (view === "movies") {
    return "movies";
  }
  if (view === "anime") {
    return "anime";
  }
  return "series";
}

export function formatProfileLabel(
  value: string | null | undefined,
): string | null {
  const trimmed = value?.trim();
  if (!trimmed) {
    return null;
  }
  if (trimmed.toLowerCase() === "4k") {
    return "4K";
  }
  if (/^\d{3,4}p$/i.test(trimmed)) {
    return trimmed.toUpperCase();
  }
  return trimmed;
}

export function bytesToReadable(raw: number | null | undefined) {
  if (!raw || raw <= 0) {
    return "—";
  }
  return formatByteCount(raw, { fractionDigits: 2, maxUnit: "GiB" });
}

export function formatRuntimeMinutes(
  minutes: number | null | undefined,
): string {
  if (!minutes || minutes <= 0) {
    return "—";
  }
  const hours = Math.floor(minutes / 60);
  const remainingMinutes = minutes % 60;
  if (hours <= 0) {
    return `${remainingMinutes}m`;
  }
  if (remainingMinutes <= 0) {
    return `${hours}h`;
  }
  return `${hours}h ${remainingMinutes}m`;
}

export function formatCatalogPopularity(value: number | null | undefined) {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    return "—";
  }
  if (Math.abs(value) >= 100) {
    return Math.round(value).toString();
  }
  return compactRatingNumber(value);
}

export function formatResolutionLabel(value: string | null | undefined) {
  const trimmed = value?.trim();
  if (!trimmed) {
    return "—";
  }
  const normalized = trimmed.toLowerCase();
  if (normalized === "4k" || normalized === "uhd") {
    return "2160p";
  }
  if (/^\d{3,4}p$/.test(normalized)) {
    return normalized;
  }
  return trimmed.toUpperCase();
}

export function formatHdrLabel(value: string | null | undefined) {
  const trimmed = value?.trim();
  if (!trimmed) {
    return "—";
  }
  const normalized = trimmed.toLowerCase().replace(/[\s_.-]+/g, "");
  if (normalized === "sdr") {
    return "SDR";
  }
  if (normalized.includes("dolbyvision") || normalized === "dv") {
    return "Dolby Vision";
  }
  if (normalized.includes("hdr10plus") || normalized.includes("hdr10+")) {
    return "HDR10+";
  }
  if (normalized.includes("hdr10")) {
    return "HDR10";
  }
  if (normalized.includes("hdr")) {
    return "HDR";
  }
  return trimmed;
}

export function formatAudioCodecLabel(value: string | null | undefined) {
  const trimmed = value?.trim();
  if (!trimmed) {
    return "—";
  }
  const normalized = trimmed.toLowerCase().replace(/[\s_.-]+/g, "");
  switch (normalized) {
    case "truehd":
      return "TrueHD";
    case "dtshdma":
    case "dtshdmasteraudio":
      return "DTS-HD MA";
    case "dtshd":
      return "DTS-HD";
    case "dtsx":
      return "DTS:X";
    case "eac3":
    case "eac3joc":
    case "ddplus":
      return "E-AC-3";
    case "ac3":
      return "AC-3";
    case "aac":
      return "AAC";
    case "flac":
      return "FLAC";
    case "opus":
      return "Opus";
    case "mp3":
      return "MP3";
    case "pcm":
      return "PCM";
    default:
      return trimmed;
  }
}

type RatingColumnDefinition = {
  label: string;
  aliases: readonly string[];
};

const RATING_COLUMN_DEFINITIONS: Partial<
  Record<TitleTableColumnKey, RatingColumnDefinition>
> = {
  ratingImdb: { label: "IMDb", aliases: ["imdb"] },
  ratingRottenTomatoes: {
    label: "Rotten Tomatoes",
    aliases: ["rottentomatoes", "tomatoes"],
  },
  ratingPopcornmeter: {
    label: "Popcornmeter",
    aliases: ["popcornmeter", "popcorn", "audience"],
  },
  ratingMetacritic: { label: "Metacritic", aliases: ["metacritic"] },
  ratingMetacriticUser: {
    label: "Metacritic User",
    aliases: ["metacriticuser", "mcuser"],
  },
  ratingLetterboxd: { label: "Letterboxd", aliases: ["letterboxd"] },
  ratingTmdb: { label: "TMDB", aliases: ["tmdb"] },
  ratingTrakt: { label: "Trakt", aliases: ["trakt"] },
  ratingMyanimelist: {
    label: "MyAnimeList",
    aliases: ["myanimelist", "mal", "myanimelistnet"],
  },
  ratingAnilist: { label: "AniList", aliases: ["anilist"] },
  ratingAnidb: { label: "AniDB", aliases: ["anidb"] },
  ratingMdblist: { label: "MDBList", aliases: ["mdblist"] },
};

export function isTitleTableRatingColumn(key: TitleTableColumnKey): boolean {
  return key.startsWith("rating");
}

export function titleTableRatingColumnWidthRem(
  key: TitleTableColumnKey,
): number {
  switch (key) {
    case "ratingRottenTomatoes":
      return 11.5;
    case "ratingPopcornmeter":
      return 10.75;
    case "ratingMetacritic":
      return 9.25;
    case "ratingMetacriticUser":
      return 12.25;
    case "ratingLetterboxd":
      return 9.25;
    case "ratingMyanimelist":
      return 10;
    case "ratingAnilist":
    case "ratingMdblist":
      return 7.25;
    case "ratingImdb":
    case "ratingTmdb":
    case "ratingTrakt":
    case "ratingAnidb":
    case "ratingScryer":
    default:
      return 6.25;
  }
}

export function titleTableRatingColumnLabel(
  key: TitleTableColumnKey,
  t: Translate,
): string {
  if (key === "ratingScryer") {
    return t("title.table.ratingScryer");
  }
  return RATING_COLUMN_DEFINITIONS[key]?.label ?? key;
}

export function titleTableRatingColumnValue(
  item: TitleRecord,
  key: TitleTableColumnKey,
): string {
  const ratings = item.ratings;
  if (!ratings) {
    return "—";
  }
  if (key === "ratingScryer") {
    return typeof ratings.rating === "number" && Number.isFinite(ratings.rating)
      ? compactRatingNumber(ratings.rating)
      : "—";
  }
  const definition = RATING_COLUMN_DEFINITIONS[key];
  if (!definition) {
    return "—";
  }
  return (
    externalRatingLabelForAliases(
      ratings.externalRatings,
      definition.aliases,
    ) ?? "—"
  );
}

export type EpisodeProgressPresentation = {
  text: string;
  percent: number;
  indicatorClassName: string;
  assistiveText: string;
};

function episodeProgressIndicatorClass(
  percent: number,
  completeClassName: string,
) {
  // Below complete, a monitored episode that has aired is missing.
  return percent >= 100 ? completeClassName : "bg-[var(--scry-danger-solid)]";
}

function episodeProgressPresentation(
  counts: EpisodeProgressCounts,
  completeClassName: string,
  t: Translate,
): EpisodeProgressPresentation {
  const text = episodeProgressText(counts);
  const percent = episodeProgressPercent(counts);
  const assistiveText =
    counts.total == null
      ? t("title.table.episodeProgressTooltip", {
          owned: counts.onDisk,
          total: counts.expected,
        })
      : t("title.table.episodeProgressExpectedTooltip", {
          onDisk: counts.onDisk,
          expected: counts.expected,
          total: counts.total,
        });
  return {
    text,
    percent,
    indicatorClassName: episodeProgressIndicatorClass(
      percent,
      completeClassName,
    ),
    assistiveText,
  };
}

export function getEpisodeProgressPresentation(
  item: TitleRecord,
  t: Translate,
): EpisodeProgressPresentation | null {
  const counts = episodeProgressCounts(item);
  if (!counts) {
    return null;
  }
  const completeClassName =
    item.contentStatus?.trim().toLowerCase() === "ended"
      ? "bg-[var(--scry-success-solid)]"
      : "bg-[var(--scry-info-solid)]";
  return episodeProgressPresentation(counts, completeClassName, t);
}

export function getCollectionEpisodeProgressPresentation(
  counts: EpisodeProgressCounts,
  t: Translate,
): EpisodeProgressPresentation {
  // A season is complete only when every one of its episodes is on disk; one
  // with unaired or unmonitored episodes left is caught up, and one with
  // nothing expected is empty.
  const progress = episodeProgressPresentation(
    counts,
    counts.total === null || counts.onDisk >= counts.total
      ? "bg-[var(--scry-success-solid)]"
      : "bg-[var(--scry-info-solid)]",
    t,
  );
  return counts.expected === 0 ? { ...progress, percent: 0 } : progress;
}

export function EpisodeProgressBar({
  progress,
  compact = false,
  className,
}: {
  progress: EpisodeProgressPresentation | null;
  compact?: boolean;
  className?: string;
}) {
  if (!progress) {
    return <span className="tabular-nums text-muted-foreground">—</span>;
  }

  return (
    <div
      data-ui="episode-progress"
      className={cn(
        "relative mx-auto w-full",
        compact ? "max-w-[8rem]" : "max-w-[10rem]",
        className,
      )}
    >
      <Progress
        value={progress.percent}
        className={cn(
          "border border-border/60 bg-muted/90 shadow-none dark:shadow-sm",
          compact ? "h-5 rounded-md" : "h-7 rounded-md",
        )}
        indicatorClassName={progress.indicatorClassName}
        aria-label={progress.assistiveText}
        aria-valuetext={progress.assistiveText}
        title={progress.assistiveText}
      />
      <span
        aria-hidden="true"
        className={cn(
          "pointer-events-none absolute inset-0 flex items-center justify-center tabular-nums font-semibold text-foreground dark:text-white dark:[text-shadow:0_1px_1px_rgba(0,0,0,0.55)]",
          compact ? "text-[11px]" : "text-sm",
        )}
        style={{
          clipPath: `inset(0 0 0 ${Math.min(100, Math.max(0, progress.percent))}%)`,
        }}
      >
        {progress.text}
      </span>
      <span
        aria-hidden="true"
        className={cn(
          "pointer-events-none absolute inset-0 flex items-center justify-center tabular-nums font-semibold text-white dark:[text-shadow:0_1px_1px_rgba(0,0,0,0.55)]",
          compact ? "text-[11px]" : "text-sm",
        )}
        style={{
          clipPath: `inset(0 ${100 - Math.min(100, Math.max(0, progress.percent))}% 0 0)`,
        }}
      >
        {progress.text}
      </span>
    </div>
  );
}

export function TitleEpisodeProgressBar({
  item,
  t,
  compact = false,
  className,
}: {
  item: TitleRecord;
  t: Translate;
  compact?: boolean;
  className?: string;
}) {
  const progress = getEpisodeProgressPresentation(item, t);
  return (
    <EpisodeProgressBar
      progress={progress}
      compact={compact}
      className={className}
    />
  );
}

export function resolveDisplayedQualityLabel(
  item: TitleRecord,
  unknownLabel: string,
) {
  return item.currentQualityTier ?? item.qualityTier ?? unknownLabel;
}

/** The Quality column: the tier of the title's own media file, nothing else. */
export function resolveMediaQualityColumnLabel(
  item: TitleRecord,
  unknownLabel: string,
) {
  return item.currentQualityTier ?? unknownLabel;
}

/** The Profile column: the title's effective quality profile name. */
export function resolveQualityProfileColumnLabel(
  item: TitleRecord,
  unknownLabel: string,
) {
  return item.qualityTier ?? unknownLabel;
}

export function defaultSortDirectionForTitleKey(
  key: TitleTableSortKey,
): TitleTableSortDirection {
  if (key.startsWith("rating")) {
    return "desc";
  }
  switch (key) {
    case "monitored":
    case "episodes":
    case "size":
    case "added":
    case "year":
    case "runtime":
    case "popularity":
    case "resolution":
    case "hdr":
      return "desc";
    default:
      return "asc";
  }
}

export function formatTitleDate(
  value: string | null | undefined,
  dateTimeFormat: UiDateTimeFormat,
): string | null {
  if (!value) {
    return null;
  }

  const parsed = new Date(value);
  if (Number.isNaN(parsed.getTime())) {
    return null;
  }

  return formatUiDate(value, dateTimeFormat);
}

export function StatusBadge({
  status,
  t,
}: {
  status?: string | null;
  t: Translate;
}) {
  const normalized = status?.toLowerCase() ?? "";
  if (normalized === "ended") {
    return (
      <span className="rounded bg-zinc-700/60 px-2 py-0.5 text-xs text-zinc-300">
        {t("title.ended")}
      </span>
    );
  }
  if (normalized === "upcoming") {
    return (
      <span className="rounded bg-[var(--scry-info-bg-strong)] px-2 py-0.5 text-xs text-[var(--scry-info-text)]">
        {t("title.upcoming")}
      </span>
    );
  }
  if (normalized === "continuing") {
    return (
      <span className="rounded bg-[var(--scry-success-bg-strong)] px-2 py-0.5 text-xs text-[var(--scry-success-text)]">
        {t("title.continuing")}
      </span>
    );
  }
  return null;
}

/** The chosen columns as one line of facts under a title's name, on phones. */
export function TitleRowFacts({
  item,
  columns,
  view,
  dateTimeFormat,
  t,
  className,
}: {
  item: TitleRecord;
  columns: TitleTableVisibleColumns;
  view: ViewId;
  dateTimeFormat: UiDateTimeFormat;
  t: Translate;
  className?: string;
}) {
  const isMovieView = view === "movies";
  const facts = [
    isMovieView && columns.year && item.year ? String(item.year) : null,
    !isMovieView && columns.episodes
      ? getEpisodeProgressPresentation(item, t)?.text
      : null,
    isMovieView && columns.quality ? item.currentQualityTier : null,
    isMovieView && columns.resolution
      ? formatResolutionLabel(item.mediaResolution)
      : null,
    isMovieView && columns.hdr ? formatHdrLabel(item.mediaHdr) : null,
    isMovieView && columns.audioCodec
      ? formatAudioCodecLabel(item.mediaAudioCodec)
      : null,
    columns.size ? bytesToReadable(item.sizeBytes) : null,
    columns.runtime ? formatRuntimeMinutes(item.runtimeMinutes) : null,
    ...titleTableSupportedRatingColumnsForView(view)
      .filter((key) => columns[key])
      .map((key) => {
        const value = titleTableRatingColumnValue(item, key);
        return value === "—"
          ? null
          : `${titleTableRatingColumnLabel(key, t)} ${value}`;
      }),
    columns.profile ? item.qualityTier : null,
    columns.library ? (item.libraryName ?? item.libraryId) : null,
    columns.root ? (item.rootFolderPath ?? item.rootFolderId) : null,
    columns.added ? formatTitleDate(item.createdAt, dateTimeFormat) : null,
  ].filter((fact) => fact && fact !== "—");
  const MonitoredIcon = item.monitored ? Eye : EyeOff;

  return (
    <span
      data-ui="title-row-facts"
      className={cn(
        "flex min-w-0 items-center gap-1.5 text-[12px] font-normal leading-4 text-[var(--scry-muted3)]",
        className,
      )}
    >
      {columns.monitored ? (
        <MonitoredIcon
          role="img"
          aria-label={
            item.monitored
              ? t("title.table.monitored")
              : t("search.monitorType.unmonitored")
          }
          className={cn(
            "size-3.5 shrink-0",
            item.monitored
              ? "text-[var(--scry-success-text-soft)]"
              : "text-[var(--scry-faint2)]",
          )}
        />
      ) : null}
      {!isMovieView && columns.status ? (
        <StatusBadge status={item.contentStatus} t={t} />
      ) : null}
      <span className="min-w-0 truncate">{facts.join(" · ")}</span>
    </span>
  );
}

type TitleTableActionButtonProps = Omit<
  React.ComponentProps<typeof IconButton>,
  "tone"
> & {
  label: string;
  tone: BoxedActionButtonTone;
  showTitleAttribute?: boolean;
};

export function TitleTableActionButton({
  label,
  tone,
  showTitleAttribute = true,
  className,
  children,
  ...props
}: TitleTableActionButtonProps) {
  const surfaceClass: Partial<Record<BoxedActionButtonTone, string>> = {
    auto: "bg-[linear-gradient(var(--scry-success-bg),var(--scry-success-bg))] hover:bg-[linear-gradient(var(--scry-success-bg-strong),var(--scry-success-bg-strong))]",
    search:
      "bg-[linear-gradient(var(--scry-info-bg),var(--scry-info-bg))] hover:bg-[linear-gradient(var(--scry-info-bg-strong),var(--scry-info-bg-strong))]",
    accent:
      "bg-[linear-gradient(rgba(var(--scry-accent-rgb),0.1),rgba(var(--scry-accent-rgb),0.1))] hover:bg-[linear-gradient(rgba(var(--scry-accent-rgb),0.2),rgba(var(--scry-accent-rgb),0.2))]",
    delete:
      "bg-[linear-gradient(var(--scry-danger-bg),var(--scry-danger-bg))] hover:bg-[linear-gradient(var(--scry-danger-bg-strong),var(--scry-danger-bg-strong))]",
  };

  return (
    <IconButton
      label={label}
      tone={tone}
      showTitleAttribute={showTitleAttribute}
      className={cn(
        "relative z-[1]",
        surfaceClass[tone] && "bg-background hover:bg-background",
        surfaceClass[tone],
        className,
      )}
      {...props}
    >
      {children}
    </IconButton>
  );
}

export function TitleTableTooltipActionButton({
  tooltip,
  tooltipClassName,
  showTitleAttribute = false,
  ...buttonProps
}: TitleTableActionButtonProps & {
  tooltip?: React.ReactNode;
  tooltipClassName?: string;
}) {
  return (
    <TitleTableActionButton
      {...buttonProps}
      tooltip={tooltip ?? buttonProps.label}
      tooltipClassName={tooltipClassName}
      tooltipUseProvider={false}
      showTitleAttribute={showTitleAttribute}
    />
  );
}

export function TitleTableEmptyState({
  colSpan,
  ...emptyStateProps
}: {
  colSpan: number;
} & TitleCollectionEmptyStateProps) {
  return (
    <TableRow data-ui="title-table-empty-row">
      <TableCell colSpan={colSpan} className="py-8">
        <TitleCollectionEmptyState {...emptyStateProps} />
      </TableCell>
    </TableRow>
  );
}

export function TitleTableLoadingState({ colSpan }: { colSpan: number }) {
  return (
    <TableRow>
      <TableCell colSpan={colSpan} className="py-10">
        <TitleCollectionLoadingState />
      </TableCell>
    </TableRow>
  );
}

type TitleCollectionEmptyStateProps = {
  t: Translate;
  showScanAction?: boolean;
  showConfigureRootsAction?: boolean;
  configureRootsReason?: "missing" | "invalid";
  configureRootsHref?: string;
  scanLoading?: boolean;
  scanDisabled?: boolean;
  scanNotice?: string | null;
  onScan?: () => Promise<void> | void;
};

export function TitleCollectionLoadingState() {
  const t = useTranslate();
  return (
    <div
      className="mx-auto flex max-w-sm items-center justify-center gap-3 rounded-xl border border-border/70 bg-card/60 px-5 py-5 text-center shadow-sm"
      aria-live="polite"
      aria-busy="true"
    >
      <LoadingMark className="h-5 w-5 text-primary" />
      <div className="text-left">
        <p className="text-sm font-medium text-foreground">
          {t("uiText.loadingLibrary")}
        </p>
        <p className="text-sm text-muted-foreground">
          {t("uiText.checkingYourTitlesAndLibrarySetup")}
        </p>
      </div>
    </div>
  );
}

export function TitleCollectionEmptyState({
  t,
  showScanAction = false,
  showConfigureRootsAction = false,
  configureRootsReason = "missing",
  configureRootsHref,
  scanLoading = false,
  scanDisabled = false,
  scanNotice,
  onScan,
}: TitleCollectionEmptyStateProps) {
  return (
    <>
      {showConfigureRootsAction && configureRootsHref ? (
        <div className="mx-auto max-w-sm rounded-xl border border-border/70 bg-card/60 px-5 py-5 text-center shadow-sm">
          <p className="text-sm font-medium text-foreground">
            {configureRootsReason === "invalid"
              ? t("title.invalidRootFoldersTitle")
              : t("settings.rootFoldersEmpty")}
          </p>
          <p className="mt-1 text-sm text-muted-foreground">
            {configureRootsReason === "invalid"
              ? t("title.invalidRootFoldersHint")
              : t("title.configureRootFoldersHint")}
          </p>
          <Button asChild type="button" variant="primary" className="mt-4">
            <Link to={configureRootsHref}>
              {t("title.configureRootFoldersButton")}
            </Link>
          </Button>
        </div>
      ) : showScanAction && onScan ? (
        <div className="mx-auto max-w-sm rounded-xl border border-border/70 bg-card/60 px-5 py-5 text-center shadow-sm">
          <p className="text-sm font-medium text-foreground">
            {t("title.noManaged")}
          </p>
          <p className="mt-1 text-sm text-muted-foreground">
            {t("title.noFilesTrackedHint")}
          </p>
          <Button
            type="button"
            variant="primary"
            className="mt-4"
            onClick={() => {
              void onScan();
            }}
            disabled={scanDisabled || scanLoading}
          >
            {scanLoading ? <LoadingMark className="mr-1.5 h-4 w-4" /> : null}
            {t("settings.libraryScanButton")}
          </Button>
          {scanNotice ? (
            <p className="mt-3 text-xs text-muted-foreground">{scanNotice}</p>
          ) : null}
        </div>
      ) : (
        <p className="text-muted-foreground">{t("title.noManaged")}</p>
      )}
    </>
  );
}

export function TitleCollectionErrorState({
  t,
  error,
  onRetry,
}: {
  t: Translate;
  error: string | null;
  onRetry: () => void;
}) {
  return (
    <div className="mx-auto max-w-sm rounded-xl border border-destructive/40 bg-card/60 px-5 py-5 text-center shadow-sm">
      <p className="text-sm font-medium text-foreground">
        {t("status.failedToLoad")}
      </p>
      {error ? (
        <p className="mt-1 text-sm text-muted-foreground">{error}</p>
      ) : null}
      <Button
        type="button"
        variant="primary"
        className="mt-4"
        onClick={onRetry}
      >
        {t("label.retry")}
      </Button>
    </div>
  );
}
