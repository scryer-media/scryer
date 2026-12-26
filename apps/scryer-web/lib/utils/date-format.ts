import type { UiDateTimeFormat } from "@/lib/types/settings";

type DateFormatOptions = {
  fallback?: string;
  dateStyle?: Intl.DateTimeFormatOptions["dateStyle"];
};

type DateTimeFormatOptions = DateFormatOptions & {
  timeStyle?: Intl.DateTimeFormatOptions["timeStyle"];
};

const ISO_DATE_ONLY_PATTERN = /^\d{4}-\d{2}-\d{2}$/;

function browserLocale(): string | undefined {
  if (typeof document === "undefined") return undefined;
  return document.documentElement.lang || undefined;
}

function parseDate(value: string | null | undefined): Date | null {
  if (!value) return null;
  // `new Date("2026-12-13")` is midnight UTC, the day before west of Greenwich.
  // A date without a time is that day wherever the viewer is.
  const date = new Date(
    ISO_DATE_ONLY_PATTERN.test(value) ? `${value}T00:00:00` : value,
  );
  return Number.isNaN(date.getTime()) ? null : date;
}

function pad2(value: number): string {
  return value.toString().padStart(2, "0");
}

function formatLocalDateParts(date: Date): string {
  return [
    date.getFullYear().toString().padStart(4, "0"),
    pad2(date.getMonth() + 1),
    pad2(date.getDate()),
  ].join("-");
}

function formatLocalTimeParts(date: Date): string {
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
}

function invalidFallback(
  value: string | null | undefined,
  fallback: string | undefined,
): string {
  return fallback ?? value ?? "";
}

export function formatUiDate(
  value: string | null | undefined,
  format: UiDateTimeFormat,
  options: DateFormatOptions = {},
): string {
  if (!value) return options.fallback ?? "";
  if (format === "ISO24H" && ISO_DATE_ONLY_PATTERN.test(value)) return value;

  const date = parseDate(value);
  if (!date) return invalidFallback(value, options.fallback);

  if (format === "ISO24H") return formatLocalDateParts(date);

  return new Intl.DateTimeFormat(browserLocale(), {
    dateStyle: options.dateStyle ?? "medium",
  }).format(date);
}

export function formatUiTime(
  value: string | null | undefined,
  format: UiDateTimeFormat,
  options: Pick<DateTimeFormatOptions, "fallback" | "timeStyle"> = {},
): string {
  const date = parseDate(value);
  if (!date) return invalidFallback(value, options.fallback);

  if (format === "ISO24H") return formatLocalTimeParts(date);

  return new Intl.DateTimeFormat(browserLocale(), {
    timeStyle: options.timeStyle ?? "short",
  }).format(date);
}

export function formatUiDateTime(
  value: string | null | undefined,
  format: UiDateTimeFormat,
  options: DateTimeFormatOptions = {},
): string {
  const date = parseDate(value);
  if (!date) return invalidFallback(value, options.fallback);

  if (format === "ISO24H") {
    return `${formatLocalDateParts(date)} ${formatLocalTimeParts(date)}`;
  }

  return new Intl.DateTimeFormat(browserLocale(), {
    dateStyle: options.dateStyle ?? "medium",
    timeStyle: options.timeStyle ?? "short",
  }).format(date);
}

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;
const DAY_MS = 24 * HOUR_MS;

/** How long ago, or how far ahead, a moment is, in the UI language. */
export function formatUiRelativeTime(
  value: string,
  now: number = Date.now(),
  locale: string | undefined = browserLocale(),
): string {
  const date = parseDate(value);
  if (!date) return value;

  const diffMs = date.getTime() - now;
  const absMs = Math.abs(diffMs);
  const format = new Intl.RelativeTimeFormat(locale, {
    numeric: absMs < MINUTE_MS ? "auto" : "always",
    style: "short",
  });
  if (absMs < MINUTE_MS) return format.format(0, "second");
  if (absMs < HOUR_MS) {
    return format.format(Math.trunc(diffMs / MINUTE_MS), "minute");
  }
  if (absMs < DAY_MS) {
    return format.format(Math.trunc(diffMs / HOUR_MS), "hour");
  }
  return format.format(Math.trunc(diffMs / DAY_MS), "day");
}
