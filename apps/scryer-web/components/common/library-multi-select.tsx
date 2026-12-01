import * as React from "react";

import {
  MultiSelectDropdown,
  type MultiSelectGroup,
} from "@/components/ui/multi-select-dropdown";
import { localizedFacetLabel } from "@/components/views/overview-localization";
import { useTranslate } from "@/lib/context/translate-context";
import { useFacets } from "@/lib/facets/use-facets";
import type { LibraryRecord } from "@/lib/types";
import {
  checkedLibraryIds,
  normalizeLibraryFilterSelection,
  toggleAllLibraries,
} from "@/lib/utils/library-filter";

// eslint-disable-next-line no-restricted-syntax -- orders the libraries the user has; a library is a record, not a facet choice
const FACET_ORDER: LibraryRecord["facet"][] = ["MOVIE", "SERIES", "ANIME"];
const MAX_INLINE_LIBRARY_LABELS = 2;

type LibraryMultiSelectProps = {
  libraries: LibraryRecord[];
  selectedLibraryIds: string[];
  onSelectedLibraryIdsChange: (libraryIds: string[]) => void;
  disabled?: boolean;
  triggerId?: string;
  allLibrariesButtonId?: string;
  triggerClassName?: string;
  contentClassName?: string;
  /**
   * Whether "All libraries" unchecks every library while all are checked, so
   * a filter can be narrowed from nothing. A form that saves an empty
   * selection as "every library" turns this off, so it never shows nothing
   * checked for that value.
   */
  allowUncheckAll?: boolean;
};

function groupLibrariesByFacet(libraries: LibraryRecord[]) {
  return FACET_ORDER.map((facet) => ({
    facet,
    libraries: libraries.filter((library) => library.facet === facet),
  })).filter((group) => group.libraries.length > 0);
}

export function LibraryMultiSelect({
  libraries,
  selectedLibraryIds,
  onSelectedLibraryIdsChange,
  disabled = false,
  triggerId,
  allLibrariesButtonId,
  triggerClassName,
  contentClassName,
  allowUncheckAll = true,
}: LibraryMultiSelectProps) {
  const t = useTranslate();

  const normalizedSelectedLibraryIds = React.useMemo(
    () => normalizeLibraryFilterSelection(selectedLibraryIds, libraries),
    [libraries, selectedLibraryIds],
  );
  // A hidden facet's libraries are not offered, unless one is already
  // selected: it stays so the selection can be seen and cleared.
  const { isVisible } = useFacets();
  const groupedLibraries = React.useMemo(
    () =>
      groupLibrariesByFacet(
        libraries.filter(
          (library) =>
            isVisible(library.facet) ||
            normalizedSelectedLibraryIds.includes(library.id),
        ),
      ),
    [isVisible, libraries, normalizedSelectedLibraryIds],
  );
  const showFacetGroups = groupedLibraries.length > 1;
  const libraryById = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library])),
    [libraries],
  );
  const selectedLibraries = React.useMemo(
    () =>
      normalizedSelectedLibraryIds
        .map((libraryId) => libraryById.get(libraryId) ?? null)
        .filter((library): library is LibraryRecord => library !== null),
    [libraryById, normalizedSelectedLibraryIds],
  );
  const triggerLabel = React.useMemo(() => {
    if (selectedLibraries.length === 0) {
      return t("libraryFilter.all");
    }

    if (selectedLibraries.length <= MAX_INLINE_LIBRARY_LABELS) {
      return selectedLibraries
        .map((library) =>
          showFacetGroups
            ? `${localizedFacetLabel(t, library.facet)}: ${library.name}`
            : library.name,
        )
        .join(", ");
    }

    return t("libraryFilter.selectedCount", {
      count: selectedLibraries.length,
    });
  }, [selectedLibraries, showFacetGroups, t]);

  // Set when the user unchecked every library through the all-libraries
  // option; the filter still means every library until one is checked.
  const [cleared, setCleared] = React.useState(false);
  if (cleared && normalizedSelectedLibraryIds.length > 0) {
    setCleared(false);
  }
  const effectiveSelectedLibraryIds = React.useMemo(
    () => checkedLibraryIds(normalizedSelectedLibraryIds, libraries, cleared),
    [cleared, libraries, normalizedSelectedLibraryIds],
  );
  const allSelected =
    libraries.length > 0 &&
    effectiveSelectedLibraryIds.length === libraries.length;
  const optionGroups = React.useMemo<MultiSelectGroup[]>(
    () =>
      groupedLibraries.map((group) => ({
        label: showFacetGroups
          ? localizedFacetLabel(t, group.facet)
          : undefined,
        options: group.libraries.map((library) => ({
          value: library.id,
          label: library.name,
        })),
      })),
    [groupedLibraries, showFacetGroups, t],
  );

  const selectAllLibraries = React.useCallback(() => {
    const next = toggleAllLibraries(
      normalizedSelectedLibraryIds,
      libraries,
      cleared,
      allowUncheckAll,
    );
    setCleared(next.cleared);
    onSelectedLibraryIdsChange(next.selectedLibraryIds);
  }, [
    allowUncheckAll,
    cleared,
    libraries,
    normalizedSelectedLibraryIds,
    onSelectedLibraryIdsChange,
  ]);

  const handleSelectedLibraryIdsChange = React.useCallback(
    (nextSelection: string[]) => {
      setCleared(false);
      onSelectedLibraryIdsChange(
        nextSelection.length === 0 || nextSelection.length === libraries.length
          ? []
          : nextSelection,
      );
    },
    [libraries.length, onSelectedLibraryIdsChange],
  );

  return (
    <MultiSelectDropdown
      id={triggerId}
      groups={optionGroups}
      selectedValues={effectiveSelectedLibraryIds}
      onSelectedValuesChange={handleSelectedLibraryIdsChange}
      triggerLabel={triggerLabel}
      disabled={disabled || libraries.length === 0}
      triggerClassName={triggerClassName}
      contentClassName={contentClassName}
      allOption={{
        id: allLibrariesButtonId,
        label: t("libraryFilter.all"),
        selected: allSelected,
        onSelect: selectAllLibraries,
      }}
    />
  );
}
