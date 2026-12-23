import { useEffect, useRef } from "react";
import { useNavigate } from "react-router";
import { useClient } from "urql";

import { showCatalogAddToast } from "@/components/root/catalog-add-toast";
import type { OverviewTitleTarget, ViewId } from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import { viewFromFacet } from "@/lib/facets/helpers";
import { titleAutocompleteSelectionQuery } from "@/lib/graphql/queries";
import { useActivityEventStream } from "@/lib/hooks/use-activity-event-stream";
import type { TitleRecord } from "@/lib/types";
import { activityHistoryRowPath, overviewTitlePath } from "@/lib/utils/routing";

const TITLE_ACTIVITY_KINDS = new Set([
  "acquisition_candidate_accepted",
  "movie_downloaded",
  "series_episode_imported",
]);
const REPLAY_GRACE_MS = 2_000;

type GrabbedReleaseToastListenerProps = {
  onOpenOverview?: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
    episodeId?: string,
  ) => void;
};

export function GrabbedReleaseToastListener({
  onOpenOverview,
}: GrabbedReleaseToastListenerProps) {
  const client = useClient();
  const navigate = useNavigate();
  const t = useTranslate();
  const mountedAtRef = useRef<number | null>(null);
  const shownEventIdsRef = useRef(new Set<string>());

  useEffect(() => {
    mountedAtRef.current = Date.now();
  }, []);

  useActivityEventStream({
    kinds: TITLE_ACTIVITY_KINDS,
    onEvent(activity) {
      const titleId = activity.titleId?.trim();
      const occurredAt = Date.parse(activity.occurredAt ?? "");
      const mountedAt = mountedAtRef.current;
      if (
        mountedAt === null ||
        !titleId ||
        !Number.isFinite(occurredAt) ||
        occurredAt < mountedAt - REPLAY_GRACE_MS ||
        shownEventIdsRef.current.has(activity.id)
      ) {
        return;
      }
      shownEventIdsRef.current.add(activity.id);

      void client
        .query<{ title?: TitleRecord | null }>(
          titleAutocompleteSelectionQuery,
          {
            id: titleId,
          },
        )
        .toPromise()
        .then(({ data, error }) => {
          const title = data?.title;
          if (error || !title) {
            return;
          }
          const view = viewFromFacet(title.facet);
          const episodeId =
            activity.kind === "series_episode_imported" &&
            activity.episodeIds?.length === 1
              ? activity.episodeIds[0]
              : undefined;
          const isGrab = activity.kind === "acquisition_candidate_accepted";
          // The release name replaces the message, which only repeats it
          // beside the title already shown above.
          const releaseName = isGrab ? activity.releaseName : null;
          showCatalogAddToast({
            titleName: title.name,
            year: title.year,
            posterUrl: title.posterUrl,
            headline: isGrab
              ? t("toast.releaseGrabbed")
              : t("toast.titleImported"),
            releaseName,
            note: releaseName ? null : activity.message,
            posterEmptyLabel: t("label.noArt"),
            viewLabel: t("toast.viewInCatalog"),
            dismissLabel: t("label.dismiss"),
            onView:
              onOpenOverview && view
                ? () =>
                    onOpenOverview(
                      view,
                      {
                        id: title.id,
                        slug: title.slug,
                        libraryId: title.libraryId,
                        librarySlug: title.librarySlug,
                      },
                      episodeId,
                    )
                : undefined,
            titlePath: view
              ? overviewTitlePath(
                  view,
                  {
                    id: title.id,
                    slug: title.slug,
                    librarySlug: title.librarySlug,
                  },
                  episodeId,
                )
              : null,
            activityPath: isGrab
              ? activityHistoryRowPath(title.id, activity.id)
              : null,
            viewActivityLabel: t("toast.viewInActivity"),
            onViewActivity: isGrab
              ? () =>
                  void navigate(activityHistoryRowPath(title.id, activity.id))
              : undefined,
          });
        });
    },
  });

  return null;
}
