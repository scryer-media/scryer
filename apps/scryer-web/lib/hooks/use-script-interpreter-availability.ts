import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";

import { scriptInterpreterAvailabilityQuery } from "@/lib/graphql/queries";
import type {
  ScriptInterpreterAvailability,
  ScriptInterpreterAvailabilityReport,
  ScriptLanguageValue,
} from "@/lib/types/scripts";

/**
 * Which script languages the server's host can run. `report` stays null until
 * it loads, and when it cannot be read, so callers show nothing rather than a
 * guess. `reload` asks again, for after an interpreter path changes.
 */
export function useScriptInterpreterAvailability() {
  const client = useClient();
  const [report, setReport] =
    useState<ScriptInterpreterAvailabilityReport | null>(null);
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let cancelled = false;
    void client
      .query<{
        scriptInterpreterAvailability?: ScriptInterpreterAvailabilityReport | null;
      }>(
        scriptInterpreterAvailabilityQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled || error) return;
        setReport(data?.scriptInterpreterAvailability ?? null);
      });
    return () => {
      cancelled = true;
    };
  }, [client, version]);

  const reload = useCallback(() => setVersion((current) => current + 1), []);
  return { report, reload };
}

/** The report's entry for one language, when the report has loaded. */
export function scriptInterpreterFor(
  report: ScriptInterpreterAvailabilityReport | null,
  language: ScriptLanguageValue,
): ScriptInterpreterAvailability | null {
  return (
    report?.interpreters.find((entry) => entry.language === language) ?? null
  );
}
