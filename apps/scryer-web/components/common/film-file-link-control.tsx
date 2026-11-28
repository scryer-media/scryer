import * as React from "react";
import { useClient } from "urql";

import { Button } from "@/components/ui/button";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  linkSameFilmFilesMutation,
  unlinkSameFilmFilesMutation,
} from "@/lib/graphql/mutations";
import type { SameFilmPairing } from "@/lib/types/titles";
import { filmLinkReasonText } from "@/lib/utils/film-link-error-message";

/**
 * Whether a movie and a series movie of the same film share one file on disk,
 * with the actions to share it or stop sharing it. The actions show only when
 * `onChanged` is given, which callers pass when the viewer manages the title.
 */
export function FilmFileLinkControl({
  pairing,
  onChanged,
}: {
  pairing: SameFilmPairing;
  /** Reloads the title after a change. */
  onChanged?: () => Promise<void> | void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [busy, setBusy] = React.useState(false);
  const link = pairing.fileLink ?? null;
  const movieTitleId = pairing.movieTitleId;

  const run = React.useCallback(
    async (kind: "link" | "unlink") => {
      if (!movieTitleId || busy) return;
      setBusy(true);
      try {
        const { error } =
          kind === "link"
            ? await client
                .mutation(linkSameFilmFilesMutation, {
                  input: {
                    seriesMovieLinkId: pairing.seriesMovieLinkId,
                    movieTitleId,
                  },
                })
                .toPromise()
            : await client
                .mutation(unlinkSameFilmFilesMutation, {
                  input: { seriesMovieLinkId: pairing.seriesMovieLinkId },
                })
                .toPromise();
        if (error) throw error;
        setGlobalStatus(
          kind === "link"
            ? t("title.filmLink.linkedStatus")
            : t("title.filmLink.unlinkedStatus"),
          { level: "SUCCESS" },
        );
        await onChanged?.();
      } catch (error: unknown) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setBusy(false);
      }
    },
    [
      busy,
      client,
      movieTitleId,
      onChanged,
      pairing.seriesMovieLinkId,
      setGlobalStatus,
      t,
    ],
  );

  if (!movieTitleId) return null;

  let sentence: string;
  if (link?.state === "LINKED") {
    sentence = t("title.filmLink.linked");
  } else if (link?.state === "BROKEN") {
    sentence = filmLinkReasonText(link.reason, t) ?? t("title.filmLink.broken");
  } else {
    sentence = t("title.filmLink.none");
  }

  return (
    <div
      data-ui="film-file-link"
      className="flex min-w-0 flex-wrap items-center gap-2 text-[11.5px] leading-4 text-[var(--scry-muted2)]"
    >
      <span className="min-w-0 break-words">{sentence}</span>
      {onChanged ? (
        link?.state === "LINKED" ? (
          <Button
            type="button"
            size="xs"
            variant="outline"
            disabled={busy}
            onClick={() => void run("unlink")}
          >
            {t("title.filmLink.unlink")}
          </Button>
        ) : (
          <Button
            type="button"
            size="xs"
            variant="outline"
            disabled={busy}
            onClick={() => void run("link")}
          >
            {t("title.filmLink.link")}
          </Button>
        )
      ) : null}
    </div>
  );
}
