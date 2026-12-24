/** A runtime in minutes as `1h 52m`, `45m` or `2h`; null when there is none. */
export function formatRuntimeLabel(
  minutes: number | null | undefined,
): string | null {
  if (!minutes || minutes <= 0) {
    return null;
  }

  const hours = Math.floor(minutes / 60);
  const remainingMinutes = minutes % 60;
  if (hours <= 0) {
    return `${remainingMinutes}m`;
  }
  if (remainingMinutes <= 0) {
    return `${hours}h`;
  }
  return `${hours}h ${remainingMinutes}m`;
}
