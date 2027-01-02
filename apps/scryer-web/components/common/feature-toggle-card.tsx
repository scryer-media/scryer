import type { LucideIcon } from "lucide-react";

import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

type FeatureToggleCardProps = {
  /** Id of the switch; the card's label points at it. */
  id: string;
  icon: LucideIcon;
  label: string;
  checked: boolean;
  disabled?: boolean;
  /** Why the switch cannot be changed, shown under the name. */
  lockedReason?: string;
  /** Identity colors for the icon tile; the accent when omitted. */
  tone?: { color: string; background: string; border: string };
  /** One or two sentences on what the part does; shown by `compact` only. */
  description?: string;
  /** `compact` is a small card: icon and switch, name, description. `tile` when omitted. */
  layout?: "tile" | "compact";
  onChange: (checked: boolean) => void;
};

const ACCENT_TONE = {
  color: "var(--scry-accent)",
  background: "rgba(var(--scry-accent-rgb), 0.12)",
  border: "rgba(var(--scry-accent-rgb), 0.35)",
};

/**
 * One switchable part of the app as a card: a large icon, its name and a
 * large switch. Laid out by `FeatureToggleGrid`.
 */
export function FeatureToggleCard({
  id,
  icon: Icon,
  label,
  checked,
  disabled,
  lockedReason,
  tone = ACCENT_TONE,
  layout = "tile",
  description,
  onChange,
}: FeatureToggleCardProps) {
  if (layout === "compact") {
    return (
      <label
        htmlFor={id}
        data-slot="feature-toggle-card"
        data-state={checked ? "on" : "off"}
        className={cn(
          "flex flex-col gap-3 rounded-xl border border-border bg-card p-4 text-card-foreground transition-colors",
          disabled ? "cursor-default" : "cursor-pointer hover:border-ring/50",
          !checked && "bg-transparent",
        )}
      >
        <span className="flex items-center justify-between gap-3">
          <span
            aria-hidden
            className={cn(
              "flex size-10 shrink-0 items-center justify-center rounded-lg border transition-opacity",
              !checked && "opacity-50 grayscale",
            )}
            style={{
              color: tone.color,
              backgroundColor: tone.background,
              borderColor: tone.border,
            }}
          >
            <Icon className="size-5" strokeWidth={1.75} />
          </span>
          <Switch
            id={id}
            checked={checked}
            disabled={disabled}
            onCheckedChange={onChange}
          />
        </span>
        <span className="flex flex-col gap-1">
          <span
            className={cn(
              "text-sm font-semibold leading-tight",
              !checked && "text-muted-foreground",
            )}
          >
            {label}
          </span>
          {lockedReason ? (
            <span className="text-xs leading-relaxed text-muted-foreground">
              {lockedReason}
            </span>
          ) : null}
          {description ? (
            <span className="text-xs leading-relaxed text-muted-foreground">
              {description}
            </span>
          ) : null}
        </span>
      </label>
    );
  }
  return (
    <div
      data-slot="feature-toggle-card"
      data-state={checked ? "on" : "off"}
      className={cn(
        "flex min-h-28 flex-col justify-between gap-3 rounded-2xl border border-border bg-card p-3 @2xl:min-h-44 @2xl:gap-6 @2xl:p-5 text-card-foreground shadow-sm transition-colors",
        !checked && "border-dashed bg-transparent shadow-none",
      )}
    >
      <div className="flex items-start justify-between gap-3">
        <span
          aria-hidden
          className={cn(
            "flex size-12 shrink-0 items-center justify-center rounded-xl border transition-opacity @2xl:size-20 @2xl:rounded-2xl",
            !checked && "opacity-50 grayscale",
          )}
          style={{
            color: tone.color,
            backgroundColor: tone.background,
            borderColor: tone.border,
          }}
        >
          <Icon className="size-7 @2xl:size-11" strokeWidth={1.5} />
        </span>
        <Switch
          id={id}
          size="xl"
          checked={checked}
          disabled={disabled}
          onCheckedChange={onChange}
          aria-label={label}
        />
      </div>
      <div className="min-w-0 space-y-1">
        <label
          htmlFor={id}
          className={cn(
            "block text-sm font-semibold leading-tight @2xl:text-lg",
            !checked && "text-muted-foreground",
          )}
        >
          {label}
        </label>
        {lockedReason ? (
          <p className="text-xs leading-relaxed text-muted-foreground">
            {lockedReason}
          </p>
        ) : null}
      </div>
    </div>
  );
}

/**
 * Lays `FeatureToggleCard`s out, three to a row where the panel has the room
 * and two below that, so every group of them lines up with the next.
 */
export function FeatureToggleGrid({ children }: { children: React.ReactNode }) {
  return (
    <div className="@container">
      <div className="grid grid-cols-2 gap-3 @2xl:grid-cols-3 @2xl:gap-4">
        {children}
      </div>
    </div>
  );
}
