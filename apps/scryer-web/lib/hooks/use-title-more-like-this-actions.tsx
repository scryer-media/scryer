import * as React from "react";
import { useNavigate } from "react-router";
import { useClient } from "urql";

import {
  CatalogAddDialog,
  CatalogRequestDialog,
} from "@/components/root/catalog-action-dialogs";
import type { TitleMoreLikeThisStripActions } from "@/components/views/title-more-like-this-strip";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useSearchContext } from "@/lib/context/search-context";
import { viewFromFacet } from "@/lib/facets/helpers";
import { useDiscoveryItemFacet, useFacets } from "@/lib/facets/use-facets";
import { useTranslate } from "@/lib/context/translate-context";
import { titleRouteTargetQuery } from "@/lib/graphql/queries";
import type { CatalogDiscoveryItem } from "@/lib/types";
import type { CatalogDialogTarget } from "@/lib/utils/catalog-dialog-target";
import { metadataResultForDiscoveryItem } from "@/lib/utils/discovery-actions";
import { buildOverviewDetailPath } from "@/lib/utils/routing";
import type { ViewId } from "@/components/root/types";

type TitleRouteTarget = {
  id: string;
  facet: string;
  slug?: string | null;
  libraryId?: string | null;
  librarySlug?: string | null;
};

type UseTitleMoreLikeThisActionsOptions = {
  canAddItems?: boolean;
  canRequestItems?: boolean;
  /**
   * Runs after an Add or Request went through; an Add names the title it
   * created.
   */
  onCatalogChanged?: (change: {
    addedTitleId: string | null;
  }) => Promise<void> | void;
};

function routePathForTitle(target: TitleRouteTarget, view: ViewId): string {
  const slug = target.slug?.trim() || null;
  const librarySlug = target.librarySlug?.trim() || null;
  const path = buildOverviewDetailPath(view, librarySlug, slug);
  if (slug && librarySlug) {
    return path;
  }
  const params = new URLSearchParams();
  params.set("id", target.id);
  return `${path}?${params.toString()}`;
}

export function useTitleMoreLikeThisActions({
  canAddItems = false,
  canRequestItems = false,
  onCatalogChanged,
}: UseTitleMoreLikeThisActionsOptions = {}): {
  stripProps: TitleMoreLikeThisStripActions;
  dialogs: React.ReactNode;
} {
  const client = useClient();
  const navigate = useNavigate();
  const search = useSearchContext();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const { hidden: hiddenFacets } = useFacets();
  const discoveryFacet = useDiscoveryItemFacet();
  // A hidden facet is not offered: its titles get no add or request action.
  const itemFacet = React.useCallback(
    (item: CatalogDiscoveryItem) => {
      const facet = discoveryFacet(item);
      return facet && !hiddenFacets.has(facet) ? facet : null;
    },
    [discoveryFacet, hiddenFacets],
  );
  const [addDialogTarget, setAddDialogTarget] =
    React.useState<CatalogDialogTarget | null>(null);
  const [requestDialogTarget, setRequestDialogTarget] =
    React.useState<CatalogDialogTarget | null>(null);

  const canAddItem = React.useCallback(
    (item: CatalogDiscoveryItem) => {
      const facet = itemFacet(item);
      return facet
        ? canAddItems || (search.librariesByFacet[facet] ?? []).length > 0
        : false;
    },
    [canAddItems, itemFacet, search.librariesByFacet],
  );

  const canRequestItem = React.useCallback(
    (item: CatalogDiscoveryItem) => {
      const facet = itemFacet(item);
      return facet
        ? canRequestItems ||
            (search.requestableLibrariesByFacet[facet] ?? []).length > 0
        : false;
    },
    [canRequestItems, itemFacet, search.requestableLibrariesByFacet],
  );

  const handleAction = React.useCallback(
    async (item: CatalogDiscoveryItem) => {
      if (item.ownedInInput) {
        return;
      }
      const facet = itemFacet(item);
      if (!facet) {
        setGlobalStatus(t("status.apiError"), { level: "ERROR" });
        return;
      }
      try {
        await search.ensureCatalogConfigReady(facet);
        const target = {
          result: metadataResultForDiscoveryItem(item),
          facet,
        };
        if ((search.librariesByFacet[facet] ?? []).length > 0) {
          setAddDialogTarget(target);
        } else if (
          (search.requestableLibrariesByFacet[facet] ?? []).length > 0
        ) {
          setRequestDialogTarget(target);
        } else {
          setGlobalStatus(t("status.permissionDenied"));
        }
      } catch (caught) {
        setGlobalStatus(
          caught instanceof Error ? caught.message : t("status.apiError"),
          { level: "ERROR" },
        );
      }
    },
    [itemFacet, search, setGlobalStatus, t],
  );

  const handleOpenResolved = React.useCallback(
    async (item: CatalogDiscoveryItem) => {
      const titleId = item.resolvedTitleId?.trim();
      if (!titleId) {
        return;
      }
      try {
        const { data, error } = await client
          .query(
            titleRouteTargetQuery,
            { id: titleId },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) {
          throw error;
        }
        const target = data?.title as TitleRouteTarget | null | undefined;
        const view = viewFromFacet(target?.facet);
        if (!target || !view) {
          setGlobalStatus(t("status.apiError"), { level: "ERROR" });
          return;
        }
        navigate(routePathForTitle(target, view));
      } catch (caught) {
        setGlobalStatus(
          caught instanceof Error ? caught.message : t("status.apiError"),
          { level: "ERROR" },
        );
      }
    },
    [client, navigate, setGlobalStatus, t],
  );

  return {
    stripProps: {
      canAddItem,
      canRequestItem,
      onAction: handleAction,
      onOpenResolved: handleOpenResolved,
    },
    dialogs: (
      <>
        <CatalogAddDialog
          target={addDialogTarget}
          catalogConfigLoading={search.catalogConfigLoading}
          onClose={() => setAddDialogTarget(null)}
          onAdd={async (result, facet, options) => {
            const titleId = await search.addMetadataSearchResultToCatalog(
              result,
              facet,
              options,
            );
            if (titleId) {
              await onCatalogChanged?.({ addedTitleId: titleId });
            }
            return titleId;
          }}
        />
        <CatalogRequestDialog
          target={requestDialogTarget}
          onClose={() => setRequestDialogTarget(null)}
          onRequest={async (result, facet, options) => {
            const accepted = await search.requestMetadataSearchResult(
              result,
              facet,
              options,
            );
            if (accepted) {
              await onCatalogChanged?.({ addedTitleId: null });
            }
            return accepted;
          }}
        />
      </>
    ),
  };
}
