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
  /** Why the switch cannot be changed, shown as the card's tooltip. */
  lockedReason?: string;
  /** Identity colors for the icon tile; the accent when omitted. */
  tone?: { color: string; background: string; border: string };
  onChange: (checked: boolean) => void;
};

const ACCENT_TONE = {
  color: "var(--scry-accent)",
  background: "rgba(var(--scry-accent-rgb), 0.12)",
  border: "rgba(var(--scry-accent-rgb), 0.35)",
};

/**
 * One switchable part of the app as a card: a large icon, its name and a
 * large switch. Laid out by `FeatureToggleGrid`, four to a row on a wide
 * screen.
 */
export function FeatureToggleCard({
  id,
  icon: Icon,
  label,
  checked,
  disabled,
  lockedReason,
  tone = ACCENT_TONE,
  onChange,
}: FeatureToggleCardProps) {
  return (
    <div
      data-slot="feature-toggle-card"
      data-state={checked ? "on" : "off"}
      title={lockedReason}
      className={cn(
        "flex min-h-44 flex-col justify-between gap-6 rounded-2xl border border-border bg-card p-5 text-card-foreground shadow-sm transition-colors",
        !checked && "border-dashed bg-transparent shadow-none",
      )}
    >
      <div className="flex items-start justify-between gap-3">
        <span
          aria-hidden
          className={cn(
            "flex size-20 shrink-0 items-center justify-center rounded-2xl border transition-opacity",
            !checked && "opacity-50 grayscale",
          )}
          style={{
            color: tone.color,
            backgroundColor: tone.background,
            borderColor: tone.border,
          }}
        >
          <Icon className="size-11" strokeWidth={1.5} />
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
      <label
        htmlFor={id}
        className={cn(
          "text-lg font-semibold leading-tight",
          !checked && "text-muted-foreground",
        )}
      >
        {label}
      </label>
    </div>
  );
}

/** Lays `FeatureToggleCard`s out: one column on a phone, four on a wide screen. */
export function FeatureToggleGrid({ children }: { children: React.ReactNode }) {
  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
      {children}
    </div>
  );
}
