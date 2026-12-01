import { useEffect, useId, useMemo, useRef } from "react";
import { useClient } from "urql";

import { useReactiveRefresh } from "@/lib/context/reactive-refresh-context";
import {
  episodePosterCountdownsQuery,
  titlePosterCountdownsQuery,
} from "@/lib/graphql/queries";
import {
  earliestPosterCountdownRollover,
  type PosterCountdown,
  shownPosterCountdown,
  watchPosterCountdownRollover,
} from "@/lib/utils/poster-countdown";
import {
  createPosterCountdownRefresher,
  forgetRefreshedPosterCountdowns,
  lifecycleDeletionDatesChangedFor,
  posterCountdownKey,
  refreshedPosterCountdown,
  storeRefreshedPosterCountdowns,
  subscribeRefreshedPosterCountdowns,
} from "@/lib/utils/poster-countdown-refresh";

/** A countdown a surface draws, with the countdown its own data carries. */
export type ShownPosterCountdown =
  | {
      subject: "title";
      titleId: string;
      countdown: PosterCountdown | null | undefined;
    }
  | {
      subject: "episode";
      titleId: string;
      episodeId: string;
      countdown: PosterCountdown | null | undefined;
    };

// The server clamps a page to 10,000 titles; stay well inside it.
const TITLE_CHUNK = 500;

type CountdownRow = {
  id?: unknown;
  posterCountdown?: PosterCountdown | null;
};

/**
 * Keeps the countdown bands of a surface current without reading the rest of
 * its data again: once when a lifecycle rule's dates move for one of its
 * titles, and once after the server's midnight if the server has not said so
 * by then. Nothing is read while the tab is hidden; one read follows on
 * return. Bands read the result through `TitlePosterSlot`'s and
 * `PosterCountdownBand`'s `countdownKey`.
 */
export function usePosterCountdownRefresh(
  shown: readonly ShownPosterCountdown[],
  options?: { pause?: boolean },
) {
  const client = useClient();
  const { registerReactiveRefresh } = useReactiveRefresh();
  const owner = useId();
  const pause = options?.pause ?? false;

  const subjectsKey = shown
    .map((item) =>
      item.subject === "title"
        ? `t:${item.titleId}`
        : `e:${item.titleId}:${item.episodeId}`,
    )
    .join("|");
  const rolloversKey = shown
    .map((item) => item.countdown?.rolloverAt ?? "")
    .join("|");
  const shownRef = useRef(shown);
  useEffect(() => {
    shownRef.current = shown;
  });
  const watchRef = useRef<(() => void) | null>(null);

  const titleIds = useMemo(
    () => new Set(shown.map((item) => item.titleId)),
    // `subjectsKey` names every title in `shown`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [subjectsKey],
  );
  const changed = useMemo(
    () => lifecycleDeletionDatesChangedFor(titleIds),
    [titleIds],
  );

  useEffect(
    () => () => forgetRefreshedPosterCountdowns(owner),
    [owner],
  );

  useEffect(() => {
    if (pause || titleIds.size === 0) {
      return;
    }

    const refresh = async () => {
      const current = shownRef.current;
      const titles = [
        ...new Set(
          current
            .filter((item) => item.subject === "title")
            .map((item) => item.titleId),
        ),
      ];
      const episodes = current.filter(
        (item) => item.subject === "episode",
      );
      const keys: string[] = [];
      const countdowns = new Map<string, PosterCountdown>();
      const reads: Promise<void>[] = [];

      for (let start = 0; start < titles.length; start += TITLE_CHUNK) {
        const chunk = titles.slice(start, start + TITLE_CHUNK);
        keys.push(...chunk.map((id) => posterCountdownKey("title", id)));
        reads.push(
          client
            .query(
              titlePosterCountdownsQuery,
              { titleIds: chunk, limit: chunk.length },
              { requestPolicy: "network-only" },
            )
            .toPromise()
            .then(({ data, error }) => {
              if (error) {
                throw error;
              }
              const items = (data?.titles?.items ?? []) as CountdownRow[];
              for (const item of items) {
                if (typeof item.id === "string" && item.posterCountdown) {
                  countdowns.set(
                    posterCountdownKey("title", item.id),
                    item.posterCountdown,
                  );
                }
              }
            }),
        );
      }

      if (episodes.length > 0) {
        const variables: Record<string, string> = {};
        episodes.forEach((item, index) => {
          variables[`t${index}`] = item.titleId;
          variables[`e${index}`] = item.episodeId;
          keys.push(posterCountdownKey("episode", item.episodeId));
        });
        reads.push(
          client
            .query(episodePosterCountdownsQuery(episodes.length), variables, {
              requestPolicy: "network-only",
            })
            .toPromise()
            .then(({ data, error }) => {
              if (error) {
                throw error;
              }
              episodes.forEach((_, index) => {
                const row = data?.[`e${index}`] as CountdownRow | null;
                if (typeof row?.id === "string" && row.posterCountdown) {
                  countdowns.set(
                    posterCountdownKey("episode", row.id),
                    row.posterCountdown,
                  );
                }
              });
            }),
        );
      }

      await Promise.all(reads);
      storeRefreshedPosterCountdowns(owner, keys, countdowns);
    };

    const refresher = createPosterCountdownRefresher({
      refresh,
      isHidden: () => typeof document !== "undefined" && document.hidden,
      now: () => Date.now(),
    });

    // Wait for the earliest midnight any band of this surface counts down
    // to, and look again whenever countdowns are read again.
    let unwatch = () => {};
    const watch = () => {
      unwatch();
      const deadline = earliestPosterCountdownRollover(
        shownRef.current.map((item) =>
          shownPosterCountdown(
            item.countdown,
            refreshedPosterCountdown(
              item.subject === "title"
                ? posterCountdownKey("title", item.titleId)
                : posterCountdownKey("episode", item.episodeId),
            ),
          ),
        ),
        Date.now(),
      );
      unwatch =
        deadline === null
          ? () => {}
          : watchPosterCountdownRollover(deadline, () => {
              refresher.rolledOver(deadline);
            });
    };
    watch();
    watchRef.current = watch;
    const unsubscribe = subscribeRefreshedPosterCountdowns(watch);

    const handleVisibilityChange = () => {
      if (document.visibilityState === "visible") {
        refresher.visible();
      }
    };
    document.addEventListener("visibilitychange", handleVisibilityChange);

    const unregister = registerReactiveRefresh({
      aliasKey: `poster-countdowns:${owner}`,
      predicate: changed,
      run: () => refresher.changed(),
    });

    return () => {
      watchRef.current = null;
      unregister();
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      unsubscribe();
      unwatch();
      refresher.dispose();
    };
  }, [changed, client, owner, pause, registerReactiveRefresh, titleIds]);

  // The surface's own data moved to other midnights: wait for those instead.
  useEffect(() => {
    watchRef.current?.();
  }, [rolloversKey]);
}
