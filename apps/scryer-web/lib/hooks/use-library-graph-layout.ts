import * as React from "react";

import type { LibraryGraphLayout } from "@/lib/utils/library-graph-arrays";
import {
  createLibraryGraphLayoutClient,
  immediateLibraryGraphLayout,
  type LibraryGraphLayoutClient,
} from "@/lib/utils/library-graph-layout-client";
import type { GraphState } from "@/lib/utils/library-graph-merge";

/** What was laid out, with its layout: never one without the other. */
export type LaidOutGraph<Source> = {
  source: Source;
  layout: LibraryGraphLayout;
};

/**
 * Lays out `source.graph`, off the page's thread when it is large. Until that
 * is ready the previous source stays, with its own layout; the first large
 * graph gives null until then.
 */
export function useLibraryGraphLayout<Source extends { graph: GraphState }>(
  source: Source | null,
): LaidOutGraph<Source> | null {
  const immediate = React.useMemo(() => {
    const layout = source && immediateLibraryGraphLayout(source.graph);
    return source && layout ? { source, layout } : null;
  }, [source]);
  const [latest, setLatest] = React.useState<LaidOutGraph<Source> | null>(
    immediate,
  );
  // Kept for the next graph to wait behind; a dropped source leaves nothing.
  if (immediate ? latest !== immediate : !source && latest)
    setLatest(immediate);

  const clientRef = React.useRef<LibraryGraphLayoutClient | null>(null);
  React.useEffect(() => {
    const client = createLibraryGraphLayoutClient();
    clientRef.current = client;
    return () => {
      client.dispose();
      clientRef.current = null;
    };
  }, []);
  React.useEffect(() => {
    if (!source || immediate) return;
    let current = true;
    void clientRef.current?.layout(source.graph).then((outcome) => {
      if (current && outcome.kind === "laidOut")
        setLatest({ source, layout: outcome.layout });
    });
    return () => {
      current = false;
    };
  }, [source, immediate]);

  return source ? (immediate ?? latest) : null;
}
