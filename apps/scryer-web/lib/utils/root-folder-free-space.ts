import { formatBytes } from "@/lib/utils/activity-utils";

/**
 * The "free space" label shown beside a root folder, or null when the server
 * has no current figure for its volume.
 */
export function rootFolderFreeSpaceLabel(
  root: { availableBytes?: number | string | null },
  t: (key: string, params?: Record<string, string>) => string,
): string | null {
  if (root.availableBytes === null || root.availableBytes === undefined) {
    return null;
  }
  const size = formatBytes(root.availableBytes);
  return size === "—" ? null : t("dashboard.storageFree", { size });
}
