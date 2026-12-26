import * as React from "react";

import { cn } from "@/lib/utils";

type AddNewButtonProps = Omit<React.ComponentProps<"button">, "children"> & {
  /** Leading icon (e.g. FolderPlus, Plus). */
  icon: React.ComponentType<{ className?: string }>;
  /** Button label. */
  label: React.ReactNode;
  /** "header" fits the button in a panel's header strip. */
  size?: "default" | "header";
};

/**
 * Dashed, accent-tinted "add a new thing" affordance — a slightly oversized
 * button used to create a new item (root folder, library, channel, etc.).
 * Renders a bespoke button (not the shared Button primitive) so its bright
 * scryer-primary dashed border isn't overridden by a variant border color.
 */
export function AddNewButton({
  icon: Icon,
  label,
  onClick,
  disabled,
  id,
  type = "button",
  className,
  size = "default",
  ...props
}: AddNewButtonProps) {
  const header = size === "header";
  return (
    <button
      id={id}
      data-slot="add-new-button"
      type={type}
      onClick={onClick}
      disabled={disabled}
      {...props}
      className={cn(
        "touch-target inline-flex items-center justify-center whitespace-nowrap border-[1.5px] border-dashed border-[var(--scry-accent)]! bg-[rgba(var(--scry-accent-rgb),0.08)] font-semibold text-[var(--scry-accent)] transition-colors hover:bg-[rgba(var(--scry-accent-rgb),0.16)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)] disabled:pointer-events-none disabled:opacity-50 [&_svg]:shrink-0",
        header
          ? "h-8 gap-1.5 rounded-[9px] px-3 text-xs"
          : "h-11 gap-2 rounded-[11px] px-4 text-[13px]",
        className,
      )}
    >
      <Icon className={header ? "size-4" : "size-[18px]"} />
      {label}
    </button>
  );
}
