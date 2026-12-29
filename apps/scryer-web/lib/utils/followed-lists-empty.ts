import type { ListsSection } from "@/components/root/types";

/**
 * What a tab with no followed lists says. Only the public tab has the catalog
 * and its box for a list URL, and only for someone who may manage lists.
 */
export function followedListsEmptyKey(
  section: ListsSection,
  canManageLists: boolean,
): string {
  if (section === "personal") return "lists.followed.emptyPersonal";
  return canManageLists
    ? "lists.followed.emptyManager"
    : "lists.followed.empty";
}
