import * as React from "react";
import { useQuery } from "urql";

import { tvSetupPostersQuery } from "@/lib/graphql/queries";
import { discoveryItemFacet } from "@/lib/utils/discovery-actions";
import { setupPosters, type SetupPosters } from "@/lib/utils/tv-setup-posters";

type PostersData = {
  discoveryHomeCards: {
    publicSections: Array<{
      items: Array<{
        targetKey: string;
        targetKind: string;
        contentType: string | null;
        posterUrl: string | null;
        isAdult: boolean;
      }>;
    }>;
  };
};

/**
 * Real posters for setup's wall and cards, from what discovery already holds.
 * Null until they arrive, and when discovery has none or cannot be read: the
 * screens then keep the posters that ship with the app.
 */
export function useTvSetupPosters(): SetupPosters | null {
  const [result] = useQuery<PostersData>({ query: tvSetupPostersQuery });
  const sections = result.data?.discoveryHomeCards.publicSections;
  return React.useMemo(
    () =>
      sections
        ? setupPosters(
            sections.flatMap((section) =>
              section.items.map((item) => ({
                targetKey: item.targetKey,
                posterUrl: item.posterUrl,
                isAdult: item.isAdult,
                facet: discoveryItemFacet(item),
              })),
            ),
          )
        : null,
    [sections],
  );
}
