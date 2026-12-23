import {
  isMovieAvailabilityValue,
  type MovieAvailabilityValue,
} from "../types/settings.ts";

/** Takes the library's own minimum availability instead of naming one. */
export const LIBRARY_DEFAULT_AVAILABILITY = "default";

/** The minimum availability picked for a movie about to be added. */
export type QueueAvailability =
  typeof LIBRARY_DEFAULT_AVAILABILITY | MovieAvailabilityValue;

/** Reads a picker value; anything unknown takes the library's default. */
export function queueAvailabilityFromValue(value: string): QueueAvailability {
  return isMovieAvailabilityValue(value) ? value : LIBRARY_DEFAULT_AVAILABILITY;
}

/** What the add request sends; the library's default sends nothing. */
export function requestedMinAvailability(
  value: QueueAvailability,
): MovieAvailabilityValue | undefined {
  return value === LIBRARY_DEFAULT_AVAILABILITY ? undefined : value;
}
