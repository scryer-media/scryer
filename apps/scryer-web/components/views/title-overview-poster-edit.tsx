import * as React from "react";
import {
  Edit,
} from "lucide-react";

import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";

/**
 * The poster on a title overview, with a shortcut into the title's artwork
 * settings. A pointer that can hover sees a pencil over the dimmed poster on
 * hover or keyboard focus; a touch screen shows a small pencil badge in the
 * corner instead. It covers the "No poster" placeholder as well.
 */
export function TitleOverviewPosterEdit({
  onEdit,
  disabled = false,
  className,
  children,
}: {
  onEdit: () => void;
  disabled?: boolean;
  /** Sizing and rounding for the wrapper; the shortcut follows its corners. */
  className?: string;
  children: React.ReactNode;
}) {
  const t = useTranslate();
  const label = t("titleArtwork.changeArtwork");

  return (
    <div className={cn("relative", className)}>
      {children}
      <button
        id="title-overview-poster-edit"
        type="button"
        aria-label={label}
        title={label}
        disabled={disabled}
        onClick={onEdit}
        className={cn(
          "touch-target absolute inset-0 flex items-center justify-center rounded-[inherit] bg-black/0 text-white opacity-0 transition-[opacity,background-color] duration-150 motion-reduce:transition-none",
          "hover:bg-black/40 hover:opacity-100 focus-visible:bg-black/40 focus-visible:opacity-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-[var(--scry-accent-ring)]",
          "disabled:pointer-events-none disabled:opacity-0",
          "[@media(hover:none)]:inset-auto [@media(hover:none)]:bottom-2 [@media(hover:none)]:right-2 [@media(hover:none)]:size-9 [@media(hover:none)]:rounded-full [@media(hover:none)]:bg-black/60 [@media(hover:none)]:opacity-100 [@media(hover:none)]:ring-1 [@media(hover:none)]:ring-white/25 [@media(hover:none)]:disabled:opacity-50",
        )}
      >
        <span
          aria-hidden="true"
          className="flex size-11 items-center justify-center rounded-full bg-black/55 shadow-[0_4px_14px_rgba(0,0,0,0.4)] ring-1 ring-white/25 [@media(hover:none)]:size-auto [@media(hover:none)]:bg-transparent [@media(hover:none)]:shadow-none [@media(hover:none)]:ring-0"
        >
          <Edit className="size-5 [@media(hover:none)]:size-4" />
        </span>
      </button>
    </div>
  );
}
