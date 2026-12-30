import * as React from "react";
import { useNavigate } from "react-router";
import { useClient } from "urql";

import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { discoveryPanelSubjectQuery } from "@/lib/graphql/queries";
import type { CatalogDiscoveryItem } from "@/lib/types/discovery";
import type { Facet } from "@/lib/types/titles";
import { discoveryItemFacet } from "@/lib/utils/discovery-actions";
import {
  discoveryLookUpFacet,
  discoveryTitlePath,
} from "@/lib/utils/discovery-target-keys";
import {
  openedFromRequestsLocationState,
  openedRequestLocationState,
  type OwnRequestState,
} from "@/lib/utils/own-request-state";

/**
 * Opens a title outside the library in the discovery title panel. Discovery
 * holds only part of what search and requests name, and keys each title by
 * one of its ids, so the keys are looked up first, one at a time, when asked.
 * Only when none of them is held is the title read from the metadata gateway.
 * A title neither knows leaves the user where they are, with a notice.
 * `onOpen` runs just before the page changes. `fromRequest` is
 * given when a request on the Requests page is opened: how it stands, for the
 * panel to show, and closing the panel goes back to Requests.
 */
export function useOpenDiscoveryTitle() {
  const client = useClient();
  const navigate = useNavigate();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  // Only the latest ask may move the page.
  const latest = React.useRef(0);
  React.useEffect(
    () => () => {
      latest.current += 1;
    },
    [],
  );

  return React.useCallback(
    async (
      facet: Facet,
      targetKeys: readonly string[],
      onOpen?: () => void,
      fromRequest?: { state: OwnRequestState | null },
    ): Promise<void> => {
      const ask = ++latest.current;
      const asks = [
        ...targetKeys.map((targetKey) => ({ targetKey })),
        ...targetKeys.map((targetKey) => ({
          targetKey,
          lookUpFacet: discoveryLookUpFacet(targetKey, facet),
        })),
      ];
      for (const keyAsk of asks) {
        const { data, error } = await client
          .query(discoveryPanelSubjectQuery, {
            input: { ...keyAsk, includeUnresolved: true },
          })
          .toPromise();
        if (latest.current !== ask) return;
        if (error) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
            { level: "ERROR" },
          );
          return;
        }
        const item: CatalogDiscoveryItem | null =
          data?.discoveryItemDetail ?? null;
        // An anime film's id can carry no kind and so read as a series' id;
        // the series it then names is another title, and rarely an anime.
        if (!item || (facet === "ANIME" && discoveryItemFacet(item) !== facet))
          continue;
        onOpen?.();
        void navigate(
          discoveryTitlePath(item.targetKey),
          fromRequest
            ? {
                state: {
                  ...openedFromRequestsLocationState(),
                  ...(fromRequest.state
                    ? openedRequestLocationState({
                        targetKey: item.targetKey,
                        state: fromRequest.state,
                      })
                    : {}),
                },
              }
            : undefined,
        );
        return;
      }
      setGlobalStatus(t("discovery.panel.titleUnavailable"), {
        level: "WARNING",
      });
    },
    [client, navigate, setGlobalStatus, t],
  );
}
