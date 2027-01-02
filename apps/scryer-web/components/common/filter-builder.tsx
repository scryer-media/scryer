/**
 * Building blocks for the granular filter panels: collapsible sections,
 * include and exclude lists, tri-state chips and rows of conditions. They are
 * controlled and hold no filter state of their own, so each page keeps its
 * filters where it already does.
 */
import * as React from "react";
import { flushSync } from "react-dom";
import { Check, ChevronDown, Plus, CircleMinus, FilterX } from "lucide-react";

import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { SubtitleLanguage } from "@/lib/constants/subtitle-languages";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { excludeListState } from "@/lib/utils/exclude-list";

export type FilterOption = {
  value: string;
  label: string;
  /** Shown before the label in the list and in the closed select. */
  icon?: React.ReactNode;
};
export type FilterListOption = SubtitleLanguage;

export const FILTER_SMALL_SELECT_CLASS =
  "h-8 w-full min-w-0 px-2.5 text-[12.5px] bg-[var(--scry-inset)]";
export const FILTER_SMALL_INPUT_CLASS =
  "h-8 rounded-[9px] border-[var(--scry-border2)] bg-[var(--scry-inset)] px-2 text-center text-[12.5px] shadow-none";
const ROW_CARD_CLASS =
  "rounded-[10px] border border-[var(--scry-border2)] bg-well p-2";
const ADD_ROW_CLASS =
  "mt-2 flex h-8 w-full items-center justify-center gap-1.5 rounded-[9px] border border-dashed border-[var(--scry-border2)] text-xs font-semibold text-[var(--scry-accent-ring)] transition hover:border-[rgba(var(--scry-accent-rgb),0.48)] disabled:opacity-40";
const LIST_LABEL_CLASS = "text-[11.5px] font-semibold text-[var(--scry-text2)]";
const HEADING_CLASS =
  "flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]";

/**
 * A collapsible group of conditions. It starts open only when it holds an
 * active condition, and tells its owner when it opens so the owner can load
 * what the group offers then rather than up front.
 */
export function FilterSection({
  icon,
  title,
  count,
  action,
  onOpen,
  children,
}: {
  icon: React.ReactNode;
  title: string;
  count: number;
  action?: React.ReactNode;
  onOpen?: () => void;
  children: React.ReactNode;
}) {
  const [open, setOpen] = React.useState(count > 0);
  const onOpenRef = React.useRef(onOpen);
  React.useLayoutEffect(() => {
    onOpenRef.current = onOpen;
  });
  React.useEffect(() => {
    if (open) onOpenRef.current?.();
  }, [open]);
  return (
    <div className="border-t border-[var(--scry-border2)] py-3.5">
      <div className="flex items-center justify-between gap-2">
        <button
          type="button"
          aria-expanded={open}
          onClick={() => setOpen((value) => !value)}
          className={cn(HEADING_CLASS, "min-w-0")}
        >
          {icon}
          <span className="truncate">{title}</span>
          {count > 0 ? (
            <span className="rounded-full bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 py-px text-[10.5px] font-bold text-[var(--scry-accent-text)]">
              {count}
            </span>
          ) : null}
          <ChevronDown
            className={cn(
              "h-3.5 w-3.5 shrink-0 transition",
              open ? "" : "-rotate-90",
            )}
            aria-hidden="true"
          />
        </button>
        {open ? action : null}
      </div>
      {open ? <div className="mt-3">{children}</div> : null}
    </div>
  );
}

/** All / Any for a group whose conditions may combine either way. */
export function FilterMatchToggle({
  value,
  onChange,
}: {
  value: "ALL" | "ANY";
  onChange: (value: "ALL" | "ANY") => void;
}) {
  const t = useTranslate();
  return (
    <div
      role="group"
      aria-label={t("filterBuilder.matchAria")}
      className="flex overflow-hidden rounded-[8px] border border-[var(--scry-border2)] text-[11px] font-semibold"
    >
      {(
        [
          { key: "ALL", label: t("filterBuilder.matchAll") },
          { key: "ANY", label: t("filterBuilder.matchAny") },
        ] as const
      ).map((option) => (
        <button
          key={option.key}
          type="button"
          aria-pressed={value === option.key}
          onClick={() => onChange(option.key)}
          className={cn(
            "px-2.5 py-1 transition",
            value === option.key
              ? "bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
              : "bg-well text-[var(--scry-muted)]",
          )}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

/**
 * A long list as a searchable multi-select, with a second one for what to
 * leave out. The second appears once asked for or once it holds a value.
 */
export function IncludeExcludeField({
  label,
  icon,
  options,
  include,
  exclude,
  onChange,
  showCode = false,
  placeholder,
  disabled,
  onOpen,
  note,
}: {
  label: string;
  /** Shown before the label, which then takes the panel's heading style. */
  icon?: React.ReactNode;
  options: FilterListOption[];
  include: string[];
  exclude: string[];
  onChange: (include: string[], exclude: string[]) => void;
  showCode?: boolean;
  placeholder?: string;
  disabled?: boolean;
  /** Called when either list opens, e.g. to load its options. */
  onOpen?: () => void;
  /** A short note under the lists, e.g. that they are incomplete. */
  note?: string;
}) {
  const t = useTranslate();
  const opened = (open: boolean) => {
    if (open) onOpen?.();
  };
  const [excludeAsked, setExcludeAsked] = React.useState(false);
  const excludeLinkRef = React.useRef<HTMLButtonElement>(null);
  const excludeState = excludeListState(excludeAsked, exclude.length);
  const showExclude = excludeState !== "closed";
  // The close button goes away with the list, so focus moves to the link that
  // takes its place.
  const closeExclude = () => {
    flushSync(() => setExcludeAsked(false));
    excludeLinkRef.current?.focus();
  };
  // A value picked on one side leaves the other.
  const setInclude = (values: string[]) =>
    onChange(
      values,
      exclude.filter((value) => !values.includes(value)),
    );
  const setExclude = (values: string[]) => {
    onChange(
      include.filter((value) => !values.includes(value)),
      values,
    );
    if (values.length === 0) setExcludeAsked(false);
  };
  return (
    <div className="mb-3.5 last:mb-0">
      <div className="mb-1.5 flex items-center justify-between gap-2">
        <span className={icon ? HEADING_CLASS : LIST_LABEL_CLASS}>
          {icon}
          {label}
        </span>
        {showExclude ? null : (
          <button
            ref={excludeLinkRef}
            type="button"
            disabled={disabled}
            onClick={() => setExcludeAsked(true)}
            className="touch-target inline-flex items-center gap-1 text-[11.5px] font-medium text-[var(--scry-accent-ring)] disabled:opacity-40"
          >
            <FilterX className="h-3 w-3" aria-hidden="true" />
            {t("filterBuilder.exclude")}
          </button>
        )}
      </div>
      <SubtitleLanguagePicker
        value={include}
        onChange={setInclude}
        languageOptions={options}
        showCode={showCode}
        disabled={disabled}
        searchPlaceholder={t("filterBuilder.search")}
        onOpenChange={opened}
        note={note}
        ariaLabel={label}
        placeholder={placeholder ?? t("filterBuilder.any")}
      />
      {showExclude ? (
        <div className="mt-1.5 flex items-start gap-2">
          <span className="mt-2.5 inline-flex shrink-0 items-center gap-1 text-[11.5px] font-semibold text-[var(--scry-danger-text)]">
            <FilterX className="h-3 w-3" aria-hidden="true" />
            {t("filterBuilder.not")}
          </span>
          <SubtitleLanguagePicker
            value={exclude}
            onChange={setExclude}
            languageOptions={options}
            showCode={showCode}
            disabled={disabled}
            searchPlaceholder={t("filterBuilder.search")}
            tone="danger"
            onOpenChange={opened}
            note={note}
            ariaLabel={t("filterBuilder.excludeAria", { label })}
            placeholder={t("filterBuilder.nothingExcluded")}
          />
          {excludeState === "empty" ? (
            <button
              type="button"
              disabled={disabled}
              aria-label={t("filterBuilder.removeCondition")}
              title={t("filterBuilder.removeCondition")}
              onClick={closeExclude}
              className="touch-target mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-[8px] text-[var(--scry-muted2)] transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)] disabled:opacity-40"
            >
              <CircleMinus className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}

type ChipState = "off" | "include" | "exclude";

/** Short lists as chips that cycle through include, exclude and off. */
export function TriStateChips({
  label,
  options,
  include,
  exclude,
  onChange,
}: {
  label: string;
  options: FilterOption[];
  include: string[];
  exclude: string[];
  onChange: (include: string[], exclude: string[]) => void;
}) {
  const t = useTranslate();
  if (options.length === 0) return null;
  const stateOf = (value: string): ChipState =>
    include.includes(value)
      ? "include"
      : exclude.includes(value)
        ? "exclude"
        : "off";
  const cycle = (value: string) => {
    const state = stateOf(value);
    const nextInclude = include.filter((entry) => entry !== value);
    const nextExclude = exclude.filter((entry) => entry !== value);
    if (state === "off") nextInclude.push(value);
    if (state === "include") nextExclude.push(value);
    onChange(nextInclude, nextExclude);
  };
  return (
    <div className="mb-3 last:mb-0">
      <div className={cn("mb-1.5", LIST_LABEL_CLASS)}>{label}</div>
      <div role="group" aria-label={label} className="flex flex-wrap gap-1.5">
        {options.map((option) => {
          const state = stateOf(option.value);
          return (
            <button
              key={option.value}
              type="button"
              aria-pressed={state === "off" ? false : true}
              title={
                state === "off"
                  ? t("filterBuilder.chipInclude")
                  : state === "include"
                    ? t("filterBuilder.chipIncluded")
                    : t("filterBuilder.chipExcluded")
              }
              onClick={() => cycle(option.value)}
              className={cn(
                "touch-target inline-flex max-w-full items-center gap-1 rounded-[8px] border px-2 py-1 text-xs font-semibold transition",
                state === "include" &&
                  "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]",
                state === "exclude" &&
                  "border-[rgba(255,112,112,0.4)] bg-[rgba(255,80,80,0.12)] text-[var(--scry-danger-text)]",
                state === "off" &&
                  "border-[var(--scry-border2)] bg-well text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
              )}
            >
              {state === "include" ? (
                <Check className="h-3 w-3" aria-hidden="true" />
              ) : null}
              {state === "exclude" ? (
                <FilterX className="h-3 w-3" aria-hidden="true" />
              ) : null}
              <span
                className={cn(
                  "truncate",
                  state === "exclude" && "line-through",
                )}
              >
                {option.label}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

/** Chips that pick any of a few values, with no exclude state. */
export function ChoiceChips({
  label,
  options,
  selected,
  onChange,
}: {
  label: string;
  options: FilterOption[];
  selected: string[];
  onChange: (selected: string[]) => void;
}) {
  return (
    <div className="mb-3 last:mb-0">
      <div className={cn("mb-1.5", LIST_LABEL_CLASS)}>{label}</div>
      <div role="group" aria-label={label} className="flex flex-wrap gap-1.5">
        {options.map((option) => {
          const on = selected.includes(option.value);
          return (
            <button
              key={option.value}
              type="button"
              aria-pressed={on}
              onClick={() =>
                onChange(
                  on
                    ? selected.filter((value) => value !== option.value)
                    : [...selected, option.value],
                )
              }
              className={cn(
                "touch-target inline-flex max-w-full items-center gap-1 rounded-[8px] border px-2 py-1 text-xs font-semibold transition",
                on
                  ? "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
                  : "border-[var(--scry-border2)] bg-well text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
              )}
            >
              {on ? <Check className="h-3 w-3" aria-hidden="true" /> : null}
              <span className="truncate">{option.label}</span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

/** The include / exclude / click-to-cycle legend over a group of chips. */
export function TriStateLegend() {
  const t = useTranslate();
  return (
    <div className="mb-3 flex items-center gap-3 text-[11px] text-[var(--scry-faint)]">
      <span className="inline-flex items-center gap-1 text-[var(--scry-accent-text)]">
        <Check className="h-3 w-3" aria-hidden="true" />
        {t("filterBuilder.legendInclude")}
      </span>
      <span className="inline-flex items-center gap-1 text-[var(--scry-danger-text)]">
        <FilterX className="h-3 w-3" aria-hidden="true" />
        {t("filterBuilder.legendExclude")}
      </span>
      <span>{t("filterBuilder.legendCycle")}</span>
    </div>
  );
}

/** A compact select over a fixed set of options. */
export function FilterSelect({
  value,
  options,
  onChange,
  ariaLabel,
  className,
  placeholder,
}: {
  value: string;
  options: FilterOption[];
  onChange: (value: string) => void;
  ariaLabel: string;
  className?: string;
  /** Shown while no option is chosen. */
  placeholder?: string;
}) {
  return (
    <Select value={value} onValueChange={onChange}>
      <SelectTrigger
        size="compact"
        aria-label={ariaLabel}
        className={cn(FILTER_SMALL_SELECT_CLASS, className)}
      >
        <SelectValue placeholder={placeholder} />
      </SelectTrigger>
      <SelectContent>
        {options.map((option) => (
          <SelectItem key={option.value} value={option.value}>
            {option.icon ? (
              <span className="inline-flex min-w-0 items-center gap-2">
                {option.icon}
                <span className="truncate">{option.label}</span>
              </span>
            ) : (
              option.label
            )}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

/** One condition: a heading select with a remove button, then its controls. */
export function ConditionRowCard({
  heading,
  onRemove,
  children,
}: {
  heading: React.ReactNode;
  onRemove: () => void;
  children: React.ReactNode;
}) {
  const t = useTranslate();
  return (
    <div className={ROW_CARD_CLASS}>
      <div className="flex items-center gap-1.5">
        <div className="min-w-0 flex-1">{heading}</div>
        <button
          type="button"
          aria-label={t("filterBuilder.removeCondition")}
          title={t("filterBuilder.removeCondition")}
          onClick={onRemove}
          className="touch-target flex size-8 shrink-0 items-center justify-center rounded-[8px] text-[var(--scry-muted2)] transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]"
        >
          <CircleMinus className="h-3.5 w-3.5" aria-hidden="true" />
        </button>
      </div>
      <div className="mt-1.5 flex flex-wrap items-center gap-x-1.5 gap-y-1.5 text-[11.5px] text-[var(--scry-faint)]">
        {children}
      </div>
    </div>
  );
}

export function AddConditionButton({
  label,
  onClick,
  disabled,
}: {
  label: string;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className={ADD_ROW_CLASS}
    >
      <Plus className="h-3.5 w-3.5" aria-hidden="true" />
      {label}
    </button>
  );
}

/** A short typed value; marked invalid while it cannot be used. */
export function ConditionInput({
  value,
  onChange,
  ariaLabel,
  invalid,
  inputMode,
  className,
  type,
  placeholder,
}: {
  value: string;
  onChange: (value: string) => void;
  ariaLabel: string;
  invalid?: boolean;
  inputMode?: React.HTMLAttributes<HTMLInputElement>["inputMode"];
  className?: string;
  type?: string;
  placeholder?: string;
}) {
  return (
    <Input
      value={value}
      type={type}
      placeholder={placeholder}
      inputMode={inputMode ?? (type ? undefined : "decimal")}
      aria-label={ariaLabel}
      aria-invalid={invalid || undefined}
      onChange={(event) => onChange(event.target.value)}
      className={cn(FILTER_SMALL_INPUT_CLASS, className)}
    />
  );
}

/** A labelled checkbox inside a filter section. */
export function FilterCheckbox({
  checked,
  onChange,
  children,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  children: React.ReactNode;
}) {
  return (
    <label className="mt-2.5 flex items-center gap-2 text-left text-[11.5px] text-[var(--scry-text2)]">
      <Checkbox
        size="compact"
        checked={checked}
        onCheckedChange={(value) => onChange(value === true)}
      />
      <span>{children}</span>
    </label>
  );
}
