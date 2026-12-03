import * as React from "react";
import { Star } from "lucide-react";
import { toast } from "sonner";
import { useClient } from "urql";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { useSearchContext } from "@/lib/context/search-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  uiSettingsInputFromSettings,
  useUiSettings,
} from "@/lib/context/ui-settings-context";
import { useFacets } from "@/lib/facets/use-facets";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  deleteSavedFilter,
  savedFilterScopeForFacet,
  setDefaultSavedFilter,
  updateSavedFilter,
  useSavedFiltersByScope,
} from "@/lib/hooks/use-saved-filters";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import {
  catalogFilterConditionCount,
  catalogFiltersFromSaved,
} from "@/lib/utils/catalog-filter-persistence";
import {
  discoveryFilterConditionCount,
  discoveryFiltersFromSaved,
} from "@/lib/utils/discovery-filter-state";
import {
  calendarFilterConditionCount,
  historyFilterConditionCount,
  normalizeCalendarFilters,
  normalizeHistoryFilters,
  normalizeWantedFilters,
  pageFiltersFromSaved,
  wantedFilterConditionCount,
} from "@/lib/utils/page-filter-state";

/** How many conditions a saved filter holds, or null when it is unreadable. */
function savedConditionCount(
  scope: SavedFilterScope,
  conditions: unknown,
): number | null {
  if (scope === "DISCOVER") {
    const saved = discoveryFiltersFromSaved(conditions);
    return saved ? discoveryFilterConditionCount(saved) : null;
  }
  if (scope === "WANTED") {
    const saved = pageFiltersFromSaved(conditions, normalizeWantedFilters);
    return saved ? wantedFilterConditionCount(saved) : null;
  }
  if (scope === "CALENDAR") {
    const saved = pageFiltersFromSaved(conditions, normalizeCalendarFilters);
    return saved ? calendarFilterConditionCount(saved) : null;
  }
  if (scope === "HISTORY") {
    const saved = pageFiltersFromSaved(conditions, normalizeHistoryFilters);
    return saved ? historyFilterConditionCount(saved) : null;
  }
  const saved = catalogFiltersFromSaved(conditions);
  return saved ? catalogFilterConditionCount(saved) : null;
}

/** Longest name the server accepts for a saved filter. */
const MAX_SAVED_FILTER_NAME_CHARS = 120;

const CARD_CLASS =
  "space-y-4 rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] p-5 shadow-[0_10px_24px_rgba(0,0,0,0.16)]";

/** Settings > Profile card that lists and manages the user's saved filters. */
export function SavedFiltersProfileCard() {
  const t = useTranslate();
  const client = useClient();
  const { facets } = useFacets();
  const { catalogConfigLoaded, librariesByFacet, requestableLibrariesByFacet } =
    useSearchContext();
  const { uiSettings, uiSettingsLoaded, setUiSettings, saveUiSettings } =
    useUiSettings();
  // Discover filters are listed unless the user can discover nothing: no
  // visible facet has a library they manage or can request into.
  const discoverable =
    !catalogConfigLoaded ||
    facets.some(
      (facet) =>
        (librariesByFacet[facet.id] ?? []).length > 0 ||
        (requestableLibrariesByFacet[facet.id] ?? []).length > 0,
    );
  const scopes = React.useMemo(
    () => [
      ...facets.map((facet) => ({
        scope: savedFilterScopeForFacet(facet.id),
        label: t(facet.navLabelKey),
      })),
      ...(discoverable
        ? [{ scope: "DISCOVER" as const, label: t("nav.discovery") }]
        : []),
      { scope: "WANTED" as const, label: t("nav.wanted") },
      { scope: "CALENDAR" as const, label: t("nav.calendar") },
      { scope: "HISTORY" as const, label: t("history.title") },
    ],
    [discoverable, facets, t],
  );
  const snapshots = useSavedFiltersByScope(scopes.map((entry) => entry.scope));
  const [renaming, setRenaming] = React.useState<string | null>(null);
  // The filter whose rename is still open. Enter, Escape and the blur that
  // follows each close it, and only the first of them counts.
  const openRename = React.useRef<string | null>(null);
  const [draft, setDraft] = React.useState("");
  const [confirmingDelete, setConfirmingDelete] = React.useState<string | null>(
    null,
  );
  const [busyId, setBusyId] = React.useState<string | null>(null);
  const [savingRestore, setSavingRestore] = React.useState(false);

  const fail = (error: unknown, fallbackKey: string) =>
    toast.error(userFacingGraphQlErrorMessage(error, t(fallbackKey), t));

  const changeRestore = async (restoreLastCatalogFilters: boolean) => {
    if (!uiSettingsLoaded || savingRestore) return;
    const previous = uiSettings;
    setSavingRestore(true);
    setUiSettings({ ...uiSettings, restoreLastCatalogFilters });
    try {
      const result = await saveUiSettings((latest) => ({
        ...uiSettingsInputFromSettings(latest),
        restoreLastCatalogFilters,
      }));
      if (result.error || !result.data?.setMyUiSettings) {
        setUiSettings(previous);
        fail(result.error, "savedFilters.restoreFailed");
      }
    } catch (error) {
      setUiSettings(previous);
      fail(error, "savedFilters.restoreFailed");
    } finally {
      setSavingRestore(false);
    }
  };

  const startRename = (item: SavedFilterRecord) => {
    openRename.current = item.id;
    setDraft(item.name);
    setRenaming(item.id);
  };

  const cancelRename = () => {
    openRename.current = null;
    setRenaming(null);
  };

  const commitRename = async (item: SavedFilterRecord) => {
    if (openRename.current !== item.id) return;
    openRename.current = null;
    const trimmed = draft.trim();
    setRenaming(null);
    if (!trimmed || trimmed === item.name) return;
    setBusyId(item.id);
    const result = await updateSavedFilter(client, {
      id: item.id,
      name: trimmed,
    });
    setBusyId(null);
    if (!result.ok) fail(result.error, "savedFilters.saveFailed");
  };

  const toggleDefault = async (item: SavedFilterRecord) => {
    setBusyId(item.id);
    const result = await setDefaultSavedFilter(
      client,
      item.scope,
      item.isDefault ? null : item.id,
    );
    setBusyId(null);
    if (!result.ok) fail(result.error, "savedFilters.defaultFailed");
  };

  const remove = async (item: SavedFilterRecord) => {
    setConfirmingDelete(null);
    setBusyId(item.id);
    const result = await deleteSavedFilter(client, item);
    setBusyId(null);
    if (!result.ok) fail(result.error, "savedFilters.deleteFailed");
  };

  const anyItems = snapshots.some((snapshot) => snapshot.items.length > 0);
  const anyFailed = snapshots.some((snapshot) => snapshot.status === "error");

  return (
    <section id="settings-profile-saved-filters" className={CARD_CLASS}>
      <div className="space-y-1">
        <h3 className="text-[15px] font-semibold text-[var(--scry-ink2)]">
          {t("savedFilters.title")}
        </h3>
        <p className="text-sm text-[var(--scry-muted3)]">
          {t("savedFilters.description")}
        </p>
      </div>
      <label className="flex items-start gap-2.5 text-sm text-[var(--scry-body)]">
        <Checkbox
          checked={uiSettings.restoreLastCatalogFilters}
          disabled={!uiSettingsLoaded || savingRestore}
          onCheckedChange={(value) => void changeRestore(value === true)}
        />
        <span>{t("savedFilters.restoreLast")}</span>
      </label>
      {anyFailed ? (
        <p role="alert" className="text-sm text-[var(--scry-danger-text)]">
          {t("savedFilters.loadFailed")}
        </p>
      ) : null}
      {snapshots.map((snapshot) => {
        if (snapshot.items.length === 0) return null;
        const label =
          scopes.find((entry) => entry.scope === snapshot.scope)?.label ??
          snapshot.scope;
        return (
          <div key={snapshot.scope} className="space-y-2">
            <div className="text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
              {label}
            </div>
            {snapshot.items.map((item) => {
              const count = savedConditionCount(item.scope, item.conditions);
              const busy = busyId === item.id;
              return (
                <div
                  key={item.id}
                  className="flex flex-col gap-3 rounded-[12px] border border-[var(--scry-line2)] bg-[var(--scry-card2)] p-4 md:flex-row md:items-center md:justify-between"
                >
                  <div className="min-w-0 space-y-1">
                    {renaming === item.id ? (
                      <Input
                        autoFocus
                        value={draft}
                        maxLength={MAX_SAVED_FILTER_NAME_CHARS}
                        aria-label={t("savedFilters.renameAria")}
                        className="max-w-xs"
                        onChange={(event) => setDraft(event.target.value)}
                        onBlur={() => void commitRename(item)}
                        onKeyDown={(event) => {
                          if (event.key === "Enter") void commitRename(item);
                          if (event.key === "Escape") cancelRename();
                        }}
                      />
                    ) : (
                      <div className="flex flex-wrap items-center gap-2 font-medium text-[var(--scry-ink2)]">
                        <span className="break-words">{item.name}</span>
                        {item.isDefault ? (
                          <span className="inline-flex items-center gap-1 rounded-md bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 py-0.5 text-[11px] font-semibold text-[var(--scry-accent-text)]">
                            <Star
                              className="h-3 w-3 fill-current"
                              aria-hidden="true"
                            />
                            {t("savedFilters.defaultMarker")}
                          </span>
                        ) : null}
                      </div>
                    )}
                    <div className="text-sm text-[var(--scry-muted3)]">
                      {count === null
                        ? t("savedFilters.unreadable")
                        : count > 0
                          ? t("savedFilters.conditionCount", { count })
                          : t("savedFilters.noConditions")}
                      {item.view ? ` · ${t("savedFilters.keepsView")}` : ""}
                    </div>
                  </div>
                  <div className="flex shrink-0 flex-wrap gap-2">
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      disabled={busy}
                      onClick={() => void toggleDefault(item)}
                    >
                      {item.isDefault
                        ? t("savedFilters.clearDefault")
                        : t("savedFilters.makeDefault")}
                    </Button>
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      disabled={busy}
                      onClick={() => startRename(item)}
                    >
                      {t("savedFilters.rename")}
                    </Button>
                    {confirmingDelete === item.id ? (
                      <>
                        <Button
                          type="button"
                          variant="destructive"
                          size="sm"
                          disabled={busy}
                          onClick={() => void remove(item)}
                        >
                          {t("savedFilters.confirmDelete")}
                        </Button>
                        <Button
                          type="button"
                          variant="outline"
                          size="sm"
                          onClick={() => setConfirmingDelete(null)}
                        >
                          {t("label.cancel")}
                        </Button>
                      </>
                    ) : (
                      <Button
                        type="button"
                        variant="destructive"
                        size="sm"
                        disabled={busy}
                        onClick={() => setConfirmingDelete(item.id)}
                      >
                        {t("label.delete")}
                      </Button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        );
      })}
      {!anyItems &&
      snapshots.every((snapshot) => snapshot.status === "loaded") ? (
        <p className="text-sm text-[var(--scry-muted3)]">
          {t("savedFilters.empty")}
        </p>
      ) : null}
    </section>
  );
}
