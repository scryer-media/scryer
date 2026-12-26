import { useEffect, useState } from "react";
import { useClient } from "urql";
import {
  opticalStartCheckQuery,
  type OpticalCopyMode,
  type OpticalImportAnswersInput,
  type OpticalSelectedTitleInput,
  type OpticalStartCheck,
} from "@/lib/graphql/optical";

/** How long a mapping stays as it is before its start is checked. */
const CHECK_DELAY_MS = 300;

/** The arguments a start would have, checked without starting. */
export type OpticalStartArguments = {
  importId: string;
  titleId: string;
  qualityProfileId: string | null;
  copyMode: OpticalCopyMode;
  /** Null while no titles are chosen that could be started with. */
  titles: readonly OpticalSelectedTitleInput[] | null;
  answers: OpticalImportAnswersInput;
};

/**
 * What the server says of a start with `start`, asked again shortly after
 * the arguments or `revision` change. Null while there is nothing to check
 * or no answer yet; a check that fails says nothing, since the start itself
 * is refused with its reason.
 */
export function useOpticalStartCheck(
  start: OpticalStartArguments | null,
  revision: number,
): OpticalStartCheck | null {
  const client = useClient();
  const [answer, setAnswer] = useState<{
    startOf: string;
    check: OpticalStartCheck;
  } | null>(null);
  // Only the arguments' values decide whether to ask again.
  const variables = start ? JSON.stringify(start) : null;
  useEffect(() => {
    if (variables === null) return;
    const asked = JSON.parse(variables) as OpticalStartArguments;
    let current = true;
    const timer = window.setTimeout(() => {
      void client
        .query<{ opticalStartCheck?: OpticalStartCheck | null }>(
          opticalStartCheckQuery,
          asked,
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then(({ data }) => {
          if (!current) return;
          const check = data?.opticalStartCheck ?? null;
          setAnswer(
            check && {
              startOf: `${asked.importId}:${asked.titleId}`,
              check,
            },
          );
        });
    }, CHECK_DELAY_MS);
    return () => {
      current = false;
      window.clearTimeout(timer);
    };
  }, [client, variables, revision]);
  // The last answer for the same disc and title stays while a new one is
  // asked for, so the questions it raises do not flicker.
  return start !== null &&
    answer !== null &&
    answer.startOf === `${start.importId}:${start.titleId}`
    ? answer.check
    : null;
}
