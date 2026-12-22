import * as React from "react";

import { useIsMobile } from "@/lib/hooks/use-mobile";
import { catalogDeviceClass } from "@/lib/utils/catalog-view-preferences";
import {
  parseHiddenLibraryFileColumns,
  type OptionalLibraryFileColumn,
} from "@/lib/utils/library-files";

const STORAGE_KEY = "scryer:library-file-columns";

function readHidden(storageKey: string): OptionalLibraryFileColumn[] {
  try {
    return parseHiddenLibraryFileColumns(
      window.localStorage.getItem(storageKey),
    );
  } catch {
    return [];
  }
}

/** The columns hidden on a catalog's Files page, held per device class. */
export function useLibraryFileColumns(viewId: string): {
  hiddenColumns: ReadonlySet<OptionalLibraryFileColumn>;
  setColumnVisible: (
    column: OptionalLibraryFileColumn,
    visible: boolean,
  ) => void;
} {
  const deviceClass = catalogDeviceClass(useIsMobile());
  const storageKey = `${STORAGE_KEY}:${deviceClass}:${viewId}`;
  const [held, setHeld] = React.useState(() => ({
    storageKey,
    hidden: readHidden(storageKey),
  }));
  if (held.storageKey !== storageKey) {
    setHeld({ storageKey, hidden: readHidden(storageKey) });
  }

  const hiddenColumns = React.useMemo(
    () => new Set(held.hidden),
    [held.hidden],
  );
  const setColumnVisible = React.useCallback(
    (column: OptionalLibraryFileColumn, visible: boolean) => {
      const hidden = visible
        ? held.hidden.filter((other) => other !== column)
        : [...new Set([...held.hidden, column])];
      setHeld({ storageKey, hidden });
      try {
        window.localStorage.setItem(storageKey, JSON.stringify(hidden));
      } catch {
        // The choice still holds for this visit.
      }
    },
    [held.hidden, storageKey],
  );

  return { hiddenColumns, setColumnVisible };
}
