/**
 * The one byte-size formatter for the web app. Sizes are binary (1 KiB = 1024
 * bytes) and carry binary unit labels everywhere, so a figure reads the same in
 * every list.
 */
export const BYTE_UNITS = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"] as const;

export type ByteUnit = (typeof BYTE_UNITS)[number];

export type ScaledByteCount = {
  value: string;
  unit: ByteUnit;
};

export type ByteCountOptions = {
  /**
   * Digits after the point from KiB up: a fixed count, or a choice made from
   * the scaled value and its unit. Defaults to one digit below 10 and none
   * from 10. Bytes always print whole.
   */
  fractionDigits?: number | ((scaled: number, unit: ByteUnit) => number);
  /** The smallest unit to print in. */
  minUnit?: ByteUnit;
  /** The largest unit to print in. */
  maxUnit?: ByteUnit;
};

function defaultFractionDigits(scaled: number): number {
  return scaled >= 10 ? 0 : 1;
}

/**
 * Scale a byte count to its unit. Returns null for a count that is not a
 * finite, non-negative number.
 */
export function scaleByteCount(
  bytes: number,
  options: ByteCountOptions = {},
): ScaledByteCount | null {
  if (!Number.isFinite(bytes) || bytes < 0) {
    return null;
  }
  const minIndex = BYTE_UNITS.indexOf(options.minUnit ?? "B");
  const maxIndex = Math.max(
    minIndex,
    BYTE_UNITS.indexOf(options.maxUnit ?? "PiB"),
  );
  let index = minIndex;
  let scaled = bytes / 1024 ** minIndex;
  while (scaled >= 1024 && index < maxIndex) {
    scaled /= 1024;
    index += 1;
  }
  const unit = BYTE_UNITS[index];
  const { fractionDigits } = options;
  const digits =
    unit === "B"
      ? 0
      : typeof fractionDigits === "number"
        ? fractionDigits
        : (fractionDigits ?? defaultFractionDigits)(scaled, unit);
  return { value: scaled.toFixed(digits), unit };
}

/** A byte count as `<value> <unit>`, or `—` when the count is unusable. */
export function formatByteCount(
  bytes: number,
  options: ByteCountOptions = {},
): string {
  const scaled = scaleByteCount(bytes, options);
  return scaled === null ? "—" : `${scaled.value} ${scaled.unit}`;
}
