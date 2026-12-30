import * as React from "react";
import { SlidersHorizontal } from "lucide-react";

import { PopoverOrSheet } from "@/components/ui/bottom-sheet";
import {
  CatalogSavedFiltersBar,
  type CatalogSavedFiltersBinding,
} from "@/components/views/media-content/catalog-saved-filters-bar";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";

/**
 * The Filters button on Wanted, Calendar and History, and on phones on Files
 * and missing subtitles: it opens the page's conditions, and its saved filters
 * where the page has them, beside the page's own controls.
 */
export function PageFilterBuilder({
  count,
  compact = false,
  className,
  onClear,
  binding,
  children,
}: {
  /** Conditions applied now, shown on the button. */
  count: number;
  /** Icon and count only, for toolbars with no room for the label. */
  compact?: boolean;
  className?: string;
  onClear: () => void;
  /** Left out on a page that has no saved filters. */
  binding?: CatalogSavedFiltersBinding;
  children: React.ReactNode;
}) {
  const t = useTranslate();
  const label = t("pageFilters.button");
  return (
    <PopoverOrSheet
      title={label}
      align="start"
      className="z-[80] max-h-[min(72dvh,680px)] w-[min(27rem,calc(100vw-2rem))] overflow-y-auto p-4"
      action={
        <button
          type="button"
          onClick={onClear}
          className="touch-target text-xs font-semibold text-[var(--scry-accent-ring)] hover:underline"
        >
          {t("pageFilters.clearAll")}
        </button>
      }
      trigger={
        <button
          id="page-filters-open"
          type="button"
          title={compact ? label : undefined}
          data-testid="page-filter-builder"
          className={cn(
            "touch-target inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-inset)] px-3 text-[13px] font-medium text-[var(--scry-body)] transition hover:border-[rgba(var(--scry-accent-rgb),0.48)]",
            className,
          )}
        >
          <SlidersHorizontal className="h-4 w-4" aria-hidden="true" />
          {compact ? <span className="sr-only">{label}</span> : label}
          {count > 0 ? (
            <span className="rounded-full bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 py-px text-[10.5px] font-bold text-[var(--scry-accent-text)]">
              {count}
            </span>
          ) : null}
        </button>
      }
    >
      {binding ? <CatalogSavedFiltersBar binding={binding} /> : null}
      {children}
    </PopoverOrSheet>
  );
}
