import { useCallback, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import {
  type OpenImport,
  readOpenImports,
  useOpticalImportForTitle,
} from "@/components/containers/optical-disc-import";
import {
  OpticalDiscGroups,
  OpticalLoadFailed,
} from "@/components/views/optical/optical-disc-entry";
import { TranscodeSectionCard } from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  ejectOpticalDiscMutation,
  opticalDrivesQuery,
  opticalImportChangedSubscription,
  type OpticalDrive,
} from "@/lib/graphql/optical";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useSessionUser } from "@/lib/hooks/use-auth";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  opticalDrivesWithDisc,
  opticalOpenImportsByDrive,
} from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import {
  hasAnyLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";

/** Open a drive's tray, and say how it went. */
export function useOpticalDiscEject(): {
  /** The drive whose tray is being opened. */
  ejecting: string | null;
  eject: (drive: Pick<OpticalDrive, "id">) => Promise<void>;
} {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [ejecting, setEjecting] = useState<string | null>(null);
  const eject = async (drive: Pick<OpticalDrive, "id">) => {
    setEjecting(drive.id);
    try {
      const { error } = await client
        .mutation(ejectOpticalDiscMutation, { driveId: drive.id })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("optical.ejected"), { level: "SUCCESS" });
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setEjecting(null);
    }
  };
  return { ejecting, eject };
}

/**
 * The discs in the drives of connected workers, with the same actions as on
 * the Optical discs page. Shows nothing while no drive holds a disc, and reads
 * nothing for a viewer who may not resolve imports or while transcoding is
 * off.
 */
export function OpticalDiscsPanel({ id }: { id: string }) {
  const user = useSessionUser();
  const permitted = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.resolveImports,
  );
  const available = useTranscodingAvailable();
  return permitted && available ? <OpticalDiscsInDrives id={id} /> : null;
}

type DiscsInDrives = { drives: OpticalDrive[]; imports: OpenImport[] };

function OpticalDiscsInDrives({ id }: { id: string }) {
  const t = useTranslate();
  const client = useClient();
  const [discs, setDiscs] = useState<DiscsInDrives | null>(null);
  /** Why the first load failed, until one succeeds. */
  const [loadError, setLoadError] = useState<string | null>(null);
  const shown = useRef(false);

  // The drives and their imports are shown together, so a disc with an import
  // is never offered as a new one. Imports are read only for a disc.
  const load = useCallback(async () => {
    try {
      const { data, error } = await client
        .query<{ opticalDrives?: OpticalDrive[] | null }>(
          opticalDrivesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const drives = (data?.opticalDrives ?? []).filter(
        (drive) => drive.state !== "EMPTY",
      );
      const imports = drives.length > 0 ? await readOpenImports(client) : [];
      setDiscs({ drives, imports });
      setLoadError(null);
      shown.current = true;
    } catch (error) {
      // What is on screen stays, and the next change reads it again.
      if (shown.current) return;
      setLoadError(opticalErrorMessage(error, t, t("status.failedToLoad")));
    }
  }, [client, t]);

  const read = useRefreshOnChange({
    subscription: opticalImportChangedSubscription,
    requestKey: `opticalImportChanged.${id}`,
    refresh: load,
  });
  // Drives arrive with each worker check-in, which rings this change.
  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: `transcodeWorkersChanged.${id}`,
    refresh: read,
  });

  const importFlow = useOpticalImportForTitle(() => void read());
  const { ejecting, eject } = useOpticalDiscEject();
  const openByDrive = useMemo(
    () => opticalOpenImportsByDrive(discs?.imports ?? [], discs?.drives ?? []),
    [discs],
  );
  const drives = useMemo(
    () => opticalDrivesWithDisc(discs?.drives ?? [], openByDrive),
    [discs, openByDrive],
  );

  // The dialog outlives its disc's row: a disc can leave the drive while its
  // import goes on.
  return (
    <>
      {loadError !== null ? (
        <TranscodeSectionCard id={id} title={t("activity.optical")}>
          <OpticalLoadFailed
            id={selectorId(id, "load-failed")}
            message={loadError}
            onRetry={() => {
              setLoadError(null);
              void read();
            }}
          />
        </TranscodeSectionCard>
      ) : drives.length > 0 ? (
        <OpticalDiscGroups
          id={id}
          drives={drives}
          openByDrive={openByDrive}
          actions={{
            inspecting: importFlow.inspecting,
            ejecting,
            cancelling: importFlow.cancelling,
            onImport: (drive) => void importFlow.inspect(drive, null),
            onContinue: (importId) => importFlow.view(importId, null),
            onCancel: importFlow.askCancel,
            onEject: (drive) => void eject(drive),
          }}
        />
      ) : null}
      {importFlow.dialog}
    </>
  );
}
