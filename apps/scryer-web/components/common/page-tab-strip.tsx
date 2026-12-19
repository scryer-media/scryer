import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

/// The tab row across the top of a page: the tabs centred over the page's
/// bottom rule in one row, and any page actions at the row's right end.
/// Every page's tabs go through this so they sit the same way everywhere.
export function PageTabStrip({
  id,
  ariaLabel,
  actions,
  className,
  children,
}: {
  id?: string;
  ariaLabel: string;
  actions?: ReactNode;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div
      data-slot="page-tab-row"
      className={cn(
        "grid grid-cols-1 items-end gap-3 border-b border-[var(--scry-border3)] sm:grid-cols-[1fr_minmax(0,auto)_1fr]",
        className,
      )}
    >
      <div
        id={id}
        data-slot="page-tab-strip"
        role="tablist"
        aria-label={ariaLabel}
        // One row that scrolls sideways when the tabs do not fit. The auto
        // margins centre the tabs when they fit and, unlike justify-center,
        // leave every tab reachable when they overflow.
        className="relative top-px flex min-h-12 gap-x-1 overflow-x-auto xl:gap-x-2 [scrollbar-width:none] sm:col-start-2 [&>:first-child]:ms-auto [&>:last-child]:me-auto"
      >
        {children}
      </div>
      {actions ? (
        <div className="order-first flex flex-wrap items-center justify-end gap-2 sm:order-none sm:col-start-3 sm:pb-2">
          {actions}
        </div>
      ) : null}
    </div>
  );
}
