import * as React from "react";
import type { EpisodeBadgeShape } from "@/lib/utils/episode-media-availability";

/** The viewer's local day, which the episode rows share with the widths below. */
export const EpisodeBadgeDayContext = React.createContext<string | null>(null);

/** The badges of the open title's loaded episodes. */
export const EpisodeBadgeShapesContext = React.createContext<
  EpisodeBadgeShape[]
>([]);

/** Gives the rows of a title the day and the badges above. */
export function EpisodeBadgeProvider({
  day,
  shapes,
  children,
}: {
  day: string;
  shapes: EpisodeBadgeShape[];
  children: React.ReactNode;
}) {
  return (
    <EpisodeBadgeDayContext.Provider value={day}>
      <EpisodeBadgeShapesContext.Provider value={shapes}>
        {children}
      </EpisodeBadgeShapesContext.Provider>
    </EpisodeBadgeDayContext.Provider>
  );
}
