import * as React from "react";
import { useLocation, useSearchParams } from "react-router";
import { useClient } from "urql";

import {
  useMediaFileDeletion,
  useMediaFilesDeletion,
} from "@/components/common/media-file-deletion";
import type { OverviewTitleTarget, ViewId } from "@/components/root/types";
import { LibraryFilesView } from "@/components/views/library-files/library-files-view";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { facetForView, type FacetDefinition } from "@/lib/facets/registry";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  libraryFilesTitleQuery,
  libraryMediaFileFilterOptionsQuery,
  libraryMediaFilesPageQuery,
  libraryMediaFilesTotalsQuery,
} from "@/lib/graphql/library-files";
import { librariesQuery } from "@/lib/graphql/queries";
import { useAuth } from "@/lib/hooks/use-auth";
import { useLibraryFilesSavedFilters } from "@/lib/hooks/use-library-files-saved-filters";
import {
  savedFilterFilesScopeForFacet,
  setActiveSavedFilterId,
} from "@/lib/hooks/use-saved-filters";
import type { LibraryRecord } from "@/lib/types";
import type {
  LibraryFilesTitle,
  LibraryMediaFile,
  LibraryMediaFileFilterOptions,
  LibraryMediaFilesPage,
  LibraryMediaFilesTotals,
  LibraryMediaFilesVariables,
} from "@/lib/types/library-files";
import {
  changeLibraryFilesState,
  clearLibraryFilesFilters,
  LIBRARY_FILES_PAGE_SIZE,
  libraryFilesAddressNamesList,
  libraryFilesTotalsVariables,
  libraryFilesVariables,
  parseLibraryFilesUrl,
  seasonNumberOfCollection,
  writeLibraryFilesUrl,
  type LibraryFilesUrlState,
} from "@/lib/utils/library-files-url";
import {
  hasPrivilegedLibraryAccess,
  hasPrivilegedTitleAccess,
} from "@/lib/utils/permissions";
import type { LibraryFilesFilterReader } from "@/lib/utils/saved-filter-conditions";

type LibraryFilesContainerProps = {
  view: ViewId;
  canManageTitlesInLibrary: (libraryId: string | null | undefined) => boolean;
  onOpenOverview: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
  ) => void;
};

const NO_OPTIONS: LibraryMediaFileFilterOptions = {
  qualityLabels: [],
  releaseGroups: [],
};
const NO_SELECTION: ReadonlySet<string> = new Set();
const NO_LIBRARIES: LibraryRecord[] = [];
const FRESH = { requestPolicy: "network-only" } as const;

/** Kept with a history entry once what its address opens with is decided. */
type LibraryFilesHistoryState = { libraryFilesOpened: true };
const OPENED: LibraryFilesHistoryState = { libraryFilesOpened: true };

function isOpened(historyState: unknown): boolean {
  return (
    (historyState as Partial<LibraryFilesHistoryState> | null)
      ?.libraryFilesOpened === true
  );
}

/** One answer, held with the request it is for so a late one never shows. */
type Answer<T> =
  | { key: string; value: T; error: null }
  | { key: string; value: null; error: string };

export function LibraryFilesContainer(props: LibraryFilesContainerProps) {
  const facet = facetForView(props.view);
  return facet ? <LibraryFiles {...props} facet={facet} /> : null;
}

function LibraryFiles({
  view,
  facet,
  canManageTitlesInLibrary,
  onOpenOverview,
}: LibraryFilesContainerProps & { facet: FacetDefinition }) {
  const client = useClient();
  const t = useTranslate();
  const { user, loading: userLoading } = useAuth();
  const setGlobalStatus = useGlobalStatus();
  const [searchParams, setSearchParams] = useSearchParams();
  const state = React.useMemo(
    () => parseLibraryFilesUrl(searchParams),
    [searchParams],
  );
  const opened = isOpened(useLocation().state);
  const changeState = React.useCallback(
    (
      next: LibraryFilesUrlState,
      options?: { replace?: boolean; opened?: boolean },
    ) => {
      // The address already shows this list: no new history entry for it.
      const unchanged =
        writeLibraryFilesUrl(searchParams, next).toString() ===
        searchParams.toString();
      if (unchanged && (opened || !options?.opened)) return;
      setSearchParams((current) => writeLibraryFilesUrl(current, next), {
        replace: options?.replace ?? false,
        state: opened || options?.opened ? OPENED : null,
      });
    },
    [opened, searchParams, setSearchParams],
  );

  const reportLoadError = React.useCallback(
    (error: unknown) =>
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      ),
    [setGlobalStatus, t],
  );

  const [librariesAnswer, setLibrariesAnswer] = React.useState<{
    libraries: LibraryRecord[] | null;
  } | null>(null);
  React.useEffect(() => {
    let cancelled = false;
    void client
      .query<{ libraries: LibraryRecord[] }>(librariesQuery, {
        facet: facet.id,
        permission: "VIEW",
      })
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) return;
        if (error) reportLoadError(error);
        setLibrariesAnswer({ libraries: data?.libraries ?? null });
      });
    return () => {
      cancelled = true;
    };
  }, [client, facet.id, reportLoadError]);
  const knownLibraries = librariesAnswer?.libraries ?? null;
  const libraries = knownLibraries ?? NO_LIBRARIES;

  const [title, setTitle] = React.useState<LibraryFilesTitle | null>(null);
  React.useEffect(() => {
    if (state.titleId === null) return;
    let cancelled = false;
    void client
      .query<{ title: LibraryFilesTitle | null }>(libraryFilesTitleQuery, {
        id: state.titleId,
      })
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) return;
        if (error) reportLoadError(error);
        setTitle(data?.title ?? null);
      });
    return () => {
      cancelled = true;
    };
  }, [client, reportLoadError, state.titleId]);
  const shownTitle = title?.id === state.titleId ? title : null;
  const seasons = React.useMemo(
    () =>
      (shownTitle?.collections ?? []).flatMap(
        (collection) =>
          seasonNumberOfCollection(collection.collectionIndex) ?? [],
      ),
    [shownTitle],
  );

  // The server tells who released a file only to those with privileged access
  // to its library, so the column and filter show where one such library does.
  const shownTitleId = state.titleId;
  const shownTitleLibraryId = shownTitle?.libraryId;
  const releaseGroupShownIn = React.useCallback(
    (chosenLibraryIds: readonly string[]) => {
      const shownLibraryIds =
        shownTitleId !== null
          ? [shownTitleLibraryId]
          : chosenLibraryIds.length > 0
            ? chosenLibraryIds
            : libraries.length > 0
              ? libraries.map((library) => library.id)
              : [undefined];
      return shownLibraryIds.some((libraryId) =>
        hasPrivilegedTitleAccess(user, libraryId),
      );
    },
    [libraries, shownTitleId, shownTitleLibraryId, user],
  );
  const canViewReleaseGroup = releaseGroupShownIn(state.libraryIds);

  const filterReader = React.useMemo<LibraryFilesFilterReader>(
    () => ({
      libraryIds: knownLibraries?.map((library) => library.id) ?? null,
      hasEpisodes: facet.hasEpisodes,
      canViewReleaseGroup: releaseGroupShownIn,
    }),
    [facet.hasEpisodes, knownLibraries, releaseGroupShownIn],
  );
  const named = React.useMemo(
    () => libraryFilesAddressNamesList(searchParams),
    [searchParams],
  );
  const savedFilters = useLibraryFilesSavedFilters({
    scope: savedFilterFilesScopeForFacet(facet.id),
    state,
    changeState,
    named,
    opened,
    reader: filterReader,
    ready: knownLibraries !== null && !userLoading,
    readyFailed: librariesAnswer !== null && knownLibraries === null,
  });
  // Nothing about the list loads until what the page opens with is decided,
  // so it never loads a list it would discard.
  const { settled } = savedFilters;

  // The request as JSON is what identifies a page: the same filters, sort and
  // page number are the same request however the address was reached.
  const requestKey = JSON.stringify(libraryFilesVariables(facet.id, state));
  const [answer, setAnswer] = React.useState<Answer<LibraryMediaFile[]> | null>(
    null,
  );
  const requestSequenceRef = React.useRef(0);
  const loadFiles = React.useCallback(async () => {
    const sequence = ++requestSequenceRef.current;
    const { data, error } = await client
      .query<
        { libraryMediaFilesPage: Pick<LibraryMediaFilesPage, "items"> },
        LibraryMediaFilesVariables
      >(
        libraryMediaFilesPageQuery,
        JSON.parse(requestKey) as LibraryMediaFilesVariables,
        FRESH,
      )
      .toPromise();
    if (requestSequenceRef.current !== sequence) return;
    setAnswer(
      data && !error
        ? {
            key: requestKey,
            value: data.libraryMediaFilesPage.items,
            error: null,
          }
        : {
            key: requestKey,
            value: null,
            error: userFacingGraphQlErrorMessage(
              error,
              t("status.failedToLoad"),
              t,
            ),
          },
    );
  }, [client, requestKey, t]);
  React.useEffect(() => {
    if (settled) void loadFiles();
  }, [loadFiles, settled]);
  React.useEffect(
    () => () => {
      requestSequenceRef.current += 1;
    },
    [],
  );
  const current = answer?.key === requestKey ? answer : null;

  // Counts the finished deletions, which change a total and can take a
  // filter's last file away.
  const [deletions, setDeletions] = React.useState(0);
  const [retries, setRetries] = React.useState(0);

  // Order and page do not change the totals, so they are read once for a set
  // of filters and held while the pages under them turn.
  const totalsKey = JSON.stringify(
    libraryFilesTotalsVariables(facet.id, state),
  );
  const [totalsAnswer, setTotalsAnswer] =
    React.useState<Answer<LibraryMediaFilesTotals> | null>(null);
  React.useEffect(() => {
    if (!settled) return;
    let cancelled = false;
    void client
      .query<
        { libraryMediaFilesPage: LibraryMediaFilesTotals },
        LibraryMediaFilesVariables
      >(
        libraryMediaFilesTotalsQuery,
        JSON.parse(totalsKey) as LibraryMediaFilesVariables,
        FRESH,
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) return;
        setTotalsAnswer(
          data && !error
            ? { key: totalsKey, value: data.libraryMediaFilesPage, error: null }
            : {
                key: totalsKey,
                value: null,
                error: userFacingGraphQlErrorMessage(
                  error,
                  t("status.failedToLoad"),
                  t,
                ),
              },
        );
      });
    return () => {
      cancelled = true;
    };
  }, [client, deletions, retries, settled, t, totalsKey]);
  const totals = totalsAnswer?.key === totalsKey ? totalsAnswer : null;

  const page = React.useMemo<LibraryMediaFilesPage | null>(
    () =>
      current?.value && totals?.value
        ? { items: current.value, ...totals.value }
        : null,
    [current, totals],
  );
  const loadError = current?.error ?? totals?.error ?? null;

  // A page past the end, after a delete or from an old link, shows the last.
  const lastPage = page
    ? Math.max(0, Math.ceil(page.totalCount / LIBRARY_FILES_PAGE_SIZE) - 1)
    : null;
  React.useEffect(() => {
    if (lastPage !== null && state.page > lastPage) {
      changeState(changeLibraryFilesState(state, { page: lastPage }), {
        replace: true,
      });
    }
  }, [changeState, lastPage, state]);

  const optionsKey = JSON.stringify({
    facet: facet.id,
    libraryIds: state.libraryIds.length > 0 ? state.libraryIds : null,
    titleId: state.titleId,
  });
  const [options, setOptions] =
    React.useState<LibraryMediaFileFilterOptions>(NO_OPTIONS);
  React.useEffect(() => {
    if (!settled) return;
    let cancelled = false;
    void client
      .query<{
        libraryMediaFileFilterOptions: LibraryMediaFileFilterOptions;
      }>(
        libraryMediaFileFilterOptionsQuery,
        JSON.parse(optionsKey) as Record<string, unknown>,
        FRESH,
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) return;
        if (error) reportLoadError(error);
        setOptions(data?.libraryMediaFileFilterOptions ?? NO_OPTIONS);
      });
    return () => {
      cancelled = true;
    };
  }, [client, deletions, optionsKey, reportLoadError, settled]);

  // A selection belongs to the page it was made on: any change of filter,
  // sort or page leaves it behind, so a delete never reaches unseen rows.
  const [selection, setSelection] = React.useState({
    key: requestKey,
    ids: NO_SELECTION,
  });
  if (selection.key !== requestKey) {
    setSelection({ key: requestKey, ids: NO_SELECTION });
  }
  const updateSelectedIds = (
    update: (current: ReadonlySet<string>) => ReadonlySet<string>,
  ) =>
    setSelection((current) => ({
      key: requestKey,
      ids: update(current.key === requestKey ? current.ids : NO_SELECTION),
    }));

  const loadFilesRef = React.useRef(loadFiles);
  React.useEffect(() => {
    loadFilesRef.current = loadFiles;
  });
  const refreshAfterDelete = async () => {
    setDeletions((count) => count + 1);
    await loadFilesRef.current();
  };
  const selectionDeletion = useMediaFilesDeletion<LibraryMediaFile>({
    onQueued: () => updateSelectedIds(() => NO_SELECTION),
    onFinished: refreshAfterDelete,
  });
  const fileDeletion = useMediaFileDeletion<LibraryMediaFile, null>({
    captureContext: () => null,
    onQueued: (file) =>
      updateSelectedIds(
        (current) => new Set([...current].filter((id) => id !== file.id)),
      ),
    onFinished: refreshAfterDelete,
  });

  return (
    <>
      <LibraryFilesView
        facet={facet}
        state={state}
        onStateChange={changeState}
        onClearFilters={() => {
          setActiveSavedFilterId(savedFilters.scope, null);
          changeState(clearLibraryFilesFilters(state));
        }}
        savedFilters={savedFilters}
        page={page}
        error={loadError}
        onRetry={() => {
          setAnswer(null);
          setTotalsAnswer(null);
          setRetries((count) => count + 1);
          void loadFiles();
        }}
        options={options}
        libraries={libraries}
        titleName={
          state.titleId === null
            ? null
            : (shownTitle?.name ??
              page?.items[0]?.titleName ??
              t("label.loading"))
        }
        seasons={seasons}
        canDeleteFiles={libraries.some((library) =>
          canManageTitlesInLibrary(library.id),
        )}
        canDeleteFile={(file) =>
          canManageTitlesInLibrary(file.libraryId) &&
          !selectionDeletion.deletingFileIds.has(file.id) &&
          !fileDeletion.deletingFileIds.has(file.id)
        }
        canViewPath={(file) => hasPrivilegedLibraryAccess(user, file.libraryId)}
        canViewReleaseGroup={canViewReleaseGroup}
        selectedIds={selection.ids}
        onSelectedIdsChange={updateSelectedIds}
        onDeleteFile={fileDeletion.requestDelete}
        onDeleteFiles={selectionDeletion.requestDelete}
        onOpenTitle={(file) =>
          onOpenOverview(view, { id: file.titleId, libraryId: file.libraryId })
        }
      />
      {selectionDeletion.dialog}
      {fileDeletion.dialog}
    </>
  );
}
