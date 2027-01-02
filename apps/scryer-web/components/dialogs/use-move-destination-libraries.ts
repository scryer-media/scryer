import * as React from "react";
import { useClient } from "urql";

import { librariesQuery } from "@/lib/graphql/queries";
import type { LibraryRecord } from "@/lib/types/titles";

/** A library the move dialog's destination controls may offer. */
export type MoveDestinationLibrary = Pick<
  LibraryRecord,
  "id" | "facet" | "name" | "roots"
>;

/**
 * Every library whose titles the user manages, of any facet: a series can
 * move to an anime library, so the libraries of the page the dialog opened
 * from are not enough. Read each time `active` turns on.
 */
export function useMoveDestinationLibraries(active: boolean): {
  /** Null until the read has answered. */
  libraries: MoveDestinationLibrary[] | null;
  error: unknown;
  reload: () => void;
} {
  const client = useClient();
  const [attempt, setAttempt] = React.useState(0);
  const [libraries, setLibraries] = React.useState<
    MoveDestinationLibrary[] | null
  >(null);
  const [error, setError] = React.useState<unknown>(null);
  const reload = React.useCallback(
    () => setAttempt((current) => current + 1),
    [],
  );

  React.useEffect(() => {
    if (!active) return undefined;
    let current = true;
    setLibraries(null);
    setError(null);
    void client
      .query<{ libraries: MoveDestinationLibrary[] }>(
        librariesQuery,
        { facet: null, permission: "MANAGE_TITLES" },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) => {
        if (!current) return;
        if (result.error) setError(result.error);
        else setLibraries(result.data?.libraries ?? []);
      });
    return () => {
      current = false;
    };
  }, [active, attempt, client]);

  return { libraries, error, reload };
}
