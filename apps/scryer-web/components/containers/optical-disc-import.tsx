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
import { OpticalImportDialog } from "@/components/containers/optical-import-dialog";
import { OpticalCancelConfirm } from "@/components/views/optical/optical-cancel-confirm";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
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
import { selectorId } from "@/lib/utils/dom-ids";
import {
  OPTICAL_DRIVE_STATE_KEYS,
  opticalDiscNoteKey,
  opticalDriveChoices,
} from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import { nextOpticalPage } from "@/lib/utils/optical-pages";
import {
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";

type DrivesResult = { opticalDrives?: OpticalDrive[] | null };
/** An open import, as far as a drive's disc is matched to it and offered. */
export type OpenImport = Pick<
  OpticalImport,
  | "id"
  | "driveId"
  | "state"
  | "readPhase"
  | "titleId"
  | "discLabel"
  | "viewerCanCancel"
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
export async function readOpenImports(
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

/**
 * Inspect the disc in a drive, and the one import dialog, which chooses its
 * library title and titles and starts it. Cancelling an import asks first,
 * from the dialog and from a list alike; `onCancelled` runs once one is.
 */
export function useOpticalImportForTitle(onCancelled?: () => void): {
  /** The drive whose disc is being inspected. */
  inspecting: string | null;
  /** Inspect a disc, for a library title already known or chosen after. */
  inspect: (
    drive: Pick<OpticalDrive, "id">,
    titleId: string | null,
  ) => Promise<void>;
  /**
   * Open an import already started, as it was left; one with no library
   * title yet starts with `suggestedTitleId` chosen.
   */
  view: (importId: string, suggestedTitleId: string | null) => void;
  /** Ask whether to cancel an import. */
  askCancel: (importId: string) => void;
  /** The import being cancelled. */
  cancelling: string | null;
  dialog: ReactNode;
} {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [inspecting, setInspecting] = useState<string | null>(null);
  const [cancelling, setCancelling] = useState<string | null>(null);
  const [cancelAsked, setCancelAsked] = useState<string | null>(null);
  const [viewing, setViewing] = useState<{
    importId: string;
    suggestedTitleId: string | null;
  } | null>(null);
  // An import cancelled here is announced once, whichever is known first:
  // the server's answer or the change it rings.
  const announced = useRef(new Set<string>());

  const inspect = useCallback(
    async (drive: Pick<OpticalDrive, "id">, titleId: string | null) => {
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
            suggestedTitleId: titleId,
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

  const cancelled = (id: string) => {
    setViewing((shown) => (shown?.importId === id ? null : shown));
    setCancelAsked((asked) => (asked === id ? null : asked));
    if (announced.current.has(id)) return;
    announced.current.add(id);
    setGlobalStatus(t("optical.importCancelled"), { level: "SUCCESS" });
    onCancelled?.();
  };

  const cancel = async (id: string) => {
    setCancelling(id);
    try {
      const { error } = await client
        .mutation(cancelOpticalImportMutation, { id })
        .toPromise();
      if (error) throw error;
      cancelled(id);
    } catch (error) {
      // The import stays as it was, and so does what shows it.
      setCancelAsked(null);
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setCancelling(null);
    }
  };

  const view = useCallback(
    (importId: string, suggestedTitleId: string | null) =>
      setViewing({ importId, suggestedTitleId }),
    [],
  );

  return {
    inspecting,
    inspect,
    view,
    askCancel: setCancelAsked,
    cancelling,
    dialog: (
      <>
        <OpticalImportDialog
          importId={viewing?.importId ?? null}
          suggestedTitleId={viewing?.suggestedTitleId ?? null}
          cancelling={cancelling !== null && cancelling === viewing?.importId}
          onCancel={(row) => setCancelAsked(row.id)}
          onCancelled={() => {
            if (viewing) cancelled(viewing.importId);
          }}
          onOtherImport={(importId) =>
            setViewing((shown) => shown && { ...shown, importId })
          }
          onClose={() => setViewing(null)}
        />
        <OpticalCancelConfirm
          open={cancelAsked !== null}
          busy={cancelling !== null}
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
  title: { id: string; libraryId: string | null } | null,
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
              void flow.inspect(drive, title.id).then(() => setChoosing(false))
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
 * The drives to import from. A drive holding a ready disc can be chosen; one
 * whose disc has an open import offers to continue that alone. The title's
 * own open import is offered whatever its drive holds.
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
  const continueButton = (id: string, row: OpenImport) => (
    <Button
      id={id}
      type="button"
      variant="primary"
      className="h-auto shrink-0"
      disabled={inspecting !== null}
      onClick={() => onView(row.id)}
    >
      {t("optical.drive.continueImport")}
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
                  <Disc3 className="h-4 w-4 shrink-0" aria-hidden="true" />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-medium">
                      {drive.label ??
                        t("optical.driveNumber", { number: index + 1 })}
                    </span>
                    <span className="block truncate text-xs text-muted-foreground">
                      {drive.workerName} ·{" "}
                      {inspecting === drive.id
                        ? t("optical.inspecting")
                        : t(
                            opticalDiscNoteKey(drive) ??
                              OPTICAL_DRIVE_STATE_KEYS[drive.state],
                          )}
                    </span>
                  </span>
                </Button>
                {choice?.view
                  ? continueButton(selectorId(id, "view"), choice.view)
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
                {continueButton(id, row)}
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
