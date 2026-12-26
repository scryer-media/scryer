import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/lib/utils";
import {
  PANEL_BODY_CLASS,
  PANEL_CLASS,
  PANEL_FLUSH_BODY_CLASS,
  PANEL_HEADER_CLASS,
  PANEL_TITLE_CLASS,
} from "@/lib/utils/panel-styles";

type PanelProps = Omit<ComponentProps<"section">, "title"> & {
  /** Shown in the header strip. With no title, actions or description the panel has no header. */
  title?: ReactNode;
  description?: ReactNode;
  /** Controls at the right of the header. */
  actions?: ReactNode;
  /** No body padding, for a table that runs edge to edge under the header. */
  flush?: boolean;
  bodyClassName?: string;
};

/** A page section: the bordered surface every settings and system page is built from. */
export function Panel({
  title,
  description,
  actions,
  className,
  flush = false,
  bodyClassName,
  children,
  ...props
}: PanelProps) {
  const hasHeader = title != null || description != null || actions != null;
  return (
    <section className={cn(PANEL_CLASS, className)} {...props}>
      {hasHeader ? (
        <div
          className={cn(
            PANEL_HEADER_CLASS,
            "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
          )}
        >
          {/* The column is as wide as its title. The description adds no
              width of its own and wraps in the room the actions leave, so
              a long description never pushes the actions onto a new row. */}
          <div className="min-w-0 flex-auto space-y-1">
            {title != null ? (
              <h2 className={cn(PANEL_TITLE_CLASS, "flex items-center gap-2")}>
                {title}
              </h2>
            ) : null}
            {description != null ? (
              <div className="text-xs text-[var(--scry-muted3)] [contain:inline-size]">
                {description}
              </div>
            ) : null}
          </div>
          {actions != null ? (
            <div className="flex max-w-full shrink-0 flex-wrap items-center gap-2 pointer-coarse:gap-y-3">
              {actions}
            </div>
          ) : null}
        </div>
      ) : null}
      {children != null ? (
        <div
          className={cn(
            flush ? PANEL_FLUSH_BODY_CLASS : PANEL_BODY_CLASS,
            bodyClassName,
          )}
        >
          {children}
        </div>
      ) : null}
    </section>
  );
}
