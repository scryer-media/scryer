import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

/// The tab row across the top of a page: the tabs centred over the page's
/// bottom rule, and any page actions at the row's right end. Every page's
/// tabs go through this so they sit the same way everywhere.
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
      className={cn(
        "grid grid-cols-1 items-end gap-3 border-b border-[var(--scry-border3)] sm:grid-cols-[1fr_auto_1fr]",
        className,
      )}
    >
      <div
        id={id}
        role="tablist"
        aria-label={ariaLabel}
        className="relative top-px flex min-h-12 flex-wrap justify-center gap-x-2 sm:col-start-2"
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
