import { Disc3 } from "lucide-react";
import {
  type ReactNode,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { PageHeader } from "@/components/common/page-header";
import { useOpticalImportForTitle } from "@/components/containers/optical-disc-import";
import { useOpticalDiscEject } from "@/components/containers/optical-discs-panel";
import { Button } from "@/components/ui/button";
import {
  OpticalDiscGroups,
  type OpticalDriveImport,
  OpticalLoadFailed,
} from "@/components/views/optical/optical-disc-entry";
import {
  OpticalImportRow,
  OpticalImportsTable,
} from "@/components/views/optical/optical-import-row";
import {
  SECTION_FOOTER_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  opticalDrivesQuery,
  opticalImportChangedSubscription,
  opticalImportsQuery,
  type OpticalDrive,
  type OpticalImport,
} from "@/lib/graphql/optical";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useOpenItemParam } from "@/lib/hooks/use-open-item-param";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { formatUiTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  opticalDriveCanEject,
  opticalDrivesWithoutImport,
  opticalOpenImportsByDrive,
} from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import { opticalReadAttemptLines } from "@/lib/utils/optical-read-attempts";
import {
  opticalReadEndedBadly,
  opticalReadOutcome,
} from "@/lib/utils/optical-read-outcome";
import {
  opticalDiscReleaseMessage,
  opticalImportCanCancel,
  opticalImportFacts,
  opticalImportOpens,
  opticalImportPresentation,
  opticalReadProgress,
} from "@/lib/utils/optical-import-status";

type DrivesResult = { opticalDrives?: OpticalDrive[] | null };
type ImportsResult = {
  opticalImports?: {
    items: OpticalImport[];
    endCursor: string | null;
    hasNextPage: boolean;
  } | null;
};

/** The page shows a disc with an open import by the import's row alone. */
const NO_IMPORTS: ReadonlyMap<string, OpticalDriveImport> = new Map();
/** How many imports a page of the list holds. */
const IMPORTS_PAGE = 50;

/**
 * Activity → Optical discs: the drives on connected workers, grouped by
 * worker, with the actions each drive offers, and the disc imports below. A
 * disc with an open import is shown by the import's row alone.
 */
export function OpticalDiscsContainer() {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [drives, setDrives] = useState<OpticalDrive[] | null>(null);
  const [imports, setImports] = useState<OpticalImport[] | null>(null);
  const [cursor, setCursor] = useState<string | null>(null);
  const [hasMore, setHasMore] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const { ejecting, eject } = useOpticalDiscEject();
  const refreshLists = useRef<() => void>(() => {});
  const importFlow = useOpticalImportForTitle(() => refreshLists.current());
  const viewImport = importFlow.view;
  // A link names the import to open, listed on this page or not.
  const [openImportId, clearOpenImportId] = useOpenItemParam();
  useEffect(() => {
    if (openImportId === null) return;
    viewImport(openImportId, null);
    clearOpenImportId();
  }, [openImportId, clearOpenImportId, viewImport]);
  /** Why the first load of a section failed, until one succeeds. */
  const [drivesError, setDrivesError] = useState<string | null>(null);
  const [importsError, setImportsError] = useState<string | null>(null);
  const drivesShown = useRef(false);
  const importsShown = useRef(false);

  const loadDrives = useCallback(async () => {
    try {
      const { data, error } = await client
        .query<DrivesResult>(
          opticalDrivesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      setDrives(data?.opticalDrives ?? []);
      setDrivesError(null);
      drivesShown.current = true;
    } catch (error) {
      // The drives on screen stay, and the next check-in reads them again.
      if (drivesShown.current) return;
      setDrivesError(opticalErrorMessage(error, t, t("status.failedToLoad")));
    }
  }, [client, t]);

  const readImports = useCallback(
    async (after: string | null) => {
      const { data, error } = await client
        .query<ImportsResult>(
          opticalImportsQuery,
          { first: IMPORTS_PAGE, after },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      return data?.opticalImports ?? null;
    },
    [client],
  );

  // A change reads the first page again; pages loaded past it are dropped,
  // since the change may have moved rows between them.
  const loadImports = useCallback(async () => {
    try {
      const page = await readImports(null);
      setImports(page?.items ?? []);
      setCursor(page?.endCursor ?? null);
      setHasMore(page?.hasNextPage ?? false);
      setImportsError(null);
      importsShown.current = true;
    } catch (error) {
      if (importsShown.current) return;
      setImportsError(opticalErrorMessage(error, t, t("status.failedToLoad")));
    }
  }, [readImports, t]);

  useEffect(() => {
    refreshLists.current = () => {
      void loadDrives();
      void loadImports();
    };
  }, [loadDrives, loadImports]);

  const loadMore = async () => {
    if (!cursor) return;
    setLoadingMore(true);
    try {
      const page = await readImports(cursor);
      if (page) {
        const known = new Set((imports ?? []).map((row) => row.id));
        setImports([
          ...(imports ?? []),
          ...page.items.filter((row) => !known.has(row.id)),
        ]);
        setCursor(page.endCursor);
        setHasMore(page.hasNextPage);
      }
    } catch (error) {
      setGlobalStatus(opticalErrorMessage(error, t, t("status.failedToLoad")), {
        level: "ERROR",
      });
    } finally {
      setLoadingMore(false);
    }
  };

  // Drives arrive with each worker check-in, which rings this change.
  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.opticalDrives",
    refresh: loadDrives,
  });
  useRefreshOnChange({
    subscription: opticalImportChangedSubscription,
    requestKey: "opticalImportChanged.opticalImports",
    refresh: loadImports,
  });

  const openByDrive = useMemo(
    () => opticalOpenImportsByDrive(imports ?? [], drives ?? []),
    [imports, drives],
  );
  const waiting = useMemo(
    () => opticalDrivesWithoutImport(drives ?? [], openByDrive),
    [drives, openByDrive],
  );
  /** The drive holding the disc of each open import, by import id. */
  const driveByImport = useMemo(() => {
    const byImport = new Map<string, OpticalDrive>();
    for (const drive of drives ?? []) {
      const open = openByDrive.get(drive.id);
      if (open && drive.state !== "EMPTY") byImport.set(open.id, drive);
    }
    return byImport;
  }, [drives, openByDrive]);

  if (
    (drives === null && drivesError === null) ||
    (imports === null && importsError === null)
  ) {
    return (
      <OpticalDiscsPage>
        <SectionLoading />
      </OpticalDiscsPage>
    );
  }

  return (
    <OpticalDiscsPage>
      {drives === null ? (
        <OpticalLoadFailed
          id="optical-discs-load-failed"
          message={drivesError}
          onRetry={() => {
            setDrivesError(null);
            void loadDrives();
          }}
        />
      ) : drives.length === 0 ? (
        <div
          id="optical-discs-empty"
          className="flex flex-col items-center gap-2 py-12 text-center text-muted-foreground"
        >
          <Disc3 className="h-8 w-8" aria-hidden="true" />
          <p className="font-medium text-[var(--scry-ink2)]">
            {t("optical.noDrives")}
          </p>
          <p>{t("optical.noDrivesHelp")}</p>
        </div>
      ) : waiting.length === 0 ? null : (
        <OpticalDiscGroups
          id="optical-discs"
          idPrefix="optical"
          drives={waiting}
          openByDrive={NO_IMPORTS}
          actions={{
            inspecting: importFlow.inspecting,
            ejecting,
            cancelling: importFlow.cancelling,
            onImport: (drive) => void importFlow.inspect(drive, null),
            onContinue: (importId) => viewImport(importId, null),
            onCancel: importFlow.askCancel,
            onEject: (drive) => void eject(drive),
          }}
        />
      )}

      <TranscodeSectionCard
        id="optical-imports"
        title={t("optical.imports.title")}
      >
        {imports === null ? (
          <OpticalLoadFailed
            id="optical-imports-load-failed"
            message={importsError}
            onRetry={() => {
              setImportsError(null);
              void loadImports();
            }}
          />
        ) : imports.length === 0 ? (
          <p
            id="optical-imports-empty"
            className="px-4 py-8 text-center text-muted-foreground"
          >
            {t("optical.imports.empty")}
          </p>
        ) : (
          <OpticalImportsTable id="optical-imports-table">
            {imports.map((row, rowIndex) => {
              const facts = opticalImportFacts(row);
              const presentation = opticalImportPresentation(facts);
              const drive = driveByImport.get(row.id);
              return (
                <OpticalImportRow
                  key={row.id}
                  id={selectorId("optical-import", String(rowIndex))}
                  discLabel={row.discLabel}
                  discFormat={row.discType}
                  libraryTitle={row.titleName}
                  titleChosen={row.titleId !== null}
                  presentation={presentation}
                  overall={row.progress}
                  progress={opticalReadProgress(facts)}
                  discRelease={opticalDiscReleaseMessage(row, t)}
                  outcome={
                    opticalReadEndedBadly(row)
                      ? opticalReadOutcome(row, t)
                      : null
                  }
                  attempts={opticalReadAttemptLines(row, t, (at) =>
                    formatUiTime(at, dateTimeFormat),
                  )}
                  expiresAt={row.expiresAt}
                  busy={ejecting !== null || importFlow.cancelling !== null}
                  opens={opticalImportOpens(row.state)}
                  onOpen={() => viewImport(row.id, null)}
                  onCancel={
                    opticalImportCanCancel(row)
                      ? () => importFlow.askCancel(row.id)
                      : undefined
                  }
                  cancelling={importFlow.cancelling === row.id}
                  onEject={
                    drive && opticalDriveCanEject(drive, row)
                      ? () => void eject(drive)
                      : undefined
                  }
                />
              );
            })}
          </OpticalImportsTable>
        )}
        {hasMore ? (
          <div className={cn(SECTION_FOOTER_CLASS, "flex justify-center")}>
            <Button
              id="optical-imports-more"
              type="button"
              variant="outline"
              size="sm"
              disabled={loadingMore}
              onClick={() => void loadMore()}
            >
              {loadingMore ? <LoadingMark className="h-3.5 w-3.5" /> : null}
              {t("label.loadMore")}
            </Button>
          </div>
        ) : null}
      </TranscodeSectionCard>

      {importFlow.dialog}
    </OpticalDiscsPage>
  );
}

/** The page every state of the drives and imports is shown in. */
function OpticalDiscsPage({ children }: { children: ReactNode }) {
  const t = useTranslate();
  return (
    <div className="min-w-0 flex-1 overflow-y-auto bg-transparent">
      <div className="mx-auto flex min-h-0 w-full max-w-none flex-1 flex-col gap-6 px-4 py-5 text-sm sm:px-6 md:px-[30px] md:py-[26px] md:pb-[60px]">
        <PageHeader
          className="mb-0"
          trail={[t("nav.group.automation")]}
          icon={Disc3}
          title={t("activity.optical")}
        />
        {children}
      </div>
    </div>
  );
}

function SectionLoading() {
  const t = useTranslate();
  return (
    <div
      role="status"
      className="flex items-center justify-center gap-2 py-16 text-muted-foreground"
    >
      <LoadingMark className="h-4 w-4" />
      {t("label.loading")}
    </div>
  );
}
