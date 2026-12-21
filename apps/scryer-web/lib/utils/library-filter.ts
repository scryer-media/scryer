import type { LibraryRecord } from "@/lib/types";

export function normalizeLibraryFilterSelection(
  selectedLibraryIds: string[],
  libraries: LibraryRecord[],
): string[] {
  if (libraries.length === 0) {
    return [];
  }

  const selectedSet = new Set(
    selectedLibraryIds
      .map((libraryId) => libraryId.trim())
      .filter((libraryId) => libraryId.length > 0),
  );
  const normalized = libraries
    .map((library) => library.id)
    .filter((libraryId) => selectedSet.has(libraryId));

  return normalized.length === 0 || normalized.length === libraries.length
    ? []
    : normalized;
}

/**
 * What the library picker shows as checked. An empty filter means every
 * library, so every box is checked, unless the user cleared them through the
 * all-libraries option to pick a few from nothing.
 */
export function checkedLibraryIds(
  selectedLibraryIds: string[],
  libraries: LibraryRecord[],
  cleared: boolean,
): string[] {
  if (selectedLibraryIds.length > 0) {
    return selectedLibraryIds;
  }
  return cleared ? [] : libraries.map((library) => library.id);
}

/**
 * The picker state after the all-libraries option is activated. While every
 * library is checked it unchecks them all, so the user can pick a few without
 * unchecking the rest one by one; otherwise it checks them all again. The
 * filter itself stays "every library" either way.
 *
 * A form whose empty selection is saved as "every library" passes
 * `allowUncheckAll: false`, so the option only ever checks every library and
 * the boxes never show nothing checked for a value that means all of them.
 */
export function toggleAllLibraries(
  selectedLibraryIds: string[],
  libraries: LibraryRecord[],
  cleared: boolean,
  allowUncheckAll = true,
): { selectedLibraryIds: string[]; cleared: boolean } {
  const allChecked =
    allowUncheckAll &&
    libraries.length > 0 &&
    checkedLibraryIds(selectedLibraryIds, libraries, cleared).length ===
      libraries.length;
  return { selectedLibraryIds: [], cleared: allChecked };
}

export function selectedLibraryIdsToQueryValue(
  selectedLibraryIds: string[],
): string[] | null {
  return selectedLibraryIds.length > 0 ? selectedLibraryIds : null;
}

export function singleSelectedLibraryId(
  selectedLibraryIds: string[],
): string | null {
  return selectedLibraryIds.length === 1 ? selectedLibraryIds[0] : null;
}
