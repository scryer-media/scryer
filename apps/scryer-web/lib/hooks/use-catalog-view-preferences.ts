import * as React from "react";
import { useClient } from "urql";
import { toast } from "@/components/ui/sonner";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import { setMyCatalogViewMutation } from "@/lib/graphql/mutations";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import type { SetMyCatalogViewInput, UiSettings } from "@/lib/types/settings";
import {
  catalogColumnsInput,
  catalogDeviceClass,
  catalogFacetForView,
  catalogSortInput,
  catalogViewModeToProfile,
  readStoredCatalogSort,
  savedCatalogSort,
  savedCatalogViewMode,
  savedCatalogVisibleColumns,
  writeStoredCatalogSort,
} from "@/lib/utils/catalog-view-preferences";
import {
  readStoredContentViewMode,
  writeStoredContentViewMode,
  type ContentViewMode,
} from "@/components/views/media-content/content-view-mode";
import {
  TITLE_TABLE_COLUMN_KEYS,
  defaultTitleTableVisibleColumnsForView,
  isTitleTableColumnSupportedForView,
  isTitleTableSortKey,
  type TitleTableColumnKey,
  type TitleTableSortDirection,
  type TitleTableSortKey,
  type TitleTableVisibleColumns,
} from "@/components/views/media-content/title-table-shared";
import type { ViewId } from "@/components/root/types";

export type CatalogSort = {
  key: TitleTableSortKey;
  direction: TitleTableSortDirection;
};

/**
 * The catalog view mode, table columns and sort for one facet on this device
 * class. The profile is authoritative once loaded; until then the view mode
 * and sort this browser stored apply, and the stored view mode also applies
 * when the profile has none saved. Once loaded, the stored sort follows the
 * profile's, so the next visit starts from what the profile will say.
 * Changes are saved to the profile per device class and facet.
 */
export function useCatalogViewPreferences(
  view: ViewId,
  t: (key: string) => string,
) {
  const client = useClient();
  const isMobile = useIsMobile();
  const { uiSettings, uiSettingsLoaded, setUiSettings } = useUiSettings();
  const deviceClass = catalogDeviceClass(isMobile);
  const facet = catalogFacetForView(view);
  const scopeKey = `${deviceClass}:${view}`;

  // Choices made in this session show at once, before the save returns.
  const [localViewModes, setLocalViewModes] = React.useState<
    Record<string, ContentViewMode>
  >({});
  const [localColumns, setLocalColumns] = React.useState<
    Record<string, TitleTableVisibleColumns>
  >({});
  const [localSorts, setLocalSorts] = React.useState<
    Record<string, CatalogSort>
  >({});
  const saveSequenceRef = React.useRef(0);
  // Saves run one at a time so the newest choice is the last write the
  // server commits.
  const saveChainRef = React.useRef<Promise<void>>(Promise.resolve());

  const isSupported = React.useCallback(
    (key: TitleTableColumnKey) => isTitleTableColumnSupportedForView(key, view),
    [view],
  );

  const { viewMode, viewModePending } = React.useMemo((): {
    viewMode: ContentViewMode;
    viewModePending: boolean;
  } => {
    const saved =
      uiSettingsLoaded && facet
        ? savedCatalogViewMode(uiSettings, deviceClass, facet)
        : null;
    const chosen =
      localViewModes[scopeKey] ?? saved ?? readStoredContentViewMode(view);
    return {
      viewMode: chosen,
      viewModePending: false,
    };
  }, [
    deviceClass,
    facet,
    localViewModes,
    scopeKey,
    uiSettings,
    uiSettingsLoaded,
    view,
  ]);

  const visibleColumns: TitleTableVisibleColumns = React.useMemo(() => {
    const local = localColumns[scopeKey];
    if (local) {
      return local;
    }
    const defaults = defaultTitleTableVisibleColumnsForView(view);
    if (!uiSettingsLoaded || !facet) {
      return defaults;
    }
    return (
      savedCatalogVisibleColumns(uiSettings, {
        deviceClass,
        facet,
        viewMode,
        columnKeys: TITLE_TABLE_COLUMN_KEYS,
        defaults,
        isSupported,
      }) ?? defaults
    );
  }, [
    deviceClass,
    facet,
    isSupported,
    localColumns,
    scopeKey,
    uiSettings,
    uiSettingsLoaded,
    view,
    viewMode,
  ]);

  // Until the profile loads, the sort this browser stored for this device
  // class and view applies, so the first catalog load already uses the
  // remembered sort. A user who asked not to reopen catalogs as last left
  // starts from the default sort; this browser then stores none.
  const savedSort = React.useMemo(() => {
    if (!facet) {
      return null;
    }
    if (uiSettingsLoaded && uiSettings.restoreLastCatalogFilters === false) {
      return null;
    }
    return uiSettingsLoaded
      ? savedCatalogSort(uiSettings, deviceClass, facet, isTitleTableSortKey)
      : readStoredCatalogSort(scopeKey, isTitleTableSortKey);
  }, [deviceClass, facet, scopeKey, uiSettings, uiSettingsLoaded]);
  const savedSortKey = savedSort?.key;
  const savedSortDirection = savedSort?.direction;

  // Once the profile has loaded, this browser stores the profile's sort for
  // this scope, or none when the profile has none.
  React.useEffect(() => {
    if (!uiSettingsLoaded || !facet) {
      return;
    }
    writeStoredCatalogSort(
      scopeKey,
      savedSortKey && savedSortDirection
        ? { key: savedSortKey, direction: savedSortDirection }
        : null,
    );
  }, [facet, savedSortDirection, savedSortKey, scopeKey, uiSettingsLoaded]);

  // Null until the user sorts or a sort is stored for this scope. The
  // saved sort keeps its identity while its key and direction do, so a
  // profile replaced with equal content does not reload the catalog.
  const sort: CatalogSort | null = React.useMemo(() => {
    const local = localSorts[scopeKey];
    if (local) {
      return local;
    }
    return savedSortKey && savedSortDirection
      ? { key: savedSortKey, direction: savedSortDirection }
      : null;
  }, [localSorts, savedSortDirection, savedSortKey, scopeKey]);

  const saveToProfile = React.useCallback(
    (input: SetMyCatalogViewInput) => {
      if (!uiSettingsLoaded) {
        return;
      }
      const sequence = ++saveSequenceRef.current;
      saveChainRef.current = saveChainRef.current.then(async () => {
        const result = await client
          .mutation<
            { setMyCatalogView?: UiSettings },
            { input: SetMyCatalogViewInput }
          >(setMyCatalogViewMutation, { input })
          .toPromise()
          .catch(() => null);
        if (!result || result.error || !result.data?.setMyCatalogView) {
          toast.error(t("status.catalogViewSaveFailed"));
          return;
        }
        if (sequence === saveSequenceRef.current) {
          setUiSettings(result.data.setMyCatalogView);
        }
      });
    },
    [client, setUiSettings, t, uiSettingsLoaded],
  );

  const setViewMode = React.useCallback(
    (mode: ContentViewMode) => {
      setLocalViewModes((current) => ({ ...current, [scopeKey]: mode }));
      writeStoredContentViewMode(mode, view);
      if (facet) {
        saveToProfile({
          deviceClass,
          facet,
          viewMode: catalogViewModeToProfile(mode),
        });
      }
    },
    [deviceClass, facet, saveToProfile, scopeKey, view],
  );

  const setColumnVisible = React.useCallback(
    (key: TitleTableColumnKey, checked: boolean) => {
      const next = { ...visibleColumns, [key]: checked };
      setLocalColumns((current) => ({ ...current, [scopeKey]: next }));
      if (facet) {
        saveToProfile({
          deviceClass,
          facet,
          columns: catalogColumnsInput(
            next,
            TITLE_TABLE_COLUMN_KEYS,
            isSupported,
          ),
        });
      }
    },
    [deviceClass, facet, isSupported, saveToProfile, scopeKey, visibleColumns],
  );

  const setSort = React.useCallback(
    (next: CatalogSort) => {
      setLocalSorts((current) => ({ ...current, [scopeKey]: next }));
      writeStoredCatalogSort(scopeKey, next);
      if (facet) {
        // The sort is saved with the view mode shown, which creates the
        // layout when the profile has none for this device class and facet.
        saveToProfile({
          deviceClass,
          facet,
          viewMode: catalogViewModeToProfile(viewMode),
          sort: catalogSortInput(next),
        });
      }
    },
    [deviceClass, facet, saveToProfile, scopeKey, viewMode],
  );

  return {
    viewMode,
    viewModePending,
    setViewMode,
    visibleColumns,
    setColumnVisible,
    sort,
    setSort,
  };
}
