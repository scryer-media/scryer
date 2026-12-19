import * as React from "react";

import { scryerFetch } from "@/lib/graphql/urql-client";
import { getAuthToken } from "@/lib/hooks/use-auth";
import { getRuntimeBasePath } from "@/lib/runtime-config";
import {
  OpticalFileError,
  fetchOpticalFile,
} from "@/lib/utils/optical-previews";

export type OpticalFileUrl =
  | { state: "idle" }
  | { state: "loading" }
  | { state: "ready"; url: string }
  /** `reason` is the route's refusal code; null when it sent none. */
  | { state: "failed"; reason: string | null };

/**
 * A menu picture or preview file, fetched as the session into an object URL
 * that lives as long as the component shows it. Null `path` fetches nothing.
 */
export function useOpticalFileUrl(path: string | null): OpticalFileUrl {
  const [file, setFile] = React.useState<OpticalFileUrl>({ state: "idle" });
  React.useEffect(() => {
    if (path === null) {
      setFile({ state: "idle" });
      return;
    }
    const controller = new AbortController();
    let url: string | null = null;
    setFile({ state: "loading" });
    void fetchOpticalFile(
      path,
      getAuthToken(),
      controller.signal,
      scryerFetch,
      getRuntimeBasePath(),
    )
      .then((blob) => {
        if (controller.signal.aborted) return;
        url = window.URL.createObjectURL(blob);
        setFile({ state: "ready", url });
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        setFile({
          state: "failed",
          reason: error instanceof OpticalFileError ? error.reason : null,
        });
      });
    return () => {
      controller.abort();
      if (url) window.URL.revokeObjectURL(url);
    };
  }, [path]);
  return file;
}
