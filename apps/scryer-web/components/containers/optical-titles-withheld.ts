import { useEffect, useState } from "react";
import { useClient, type Client, type OperationResult } from "urql";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalTitlesNotOfferedQuery,
  type OpticalImport,
  type OpticalTitleNotOffered,
  type OpticalTitlesNotOfferedPage,
} from "@/lib/graphql/optical";
import { opticalTitlesWithheld } from "@/lib/utils/optical-copy-mode";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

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
): Promise<OpticalTitleNotOffered[]> {
  const titles: OpticalTitleNotOffered[] = [];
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
    if (!answer.hasNextPage || answer.endCursor === null) break;
    after = answer.endCursor;
  }
  return titles;
}

/**
 * The titles Scryer leaves out of the inspected disc's list for the library
 * title `targetId`, each with why.
 */
export function useOpticalTitlesWithheld(
  row: Pick<OpticalImport, "id" | "state" | "readPhase"> | null,
  targetId: string | null,
): readonly OpticalTitleNotOffered[] {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [answer, setAnswer] = useState<{
    key: string;
    titles: readonly OpticalTitleNotOffered[];
  } | null>(null);
  const importId =
    row !== null &&
    row.state === "OPEN" &&
    row.readPhase !== "NAVIGATING" &&
    row.readPhase !== "NAVIGATION_FAILED"
      ? row.id
      : null;
  const key =
    importId !== null && targetId !== null ? `${importId}:${targetId}` : null;
  useEffect(() => {
    if (key === null || importId === null || targetId === null) return;
    let current = true;
    readNotOffered(client, importId, targetId).then(
      (titles) => {
        if (current) setAnswer({ key, titles: opticalTitlesWithheld(titles) });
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
  }, [client, key, importId, targetId, setGlobalStatus, t]);
  return answer !== null && answer.key === key ? answer.titles : NONE_WITHHELD;
}
