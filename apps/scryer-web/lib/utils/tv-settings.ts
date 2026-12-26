import { serverLabel, SHARE_PORT } from "./network-share-setup.ts";
import { TV_APP_ROOT, TV_SETTINGS_SEGMENT } from "./tv-app.ts";
import type { StorageLocation } from "./tv-setup.ts";

/** Where the TV's own settings and the server's state are shown. */
export const TV_SETTINGS_PATH = `${TV_APP_ROOT}/${TV_SETTINGS_SEGMENT}`;

/**
 * The address the Android app answers with its own screen: the server's
 * address, version and file access, and starting or stopping it.
 */
export const TV_SERVER_SCREEN_PATH = "/device/server";

/** What opens over the settings as a step in the history, so BACK closes it. */
export const TV_SETTINGS_PANELS = ["phone"] as const;
export type TvSettingsPanel = (typeof TV_SETTINGS_PANELS)[number];

/** The state of the history entry that has `tvPanel` open. */
export function tvSettingsPanelState(tvPanel: TvSettingsPanel): {
  tvPanel: TvSettingsPanel;
} {
  return { tvPanel };
}

/** The panel a history entry has open, or null when it has none. */
export function tvSettingsPanel(state: unknown): TvSettingsPanel | null {
  const named =
    typeof state === "object" && state !== null && "tvPanel" in state
      ? state.tvPanel
      : null;
  return TV_SETTINGS_PANELS.find((panel) => panel === named) ?? null;
}

/** The server a share is on, with its port when that is not the usual one. */
export function tvShareServer(share: { host: string; port: number }): string {
  return serverLabel({
    host: share.host,
    port: share.port === SHARE_PORT ? null : share.port,
  });
}

/** A share as an address: `//nas/Media`, `//nas:4445/Media`. */
export function tvShareAddress(share: {
  host: string;
  port: number;
  share: string;
}): string {
  return `//${tvShareServer(share)}/${share.share}`;
}

/** A library folder and the disk behind it, as the server reports it. */
export type TvStorageRoot = {
  path: string;
  libraryName: string | null;
  usedBytes: number | null;
  totalBytes: number | null;
};

export type TvStorageTone = "idle" | "warn" | "bad";

export type TvStorageRow = {
  path: string;
  /** Every library that keeps files in this folder, in the order given. */
  libraries: string[];
  totalBytes: number | null;
  freeBytes: number | null;
  /** How full the disk is, 0 to 100; null when the server could not read it. */
  percent: number | null;
  tone: TvStorageTone;
};

/** From this fullness a disk is worth a look, and from this one it is urgent. */
export const TV_STORAGE_WARN_PERCENT = 85;
export const TV_STORAGE_BAD_PERCENT = 95;

/**
 * One row per folder. A folder several libraries share is listed once, and a
 * disk that cannot be read (a drive that was unplugged, say) keeps its row
 * with no figures, marked as a problem.
 */
export function tvStorageRows(roots: readonly TvStorageRoot[]): TvStorageRow[] {
  const rows = new Map<string, TvStorageRow>();
  for (const root of roots) {
    const held = rows.get(root.path);
    if (held) {
      if (root.libraryName && !held.libraries.includes(root.libraryName)) {
        held.libraries.push(root.libraryName);
      }
      continue;
    }
    const known =
      root.usedBytes !== null &&
      root.totalBytes !== null &&
      root.totalBytes > 0;
    const percent = known
      ? Math.min(100, Math.max(0, (root.usedBytes! / root.totalBytes!) * 100))
      : null;
    rows.set(root.path, {
      path: root.path,
      libraries: root.libraryName ? [root.libraryName] : [],
      totalBytes: known ? root.totalBytes : null,
      freeBytes: known ? Math.max(0, root.totalBytes! - root.usedBytes!) : null,
      percent,
      tone:
        percent === null || percent >= TV_STORAGE_BAD_PERCENT
          ? "bad"
          : percent >= TV_STORAGE_WARN_PERCENT
            ? "warn"
            : "idle",
    });
  }
  return [...rows.values()];
}

const TONE_ORDER: Record<TvStorageTone, number> = { bad: 0, warn: 1, idle: 2 };

/**
 * The rows a screen has room for, and how many it leaves out. When some are
 * left out the disks that need a look are kept first.
 */
export function tvStorageShown(
  rows: readonly TvStorageRow[],
  room: number,
): { shown: TvStorageRow[]; hidden: number } {
  if (rows.length <= room) return { shown: [...rows], hidden: 0 };
  return {
    shown: rows
      .toSorted((a, b) => TONE_ORDER[a.tone] - TONE_ORDER[b.tone])
      .slice(0, room),
    hidden: rows.length - room,
  };
}

/** A library folder as a storage location and the folders below it. */
export type TvStoragePlace<T> = { location: T; below: string[] };

/**
 * The storage location a library folder sits in: the deepest one whose path
 * leads to it, with the folder names from there down. Null when the folder is
 * in none of them, which is every folder on a device that names no locations.
 */
export function tvStoragePlace<T extends Pick<StorageLocation, "path">>(
  path: string,
  locations: readonly T[],
): TvStoragePlace<T> | null {
  const parts = (value: string) =>
    value.split("/").filter((part) => part.length > 0);
  const folder = parts(path);
  let best: { location: T; depth: number } | null = null;
  for (const location of locations) {
    const lead = parts(location.path);
    if (lead.length === 0 || lead.length > folder.length) continue;
    if (!lead.every((part, index) => part === folder[index])) continue;
    if (!best || lead.length > best.depth) {
      best = { location, depth: lead.length };
    }
  }
  return best
    ? { location: best.location, below: folder.slice(best.depth) }
    : null;
}
