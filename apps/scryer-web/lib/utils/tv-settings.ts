import { TV_APP_ROOT, TV_SETTINGS_SEGMENT } from "./tv-app.ts";

/** Where the TV's own settings and the server's state are shown. */
export const TV_SETTINGS_PATH = `${TV_APP_ROOT}/${TV_SETTINGS_SEGMENT}`;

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
