import { hasGraphQlErrorReason } from "../graphql/error-message.ts";
import { inferLocalPathStyleFromPath } from "./local-path-style.ts";

/**
 * Where a folder picker starts with no folder of its own. On Windows, which
 * has no folder there, the server lists the drives.
 */
export const FOLDER_BROWSER_START = "/";

export type FolderPathSegment = { label: string; path: string };

/** The part of a Windows path above its first folder: a drive or a share. */
function windowsRoot(path: string): string {
  return (
    /^[A-Za-z]:[\\/]/.exec(path)?.[0] ??
    /^\\\\[^\\/]+[\\/][^\\/]+/.exec(path)?.[0] ??
    ""
  );
}

/** The folders from the top of `path` down to it, each with its own path. */
export function folderPathSegments(path: string): FolderPathSegment[] {
  if (inferLocalPathStyleFromPath(path) !== "windows") {
    const names = path.split("/").filter(Boolean);
    return names.map((label, index) => ({
      label,
      path: `/${names.slice(0, index + 1).join("/")}`,
    }));
  }
  const root = windowsRoot(path);
  const segments = [{ label: root, path: root }];
  let current = root;
  for (const label of path.slice(root.length).split(/[\\/]/).filter(Boolean)) {
    current = /[\\/]$/.test(current)
      ? `${current}${label}`
      : `${current}\\${label}`;
    segments.push({ label, path: current });
  }
  return segments;
}

/** The folder above `path`, or null at the start. */
export function parentFolderPath(path: string): string | null {
  if (path === FOLDER_BROWSER_START) return null;
  return folderPathSegments(path).at(-2)?.path ?? FOLDER_BROWSER_START;
}

/** Whether a listing is Windows' drives, which is not itself a folder. */
export function isDriveList(
  path: string,
  entries: readonly { path: string }[],
): boolean {
  return (
    path === FOLDER_BROWSER_START &&
    entries.some(
      (entry) => inferLocalPathStyleFromPath(entry.path) === "windows",
    )
  );
}

const NO_SUCH_FOLDER_REASONS = [
  "INTERFACE_BROWSE_DIRECTORY_MISSING",
  "INTERFACE_BROWSE_PATH_NOT_ABSOLUTE",
  "INTERFACE_BROWSE_PATH_NOT_DIRECTORY",
];

/** Whether the server refused a folder because it is not one it has. */
export function isNoSuchFolderError(error: unknown): boolean {
  return NO_SUCH_FOLDER_REASONS.some((reason) =>
    hasGraphQlErrorReason(error, reason, "VALIDATION_ERROR"),
  );
}
