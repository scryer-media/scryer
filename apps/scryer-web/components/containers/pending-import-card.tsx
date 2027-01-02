import * as React from "react";
import { ChevronDown, Search, ScanSearch } from "lucide-react";
import { Link } from "react-router";

import { TitlePoster } from "@/components/title-poster";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  ITEM_MENU_HOLD_CLASS,
  type ItemMenuEntry,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import type { TitleMenuSelection } from "@/components/views/media-content/title-item-menu";
import {
  joinMenuGroups,
  selectMenuEntry,
} from "@/components/views/series-overview/series-item-menu";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import { Input } from "@/components/ui/input";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  PendingImportBindingEpisode,
  PendingImportBindingPreview,
  PendingImportItem,
} from "@/lib/types";
import {
  canFixConflictMatch,
  isResolvableConflict,
} from "@/lib/pending-import-conflicts";
import { LoadingMark } from "@/components/common/loading-mark";
import { cn } from "@/lib/utils";

type MetadataSearchResult = {
  tvdbId: string;
  smgId?: number | null;
  tmdbId?: number | null;
  externalIds?: Array<{ source: string; value: string }>;
  name: string;
  imdbId: string | null;
  slug: string | null;
  type: string | null;
  year: number | null;
  status: string | null;
  overview: string | null;
  popularity: number | null;
  posterUrl: string | null;
  language: string | null;
  runtimeMinutes: number | null;
  sortTitle: string | null;
  existingTitleId?: string | null;
};

/** One card's menu, which the screen looks up by the import's id. */
export type PendingImportMenu = {
  name: string;
  contents: (
    selection: TitleMenuSelection,
  ) => Pick<ItemMenuRequest, "heading" | "entries">;
};

/** Holds a card's menu until the returned function is called. */
export type RegisterPendingImportMenu = (
  pendingImportId: string,
  menu: PendingImportMenu,
) => () => void;

export type PendingImportCardProps = {
  item: PendingImportItem;
  isActive: boolean;
  isResolving: boolean;
  isBusy: boolean;
  libraryLabel: string;
  knownTitleHref: string | null;
  knownTitleLabel: string;
  summary: string;
  bindingLoading: boolean;
  bindingError: string | null;
  bindingPreview: PendingImportBindingPreview | null;
  bindingGroups: [string, PendingImportBindingEpisode[]][];
  expandedBindingSeasonKeys: string[];
  selectedEpisodeIds: string[];
  searchQuery: string;
  searchYear: number | null;
  searchResults: MetadataSearchResult[];
  searchError: string | null;
  searching: boolean;
  formatBindingEpisodeDisplay: (episode: PendingImportBindingEpisode) => {
    key: string | null;
    label: string;
    showSeparateLabel: boolean;
  };
  onOpenSearch: (item: PendingImportItem) => void;
  onRequestIgnore: (item: PendingImportItem) => void;
  onBind: () => void;
  selected?: boolean;
  conflictBusy?: boolean;
  onSelectedChange?: (item: PendingImportItem, checked: boolean) => void;
  onResolveConflict?: (
    item: PendingImportItem,
    policy: "ADOPT_ALL" | "KEEP_ONE",
  ) => void;
  /** Opens the episode picker for an import whose numbering was ambiguous. */
  onAssignEpisode?: (item: PendingImportItem) => void;
  /** Saves the Library numbering a title's held first-scan files follow. */
  onChooseLibraryNumbering?: (
    item: PendingImportItem,
    numbering: "OFFICIAL" | "COMMUNITY",
  ) => void;
  onResolve: (
    result: MetadataSearchResult,
    options?: { attachToExistingTitle?: boolean },
  ) => void;
  onToggleEpisodeSelection: (episodeId: string, checked: boolean) => void;
  onSetSelectedEpisodeIds: React.Dispatch<React.SetStateAction<string[]>>;
  onSetExpandedBindingSeasonKeys: React.Dispatch<
    React.SetStateAction<string[]>
  >;
  onSearchQueryChange: (value: string) => void;
  onSearchYearChange: (value: number | null) => void;
  onClearActiveItem: () => void;
  registerMenu?: RegisterPendingImportMenu;
};

export const PendingImportCard = React.memo(function PendingImportCard({
  item,
  isActive,
  isResolving,
  isBusy,
  libraryLabel,
  knownTitleHref,
  knownTitleLabel,
  summary,
  bindingLoading,
  bindingError,
  bindingPreview,
  bindingGroups,
  expandedBindingSeasonKeys,
  selectedEpisodeIds,
  searchQuery,
  searchYear,
  searchResults,
  searchError,
  searching,
  formatBindingEpisodeDisplay,
  onOpenSearch,
  onRequestIgnore,
  onBind,
  onAssignEpisode,
  onChooseLibraryNumbering,
  selected,
  conflictBusy,
  onSelectedChange,
  onResolveConflict,
  onResolve,
  onToggleEpisodeSelection,
  onSetSelectedEpisodeIds,
  onSetExpandedBindingSeasonKeys,
  onSearchQueryChange,
  onSearchYearChange,
  onClearActiveItem,
  registerMenu,
}: PendingImportCardProps) {
  const t = useTranslate();
  // Both codes describe a folder-ownership problem rather than a metadata one,
  // so neither is repaired by searching or binding metadata.
  const isInvalidOwnership = item.reason === "invalid_title_folder_ownership";
  const isFolderOwnershipChange =
    item.reason === "folder_ownership_changed_by_user";
  const isOwnershipConflict =
    item.reason === "title_already_owns_another_folder" ||
    isFolderOwnershipChange ||
    isInvalidOwnership;
  // The title's first scan held its files until someone says which
  // numbering they were named in; the choice links them all at once.
  const isLayoutChoice =
    item.reason === "library_layout_choice_required" && Boolean(item.titleId);
  const canSearchOrBind =
    !isOwnershipConflict &&
    !isLayoutChoice &&
    !(item.titleId && item.facet === "MOVIE");
  // A movie bound to a title that already owns another folder can be matched
  // again to the right title; the search replaces that binding.
  const canFixMatch = canFixConflictMatch(item);
  const showsTitleSearch = canFixMatch || (canSearchOrBind && !item.titleId);
  // The scan found the title but could not tell which episode the file's
  // absolute number means, so the operator picks it.
  const canAssignEpisode =
    canSearchOrBind &&
    Boolean(item.titleId) &&
    item.reason === "anime_numbering_ambiguous" &&
    Boolean(onAssignEpisode);

  const menuActions: ItemMenuEntry[] = [];
  if (isResolvableConflict(item) && onResolveConflict) {
    menuActions.push(
      {
        kind: "action",
        id: "adopt-all",
        label: t("pendingImports.conflict.adoptAll"),
        disabled: isBusy || conflictBusy,
        onSelect: () => onResolveConflict(item, "ADOPT_ALL"),
      },
      {
        kind: "action",
        id: "keep-one",
        label: t("pendingImports.conflict.keepOne"),
        disabled: isBusy || conflictBusy,
        onSelect: () => onResolveConflict(item, "KEEP_ONE"),
      },
    );
  }
  if (canFixMatch) {
    menuActions.push({
      kind: "action",
      id: "fix-match",
      label: t("title.fixMatchAction"),
      icon: ScanSearch,
      disabled: isBusy || conflictBusy,
      onSelect: () => onOpenSearch(item),
    });
  }
  if (isLayoutChoice && item.status === "PENDING" && onChooseLibraryNumbering) {
    menuActions.push(
      {
        kind: "action",
        id: "layout-official",
        label: t("pendingImports.layoutChoice.official"),
        disabled: isBusy,
        onSelect: () => onChooseLibraryNumbering(item, "OFFICIAL"),
      },
      {
        kind: "action",
        id: "layout-community",
        label: t("pendingImports.layoutChoice.community"),
        disabled: isBusy,
        onSelect: () => onChooseLibraryNumbering(item, "COMMUNITY"),
      },
    );
  }
  if (canAssignEpisode) {
    menuActions.push({
      kind: "action",
      id: "assign-episode",
      label: t("episodeAssign.action"),
      disabled: isBusy,
      onSelect: () => onAssignEpisode?.(item),
    });
  }
  if (canSearchOrBind) {
    menuActions.push({
      kind: "action",
      id: "search",
      label: t(
        item.titleId
          ? "pendingImports.bindEpisodes"
          : "pendingImports.searchAction",
      ),
      icon: item.titleId ? undefined : Search,
      disabled: isBusy,
      onSelect: () => onOpenSearch(item),
    });
  }
  const isSelected = selected ?? false;
  const menuSelect: ItemMenuEntry[] =
    item.status === "PENDING" && onSelectedChange
      ? [
          selectMenuEntry(t, isSelected, isBusy || conflictBusy === true, () =>
            onSelectedChange(item, !isSelected),
          ),
        ]
      : [];
  const menuIgnore: ItemMenuEntry[] =
    item.status === "PENDING"
      ? [
          {
            kind: "action",
            id: "ignore",
            label: t("pendingImports.ignore"),
            tone: "danger",
            disabled: isBusy,
            onSelect: () => onRequestIgnore(item),
          },
        ]
      : [];
  // A card with nothing to offer keeps the browser's menu.
  const hasMenu =
    registerMenu !== undefined &&
    menuActions.length + menuSelect.length + menuIgnore.length > 0;
  // An ignored import cannot be selected, so its own actions always stand.
  const menuContents: PendingImportMenu["contents"] = (selection) => {
    if (selection.selecting && menuSelect.length > 0) {
      return isSelected
        ? {
            heading: t("pendingImports.conflict.selected", {
              count: selection.count,
            }),
            entries: joinMenuGroups([selection.entries, menuSelect]),
          }
        : { heading: item.displayName, entries: menuSelect };
    }
    return {
      heading: item.displayName,
      entries: joinMenuGroups([menuActions, menuSelect, menuIgnore]),
    };
  };
  // Keeps the screen's copy of the menu as fresh as the last render.
  React.useEffect(() =>
    registerMenu?.(item.id, {
      name: item.displayName,
      contents: menuContents,
    }),
  );

  return (
    <Card
      id={`pending-import-card-${item.id}`}
      data-pending-import-id={hasMenu ? item.id : undefined}
      className={cn(
        "border-border/80 bg-card/60",
        hasMenu && ITEM_MENU_HOLD_CLASS,
      )}
    >
      <CardHeader className="space-y-2">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
          <div className="flex min-w-0 items-start gap-3">
            {item.status === "PENDING" && onSelectedChange ? (
              <Checkbox
                id={`pending-import-conflict-select-${item.id}`}
                size="large"
                aria-label={t("pendingImports.selectItem", {
                  name: item.displayName,
                })}
                checked={selected ?? false}
                disabled={isBusy || conflictBusy}
                onCheckedChange={(checked) =>
                  onSelectedChange(item, checked === true)
                }
              />
            ) : null}
            <div className="min-w-0 space-y-1">
              <CardTitle className="text-base">{item.displayName}</CardTitle>
              <p
                id={`pending-import-status-${item.id}`}
                className="text-sm text-muted-foreground"
              >
                {summary}
              </p>
              <p className="text-xs text-muted-foreground">
                {t("pendingImports.library")} {libraryLabel}
              </p>
            </div>
          </div>
          <div className="flex flex-col gap-2 sm:flex-row">
            {isResolvableConflict(item) && onResolveConflict ? (
              <>
                <Button
                  id={`pending-import-conflict-adopt-${item.id}`}
                  size="sm"
                  variant="outline"
                  disabled={isBusy || conflictBusy}
                  onClick={() => onResolveConflict(item, "ADOPT_ALL")}
                >
                  {t("pendingImports.conflict.adoptAll")}
                </Button>
                <Button
                  id={`pending-import-conflict-keep-one-${item.id}`}
                  size="sm"
                  variant="outline"
                  disabled={isBusy || conflictBusy}
                  onClick={() => onResolveConflict(item, "KEEP_ONE")}
                >
                  {t("pendingImports.conflict.keepOne")}
                </Button>
              </>
            ) : null}
            {canFixMatch ? (
              <Button
                type="button"
                size="sm"
                id={`pending-import-fix-match-${item.id}`}
                variant={isActive ? "secondary" : "outline"}
                onClick={() => onOpenSearch(item)}
                disabled={isBusy || conflictBusy}
              >
                <ScanSearch className="mr-2 h-4 w-4" />
                {t("title.fixMatchAction")}
              </Button>
            ) : null}
            {isLayoutChoice &&
            item.status === "PENDING" &&
            onChooseLibraryNumbering ? (
              <>
                <Button
                  type="button"
                  size="sm"
                  id={`pending-import-layout-official-${item.id}`}
                  variant="outline"
                  disabled={isBusy}
                  onClick={() => onChooseLibraryNumbering(item, "OFFICIAL")}
                >
                  {t("pendingImports.layoutChoice.official")}
                </Button>
                <Button
                  type="button"
                  size="sm"
                  id={`pending-import-layout-community-${item.id}`}
                  variant="outline"
                  disabled={isBusy}
                  onClick={() => onChooseLibraryNumbering(item, "COMMUNITY")}
                >
                  {t("pendingImports.layoutChoice.community")}
                </Button>
              </>
            ) : null}
            {canAssignEpisode ? (
              <Button
                type="button"
                size="sm"
                id={`pending-import-assign-episode-${item.id}`}
                onClick={() => onAssignEpisode?.(item)}
                disabled={isBusy}
              >
                {t("episodeAssign.action")}
              </Button>
            ) : null}
            {canSearchOrBind ? (
              <Button
                type="button"
                size="sm"
                id={
                  item.titleId
                    ? `pending-import-bind-episodes-${item.id}`
                    : `pending-import-search-${item.id}`
                }
                variant={isActive ? "secondary" : "default"}
                onClick={() => onOpenSearch(item)}
                disabled={isBusy}
              >
                {item.titleId ? null : <Search className="mr-2 h-4 w-4" />}
                {item.titleId
                  ? t("pendingImports.bindEpisodes")
                  : t("pendingImports.searchAction")}
              </Button>
            ) : null}
            {item.status === "PENDING" ? (
              <Button
                type="button"
                size="sm"
                id={`pending-import-ignore-${item.id}`}
                variant="destructive"
                onClick={() => onRequestIgnore(item)}
                disabled={isBusy}
              >
                {t("pendingImports.ignore")}
              </Button>
            ) : null}
          </div>
        </div>
      </CardHeader>
      <CardContent className="space-y-3 text-sm">
        <div>
          <span className="font-medium text-foreground">
            {t("pendingImports.path")}:
          </span>{" "}
          <span className="break-all font-[family-name:var(--font-code)] text-muted-foreground">
            {item.path}
          </span>
        </div>
        {item.titleId ? (
          <div>
            <span className="font-medium text-foreground">
              {t("pendingImports.knownTitle")}
            </span>{" "}
            {knownTitleHref ? (
              <Link
                to={knownTitleHref}
                className="break-all text-foreground underline-offset-4 hover:underline"
              >
                {knownTitleLabel}
              </Link>
            ) : (
              <span className="break-all text-muted-foreground">
                {knownTitleLabel}
              </span>
            )}
          </div>
        ) : null}
        {isOwnershipConflict ? (
          <p
            className="rounded-lg border border-border/80 bg-background/60 p-3 text-sm text-muted-foreground"
            data-ui="pending-import-ownership-conflict-help"
          >
            {isInvalidOwnership
              ? t("pendingImports.invalidOwnershipHelp")
              : isFolderOwnershipChange
                ? t("pendingImports.folderOwnershipChangedHelp")
                : t(
                    isResolvableConflict(item)
                      ? "pendingImports.conflict.ownershipHelp"
                      : "pendingImports.ownershipConflictHelp",
                    {
                      folder: item.titleFolderPath,
                    },
                  )}
          </p>
        ) : null}
        {isActive && (canSearchOrBind || canFixMatch) ? (
          <div className="space-y-3 rounded-lg border border-border/80 bg-background/60 p-3">
            {!showsTitleSearch ? (
              <>
                {bindingLoading ? (
                  <div className="flex items-center gap-2 text-sm text-muted-foreground">
                    <LoadingMark className="h-4 w-4" />
                    {t("pendingImports.loadingEpisodeBindings")}
                  </div>
                ) : null}
                {bindingError ? (
                  <div className="text-sm text-destructive">{bindingError}</div>
                ) : null}
                {bindingPreview ? (
                  <div className="space-y-4">
                    <div className="space-y-1">
                      <div className="text-sm font-medium text-foreground">
                        {bindingPreview.title.name}
                      </div>
                      <div className="text-xs text-muted-foreground">
                        {bindingPreview.file.fileName}
                      </div>
                      <div className="text-xs text-muted-foreground">
                        {t("pendingImports.parsedHints")}
                        {bindingPreview.file.parsedSeason != null
                          ? t("pendingImports.parsedHintSeason", {
                              season: bindingPreview.file.parsedSeason,
                            })
                          : ""}
                        {bindingPreview.file.parsedEpisodes.length > 0
                          ? t("pendingImports.parsedHintEpisodes", {
                              episodes:
                                bindingPreview.file.parsedEpisodes.join(", "),
                            })
                          : ""}
                        {bindingPreview.file.parsedAbsoluteNumbers.length > 0
                          ? t("pendingImports.parsedHintAbsolute", {
                              absolute:
                                bindingPreview.file.parsedAbsoluteNumbers.join(
                                  ", ",
                                ),
                            })
                          : ""}
                      </div>
                    </div>

                    <div className="flex flex-wrap gap-2">
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={isBusy}
                        onClick={() => {
                          const suggestedEpisodeIds =
                            bindingPreview.file.suggestedEpisodeIds;
                          onSetSelectedEpisodeIds(suggestedEpisodeIds);
                          onSetExpandedBindingSeasonKeys(
                            bindingSeasonKeysForSelection(
                              bindingPreview.availableEpisodes,
                              suggestedEpisodeIds,
                            ),
                          );
                        }}
                      >
                        {t("pendingImports.useSuggested")}
                      </Button>
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={isBusy}
                        onClick={() => {
                          onSetSelectedEpisodeIds([]);
                          onSetExpandedBindingSeasonKeys([]);
                        }}
                      >
                        {t("label.clear")}
                      </Button>
                    </div>

                    <div className="space-y-4">
                      {bindingGroups.map(([seasonKey, episodes]) => {
                        const seasonOpen =
                          expandedBindingSeasonKeys.includes(seasonKey);
                        return (
                          <Collapsible
                            key={seasonKey}
                            open={seasonOpen}
                            onOpenChange={(open) =>
                              onSetExpandedBindingSeasonKeys((current) =>
                                open
                                  ? current.includes(seasonKey)
                                    ? current
                                    : [...current, seasonKey]
                                  : current.filter((key) => key !== seasonKey),
                              )
                            }
                            className="space-y-2"
                          >
                            <div className="flex items-center justify-between gap-3">
                              <CollapsibleTrigger asChild>
                                <button
                                  type="button"
                                  className="flex min-w-0 items-center gap-2 text-left text-sm font-medium text-foreground"
                                >
                                  <ChevronDown
                                    className={`h-4 w-4 shrink-0 transition-transform ${
                                      seasonOpen ? "rotate-0" : "-rotate-90"
                                    }`}
                                  />
                                  <span>
                                    {seasonKey === "specials"
                                      ? t("pendingImports.specials")
                                      : t("pendingImports.seasonNumber", {
                                          number: seasonKey,
                                        })}
                                  </span>
                                </button>
                              </CollapsibleTrigger>
                              <Button
                                type="button"
                                size="sm"
                                variant="ghost"
                                disabled={isBusy}
                                onClick={() => {
                                  onSetSelectedEpisodeIds((current) => {
                                    const next = new Set(current);
                                    for (const episode of episodes) {
                                      next.add(episode.id);
                                    }
                                    return Array.from(next);
                                  });
                                  onSetExpandedBindingSeasonKeys((current) =>
                                    current.includes(seasonKey)
                                      ? current
                                      : [...current, seasonKey],
                                  );
                                }}
                              >
                                {t("pendingImports.selectSeason")}
                              </Button>
                            </div>
                            <CollapsibleContent>
                              <div className="space-y-2 rounded-md border border-border/70 p-3">
                                {episodes.map((episode) => {
                                  const episodeDisplay =
                                    formatBindingEpisodeDisplay(episode);
                                  return (
                                    <label
                                      key={episode.id}
                                      className="flex items-start gap-3 text-sm text-foreground"
                                    >
                                      <Checkbox
                                        checked={selectedEpisodeIds.includes(
                                          episode.id,
                                        )}
                                        onCheckedChange={(checked) =>
                                          onToggleEpisodeSelection(
                                            episode.id,
                                            Boolean(checked),
                                          )
                                        }
                                        disabled={isBusy}
                                      />
                                      <span className="min-w-0">
                                        {episodeDisplay.showSeparateLabel ? (
                                          <>
                                            <span className="font-medium">
                                              {episodeDisplay.key}
                                            </span>
                                            <span className="ml-2 text-muted-foreground">
                                              {episodeDisplay.label}
                                            </span>
                                          </>
                                        ) : (
                                          <span>
                                            {episodeDisplay.key ??
                                              episodeDisplay.label}
                                          </span>
                                        )}
                                      </span>
                                    </label>
                                  );
                                })}
                              </div>
                            </CollapsibleContent>
                          </Collapsible>
                        );
                      })}
                    </div>

                    <div className="flex justify-end">
                      <Button
                        type="button"
                        id={`pending-import-bind-selected-${item.id}`}
                        disabled={isBusy || selectedEpisodeIds.length === 0}
                        onClick={() => void onBind()}
                      >
                        {isResolving ? (
                          <LoadingMark className="mr-2 h-4 w-4" />
                        ) : null}
                        {t("pendingImports.bindSelectedEpisodes")}
                      </Button>
                    </div>
                  </div>
                ) : null}
              </>
            ) : (
              <>
                <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                  <Input
                    id={`pending-import-search-query-${item.id}`}
                    enterKeyHint="search"
                    autoCapitalize="none"
                    autoCorrect="off"
                    spellCheck={false}
                    className="min-w-0 flex-1"
                    value={searchQuery}
                    onChange={(event) =>
                      onSearchQueryChange(event.target.value)
                    }
                    placeholder={t("pendingImports.searchPlaceholder")}
                    disabled={isBusy}
                  />
                  <div className="flex items-center gap-2">
                    <Input
                      id={`pending-import-search-year-${item.id}`}
                      type="number"
                      inputMode="numeric"
                      enterKeyHint="search"
                      min={1888}
                      max={2100}
                      className="w-28"
                      value={searchYear == null ? "" : String(searchYear)}
                      onChange={(event) => {
                        const raw = event.target.value.trim();
                        if (!raw) {
                          onSearchYearChange(null);
                          return;
                        }
                        const parsed = Number.parseInt(raw, 10);
                        onSearchYearChange(
                          Number.isNaN(parsed) ? null : parsed,
                        );
                      }}
                      placeholder={t("pendingImports.searchYearPlaceholder")}
                      aria-label={t("pendingImports.searchYearLabel")}
                      disabled={isBusy}
                    />
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      id={`pending-import-search-year-clear-${item.id}`}
                      onClick={() => onSearchYearChange(null)}
                      disabled={isBusy || searchYear == null}
                    >
                      {t("pendingImports.searchYearClear")}
                    </Button>
                  </div>
                </div>

                <p
                  className="text-xs text-muted-foreground"
                  data-ui="pending-import-search-year-hint"
                >
                  {t("pendingImports.searchYearHint")}
                </p>

                {searching ? (
                  <div
                    className="flex items-center gap-2 text-sm text-muted-foreground"
                    data-ui="pending-import-search-pending"
                  >
                    <LoadingMark className="h-4 w-4" />
                    {t("pendingImports.searching")}
                  </div>
                ) : null}

                {!searching && searchError ? (
                  <div
                    className="text-sm text-destructive"
                    data-ui="pending-import-search-error"
                  >
                    {t("pendingImports.searchRequestFailed", {
                      error: searchError,
                    })}
                  </div>
                ) : null}

                {!searching &&
                !searchError &&
                searchQuery.trim() &&
                searchResults.length === 0 ? (
                  <div
                    className="text-sm text-muted-foreground"
                    data-ui="pending-import-search-empty"
                  >
                    {t("pendingImports.noSearchResults")}
                  </div>
                ) : null}

                <div className="space-y-3">
                  {searchResults.map((result) => {
                    const alreadyInLibrary = Boolean(result.existingTitleId);

                    return (
                      <div
                        key={`${item.id}-${result.smgId ?? result.tvdbId ?? result.name}`}
                        className="flex gap-3 rounded-lg border border-border bg-card/40 p-3"
                        data-ui="pending-import-search-result"
                        data-pending-import-id={item.id}
                        data-tvdb-id={result.tvdbId ?? ""}
                        data-smg-id={
                          result.smgId == null ? "" : String(result.smgId)
                        }
                        data-title-name={result.name}
                        data-existing-title-id={result.existingTitleId ?? ""}
                      >
                        <div className="h-24 w-16 flex-none overflow-hidden rounded-md border border-border bg-muted">
                          {result.posterUrl ? (
                            <TitlePoster
                              src={result.posterUrl}
                              alt={result.name}
                            />
                          ) : null}
                        </div>
                        <div className="min-w-0 flex-1 space-y-1">
                          <div className="flex flex-wrap items-center gap-2">
                            <span className="font-medium text-foreground">
                              {result.name}
                            </span>
                            {result.year ? (
                              <span className="text-xs text-muted-foreground">
                                {result.year}
                              </span>
                            ) : null}
                            <span className="text-xs text-muted-foreground">
                              {result.smgId != null
                                ? `SMG ${result.smgId}`
                                : `TVDB ${result.tvdbId}`}
                            </span>
                            {alreadyInLibrary ? (
                              <span
                                className="rounded-full border border-border bg-muted px-2 py-0.5 text-xs text-muted-foreground"
                                data-ui="pending-import-already-in-library"
                              >
                                {t("pendingImports.alreadyInLibrary")}
                              </span>
                            ) : null}
                          </div>
                          {result.status ? (
                            <div className="text-xs text-muted-foreground">
                              {result.status}
                            </div>
                          ) : null}
                          {result.overview ? (
                            <p className="line-clamp-3 text-sm text-muted-foreground">
                              {result.overview}
                            </p>
                          ) : null}
                        </div>
                        <div className="flex flex-none items-start">
                          <Button
                            type="button"
                            size="sm"
                            id={`pending-import-search-${
                              alreadyInLibrary ? "attach" : "match"
                            }-${item.id}-${result.smgId ?? result.tvdbId}`}
                            data-ui={
                              alreadyInLibrary
                                ? "pending-import-search-attach"
                                : "pending-import-search-match"
                            }
                            variant={alreadyInLibrary ? "secondary" : "default"}
                            onClick={() =>
                              void onResolve(
                                result,
                                alreadyInLibrary
                                  ? { attachToExistingTitle: true }
                                  : undefined,
                              )
                            }
                            disabled={isBusy}
                          >
                            {alreadyInLibrary
                              ? t("pendingImports.attachToExistingTitle")
                              : t("pendingImports.match")}
                          </Button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              </>
            )}

            <div className="flex justify-end">
              <Button
                type="button"
                variant="ghost"
                onClick={onClearActiveItem}
                disabled={isBusy}
              >
                {t("label.cancel")}
              </Button>
            </div>
          </div>
        ) : null}
      </CardContent>
    </Card>
  );
});

function bindingSeasonKeyForEpisode(
  episode: PendingImportBindingEpisode,
): string {
  return episode.seasonNumber?.trim() || "specials";
}

function bindingSeasonKeysForSelection(
  episodes: PendingImportBindingEpisode[],
  selectedEpisodeIds: string[],
): string[] {
  if (selectedEpisodeIds.length === 0) {
    return [];
  }

  const selectedIds = new Set(selectedEpisodeIds);
  const expandedKeys = new Set<string>();
  for (const episode of episodes) {
    if (selectedIds.has(episode.id)) {
      expandedKeys.add(bindingSeasonKeyForEpisode(episode));
    }
  }
  return Array.from(expandedKeys);
}
