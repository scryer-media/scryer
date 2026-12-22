import * as React from "react";

import { useIsMobile } from "@/lib/hooks/use-mobile";
import { catalogDeviceClass } from "@/lib/utils/catalog-view-preferences";
import {
  parseLibraryFileColumnChoices,
  type LibraryFileColumnChoices,
  type OptionalLibraryFileColumn,
} from "@/lib/utils/library-files-columns";

const STORAGE_KEY = "scryer:library-file-columns";

function readChoices(storageKey: string): LibraryFileColumnChoices {
  try {
    return parseLibraryFileColumnChoices(
      window.localStorage.getItem(storageKey),
    );
  } catch {
    return {};
  }
}

/** The columns turned on or off on a catalog's Files page, per device class. */
export function useLibraryFileColumns(viewId: string): {
  columnChoices: LibraryFileColumnChoices;
  setColumnVisible: (
    column: OptionalLibraryFileColumn,
    visible: boolean,
  ) => void;
} {
  const deviceClass = catalogDeviceClass(useIsMobile());
  const storageKey = `${STORAGE_KEY}:${deviceClass}:${viewId}`;
  const [held, setHeld] = React.useState(() => ({
    storageKey,
    choices: readChoices(storageKey),
  }));
  if (held.storageKey !== storageKey) {
    setHeld({ storageKey, choices: readChoices(storageKey) });
  }

  const setColumnVisible = React.useCallback(
    (column: OptionalLibraryFileColumn, visible: boolean) => {
      const choices = { ...held.choices, [column]: visible };
      setHeld({ storageKey, choices });
      try {
        window.localStorage.setItem(storageKey, JSON.stringify(choices));
      } catch {
        // The choice still holds for this visit.
      }
    },
    [held.choices, storageKey],
  );

  return { columnChoices: held.choices, setColumnVisible };
}
