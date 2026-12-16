import type { ReactNode } from "react";
import { InfoHelp } from "@/components/common/info-help";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { TableHead, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";

/** The header row of a table inside a section card. */
export const SECTION_TABLE_HEAD_ROW_CLASS =
  "border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]";
/** A body row of a table inside a section card. */
export const SECTION_TABLE_ROW_CLASS =
  "border-[var(--scry-border3)] hover:bg-[var(--scry-rowHover)]";
/** The row under a table row that holds what its chevron opens. */
export const SECTION_TABLE_DETAIL_ROW_CLASS =
  "border-[var(--scry-border3)] hover:bg-transparent";
/** The inset strip at the foot of a section card. */
export const SECTION_FOOTER_CLASS =
  "border-t border-[var(--scry-border3)] bg-[var(--scry-inset)] px-4 py-3";
/** A table or list framed inside a dialog, the way a section card frames one. */
export const SECTION_FRAME_CLASS =
  "overflow-hidden rounded-[12px] border border-[var(--scry-border3)]";
/** Status text: plain coloured words, never a pill. */
export const STATUS_TONE_CLASS = {
  ok: "text-[var(--scry-success-text-soft)]",
  warn: "text-[var(--scry-warning-text)]",
  bad: "text-[var(--scry-danger-text-soft)]",
  muted: "text-muted-foreground",
} as const;

/**
 * One area of the Transcoding settings: a rounded card with a header bar
 * that carries the title, its explanation behind an info icon, and anything
 * the area wants at the header's right end.
 */
export function TranscodeSectionCard({
  id,
  title,
  help,
  aside,
  children,
}: {
  id: string;
  title: string;
  help?: ReactNode;
  aside?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section
      id={id}
      className="overflow-hidden rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] shadow-[0_10px_24px_rgba(0,0,0,0.16)]"
    >
      <div
        className={cn(
          "border-b border-[var(--scry-border3)] bg-[linear-gradient(180deg,rgba(255,255,255,0.035),rgba(255,255,255,0))] px-4 py-3",
          aside ? "flex flex-wrap items-center justify-between gap-3" : null,
        )}
      >
        <h2 className="inline-flex items-center gap-2 text-[15px] font-semibold text-[var(--scry-ink2)]">
          {title}
          {help ? <InfoHelp text={help} ariaLabel={title} /> : null}
        </h2>
        {aside}
      </div>
      {children}
    </section>
  );
}

/** A table header cell in a section card's table. */
export function SectionTableHead({
  className,
  children,
}: {
  className?: string;
  children?: ReactNode;
}) {
  return (
    <TableHead
      className={cn("font-semibold text-[var(--scry-muted3)]", className)}
    >
      {children}
    </TableHead>
  );
}

/** The header row of a section card's table. */
export function SectionTableHeadRow({ children }: { children: ReactNode }) {
  return (
    <TableRow className={SECTION_TABLE_HEAD_ROW_CLASS}>{children}</TableRow>
  );
}

/** A labelled switch on its own line, its explanation behind an info icon. */
export function SwitchRow({
  id,
  label,
  help,
  checked,
  disabled,
  onChange,
  first = false,
  className,
}: {
  id: string;
  label: string;
  help: ReactNode;
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
  first?: boolean;
  className?: string;
}) {
  return (
    <div
      className={cn(
        "flex items-center justify-between gap-3 py-3",
        first ? null : "border-t border-[var(--scry-border3)]",
        className,
      )}
    >
      <span className="flex items-center gap-2 text-sm font-medium leading-none">
        <label htmlFor={id}>{label}</label>
        <InfoHelp text={help} ariaLabel={label} />
      </span>
      <SettingsToggleSwitch
        id={id}
        checked={checked}
        disabled={disabled}
        onChange={onChange}
      />
    </div>
  );
}
