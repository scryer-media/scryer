import { Disc3 } from "lucide-react";
import { type ReactNode, useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { TitleAutocompletePicker } from "@/components/common/title-autocomplete-picker";
import { OpticalImportDialog } from "@/components/containers/optical-import-dialog";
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
import { useFacets } from "@/lib/facets/use-facets";
import {
  cancelOpticalImportMutation,
  inspectOpticalDiscMutation,
  opticalDrivesQuery,
  type OpticalDrive,
} from "@/lib/graphql/optical";
import { useSessionUser } from "@/lib/hooks/use-auth";
import type { TitleRecord } from "@/lib/types";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  OPTICAL_DRIVE_STATE_KEYS,
  opticalDriveCanInspect,
} from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import { opticalStartsReadFor } from "@/lib/utils/optical-import-status";
import {
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";

type DrivesResult = { opticalDrives?: OpticalDrive[] | null };

/** The library title a disc is imported into. */
export type OpticalImportTarget = { id: string; facet: string };

/**
 * Inspect the disc in a drive for a library title and follow the import: a
 * film's read starts for the title once the disc is inspected; any other
 * title only opens the import. Returns the inspect call and the dialog.
 */
export function useOpticalImportForTitle(): {
  inspecting: string | null;
  inspect: (
    drive: Pick<OpticalDrive, "id">,
    target: OpticalImportTarget,
  ) => Promise<void>;
  dialog: ReactNode;
} {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [inspecting, setInspecting] = useState<string | null>(null);
  const [cancelling, setCancelling] = useState(false);
  const [viewing, setViewing] = useState<{
    importId: string;
    startForTitleId: string | null;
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
            startForTitleId: opticalStartsReadFor(target),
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
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setCancelling(false);
    }
  };

  return {
    inspecting,
    inspect,
    dialog: (
      <OpticalImportDialog
        importId={viewing?.importId ?? null}
        startForTitleId={viewing?.startForTitleId ?? null}
        cancelling={cancelling}
        onCancel={(row) => void cancel(row.id)}
        onClose={() => setViewing(null)}
      />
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
  const [choosing, setChoosing] = useState(false);
  const flow = useOpticalImportForTitle();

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
    },
    dialogs: (
      <>
        {title ? (
          <OpticalDriveChooser
            open={choosing}
            drives={drives ?? []}
            inspecting={flow.inspecting}
            onChoose={(drive) =>
              void flow.inspect(drive, title).then(() => setChoosing(false))
            }
            onClose={() => setChoosing(false)}
            description={t("optical.discImport.chooseDrive")}
          />
        ) : null}
        {flow.dialog}
      </>
    ),
  };
}

/** The drives to import from; only one holding a ready disc can be chosen. */
function OpticalDriveChooser({
  open,
  drives,
  inspecting,
  description,
  onChoose,
  onClose,
}: {
  open: boolean;
  drives: readonly OpticalDrive[];
  inspecting: string | null;
  description: string;
  onChoose: (drive: OpticalDrive) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const ready = drives.some(opticalDriveCanInspect);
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
            const canInspect = opticalDriveCanInspect(drive);
            const id = selectorId("optical-drive-chooser", "drive", index);
            return (
              <li key={drive.id}>
                <Button
                  id={id}
                  type="button"
                  variant="outline"
                  className="h-auto w-full justify-start gap-3 py-2 text-left"
                  disabled={!canInspect || inspecting !== null}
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
              </li>
            );
          })}
        </ul>
        {!ready ? (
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
  const user = useSessionUser();
  const { isVisible } = useFacets();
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
        <TitleAutocompletePicker
          id="optical-title-chooser-search"
          selectedTitle={title}
          selectedTitleId={title?.id ?? null}
          onSelectedTitleChange={setTitle}
          placeholder={t("optical.discImport.titlePlaceholder")}
          ariaLabel={t("optical.discImport.titleHeading")}
          disabled={busy}
          keepResult={(found) =>
            isVisible(found.facet) &&
            hasLibraryPermission(
              user,
              found.libraryId,
              LIBRARY_PERMISSIONS.resolveImports,
            )
          }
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
