import * as React from "react";
import { BookmarkPlus, Star } from "lucide-react";
import { Link } from "react-router";
import { toast } from "@/components/ui/sonner";
import { useClient } from "urql";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  createSavedFilter,
  savedFilterScopeLabelKey,
  setActiveSavedFilterId,
  updateSavedFilter,
  useSavedFilters,
} from "@/lib/hooks/use-saved-filters";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import { cn } from "@/lib/utils";
import { savedFiltersBarId } from "@/lib/utils/dom-ids";
import { focusesFieldOnOpen } from "@/lib/utils/open-focus";
import { savedFilterConditionCount } from "@/lib/utils/saved-filter-conditions";

/** Longest name the server accepts for a saved filter. */
const MAX_SAVED_FILTER_NAME_CHARS = 120;

/** What a catalog, or Discover, lends its saved filters bar. */
export type CatalogSavedFiltersBinding = {
  scope: SavedFilterScope;
  /** What the shown filters ask for; equal signatures show the same titles. */
  signature: string;
  /**
   * A saved filter's signature here, whichever page it was saved on, or null
   * for one this version cannot read.
   */
  savedSignature: (record: SavedFilterRecord) => string | null;
  /** How many of a saved filter's conditions this page leaves out. */
  skipped: (record: SavedFilterRecord) => number;
  /** The conditions a saved filter stores for the shown filters. */
  conditions: () => Record<string, unknown>;
  /** The sort and layout a saved filter may keep; null when there is none. */
  view: Record<string, unknown> | null;
  /** Shows a saved filter's conditions, or no filters for null. */
  apply: (record: SavedFilterRecord | null) => void;
  /**
   * False for a readable filter the user cannot use here, such as one whose
   * facets are all hidden; it is shown but never applied. Absent means every
   * readable filter applies.
   */
  applicable?: (record: SavedFilterRecord) => boolean;
};

/** The box label for making a filter the one a page opens with. */
function openWithKey(scope: SavedFilterScope): string {
  switch (scope) {
    case "DISCOVER":
      return "savedFilters.openDiscoverWithThis";
    case "WANTED":
    case "CALENDAR":
    case "HISTORY":
    case "MOVIE_FILES":
    case "SERIES_FILES":
    case "ANIME_FILES":
      return "savedFilters.openPageWithThis";
    default:
      return "savedFilters.openWithThis";
  }
}

const CHIP_CLASS =
  "inline-flex max-w-full items-center gap-1.5 rounded-[8px] border px-2.5 py-1 text-xs font-semibold transition";
const CHIP_ON_CLASS =
  "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]";
const CHIP_OFF_CLASS =
  "border-[var(--scry-border2)] bg-well text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]";
const LINK_CLASS =
  "text-xs font-semibold text-[var(--scry-accent-ring)] hover:underline disabled:opacity-40";

/** Saved filters for one catalog, kept on the user's profile. */
export function CatalogSavedFiltersBar({
  binding,
  className,
}: {
  binding: CatalogSavedFiltersBinding;
  className?: string;
}) {
  const t = useTranslate();
  const client = useClient();
  const {
    scope,
    signature: currentSignature,
    savedSignature,
    skipped,
    conditions,
    view,
    apply,
    applicable,
  } = binding;
  const snapshot = useSavedFilters(scope);
  const active =
    snapshot.items.find((item) => item.id === snapshot.activeId) ?? null;
  const activeSignature = React.useMemo(
    () => (active ? savedSignature(active) : null),
    [active, savedSignature],
  );
  // A filter this version cannot read is never offered for overwriting.
  const dirty =
    active !== null &&
    activeSignature !== null &&
    activeSignature !== currentSignature;
  // Only a filter saved on this page is overwritten from it: one saved on
  // another page holds conditions this page cannot show.
  const updatable = active !== null && active.scope === scope;
  // A filter that asks for nothing is what "No saved filter" already is.
  const hasConditions =
    (savedFilterConditionCount(conditions(), scope) ?? 0) > 0;
  const activeSkipped = active ? skipped(active) : 0;

  const [saveOpen, setSaveOpen] = React.useState(false);
  const [name, setName] = React.useState("");
  const [asDefault, setAsDefault] = React.useState(false);
  const [keepView, setKeepView] = React.useState(true);
  const [busy, setBusy] = React.useState(false);
  // Set before the first await, so a second Enter or click in the same tick
  // cannot start another write; `busy` only updates on the next render.
  const writing = React.useRef(false);

  // A filter deleted elsewhere is no longer shown.
  React.useEffect(() => {
    if (
      snapshot.status === "loaded" &&
      snapshot.activeId !== null &&
      active === null
    ) {
      setActiveSavedFilterId(scope, null);
    }
  }, [active, scope, snapshot.activeId, snapshot.status]);

  const fail = (error: unknown, fallbackKey: string) =>
    toast.error(userFacingGraphQlErrorMessage(error, t(fallbackKey), t));

  const save = async () => {
    const trimmed = name.trim();
    if (!trimmed || !hasConditions || writing.current) return;
    writing.current = true;
    setBusy(true);
    const result = await createSavedFilter(client, {
      scope,
      name: trimmed,
      conditions: conditions(),
      view: keepView ? view : null,
      isDefault: asDefault,
    }).finally(() => {
      writing.current = false;
      setBusy(false);
    });
    if (!result.ok) {
      if (!result.superseded) fail(result.error, "savedFilters.saveFailed");
      return;
    }
    if (!result.record) {
      fail(null, "savedFilters.saveFailed");
      return;
    }
    setActiveSavedFilterId(scope, result.record.id);
    setSaveOpen(false);
    setName("");
    setAsDefault(false);
    setKeepView(true);
  };

  const update = async () => {
    if (!active || !updatable || !hasConditions || writing.current) return;
    writing.current = true;
    setBusy(true);
    const result = await updateSavedFilter(client, {
      id: active.id,
      conditions: conditions(),
      // A filter that kept a view keeps the current one.
      ...(active.view && view ? { view } : {}),
    }).finally(() => {
      writing.current = false;
      setBusy(false);
    });
    if (!result.ok && !result.superseded) {
      fail(result.error, "savedFilters.saveFailed");
    }
  };

  return (
    <div
      id={savedFiltersBarId(scope)}
      className={cn("mb-4", className)}
      data-testid="catalog-saved-filters"
    >
      <div className="mb-2 flex items-center justify-between gap-2">
        <span className="text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
          {t("savedFilters.mine")}
        </span>
        <Link
          to="/settings/profile#settings-profile-saved-filters"
          className={LINK_CLASS}
        >
          {t("savedFilters.manage")}
        </Link>
      </div>
      {snapshot.status === "error" ? (
        <p
          role="alert"
          className="mb-2 text-[11.5px] text-[var(--scry-danger-text)]"
        >
          {t("savedFilters.loadFailed")}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-1.5">
        <button
          id={savedFiltersBarId(scope, "none")}
          type="button"
          aria-pressed={snapshot.activeId === null}
          onClick={() => {
            setActiveSavedFilterId(scope, null);
            apply(null);
          }}
          className={cn(
            CHIP_CLASS,
            snapshot.activeId === null ? CHIP_ON_CLASS : CHIP_OFF_CLASS,
          )}
        >
          {t("savedFilters.none")}
        </button>
        {snapshot.items.map((item) => {
          const unreadable = savedSignature(item) === null;
          const unusable =
            !unreadable && applicable ? !applicable(item) : false;
          const elsewhere = item.scope !== scope;
          return (
            <button
              key={item.id}
              id={savedFiltersBarId(scope, "item", item.id)}
              type="button"
              aria-pressed={snapshot.activeId === item.id}
              disabled={unreadable || unusable}
              title={
                unreadable
                  ? t("savedFilters.unreadable")
                  : unusable
                    ? t("savedFilters.notApplicable")
                    : undefined
              }
              onClick={() => {
                setActiveSavedFilterId(scope, item.id);
                apply(item);
              }}
              className={cn(
                CHIP_CLASS,
                snapshot.activeId === item.id ? CHIP_ON_CLASS : CHIP_OFF_CLASS,
                (unreadable || unusable) && "cursor-not-allowed opacity-50",
              )}
            >
              {item.defaultFor.includes(scope) ? (
                <Star
                  className="h-3 w-3 shrink-0 fill-current"
                  aria-label={t("savedFilters.defaultMarker")}
                />
              ) : null}
              <span className="truncate">{item.name}</span>
              {elsewhere ? (
                <span className="shrink-0 font-normal opacity-70">
                  · {t(savedFilterScopeLabelKey(item.scope))}
                </span>
              ) : null}
            </button>
          );
        })}
        <Popover open={saveOpen} onOpenChange={setSaveOpen}>
          <PopoverTrigger asChild>
            <button
              id={savedFiltersBarId(scope, "save-open")}
              type="button"
              className={cn(
                CHIP_CLASS,
                "border-dashed border-[var(--scry-border2)] text-[var(--scry-accent-ring)]",
              )}
            >
              <BookmarkPlus className="h-3.5 w-3.5" aria-hidden="true" />
              {t("savedFilters.save")}
            </button>
          </PopoverTrigger>
          <PopoverContent
            align="end"
            sideOffset={8}
            className="z-[90] w-[19rem] space-y-3 p-3.5"
          >
            <div>
              <div className="text-sm font-semibold text-[var(--scry-ink2)]">
                {t("savedFilters.saveTitle")}
              </div>
              <p className="mt-0.5 text-xs text-[var(--scry-muted3)]">
                {t(
                  hasConditions
                    ? "savedFilters.saveHint"
                    : "savedFilters.needsCondition",
                )}
              </p>
            </div>
            <Input
              id={savedFiltersBarId(scope, "name")}
              autoFocus={focusesFieldOnOpen()}
              value={name}
              maxLength={MAX_SAVED_FILTER_NAME_CHARS}
              aria-label={t("savedFilters.namePlaceholder")}
              placeholder={t("savedFilters.namePlaceholder")}
              onChange={(event) => setName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") void save();
              }}
            />
            <label className="flex items-start gap-2.5 text-xs text-[var(--scry-body)]">
              <Checkbox
                id={savedFiltersBarId(scope, "default")}
                checked={asDefault}
                onCheckedChange={(value) => setAsDefault(value === true)}
              />
              <span>{t(openWithKey(scope))}</span>
            </label>
            {view ? (
              <label className="flex items-start gap-2.5 text-xs text-[var(--scry-body)]">
                <Checkbox
                  id={savedFiltersBarId(scope, "keep-view")}
                  checked={keepView}
                  onCheckedChange={(value) => setKeepView(value === true)}
                />
                <span>{t("savedFilters.keepView")}</span>
              </label>
            ) : null}
            <div className="flex justify-end gap-2">
              <Button
                id={savedFiltersBarId(scope, "cancel")}
                type="button"
                variant="outline"
                size="sm"
                onClick={() => setSaveOpen(false)}
              >
                {t("label.cancel")}
              </Button>
              <Button
                id={savedFiltersBarId(scope, "save")}
                type="button"
                size="sm"
                disabled={!name.trim() || !hasConditions || busy}
                onClick={() => void save()}
              >
                {t("label.save")}
              </Button>
            </div>
          </PopoverContent>
        </Popover>
      </div>
      {active && !dirty && activeSkipped > 0 ? (
        <p className="mt-2 text-xs text-[var(--scry-muted3)]">
          {t("savedFilters.skippedHere", { count: activeSkipped })}
        </p>
      ) : null}
      {active && dirty ? (
        <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 rounded-[8px] border border-[var(--scry-border2)] bg-well px-2.5 py-1.5 text-xs text-[var(--scry-muted3)]">
          <span className="min-w-0 flex-1">{t("savedFilters.unsaved")}</span>
          {updatable ? (
            <button
              id={savedFiltersBarId(scope, "update")}
              type="button"
              className={LINK_CLASS}
              disabled={busy || !hasConditions}
              onClick={() => void update()}
            >
              {t("savedFilters.update")}
            </button>
          ) : null}
          <button
            id={savedFiltersBarId(scope, "save-as-new")}
            type="button"
            className={LINK_CLASS}
            onClick={() => setSaveOpen(true)}
          >
            {t("savedFilters.saveAsNew")}
          </button>
          <button
            id={savedFiltersBarId(scope, "revert")}
            type="button"
            className="touch-target text-xs font-semibold text-[var(--scry-text2)] hover:underline"
            onClick={() => apply(active)}
          >
            {t("savedFilters.revert")}
          </button>
        </div>
      ) : null}
    </div>
  );
}
