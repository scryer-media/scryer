import { Disc3 } from "lucide-react";
import {
  type ReactNode,
  useCallback,
  useEffect,
  useMemo,
  useState,
} from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { OpticalImportDialog } from "@/components/containers/optical-import-dialog";
import { OpticalCancelConfirm } from "@/components/views/optical/optical-cancel-confirm";
import { OpticalTitlePicker } from "@/components/views/optical/optical-title-picker";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  cancelOpticalImportMutation,
  inspectOpticalDiscMutation,
  opticalDrivesQuery,
  opticalOpenImportsQuery,
  type OpticalDrive,
  type OpticalImport,
} from "@/lib/graphql/optical";
import { useSessionUser } from "@/lib/hooks/use-auth";
import type { TitleRecord } from "@/lib/types";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  OPTICAL_DRIVE_STATE_KEYS,
  opticalDriveChoices,
} from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import { nextOpticalPage } from "@/lib/utils/optical-pages";
import {
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";

type DrivesResult = { opticalDrives?: OpticalDrive[] | null };
type OpenImport = Pick<
  OpticalImport,
  "id" | "driveId" | "state" | "readPhase" | "titleId" | "discLabel"
>;
type OpenImportsResult = {
  opticalImports?: {
    items: OpenImport[];
    endCursor: string | null;
    hasNextPage: boolean;
  } | null;
};

/**
 * The open imports the viewer may see, newest first, read a page at a time up
 * to a bound.
 */
async function readOpenImports(
  client: ReturnType<typeof useClient>,
): Promise<OpenImport[]> {
  const imports: OpenImport[] = [];
  let after: string | null = null;
  for (let read = 1; ; read += 1) {
    const { data, error } = await client
      .query<OpenImportsResult>(
        opticalOpenImportsQuery,
        { after },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    const page: OpenImportsResult["opticalImports"] = data?.opticalImports;
    if (!page) return imports;
    imports.push(...page.items);
    after = nextOpticalPage(page, after, read);
    if (after === null) return imports;
  }
}

/** The library title a disc is imported into. */
export type OpticalImportTarget = { id: string; facet: string };

/**
 * Inspect the disc in a drive for a library title and follow the import,
 * whose dialog chooses its titles and starts it. Returns the inspect call
 * and the dialog.
 */
export function useOpticalImportForTitle(): {
  inspecting: string | null;
  inspect: (
    drive: Pick<OpticalDrive, "id">,
    target: OpticalImportTarget,
  ) => Promise<void>;
  /**
   * Open an import already started on a drive; one with no library title yet
   * starts with `suggestedTitleId` chosen.
   */
  view: (importId: string, suggestedTitleId: string) => void;
  dialog: ReactNode;
} {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [inspecting, setInspecting] = useState<string | null>(null);
  const [cancelling, setCancelling] = useState(false);
  const [cancelAsked, setCancelAsked] = useState<string | null>(null);
  const [viewing, setViewing] = useState<{
    importId: string;
    startForTitleId: string | null;
    suggestedTitleId: string | null;
  } | null>(null);

  const inspect = useCallback(
    async (drive: Pick<OpticalDrive, "id">, target: OpticalImportTarget) => {
      setInspecting(drive.id);
      try {
        const { data, error } = await client
          .mutation<{ inspectOpticalDisc?: string | null }>(
            inspectOpticalDiscMutation,
            { driveId: drive.id },
          )
          .toPromise();
        if (error) throw error;
        if (data?.inspectOpticalDisc) {
          setViewing({
            importId: data.inspectOpticalDisc,
            startForTitleId: target.id,
            suggestedTitleId: null,
          });
        }
      } catch (error) {
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToUpdate")),
          { level: "ERROR" },
        );
      } finally {
        setInspecting(null);
      }
    },
    [client, setGlobalStatus, t],
  );

  const cancel = async (id: string) => {
    setCancelling(true);
    try {
      const { error } = await client
        .mutation(cancelOpticalImportMutation, { id })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("optical.importCancelled"), { level: "SUCCESS" });
      setCancelAsked(null);
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setCancelling(false);
    }
  };

  const view = useCallback((importId: string, suggestedTitleId: string) => {
    setViewing({ importId, startForTitleId: null, suggestedTitleId });
  }, []);

  return {
    inspecting,
    inspect,
    view,
    dialog: (
      <>
        <OpticalImportDialog
          importId={viewing?.importId ?? null}
          startForTitleId={viewing?.startForTitleId ?? null}
          suggestedTitleId={viewing?.suggestedTitleId ?? null}
          cancelling={cancelling}
          onCancel={(row) => setCancelAsked(row.id)}
          onClose={() => setViewing(null)}
        />
        <OpticalCancelConfirm
          open={cancelAsked !== null}
          busy={cancelling}
          onConfirm={() => (cancelAsked ? cancel(cancelAsked) : undefined)}
          onClose={() => setCancelAsked(null)}
        />
      </>
    ),
  };
}

/**
 * "Import from disc" on a title's page: offered to a viewer who may resolve
 * imports in the title's library while some drive is listed, which needs
 * optical import on. The drives are read once when the page opens and again
 * when the chooser opens.
 */
export function useTitleDiscImport(
  title: (OpticalImportTarget & { libraryId: string | null }) | null,
): { available: boolean; open: () => void; dialogs: ReactNode } {
  const t = useTranslate();
  const client = useClient();
  const user = useSessionUser();
  const permitted =
    title !== null &&
    hasLibraryPermission(
      user,
      title.libraryId,
      LIBRARY_PERMISSIONS.resolveImports,
    );
  const [drives, setDrives] = useState<OpticalDrive[] | null>(null);
  const [openImports, setOpenImports] = useState<OpenImport[]>([]);
  const [choosing, setChoosing] = useState(false);
  const setGlobalStatus = useGlobalStatus();
  const flow = useOpticalImportForTitle();

  // The title's own open import, and the one that holds a drive, are offered
  // to view. Read when the chooser opens.
  const loadOpenImports = useCallback(async () => {
    try {
      setOpenImports(await readOpenImports(client));
    } catch (error) {
      setOpenImports([]);
      setGlobalStatus(opticalErrorMessage(error, t, t("status.failedToLoad")), {
        level: "ERROR",
      });
    }
  }, [client, setGlobalStatus, t]);

  const loadDrives = useCallback(async () => {
    const { data, error } = await client
      .query<DrivesResult>(
        opticalDrivesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    // With optical import off, or no drive on any worker, nothing is offered.
    setDrives(error ? [] : (data?.opticalDrives ?? []));
  }, [client]);

  useEffect(() => {
    if (permitted) void loadDrives();
  }, [permitted, loadDrives]);

  const available = permitted && (drives?.length ?? 0) > 0;
  return {
    available,
    open: () => {
      setChoosing(true);
      void loadDrives();
      void loadOpenImports();
    },
    dialogs: (
      <>
        {title ? (
          <OpticalDriveChooser
            open={choosing}
            drives={drives ?? []}
            openImports={openImports}
            titleId={title.id}
            inspecting={flow.inspecting}
            onChoose={(drive) =>
              void flow.inspect(drive, title).then(() => setChoosing(false))
            }
            onView={(importId) => {
              setChoosing(false);
              flow.view(importId, title.id);
            }}
            onClose={() => setChoosing(false)}
            description={t("optical.discImport.chooseDrive")}
          />
        ) : null}
        {flow.dialog}
      </>
    ),
  };
}

/**
 * The drives to import from. A drive holding a ready disc can be chosen; an
 * open import on it is offered beside that, and alone while it holds the
 * drive. The title's own open import is offered whatever its drive holds.
 */
function OpticalDriveChooser({
  open,
  drives,
  openImports,
  titleId,
  inspecting,
  description,
  onChoose,
  onView,
  onClose,
}: {
  open: boolean;
  drives: readonly OpticalDrive[];
  openImports: readonly OpenImport[];
  /** The library title the disc is imported into. */
  titleId: string;
  inspecting: string | null;
  description: string;
  onChoose: (drive: OpticalDrive) => void;
  onView: (importId: string) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const { byDrive, elsewhere } = useMemo(
    () => opticalDriveChoices(drives, openImports, titleId),
    [drives, openImports, titleId],
  );
  const offered =
    elsewhere.length > 0 ||
    [...byDrive.values()].some((choice) => choice.inspect || choice.view);
  const viewButton = (id: string, row: OpenImport) => (
    <Button
      id={id}
      type="button"
      variant="outline"
      className="h-auto shrink-0"
      disabled={inspecting !== null}
      onClick={() => onView(row.id)}
    >
      {row.titleId === titleId
        ? t("optical.drive.viewTitleImport")
        : t("optical.drive.viewImport")}
    </Button>
  );
  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <DialogContent id="optical-drive-chooser" className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("optical.discImport.action")}</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
        </DialogHeader>
        <ul className="space-y-2 text-sm">
          {drives.map((drive, index) => {
            const choice = byDrive.get(drive.id);
            const id = selectorId("optical-drive-chooser", "drive", index);
            return (
              <li key={drive.id} className="flex items-stretch gap-2">
                <Button
                  id={id}
                  type="button"
                  variant="outline"
                  className="h-auto min-w-0 flex-1 justify-start gap-3 py-2 text-left"
                  disabled={!choice?.inspect || inspecting !== null}
                  onClick={() => onChoose(drive)}
                >
                  {inspecting === drive.id ? (
                    <LoadingMark className="h-4 w-4" />
                  ) : (
                    <Disc3 className="h-4 w-4 shrink-0" aria-hidden="true" />
                  )}
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-medium">
                      {drive.label ??
                        t("optical.driveNumber", { number: index + 1 })}
                    </span>
                    <span className="block truncate text-xs text-muted-foreground">
                      {drive.workerName} ·{" "}
                      {t(OPTICAL_DRIVE_STATE_KEYS[drive.state])}
                    </span>
                  </span>
                </Button>
                {choice?.view
                  ? viewButton(selectorId(id, "view"), choice.view)
                  : null}
              </li>
            );
          })}
          {elsewhere.map((row, index) => {
            const id = selectorId("optical-drive-chooser", "import", index);
            return (
              <li key={row.id} className="flex items-center gap-3">
                <span className="min-w-0 flex-1 truncate">
                  {row.discLabel ?? t("optical.import.unlabelled")}
                </span>
                {viewButton(id, row)}
              </li>
            );
          })}
        </ul>
        {!offered ? (
          <p
            id="optical-drive-chooser-none"
            className="text-sm text-muted-foreground"
          >
            {t("optical.discImport.noReadyDrive")}
          </p>
        ) : null}
      </DialogContent>
    </Dialog>
  );
}

/**
 * Activity's Import on a drive: the library title to import the disc into,
 * from the app's title search, limited to visible facets and to libraries the
 * viewer may resolve imports in.
 */
export function OpticalTitleChooser({
  open,
  busy,
  onChoose,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  onChoose: (title: TitleRecord) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const [title, setTitle] = useState<TitleRecord | null>(null);

  useEffect(() => {
    if (!open) setTitle(null);
  }, [open]);

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <DialogContent id="optical-title-chooser" className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("optical.discImport.titleHeading")}</DialogTitle>
          <DialogDescription>
            {t("optical.discImport.chooseTitle")}
          </DialogDescription>
        </DialogHeader>
        <OpticalTitlePicker
          id="optical-title-chooser-search"
          value={title}
          onChange={setTitle}
          disabled={busy}
        />
        <DialogFooter>
          <Button
            id="optical-title-chooser-cancel"
            type="button"
            variant="outline"
            onClick={onClose}
          >
            {t("label.cancel")}
          </Button>
          <Button
            id="optical-title-chooser-import"
            type="button"
            variant="primary"
            disabled={title === null || busy}
            onClick={() => title && onChoose(title)}
          >
            {busy ? <LoadingMark className="h-3.5 w-3.5" /> : null}
            {t("optical.drive.import")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
