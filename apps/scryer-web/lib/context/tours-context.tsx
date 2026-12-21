import * as React from "react";
import type { TourPanel } from "@/lib/tours/types";

export type ToursContextValue = {
  /** Opens a tour from its first step, e.g. from a "Replay the tour" menu item. */
  startTour: (tourId: string) => void;
  /** The tour on screen, or null. */
  activeTourId: string | null;
  /** The panel the tour is showing with sample content, or null. */
  shownPanel: TourPanel | null;
  /** A tour has just left the viewer at the search, which says so. */
  isSearchInvited: boolean;
};

// Kept apart from TourProvider, whose registry loads the pages that read this
// context. In one module that is an import cycle, and a live reload of any of
// those pages in development would leave the page with two contexts.
export const ToursContext = React.createContext<ToursContextValue | null>(null);

export function useTours(): ToursContextValue {
  const value = React.useContext(ToursContext);
  if (!value) throw new Error("useTours must be used within TourProvider");
  return value;
}
