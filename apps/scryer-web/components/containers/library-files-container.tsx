import * as React from "react";
import { useSearchParams } from "react-router";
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
} from "@/lib/graphql/library-files";
import { librariesQuery } from "@/lib/graphql/queries";
import { useAuth } from "@/lib/hooks/use-auth";
import type { LibraryRecord } from "@/lib/types";
import type {
  LibraryFilesTitle,
  LibraryMediaFile,
  LibraryMediaFileFilterOptions,
  LibraryMediaFilesPage,
  LibraryMediaFilesVariables,
} from "@/lib/types/library-files";
import {
  changeLibraryFilesState,
  LIBRARY_FILES_PAGE_SIZE,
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
const FRESH = { requestPolicy: "network-only" } as const;

/** One answer, held with the request it is for so a late one never shows. */
type Answer =
  | { key: string; page: LibraryMediaFilesPage; error: null }
  | { key: string; page: null; error: string };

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
  const { user } = useAuth();
  const setGlobalStatus = useGlobalStatus();
  const [searchParams, setSearchParams] = useSearchParams();
  const state = React.useMemo(
    () => parseLibraryFilesUrl(searchParams),
    [searchParams],
  );
  const changeState = React.useCallback(
    (next: LibraryFilesUrlState, options?: { replace?: boolean }) =>
      setSearchParams((current) => writeLibraryFilesUrl(current, next), {
        replace: options?.replace ?? false,
      }),
    [setSearchParams],
  );

  const reportLoadError = React.useCallback(
    (error: unknown) =>
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      ),
    [setGlobalStatus, t],
  );

  // The request as JSON is what identifies a page: the same filters, sort and
  // page number are the same request however the address was reached.
  const requestKey = JSON.stringify(libraryFilesVariables(facet.id, state));
  const [answer, setAnswer] = React.useState<Answer | null>(null);
  const requestSequenceRef = React.useRef(0);
  const loadFiles = React.useCallback(async () => {
    const sequence = ++requestSequenceRef.current;
    const { data, error } = await client
      .query<
        { libraryMediaFilesPage: LibraryMediaFilesPage },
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
        ? { key: requestKey, page: data.libraryMediaFilesPage, error: null }
        : {
            key: requestKey,
            page: null,
            error: userFacingGraphQlErrorMessage(
              error,
              t("status.failedToLoad"),
              t,
            ),
          },
    );
  }, [client, requestKey, t]);
  React.useEffect(() => {
    void loadFiles();
  }, [loadFiles]);
  React.useEffect(
    () => () => {
      requestSequenceRef.current += 1;
    },
    [],
  );
  const current = answer?.key === requestKey ? answer : null;
  const page = current?.page ?? null;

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

  const [libraries, setLibraries] = React.useState<LibraryRecord[]>([]);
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
        setLibraries(data?.libraries ?? []);
      });
    return () => {
      cancelled = true;
    };
  }, [client, facet.id, reportLoadError]);

  const optionsKey = JSON.stringify({
    facet: facet.id,
    libraryIds: state.libraryIds.length > 0 ? state.libraryIds : null,
    titleId: state.titleId,
  });
  const [options, setOptions] =
    React.useState<LibraryMediaFileFilterOptions>(NO_OPTIONS);
  // Counts the finished deletions, which can take a filter's last file away.
  const [deletions, setDeletions] = React.useState(0);
  React.useEffect(() => {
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
  }, [client, deletions, optionsKey, reportLoadError]);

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
  const shownLibraryIds =
    state.titleId !== null
      ? [shownTitle?.libraryId]
      : state.libraryIds.length > 0
        ? state.libraryIds
        : libraries.length > 0
          ? libraries.map((library) => library.id)
          : [undefined];
  const canViewReleaseGroup = shownLibraryIds.some((libraryId) =>
    hasPrivilegedTitleAccess(user, libraryId),
  );

  // A selection belongs to the page it was made on: any change of filter,
  // sort or page leaves it behind, so a delete never reaches unseen rows.
  const [selection, setSelection] = React.useState({
    key: requestKey,
    ids: NO_SELECTION,
  });
  if (selection.key !== requestKey) {
    setSelection({ key: requestKey, ids: NO_SELECTION });
  }
  const setSelectedIds = (ids: ReadonlySet<string>) =>
    setSelection({ key: requestKey, ids });

  const loadFilesRef = React.useRef(loadFiles);
  React.useEffect(() => {
    loadFilesRef.current = loadFiles;
  });
  const refreshAfterDelete = async () => {
    setDeletions((count) => count + 1);
    await loadFilesRef.current();
  };
  const selectionDeletion = useMediaFilesDeletion<LibraryMediaFile>({
    onQueued: () => setSelectedIds(NO_SELECTION),
    onFinished: refreshAfterDelete,
  });
  const fileDeletion = useMediaFileDeletion<LibraryMediaFile, null>({
    captureContext: () => null,
    onQueued: (file) =>
      setSelectedIds(
        new Set([...selection.ids].filter((id) => id !== file.id)),
      ),
    onFinished: refreshAfterDelete,
  });

  return (
    <>
      <LibraryFilesView
        facet={facet}
        state={state}
        onStateChange={changeState}
        page={page}
        error={current?.error ?? null}
        onRetry={() => {
          setAnswer(null);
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
        onSelectedIdsChange={setSelectedIds}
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
