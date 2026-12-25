import type {
  TranscodeWorkerPairing,
  TranscodeWorkerPlatform,
} from "../graphql/transcoding.ts";

/** The longest worker name the server keeps. */
export const WORKER_NAME_MAX_CHARS = 64;

/** Product names, the same in every language. */
const PLATFORM_NAMES: Readonly<Record<TranscodeWorkerPlatform, string>> = {
  WINDOWS: "Windows",
  MACOS: "macOS",
  LINUX: "Linux",
};

export function pairingPlatformName(platform: TranscodeWorkerPlatform): string {
  return PLATFORM_NAMES[platform];
}

/** The code as the app shows it: two groups of three digits. */
export function groupedPairingCode(code: string): string {
  return `${code.slice(0, 3)} ${code.slice(3)}`;
}

/** What a waiting worker is called: its name, or what it is and where from. */
export function pairingLabel(
  pairing: Pick<TranscodeWorkerPairing, "name" | "platform" | "address">,
): string {
  if (pairing.name) return pairing.name;
  const platform = pairingPlatformName(pairing.platform);
  return pairing.address ? `${platform} (${pairing.address})` : platform;
}

/**
 * The name to offer when approving: the one the worker sent, else its
 * platform, with a number behind it when a worker already has that name.
 */
export function suggestedWorkerName(
  pairing: Pick<TranscodeWorkerPairing, "name" | "platform">,
  workerNames: readonly string[],
): string {
  const taken = new Set(workerNames.map((name) => name.toLowerCase()));
  const base = pairing.name || pairingPlatformName(pairing.platform);
  if (!taken.has(base.toLowerCase())) return base;
  for (let number = 2; ; number += 1) {
    const suffix = ` ${number}`;
    const candidate = `${base.slice(0, WORKER_NAME_MAX_CHARS - suffix.length)}${suffix}`;
    if (!taken.has(candidate.toLowerCase())) return candidate;
  }
}

/** The time until `expiresAt` as minutes and seconds, never below zero. */
export function pairingTimeLeft(expiresAt: string, nowMs: number): string {
  const until = Date.parse(expiresAt) - nowMs;
  const seconds = Number.isFinite(until)
    ? Math.max(0, Math.ceil(until / 1000))
    : 0;
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

/** When the first of the waiting workers stops waiting. */
export function nextPairingExpiry(
  pairings: readonly Pick<TranscodeWorkerPairing, "expiresAt">[],
): string | null {
  let first: string | null = null;
  for (const { expiresAt } of pairings) {
    if (first === null || Date.parse(expiresAt) < Date.parse(first)) {
      first = expiresAt;
    }
  }
  return first;
}
