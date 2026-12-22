import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalCopyChoicesQuery,
  opticalTitlesNotOfferedQuery,
  scanOpticalTitlesMutation,
  type OpticalCopyChoices,
  type OpticalCopyMode,
  type OpticalImport,
  type OpticalTitleNotOffered,
} from "@/lib/graphql/optical";
import {
  opticalCopyModeShown,
  opticalTitlesModeOffered,
} from "@/lib/utils/optical-copy-mode";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

/** What an import whose choices could not be read is offered. */
const WHOLE_DISC_ONLY: OpticalCopyChoices = {
  default: "WHOLE_DISC",
  available: ["WHOLE_DISC"],
};

/**
 * What an import's read copies: how its disc can be read, the operator's
 * choice, MakeMKV's scan of the disc and the titles it cannot deliver.
 */
export function useOpticalCopyChoice(
  row: OpticalImport | null,
  reload: (importId: string) => Promise<void>,
): {
  /** How the disc can be read is known, so a read can start. */
  known: boolean;
  /** Reading chosen titles alone can be picked. */
  offered: boolean;
  mode: OpticalCopyMode;
  choose: (mode: OpticalCopyMode) => void;
  scanning: boolean;
  scan: () => Promise<void>;
  /** Null until the disc is scanned and the answer is read. */
  notOffered: readonly OpticalTitleNotOffered[] | null;
} {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [answer, setAnswer] = useState<{
    importId: string;
    choices: OpticalCopyChoices;
  } | null>(null);
  const [chosen, setChosen] = useState<{
    importId: string;
    mode: OpticalCopyMode;
  } | null>(null);
  const [refused, setRefused] = useState<{
    importId: string;
    titles: OpticalTitleNotOffered[];
  } | null>(null);
  const [scanning, setScanning] = useState(false);

  const importId = row?.id ?? null;
  // Only a read that has not started is chosen for.
  const choosing =
    row !== null &&
    row.state === "OPEN" &&
    row.titleId === null &&
    row.readPhase === "NONE"
      ? row.id
      : null;
  useEffect(() => {
    if (!choosing) return;
    let current = true;
    void client
      .query<{ opticalCopyChoices?: OpticalCopyChoices | null }>(
        opticalCopyChoicesQuery,
        { importId: choosing },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!current) return;
        setAnswer({
          importId: choosing,
          choices: data?.opticalCopyChoices ?? WHOLE_DISC_ONLY,
        });
      });
    return () => {
      current = false;
    };
  }, [client, choosing]);

  const choices =
    answer !== null && answer.importId === importId ? answer.choices : null;
  const own =
    chosen !== null && chosen.importId === importId ? chosen.mode : null;
  const mode = row ? opticalCopyModeShown(row, own, choices) : "WHOLE_DISC";

  const listed =
    mode === "SELECTED_TITLES" && row?.titleScan === "READY" && choosing
      ? choosing
      : null;
  useEffect(() => {
    if (!listed) return;
    let current = true;
    void client
      .query<{ opticalTitlesNotOffered?: OpticalTitleNotOffered[] | null }>(
        opticalTitlesNotOfferedQuery,
        { importId: listed },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        if (error) {
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
          return;
        }
        const titles = data?.opticalTitlesNotOffered ?? null;
        setRefused(titles && { importId: listed, titles });
      });
    return () => {
      current = false;
    };
  }, [client, listed, setGlobalStatus, t]);

  const scan = useCallback(async () => {
    if (!importId) return;
    setScanning(true);
    try {
      const { error } = await client
        .mutation(scanOpticalTitlesMutation, { importId })
        .toPromise();
      if (error) throw error;
      await reload(importId);
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setScanning(false);
    }
  }, [client, importId, reload, setGlobalStatus, t]);

  return {
    known: choices !== null,
    offered: opticalTitlesModeOffered(choices),
    mode,
    choose: (next) => {
      if (importId) setChosen({ importId, mode: next });
    },
    scanning,
    scan,
    notOffered: listed && refused?.importId === listed ? refused.titles : null,
  };
}
