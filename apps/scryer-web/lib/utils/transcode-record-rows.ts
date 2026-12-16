import type { Rav1eSettings } from "../graphql/transcoding.ts";

/** The rav1e settings a transcode record shows, in order. */
export const RAV1E_KEYS = [
  "speed",
  "quantizer",
  "tiles",
  "minKeyframeInterval",
  "maxKeyframeInterval",
  "tune",
  "filmGrain",
  "lowLatency",
] as const satisfies ReadonlyArray<keyof Rav1eSettings>;

export type ExpertEntry = { key: string; value: string | number | true };

/**
 * The settings of `keys` that are set, in the order of `keys`. Only listed
 * keys are read, so response metadata such as `__typename` never shows.
 */
export function expertEntries(
  settings: object | null | undefined,
  keys: readonly string[],
): ExpertEntry[] {
  if (!settings) return [];
  const values = settings as Record<string, unknown>;
  return keys.flatMap((key): ExpertEntry[] => {
    const value = values[key];
    if (value === true) return [{ key, value }];
    if (typeof value === "number" || typeof value === "string") {
      return [{ key, value }];
    }
    return [];
  });
}
