import { type ReactNode, useCallback, useRef, useState } from "react";
import { useClient } from "urql";
import { OpticalImportDialog } from "@/components/containers/optical-import-dialog";
import { OpticalCancelConfirm } from "@/components/views/optical/optical-cancel-confirm";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  cancelOpticalImportMutation,
  inspectOpticalDiscMutation,
  opticalOpenImportsQuery,
  type OpticalDrive,
  type OpticalImport,
} from "@/lib/graphql/optical";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import { nextOpticalPage } from "@/lib/utils/optical-pages";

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
