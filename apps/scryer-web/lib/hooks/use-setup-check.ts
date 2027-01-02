import { useEffect, useState } from "react";
import { useNavigate } from "react-router";

import { setupCompleteQuery } from "@/lib/graphql/queries";
import { backendClient } from "@/lib/graphql/urql-client";

/**
 * Sends the viewer to setup when it is not done, and says when the app may be
 * drawn. The check runs once `ready`: someone is signed in and the server is
 * up. `takeResumePath` names a page to go back to in place of the check; keep
 * it stable between renders.
 */
export function useSetupCheck(
  ready: boolean,
  takeResumePath?: () => string | null,
): boolean {
  const navigate = useNavigate();
  const [checked, setChecked] = useState(false);

  useEffect(() => {
    if (!ready || checked) return;
    const resume = takeResumePath?.();
    if (resume) {
      navigate(resume, { replace: true });
      return;
    }
    let live = true;
    void backendClient
      .query<{ setupStatus?: { setupComplete: boolean } | null }>(
        setupCompleteQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!live) return;
        if (data?.setupStatus?.setupComplete === false) {
          navigate("/setup", { replace: true });
          return;
        }
        // A failed check opens the app: a screen that cannot load says so.
        setChecked(true);
      });
    return () => {
      live = false;
    };
  }, [ready, checked, navigate, takeResumePath]);

  return checked;
}
