import { Button } from "@/components/ui/button";
import {
  OpticalDriveRow,
  OpticalWorkerGroup,
} from "@/components/views/optical/optical-drive-row";
import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalDrive, OpticalImport } from "@/lib/graphql/optical";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  groupOpticalDrivesByWorker,
  opticalDriveCanEject,
  opticalDriveCanInspect,
} from "@/lib/utils/optical-drives";
import { opticalImportCanCancel } from "@/lib/utils/optical-import-status";

/** What a drive's row needs of its disc's open import. */
export type OpticalDriveImport = Pick<
  OpticalImport,
  "id" | "state" | "readPhase" | "viewerCanCancel"
>;

/** What the rows can do, and what is under way. */
export type OpticalDiscActions = {
  /** The drive whose disc is being inspected. */
  inspecting: string | null;
  /** The drive whose tray is being opened. */
  ejecting: string | null;
  /** The import being cancelled. */
  cancelling: string | null;
  onImport: (drive: OpticalDrive) => void;
  onContinue: (importId: string) => void;
  onCancel: (importId: string) => void;
  onEject: (drive: OpticalDrive) => void;
};

/**
 * Drives grouped by their worker, each with what its disc offers: importing
 * it, or going on with the import it has.
 */
export function OpticalDiscGroups({
  id,
  idPrefix = id,
  drives,
  openByDrive,
  actions,
}: {
  id: string;
  /** What the ids of the workers and their drives start with. */
  idPrefix?: string;
  drives: readonly OpticalDrive[];
  /** The open import of the disc in each drive, by drive id. */
  openByDrive: ReadonlyMap<string, OpticalDriveImport>;
  actions: OpticalDiscActions;
}) {
  return (
    <div id={id} className="space-y-4 text-sm">
      {groupOpticalDrivesByWorker(drives).map((group, groupIndex) => {
        const groupId = selectorId(idPrefix, "worker", String(groupIndex));
        return (
          <OpticalWorkerGroup
            key={group.workerId}
            id={groupId}
            workerName={group.workerName}
          >
            {group.drives.map((drive, driveIndex) => (
              <OpticalDiscEntry
                key={drive.id}
                id={selectorId(groupId, "drive", String(driveIndex))}
                drive={drive}
                index={driveIndex}
                openImport={openByDrive.get(drive.id) ?? null}
                actions={actions}
              />
            ))}
          </OpticalWorkerGroup>
        );
      })}
    </div>
  );
}

/** One drive and the actions its disc offers. */
export function OpticalDiscEntry({
  id,
  drive,
  index,
  openImport,
  showWorker = false,
  actions,
}: {
  id: string;
  drive: OpticalDrive;
  index: number;
  openImport: OpticalDriveImport | null;
  /** Name the worker, where the drives are not grouped by it. */
  showWorker?: boolean;
  actions: OpticalDiscActions;
}) {
  const t = useTranslate();
  const inspecting = actions.inspecting === drive.id;
  const busy =
    inspecting || actions.ejecting !== null || actions.cancelling !== null;
  return (
    <OpticalDriveRow
      id={id}
      drive={drive}
      index={index}
      workerName={showWorker ? drive.workerName : undefined}
      actions={
        openImport ? (
          <>
            <Button
              id={selectorId(id, "continue")}
              type="button"
              variant="primary"
              size="sm"
              disabled={busy}
              onClick={() => actions.onContinue(openImport.id)}
            >
              {t("optical.drive.continueImport")}
            </Button>
            {opticalImportCanCancel(openImport) ? (
              <Button
                id={selectorId(id, "cancel")}
                type="button"
                variant="outline"
                size="sm"
                className="border-[var(--scry-danger-border)] text-[var(--scry-danger-text)] hover:bg-[var(--scry-danger-bg)] hover:text-[var(--scry-danger-text)]"
                disabled={busy}
                onClick={() => actions.onCancel(openImport.id)}
              >
                {t("uiAttr.Cancel_import")}
              </Button>
            ) : null}
          </>
        ) : (
          <>
            {opticalDriveCanInspect(drive) ? (
              <Button
                id={selectorId(id, "import")}
                type="button"
                variant="primary"
                size="sm"
                disabled={busy}
                onClick={() => actions.onImport(drive)}
              >
                {inspecting
                  ? t("optical.inspecting")
                  : t("optical.drive.import")}
              </Button>
            ) : null}
            {opticalDriveCanEject(drive, null) ? (
              <Button
                id={selectorId(id, "eject")}
                type="button"
                variant="outline"
                size="sm"
                disabled={busy}
                onClick={() => actions.onEject(drive)}
              >
                {t("optical.drive.eject")}
              </Button>
            ) : null}
          </>
        )
      }
    />
  );
}

/** A section that could not be read at all, and reading it again. */
export function OpticalLoadFailed({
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
