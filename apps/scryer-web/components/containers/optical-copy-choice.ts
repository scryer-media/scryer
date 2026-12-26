import { useCallback, useEffect, useState } from "react";
import { useClient, type Client, type OperationResult } from "urql";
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
  type OpticalTitlesNotOfferedPage,
} from "@/lib/graphql/optical";
import {
  opticalCopyModeShown,
  opticalTitlesModeOffered,
  opticalTitlesWithheld,
} from "@/lib/utils/optical-copy-mode";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

/** What an import whose choices could not be read is offered. */
const WHOLE_DISC_ONLY: OpticalCopyChoices = {
  default: "WHOLE_DISC",
  available: ["WHOLE_DISC"],
};

/** The most titles the server lists in one page. */
const NOT_OFFERED_PAGE = 200;
/** No disc has more titles than these pages hold. */
const NOT_OFFERED_PAGES = 50;

const NONE_WITHHELD: readonly OpticalTitleNotOffered[] = [];

/** Every title of the disc that is not offered for the library title. */
async function readNotOffered(
  client: Client,
  importId: string,
  titleId: string,
): Promise<{ scanned: boolean; titles: OpticalTitleNotOffered[] }> {
  const titles: OpticalTitleNotOffered[] = [];
  let scanned = false;
  let after: string | null = null;
  for (let page = 0; page < NOT_OFFERED_PAGES; page += 1) {
    const result: OperationResult<{
      opticalTitlesNotOffered: OpticalTitlesNotOfferedPage;
    }> = await client
      .query(
        opticalTitlesNotOfferedQuery,
        { importId, first: NOT_OFFERED_PAGE, after, titleId },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (result.error) throw result.error;
    const answer = result.data?.opticalTitlesNotOffered;
    if (!answer) break;
    titles.push(...answer.titles);
    scanned = answer.scanned;
    if (!answer.hasNextPage || answer.endCursor === null) break;
    after = answer.endCursor;
  }
  return { scanned, titles };
}

/**
 * What an import's read copies: how its disc can be read, the operator's
 * choice, MakeMKV's scan of the disc, the titles it cannot deliver and those
 * Scryer leaves out of its list for the library title `targetId`.
 */
export function useOpticalCopyChoice(
  row: OpticalImport | null,
  targetId: string | null,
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
  /** The titles Scryer leaves out of the disc's list, each with why. */
  withheld: readonly OpticalTitleNotOffered[];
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
    key: string;
    scanned: boolean;
    titles: OpticalTitleNotOffered[];
    withheld: OpticalTitleNotOffered[];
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

  // What is left out comes from the inspected disc and the library title;
  // MakeMKV's scan adds what it cannot deliver.
  const inspected =
    row !== null &&
    row.state === "OPEN" &&
    row.readPhase !== "NAVIGATING" &&
    row.readPhase !== "NAVIGATION_FAILED"
      ? row.id
      : null;
  const scanned = row?.titleScan === "READY";
  const listed =
    inspected !== null && targetId !== null
      ? `${inspected}:${targetId}:${scanned}`
      : null;
  useEffect(() => {
    if (listed === null || inspected === null || targetId === null) return;
    let current = true;
    readNotOffered(client, inspected, targetId).then(
      (answer) => {
        if (!current) return;
        setRefused({
          key: listed,
          ...answer,
          withheld: opticalTitlesWithheld(answer.titles),
        });
      },
      (error: unknown) => {
        if (!current) return;
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      },
    );
    return () => {
      current = false;
    };
  }, [client, listed, inspected, targetId, setGlobalStatus, t]);
  const answered = refused !== null && refused.key === listed ? refused : null;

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
    notOffered:
      mode === "SELECTED_TITLES" && choosing && answered?.scanned
        ? answered.titles
        : null,
    withheld: answered?.withheld ?? NONE_WITHHELD,
  };
}
