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
import {
  OpticalTitleChooser,
  useOpticalImportForTitle,
} from "@/components/containers/optical-disc-import";
import { OpticalImportDialog } from "@/components/containers/optical-import-dialog";
import { Button } from "@/components/ui/button";
import {
  OpticalDriveRow,
  OpticalWorkerGroup,
} from "@/components/views/optical/optical-drive-row";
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
  cancelOpticalImportMutation,
  ejectOpticalDiscMutation,
  opticalDrivesQuery,
  opticalImportChangedSubscription,
  opticalImportsQuery,
  startOpticalImportMutation,
  type OpticalDrive,
  type OpticalImport,
} from "@/lib/graphql/optical";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useOpenItemParam } from "@/lib/hooks/use-open-item-param";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { OpticalCancelConfirm } from "@/components/views/optical/optical-cancel-confirm";
import { cn } from "@/lib/utils";
import { formatUiTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  groupOpticalDrivesByWorker,
  opticalDriveActions,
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
  opticalImportPresentation,
  opticalReadProgress,
  opticalReadProgressLabel,
} from "@/lib/utils/optical-import-status";

type DrivesResult = { opticalDrives?: OpticalDrive[] | null };
type ImportsResult = {
  opticalImports?: {
    items: OpticalImport[];
    endCursor: string | null;
    hasNextPage: boolean;
  } | null;
};

/** How many imports a page of the list holds. */
const IMPORTS_PAGE = 50;

/** The drive and import action running, so one runs at a time. */
type Busy = { key: string; kind: "eject" | "cancel" | "retry" } | null;

/**
 * Activity → Optical discs: the drives on connected workers, grouped by
 * worker, with the actions each drive offers, and the disc imports below.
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
  const [busy, setBusy] = useState<Busy>(null);
  /** The import open in the dialog, by id. */
  const [viewing, setViewing] = useState<string | null>(null);
  // A link names the import to open, listed on this page or not.
  const [openImportId, clearOpenImportId] = useOpenItemParam();
  useEffect(() => {
    if (openImportId === null) return;
    setViewing(openImportId);
    clearOpenImportId();
  }, [openImportId, clearOpenImportId]);
  /** The drive a library title is being chosen for. */
  const [importing, setImporting] = useState<OpticalDrive | null>(null);
  const importFlow = useOpticalImportForTitle();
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

  const groups = useMemo(
    () => (drives ? groupOpticalDrivesByWorker(drives) : []),
    [drives],
  );
  const openByDrive = useMemo(
    () => opticalOpenImportsByDrive(imports ?? []),
    [imports],
  );

  const run = async (
    next: NonNullable<Busy>,
    action: () => Promise<string | null>,
  ) => {
    setBusy(next);
    try {
      const done = await action();
      if (done) setGlobalStatus(done, { level: "SUCCESS" });
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setBusy(null);
    }
  };

  const eject = (drive: OpticalDrive) =>
    run({ key: drive.id, kind: "eject" }, async () => {
      const { error } = await client
        .mutation(ejectOpticalDiscMutation, { driveId: drive.id })
        .toPromise();
      if (error) throw error;
      return t("optical.ejected");
    });

  // A paused read of the whole disc starts a new set of attempts as it was.
  const readAgain = (row: OpticalImport) =>
    run({ key: row.id, kind: "retry" }, async () => {
      const { error } = await client
        .mutation(startOpticalImportMutation, {
          importId: row.id,
          titleId: row.titleId,
          copyMode: row.copyMode,
          titles: null,
        })
        .toPromise();
      if (error) throw error;
      await loadImports();
      return null;
    });

  // Cancelling cannot be undone, so it is asked first.
  const [cancelAsked, setCancelAsked] = useState<string | null>(null);
  const cancel = (id: string) =>
    run({ key: id, kind: "cancel" }, async () => {
      const { error } = await client
        .mutation(cancelOpticalImportMutation, { id })
        .toPromise();
      if (error) throw error;
      setCancelAsked(null);
      return t("optical.importCancelled");
    });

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
        <SectionLoadFailed
          id="optical-discs-load-failed"
          message={drivesError}
          onRetry={() => {
            setDrivesError(null);
            void loadDrives();
          }}
        />
      ) : groups.length === 0 ? (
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
      ) : (
        <div id="optical-discs" className="space-y-4">
          {groups.map((group, groupIndex) => {
            const groupId = selectorId("optical-worker", String(groupIndex));
            return (
              <OpticalWorkerGroup
                key={group.workerId}
                id={groupId}
                workerName={group.workerName}
              >
                {group.drives.map((drive, driveIndex) => (
                  <OpticalDriveEntry
                    key={drive.id}
                    id={selectorId(groupId, "drive", String(driveIndex))}
                    drive={drive}
                    index={driveIndex}
                    openImport={openByDrive.get(drive.id) ?? null}
                    busy={busy}
                    inspecting={importFlow.inspecting === drive.id}
                    onInspect={() => setImporting(drive)}
                    onView={(row) => setViewing(row.id)}
                    onCancel={(row) => setCancelAsked(row.id)}
                    onEject={() => void eject(drive)}
                  />
                ))}
              </OpticalWorkerGroup>
            );
          })}
        </div>
      )}

      <TranscodeSectionCard
        id="optical-imports"
        title={t("optical.imports.title")}
      >
        {imports === null ? (
          <SectionLoadFailed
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
              // A failed read is read again from the import, where its
              // reader is chosen; a failed inspection is not retried here.
              const paused = presentation.status === "readPaused";
              // Chosen titles are named again, which the import does.
              const retryHere =
                paused && row.titleId !== null && row.copyMode === "WHOLE_DISC";
              const served =
                retryHere ||
                presentation.action === "VIEW" ||
                presentation.action === "REVIEW"
                  ? presentation
                  : presentation.status === "readFailed" || paused
                    ? { ...presentation, action: "REVIEW" as const }
                    : { ...presentation, action: null };
              return (
                <OpticalImportRow
                  key={row.id}
                  id={selectorId("optical-import", String(rowIndex))}
                  discLabel={row.discLabel}
                  discFormat={row.discType}
                  libraryTitle={row.titleName}
                  titleChosen={row.titleId !== null}
                  presentation={served}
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
                  busy={busy !== null}
                  onAction={(action) =>
                    action === "RETRY"
                      ? void readAgain(row)
                      : setViewing(row.id)
                  }
                  onView={retryHere ? () => setViewing(row.id) : undefined}
                  onCancel={
                    paused && opticalImportCanCancel(row)
                      ? () => setCancelAsked(row.id)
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

      <OpticalTitleChooser
        open={importing !== null}
        busy={importFlow.inspecting !== null}
        onChoose={(title) => {
          if (!importing) return;
          void importFlow
            .inspect(importing, title)
            .then(() => setImporting(null));
        }}
        onClose={() => setImporting(null)}
      />
      {importFlow.dialog}
      <OpticalImportDialog
        importId={viewing}
        cancelling={busy?.kind === "cancel" && busy.key === viewing}
        onCancel={(row) => setCancelAsked(row.id)}
        onClose={() => setViewing(null)}
      />
      <OpticalCancelConfirm
        open={cancelAsked !== null}
        busy={busy?.kind === "cancel"}
        onConfirm={() => (cancelAsked ? cancel(cancelAsked) : undefined)}
        onClose={() => setCancelAsked(null)}
      />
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

/** A section that could not be read at all, and reading it again. */
function SectionLoadFailed({
  id,
  message,
  onRetry,
}: {
  id: string;
  message: string | null;
  onRetry: () => void;
}) {
  const t = useTranslate();
  return (
    <div
      id={id}
      className="flex flex-col items-center gap-3 px-4 py-8 text-center"
    >
      <p role="alert" className="text-[var(--scry-danger-text-soft)]">
        {message}
      </p>
      <Button
        id={selectorId(id, "retry")}
        type="button"
        variant="outline"
        size="sm"
        onClick={onRetry}
      >
        {t("label.retry")}
      </Button>
    </div>
  );
}

/** One drive with the actions it offers. */
function OpticalDriveEntry({
  id,
  drive,
  index,
  openImport,
  busy,
  inspecting,
  onInspect,
  onView,
  onCancel,
  onEject,
}: {
  id: string;
  drive: OpticalDrive;
  index: number;
  openImport: OpticalImport | null;
  busy: Busy;
  inspecting: boolean;
  onInspect: () => void;
  onView: (row: OpticalImport) => void;
  onCancel: (row: OpticalImport) => void;
  onEject: () => void;
}) {
  const t = useTranslate();
  const actions = opticalDriveActions(drive, openImport);
  const facts = openImport ? opticalImportFacts(openImport) : null;
  const progress = facts ? opticalReadProgress(facts) : null;
  const pending = (kind: NonNullable<Busy>["kind"], key: string) =>
    busy?.kind === kind && busy.key === key;
  return (
    <OpticalDriveRow
      id={id}
      drive={drive}
      index={index}
      read={
        progress
          ? {
              fraction: progress.fraction,
              label: opticalReadProgressLabel(progress, t),
            }
          : null
      }
      actions={
        <>
          {actions.import ? (
            <Button
              id={selectorId(id, "import")}
              type="button"
              variant="primary"
              size="sm"
              disabled={busy !== null || inspecting}
              onClick={onInspect}
            >
              {inspecting ? <LoadingMark className="h-3.5 w-3.5" /> : null}
              {inspecting ? t("optical.inspecting") : t("optical.drive.import")}
            </Button>
          ) : null}
          {actions.view && openImport ? (
            <Button
              id={selectorId(id, "view")}
              type="button"
              variant="outline"
              size="sm"
              onClick={() => onView(openImport)}
            >
              {t("optical.drive.viewImport")}
            </Button>
          ) : null}
          {actions.cancel && openImport ? (
            <Button
              id={selectorId(id, "cancel")}
              type="button"
              variant="outline"
              size="sm"
              disabled={busy !== null}
              onClick={() => onCancel(openImport)}
            >
              {pending("cancel", openImport.id) ? (
                <LoadingMark className="h-3.5 w-3.5" />
              ) : null}
              {t("uiAttr.Cancel_import")}
            </Button>
          ) : null}
          {actions.eject ? (
            <Button
              id={selectorId(id, "eject")}
              type="button"
              variant="outline"
              size="sm"
              disabled={busy !== null}
              onClick={onEject}
            >
              {pending("eject", drive.id) ? (
                <LoadingMark className="h-3.5 w-3.5" />
              ) : null}
              {t("optical.drive.eject")}
            </Button>
          ) : null}
        </>
      }
    />
  );
}
