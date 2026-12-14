import * as React from "react";
import type { EpisodeBadgeShape } from "@/lib/utils/episode-media-availability";

/** The badges of the open title's loaded episodes. */
export const EpisodeBadgeShapesContext = React.createContext<
  EpisodeBadgeShape[]
>([]);
