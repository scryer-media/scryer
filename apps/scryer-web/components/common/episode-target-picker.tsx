import * as React from "react";
import { Check, ChevronsUpDown, Search } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Popover,
  PopoverAnchor,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Sheet } from "@/components/ui/sheet";
import {
  BottomSheetContent,
  useOpensAsSheet,
} from "@/components/ui/bottom-sheet";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  EPISODE_TARGET_PREFIX,
  SERIES_MOVIE_TARGET_PREFIX,
  UNASSIGNED_TARGET,
  buildEpisodeTargetRows,
  episodeTargetIds,
  episodeTargetValue,
  type EpisodeTargetEpisode,
  type EpisodeTargetSeriesMovie,
} from "@/lib/utils/episode-target";

/** The words a picker shows; each caller supplies its own copy. */
export type EpisodeTargetPickerLabels = {
  /** The "leave unassigned" option; omit to offer no such option. */
  unassigned?: string;
  seriesMovies: string;
  seasonGroup: (season: number) => string;
  filterPlaceholder: string;
  filterLabel: string;
  listLabel: string;
  noMatches: string;
  selectPlaceholder: string;
};

type EpisodeTargetPickerContentProps = {
  /** Prefix of the option element ids, e.g. `activity-manual-import`. */
  idPrefix: string;
  value: string;
  groupedEpisodes: ReadonlyMap<number, readonly EpisodeTargetEpisode[]>;
  seriesMovies: readonly EpisodeTargetSeriesMovie[];
  labels: EpisodeTargetPickerLabels;
  /**
   * Marked while nothing is chosen, so that Enter, or one click, takes it.
   */
  suggestedValue?: string | null;
  multiple: boolean;
  onMultipleChange: (multiple: boolean) => void;
  onSelect: (value: string) => void;
  /**
   * Phone presentation: a bottom sheet with larger rows. The filter is not
   * focused on open, so the on-screen keyboard stays down until it is tapped.
   */
  sheet: boolean;
  /** Given the focus back when the picker closes, when it has no trigger. */
  returnFocus?: (() => void) | undefined;
  onClose: () => void;
};

function EpisodeTargetPickerContent({
  idPrefix,
  value,
  groupedEpisodes,
  seriesMovies,
  labels,
  suggestedValue = null,
  multiple,
  onMultipleChange,
  onSelect,
  sheet,
  returnFocus,
  onClose,
}: EpisodeTargetPickerContentProps) {
  const t = useTranslate();
  const [query, setQuery] = React.useState("");
  const searchRef = React.useRef<HTMLInputElement>(null);
  const selectedEpisodeIds = React.useMemo(
    () => new Set(episodeTargetIds(value)),
    [value],
  );
  const isSelected = (rowValue: string) => {
    const ids = episodeTargetIds(rowValue);
    if (ids.length === 0) return rowValue === value;
    return ids.every((id) => selectedEpisodeIds.has(id));
  };
  const offered = value === UNASSIGNED_TARGET ? suggestedValue : null;
  // A file that holds two episodes must be assignable to both at once; the
  // single-target picker stays the default so the common case is unchanged.
  const toggleEpisode = (rowValue: string) => {
    const [episodeId] = episodeTargetIds(rowValue);
    if (!episodeId) {
      onSelect(rowValue);
      return;
    }
    const next = new Set(selectedEpisodeIds);
    if (next.has(episodeId)) next.delete(episodeId);
    else next.add(episodeId);
    onSelect(
      next.size === 0
        ? UNASSIGNED_TARGET
        : episodeTargetValue(Array.from(next)),
    );
  };
  const scrollRef = React.useRef<HTMLDivElement>(null);
  const rows = React.useMemo(
    () =>
      buildEpisodeTargetRows(groupedEpisodes, seriesMovies, query, t, labels),
    [groupedEpisodes, labels, query, seriesMovies, t],
  );
  // An unfiltered list opens on the current target; a filtered one starts at
  // its first match.
  React.useEffect(() => {
    const list = scrollRef.current;
    if (!list) return;
    const selected = query
      ? null
      : (list.querySelector<HTMLElement>("[data-suggested]") ??
        list.querySelector<HTMLElement>('[aria-selected="true"]'));
    if (!selected) {
      list.scrollTo({ top: 0 });
      return;
    }
    const listBox = list.getBoundingClientRect();
    const selectedBox = selected.getBoundingClientRect();
    list.scrollTo({
      top:
        list.scrollTop +
        (selectedBox.top - listBox.top) -
        (listBox.height - selectedBox.height) / 2,
    });
  }, [query]);

  const body = (
    <>
      <label
        className={cn(
          "mb-2 flex items-center gap-2 px-1 text-muted-foreground",
          sheet ? "min-h-10 text-sm" : "text-xs pointer-coarse:min-h-10",
        )}
      >
        <input
          type="checkbox"
          checked={multiple}
          onChange={(event) => onMultipleChange(event.target.checked)}
          aria-label={t("queue.manualImportMultipleEpisodesLabel")}
        />
        <span>{t("queue.manualImportMultipleEpisodes")}</span>
      </label>
      <label className="touch-target relative mb-2 block">
        <Search className="pointer-events-none absolute left-2.5 top-1/2 z-[2] h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
        <Input
          ref={searchRef}
          enterKeyHint="search"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "Enter" || query || offered === null) return;
            event.preventDefault();
            onSelect(offered);
          }}
          placeholder={labels.filterPlaceholder}
          aria-label={labels.filterLabel}
          className={sheet ? "h-10 pl-8 text-base" : "h-8 pl-8 text-xs"}
        />
      </label>
      {rows.length === 0 ? (
        <div
          className={cn(
            "px-2 py-6 text-center text-muted-foreground",
            sheet ? "text-sm" : "text-xs",
          )}
        >
          {labels.noMatches}
        </div>
      ) : (
        <div
          ref={scrollRef}
          role="listbox"
          aria-label={labels.listLabel}
          className={cn(
            "overflow-y-auto overscroll-contain",
            sheet ? "min-h-0 flex-1" : "h-[280px]",
          )}
        >
          <div className="w-full">
            {rows.map((row) => (
              <div key={row.key}>
                {row.kind === "group" ? (
                  <div className="px-2 pt-2 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground/60">
                    {row.label}
                  </div>
                ) : (
                  <button
                    type="button"
                    role="option"
                    aria-selected={isSelected(row.value)}
                    data-suggested={row.value === offered || undefined}
                    id={
                      row.value === UNASSIGNED_TARGET
                        ? selectorId(`${idPrefix}-skip-option`)
                        : row.value.startsWith(SERIES_MOVIE_TARGET_PREFIX)
                          ? selectorId(
                              `${idPrefix}-series-movie-option`,
                              row.value.slice(
                                SERIES_MOVIE_TARGET_PREFIX.length,
                              ),
                            )
                          : selectorId(
                              `${idPrefix}-episode-option`,
                              row.value.slice(EPISODE_TARGET_PREFIX.length),
                            )
                    }
                    className={cn(
                      "flex w-full items-center gap-2 rounded-md px-2 text-left text-foreground hover:bg-accent focus-visible:bg-accent focus-visible:outline-none",
                      sheet ? "h-11 text-sm" : "h-9 text-xs",
                      row.value === offered && "bg-accent",
                    )}
                    onClick={() => {
                      if (multiple) toggleEpisode(row.value);
                      else onSelect(row.value);
                    }}
                  >
                    <Check
                      className={`h-3.5 w-3.5 shrink-0 ${
                        isSelected(row.value) ? "opacity-100" : "opacity-0"
                      }`}
                    />
                    <span className="truncate">{row.label}</span>
                    {row.value === offered ? (
                      <Badge tone="info" className="ml-auto shrink-0">
                        {t("episodeAssign.suggested")}
                      </Badge>
                    ) : null}
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      )}
    </>
  );

  if (sheet) {
    return (
      <Sheet
        open
        onOpenChange={(next) => {
          if (!next) onClose();
        }}
      >
        <BottomSheetContent title={labels.listLabel}>{body}</BottomSheetContent>
      </Sheet>
    );
  }

  return (
    <PopoverContent
      align="start"
      className="z-[90] w-[var(--radix-popover-trigger-width)] min-w-[280px] p-2"
      onOpenAutoFocus={(event) => {
        event.preventDefault();
        searchRef.current?.focus();
      }}
      onCloseAutoFocus={
        returnFocus
          ? (event) => {
              event.preventDefault();
              returnFocus();
            }
          : undefined
      }
    >
      {body}
    </PopoverContent>
  );
}

export type EpisodeTargetSelectProps = {
  /** Id of the combobox trigger. */
  triggerId: string;
  idPrefix: string;
  value: string;
  groupedEpisodes: ReadonlyMap<number, readonly EpisodeTargetEpisode[]>;
  seriesMovies: readonly EpisodeTargetSeriesMovie[];
  /** Display label for each option value, used on the trigger. */
  targetLabels: ReadonlyMap<string, string>;
  labels: EpisodeTargetPickerLabels;
  /** Says what the trigger chooses for, when no label beside it does. */
  ariaLabel?: string;
  onChange: (value: string) => void;
};

/**
 * Whether several episodes are chosen at once. A selection of several opens
 * the picker already in that mode, so "change" edits the set instead of
 * replacing it.
 */
function useMultipleTargets(count: number) {
  const [multiple, setMultiple] = React.useState(count > 1);
  React.useEffect(() => {
    if (count > 1) setMultiple(true);
  }, [count]);
  return [multiple, setMultiple] as const;
}

/**
 * A searchable season/episode combobox. Episodes are grouped by season and a
 * checkbox switches to multi-select for a file that holds several episodes.
 */
export const EpisodeTargetSelect = React.memo(function EpisodeTargetSelect({
  triggerId,
  idPrefix,
  value,
  groupedEpisodes,
  seriesMovies,
  targetLabels,
  labels,
  ariaLabel,
  onChange,
}: EpisodeTargetSelectProps) {
  const [open, setOpen] = React.useState(false);
  const selectedEpisodeIds = React.useMemo(
    () => episodeTargetIds(value),
    [value],
  );
  const [multiple, setMultiple] = useMultipleTargets(selectedEpisodeIds.length);

  const sheet = useOpensAsSheet();

  return (
    <Popover modal={!sheet} open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          type="button"
          id={triggerId}
          variant="outline"
          role="combobox"
          aria-expanded={open}
          aria-label={ariaLabel}
          className="h-auto min-h-8 w-full justify-between gap-2 px-3 py-1 text-xs font-normal"
        >
          {selectedEpisodeIds.length > 1 ? (
            <span className="flex min-w-0 flex-wrap items-center gap-1">
              {selectedEpisodeIds.map((episodeId) => (
                <Badge
                  key={episodeId}
                  tone="info"
                  className="max-w-full px-1.5 text-[10px]"
                >
                  <span className="truncate">
                    {targetLabels.get(episodeTargetValue([episodeId])) ??
                      episodeId}
                  </span>
                </Badge>
              ))}
            </span>
          ) : (
            <span className="truncate">
              {targetLabels.get(value) ?? labels.selectPlaceholder}
            </span>
          )}
          <ChevronsUpDown className="h-3.5 w-3.5 shrink-0 opacity-60" />
        </Button>
      </PopoverTrigger>
      {open ? (
        <EpisodeTargetPickerContent
          idPrefix={idPrefix}
          value={value}
          groupedEpisodes={groupedEpisodes}
          seriesMovies={seriesMovies}
          labels={labels}
          multiple={multiple}
          onMultipleChange={setMultiple}
          sheet={sheet}
          onClose={() => setOpen(false)}
          onSelect={(nextValue) => {
            onChange(nextValue);
            if (!multiple) setOpen(false);
          }}
        />
      ) : null}
    </Popover>
  );
});

type EpisodeTargetPopoverProps = Pick<
  EpisodeTargetPickerContentProps,
  | "idPrefix"
  | "value"
  | "groupedEpisodes"
  | "seriesMovies"
  | "labels"
  | "suggestedValue"
  | "onClose"
> & {
  /** What the picker opens beside, and what gets the focus back. */
  anchor: HTMLElement;
  onChange: (value: string) => void;
};

/**
 * The picker of `EpisodeTargetSelect`, opened beside something else that was
 * clicked. It is open for as long as it is rendered.
 */
export function EpisodeTargetPopover({
  anchor,
  value,
  onChange,
  onClose,
  ...picker
}: EpisodeTargetPopoverProps) {
  const sheet = useOpensAsSheet();
  const [multiple, setMultiple] = useMultipleTargets(
    episodeTargetIds(value).length,
  );
  const anchorRef = React.useRef(anchor);
  React.useLayoutEffect(() => {
    anchorRef.current = anchor;
  }, [anchor]);
  const close = () => {
    onClose();
    // The sheet has no trigger to give the focus back to.
    if (sheet) window.setTimeout(() => anchorRef.current.focus());
  };
  return (
    <Popover
      modal={!sheet}
      open
      onOpenChange={(next) => {
        if (!next) close();
      }}
    >
      <PopoverAnchor virtualRef={anchorRef} />
      <EpisodeTargetPickerContent
        {...picker}
        value={value}
        multiple={multiple}
        onMultipleChange={setMultiple}
        sheet={sheet}
        returnFocus={() => anchorRef.current.focus()}
        onClose={close}
        onSelect={(next) => {
          onChange(next);
          if (!multiple) close();
        }}
      />
    </Popover>
  );
}
