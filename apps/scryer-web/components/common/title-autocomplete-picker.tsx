import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import * as React from "react";
import { Search, Eraser } from "lucide-react";
import { useClient } from "urql";

import { TitlePosterSlot } from "@/components/title-poster-slot";
import { Input } from "@/components/ui/input";
import {
  Popover,
  PopoverAnchor,
  PopoverContent,
} from "@/components/ui/popover";
import { ActionTooltip } from "@/components/ui/tooltip";
import { sectionLabelForFacet } from "@/lib/facets/helpers";
import {
  titleAutocompleteSelectionQuery,
  titlesQuery,
} from "@/lib/graphql/queries";
import { useTranslate } from "@/lib/context/translate-context";
import type { TitleRecord } from "@/lib/types";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { LoadingMark } from "@/components/common/loading-mark";

const MIN_SEARCH_LENGTH = 2;
const SEARCH_DEBOUNCE_MS = 250;
const MAX_RESULTS = 10;
/**
 * Pages of matches read, at most, to fill the menu when `keepResult` drops
 * some: a choice limited to some libraries still shows its matches.
 */
const MAX_SEARCH_PAGES = 5;

type TitlesPage = { titles?: { items?: TitleRecord[]; hasMore?: boolean } };

type TitleAutocompletePickerProps = {
  /** The input's id; each option's id is built from it and the title's id. */
  id?: string;
  selectedTitle: TitleRecord | null;
  selectedTitleId: string | null;
  onSelectedTitleChange: (title: TitleRecord | null) => void;
  placeholder?: string;
  ariaLabel?: string;
  className?: string;
  disabled?: boolean;
  /** Keeps only the found titles this choice may take. */
  keepResult?: (title: TitleRecord) => boolean;
};

function formatTitleSecondaryLine(
  title: TitleRecord,
  facetLabel: string,
): string {
  return title.year ? `${facetLabel} • ${title.year}` : facetLabel;
}

/** An option's id: from the picker's id and the title's id when it has one. */
function optionId(
  id: string | undefined,
  listboxId: string,
  index: number,
  title: TitleRecord | undefined,
): string {
  return id && title
    ? selectorId(id, "option", title.id)
    : `${listboxId}-option-${index}`;
}

function formatSelectedTitleLabel(title: TitleRecord): string {
  return title.year ? `${title.name} (${title.year})` : title.name;
}

export function TitleAutocompletePicker({
  id,
  selectedTitle,
  selectedTitleId,
  onSelectedTitleChange,
  placeholder,
  ariaLabel,
  className,
  disabled = false,
  keepResult,
}: TitleAutocompletePickerProps) {
  const client = useClient();
  const t = useTranslate();
  const anchorRef = React.useRef<HTMLDivElement | null>(null);
  const searchRequestId = React.useRef(0);
  const hydrateRequestId = React.useRef(0);
  const listboxId = React.useId();
  const keepResultRef = React.useRef(keepResult);
  React.useEffect(() => {
    keepResultRef.current = keepResult;
  });

  const [query, setQuery] = React.useState("");
  const [open, setOpen] = React.useState(false);
  const [results, setResults] = React.useState<TitleRecord[]>([]);
  const [activeResultIndex, setActiveResultIndex] = React.useState(-1);
  const [loading, setLoading] = React.useState(false);
  const [searchError, setSearchError] = React.useState<string | null>(null);
  const [searchPerformed, setSearchPerformed] = React.useState(false);
  const [menuWidth, setMenuWidth] = React.useState<number | undefined>(
    undefined,
  );
  const [hydratedTitle, setHydratedTitle] = React.useState<TitleRecord | null>(
    null,
  );
  const [hydrationResolved, setHydrationResolved] = React.useState(false);

  const normalizedSelectedTitleId = selectedTitleId?.trim() || null;
  const resolvedSelectedTitle =
    selectedTitle?.id === normalizedSelectedTitleId
      ? selectedTitle
      : hydratedTitle?.id === normalizedSelectedTitleId
        ? hydratedTitle
        : null;
  const unresolvedSelection =
    normalizedSelectedTitleId !== null &&
    !resolvedSelectedTitle &&
    hydrationResolved;

  const refreshMenuWidth = React.useCallback(() => {
    if (anchorRef.current) {
      setMenuWidth(anchorRef.current.offsetWidth);
    }
  }, []);

  React.useEffect(() => {
    refreshMenuWidth();
  }, [refreshMenuWidth, resolvedSelectedTitle, query]);

  React.useEffect(() => {
    setActiveResultIndex((current) =>
      current >= results.length ? -1 : current,
    );
  }, [results]);

  React.useEffect(() => {
    if (!open || activeResultIndex < 0) return;
    document
      .getElementById(
        optionId(id, listboxId, activeResultIndex, results[activeResultIndex]),
      )
      ?.scrollIntoView({ block: "nearest" });
  }, [activeResultIndex, id, listboxId, open, results]);

  React.useEffect(() => {
    if (!normalizedSelectedTitleId) {
      hydrateRequestId.current += 1;
      setHydratedTitle(null);
      setHydrationResolved(false);
      return;
    }

    if (selectedTitle?.id === normalizedSelectedTitleId) {
      hydrateRequestId.current += 1;
      setHydratedTitle(selectedTitle);
      setHydrationResolved(true);
      return;
    }

    const requestId = ++hydrateRequestId.current;
    setHydratedTitle(null);
    setHydrationResolved(false);

    void client
      .query<{ title?: TitleRecord | null }>(titleAutocompleteSelectionQuery, {
        id: normalizedSelectedTitleId,
      })
      .toPromise()
      .then(({ data, error }) => {
        if (requestId !== hydrateRequestId.current) {
          return;
        }
        if (error) {
          setHydratedTitle(null);
          return;
        }
        setHydratedTitle((data?.title as TitleRecord | null) ?? null);
      })
      .finally(() => {
        if (requestId === hydrateRequestId.current) {
          setHydrationResolved(true);
        }
      });
  }, [client, normalizedSelectedTitleId, selectedTitle]);

  React.useEffect(() => {
    if (resolvedSelectedTitle || disabled) {
      searchRequestId.current += 1;
      setOpen(false);
      setResults((current) => (current.length === 0 ? current : []));
      setLoading(false);
      setSearchError(null);
      setSearchPerformed(false);
      return;
    }

    const trimmed = query.trim();
    if (trimmed.length < MIN_SEARCH_LENGTH) {
      searchRequestId.current += 1;
      setOpen(false);
      setResults((current) => (current.length === 0 ? current : []));
      setLoading(false);
      setSearchError(null);
      setSearchPerformed(false);
      return;
    }

    const requestId = ++searchRequestId.current;
    const handle = window.setTimeout(() => {
      setLoading(true);
      setSearchError(null);
      setSearchPerformed(true);

      // Matches are read a page at a time until the kept ones fill the
      // menu or there are no more, so a filter cannot leave it empty while
      // later pages hold titles it keeps.
      const search = async (): Promise<TitleRecord[] | null> => {
        const kept: TitleRecord[] = [];
        for (let page = 0; page < MAX_SEARCH_PAGES; page += 1) {
          const { data, error } = await client
            .query<TitlesPage>(titlesQuery, {
              facet: null,
              query: trimmed,
              limit: MAX_RESULTS,
              offset: page * MAX_RESULTS,
            })
            .toPromise();
          if (requestId !== searchRequestId.current) return null;
          if (error) throw error;
          const found = data?.titles?.items ?? [];
          const keep = keepResultRef.current;
          kept.push(...(keep ? found.filter(keep) : found));
          if (!keep || kept.length >= MAX_RESULTS || !data?.titles?.hasMore) {
            break;
          }
        }
        return kept.slice(0, MAX_RESULTS);
      };

      void search()
        .then((found) => {
          if (found === null || requestId !== searchRequestId.current) {
            return;
          }
          setResults(found);
          setOpen(true);
          refreshMenuWidth();
        })
        .catch((error: unknown) => {
          if (requestId !== searchRequestId.current) {
            return;
          }
          setResults([]);
          setSearchError(
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          );
          setOpen(true);
          refreshMenuWidth();
        })
        .finally(() => {
          if (requestId === searchRequestId.current) {
            setLoading(false);
          }
        });
    }, SEARCH_DEBOUNCE_MS);

    return () => {
      window.clearTimeout(handle);
    };
  }, [client, disabled, query, refreshMenuWidth, resolvedSelectedTitle, t]);

  const clearSelection = React.useCallback(() => {
    hydrateRequestId.current += 1;
    searchRequestId.current += 1;
    setQuery("");
    setOpen(false);
    setResults([]);
    setActiveResultIndex(-1);
    setSearchError(null);
    setSearchPerformed(false);
    setHydratedTitle(null);
    setHydrationResolved(false);
    onSelectedTitleChange(null);
  }, [onSelectedTitleChange]);

  const handleSelect = React.useCallback(
    (title: TitleRecord) => {
      setQuery("");
      setOpen(false);
      setResults([]);
      setActiveResultIndex(-1);
      setSearchError(null);
      setSearchPerformed(false);
      setHydratedTitle(title);
      setHydrationResolved(true);
      onSelectedTitleChange(title);
    },
    [onSelectedTitleChange],
  );

  const shouldShowEmptyState =
    !loading && searchPerformed && !searchError && results.length === 0;

  return (
    <div className={cn("space-y-2", className)}>
      {resolvedSelectedTitle || unresolvedSelection ? (
        <div
          id={id ? selectorId(id, "selected") : undefined}
          data-title-id={normalizedSelectedTitleId ?? undefined}
          className="flex min-h-10 flex-wrap items-center gap-2 rounded-md border border-border bg-card px-2 py-1.5"
        >
          <div className="inline-flex items-center overflow-hidden rounded-full bg-accent text-accent-foreground">
            <span className="px-3 py-1 text-sm">
              {resolvedSelectedTitle
                ? formatSelectedTitleLabel(resolvedSelectedTitle)
                : t("label.unknown")}
            </span>
            <ActionTooltip content={t("label.clear")}>
              <button
                type="button"
                onClick={clearSelection}
                disabled={disabled}
                className="touch-target inline-flex h-7 w-8 items-center justify-center border-l border-accent-foreground/15 text-accent-foreground/80 transition-colors hover:bg-accent-foreground/10 hover:text-accent-foreground disabled:cursor-not-allowed disabled:opacity-50"
                aria-label={t("label.clear")}
              >
                <Eraser className="h-4 w-4" />
              </button>
            </ActionTooltip>
          </div>
        </div>
      ) : (
        <Popover
          open={open}
          onOpenChange={(nextOpen) => {
            setOpen(nextOpen);
            if (!nextOpen) setActiveResultIndex(-1);
          }}
        >
          <PopoverAnchor asChild>
            <div ref={anchorRef} className="w-full">
              <Input
                id={id}
                value={query}
                onChange={(event) => {
                  const nextValue = event.target.value;
                  setQuery(nextValue);
                  setResults([]);
                  setActiveResultIndex(-1);
                  if (nextValue.trim().length < MIN_SEARCH_LENGTH) {
                    setOpen(false);
                  }
                }}
                onKeyDown={(event) => {
                  if (event.key === "Escape") {
                    setOpen(false);
                    setActiveResultIndex(-1);
                    return;
                  }
                  if (event.key === "Enter") {
                    const activeResult = results[activeResultIndex];
                    if (open && activeResult) {
                      event.preventDefault();
                      handleSelect(activeResult);
                    }
                    return;
                  }
                  if (event.key !== "ArrowDown" && event.key !== "ArrowUp")
                    return;
                  if (results.length === 0) return;
                  event.preventDefault();
                  setOpen(true);
                  setActiveResultIndex((current) => {
                    if (event.key === "ArrowDown") {
                      return current < 0 ? 0 : (current + 1) % results.length;
                    }
                    return current <= 0 ? results.length - 1 : current - 1;
                  });
                }}
                onFocus={() => {
                  if (query.trim().length >= MIN_SEARCH_LENGTH) {
                    setOpen(true);
                    refreshMenuWidth();
                  }
                }}
                placeholder={placeholder ?? t("queue.assignTitlePlaceholder")}
                aria-label={ariaLabel}
                enterKeyHint="search"
                autoCapitalize="none"
                autoCorrect="off"
                spellCheck={false}
                role="combobox"
                aria-autocomplete="list"
                aria-expanded={open}
                aria-controls={open ? listboxId : undefined}
                aria-activedescendant={
                  activeResultIndex >= 0
                    ? optionId(
                        id,
                        listboxId,
                        activeResultIndex,
                        results[activeResultIndex],
                      )
                    : undefined
                }
                disabled={disabled}
              />
            </div>
          </PopoverAnchor>
          <PopoverContent
            align="start"
            className="p-0"
            sideOffset={6}
            style={menuWidth ? { width: menuWidth } : undefined}
            onOpenAutoFocus={(event) => event.preventDefault()}
          >
            <div
              id={listboxId}
              role="listbox"
              className="max-h-80 overflow-y-auto p-2"
            >
              {loading ? (
                <div className="flex items-center gap-2 px-2 py-3 text-sm text-muted-foreground">
                  <LoadingMark className="h-4 w-4" />
                  <span>{t("label.loading")}</span>
                </div>
              ) : null}
              {searchError ? (
                <div className="px-2 py-3 text-sm text-[var(--scry-danger-text-soft)]">
                  {searchError}
                </div>
              ) : null}
              {shouldShowEmptyState ? (
                <div className="px-2 py-3 text-sm text-muted-foreground">
                  {t("queue.assignTitleEmpty")}
                </div>
              ) : null}
              {!loading && !searchError && results.length > 0 ? (
                <div className="space-y-1">
                  {results.map((title, index) => {
                    const facetLabel = sectionLabelForFacet(t, title.facet);
                    const posterUrl = selectPosterVariantUrl(
                      title.posterUrl,
                      "w250",
                    );
                    return (
                      <button
                        key={title.id}
                        id={optionId(id, listboxId, index, title)}
                        type="button"
                        role="option"
                        aria-selected={index === activeResultIndex}
                        onClick={() => handleSelect(title)}
                        onMouseMove={() => setActiveResultIndex(index)}
                        className={cn(
                          "flex w-full items-center gap-3 rounded-md px-2 py-2 text-left transition-colors hover:bg-accent",
                          index === activeResultIndex && "bg-accent",
                        )}
                      >
                        <TitlePosterSlot
                          src={posterUrl}
                          metadataFetchedAt={title.metadataFetchedAt}
                          createdAt={title.createdAt}
                          alt={title.name}
                          className="h-12 w-8 shrink-0 rounded-sm object-cover"
                          placeholderClassName="h-12 w-8 shrink-0 rounded-sm"
                          emptyLabel={title.name}
                          fallbackTitle={title.name}
                          fallbackTone={title.facet}
                          fallbackShowText={false}
                        />
                        <div className="min-w-0 flex-1">
                          <div className="truncate font-medium text-foreground">
                            {title.name}
                          </div>
                          <div className="truncate text-xs text-muted-foreground">
                            {formatTitleSecondaryLine(title, facetLabel)}
                          </div>
                        </div>
                        <Search className="h-4 w-4 shrink-0 text-muted-foreground/60" />
                      </button>
                    );
                  })}
                </div>
              ) : null}
            </div>
          </PopoverContent>
        </Popover>
      )}
    </div>
  );
}
