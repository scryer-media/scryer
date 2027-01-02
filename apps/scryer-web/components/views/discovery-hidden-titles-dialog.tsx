import * as React from "react";
import { useClient } from "urql";

import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useTranslate } from "@/lib/context/translate-context";
import { facetById } from "@/lib/facets/registry";
import { myDismissedDiscoveryItemsQuery } from "@/lib/graphql/queries";
import type { DismissedDiscoveryItem } from "@/lib/types";
import { discoveryErrorMessage } from "@/lib/utils/discovery-error-message";

const PAGE_SIZE = 50;

type DismissedPage = {
  myDismissedDiscoveryItems?: {
    totalCount: number;
    items: DismissedDiscoveryItem[];
  };
};

type ListState = {
  items: DismissedDiscoveryItem[];
  /** Null before the first page. */
  totalCount: number | null;
  loading: boolean;
  error: string | null;
};

const FIRST_LOAD: ListState = {
  items: [],
  totalCount: null,
  loading: true,
  error: null,
};

/** The titles the viewer is not interested in, each with a way back. */
export function DiscoveryHiddenTitlesDialog({
  open,
  onOpenChange,
  onRestore,
  onRestoreAll,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onRestore: (targetKey: string) => Promise<void>;
  onRestoreAll: () => Promise<void>;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        id="discovery-hidden-titles"
        data-ui="discovery-hidden-titles"
        className="flex max-h-[calc(100dvh-2rem)] flex-col sm:max-w-lg"
      >
        {open ? (
          <HiddenTitlesBody onRestore={onRestore} onRestoreAll={onRestoreAll} />
        ) : null}
      </DialogContent>
    </Dialog>
  );
}

function HiddenTitlesBody({
  onRestore,
  onRestoreAll,
}: {
  onRestore: (targetKey: string) => Promise<void>;
  onRestoreAll: () => Promise<void>;
}) {
  const t = useTranslate();
  const client = useClient();
  const [list, setList] = React.useState<ListState>(FIRST_LOAD);
  /** The title being restored, or every one of them. */
  const [restoring, setRestoring] = React.useState<
    { all: true } | { all: false; targetKey: string } | null
  >(null);
  const [actionError, setActionError] = React.useState<string | null>(null);
  const mountedRef = React.useRef(true);
  React.useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
    };
  }, []);

  const loadFrom = React.useCallback(
    async (offset: number) => {
      try {
        const { data, error } = await client
          .query<DismissedPage>(
            myDismissedDiscoveryItemsQuery,
            { limit: PAGE_SIZE, offset },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (!mountedRef.current) return;
        const page = data?.myDismissedDiscoveryItems;
        if (error || !page) throw error ?? new Error();
        setList((current) => {
          const kept = offset === 0 ? [] : current.items;
          const known = new Set(kept.map((item) => item.targetKey));
          return {
            items: [
              ...kept,
              ...page.items.filter((item) => !known.has(item.targetKey)),
            ],
            totalCount: page.totalCount,
            loading: false,
            error: null,
          };
        });
      } catch (caught) {
        if (!mountedRef.current) return;
        const message = discoveryErrorMessage(
          caught,
          t,
          t("discovery.hiddenTitlesFailed"),
        );
        setList((current) => ({ ...current, loading: false, error: message }));
      }
    },
    [client, t],
  );

  React.useEffect(() => {
    void loadFrom(0);
  }, [loadFrom]);

  const load = (offset: number) => {
    setList((current) => ({ ...current, loading: true, error: null }));
    void loadFrom(offset);
  };

  const restore = async (item: DismissedDiscoveryItem | null) => {
    setRestoring(
      item ? { all: false, targetKey: item.targetKey } : { all: true },
    );
    setActionError(null);
    try {
      await (item ? onRestore(item.targetKey) : onRestoreAll());
      if (!mountedRef.current) return;
      setList((current) =>
        item
          ? {
              ...current,
              items: current.items.filter(
                (candidate) => candidate.targetKey !== item.targetKey,
              ),
              totalCount: Math.max(0, (current.totalCount ?? 1) - 1),
            }
          : { ...current, items: [], totalCount: 0 },
      );
    } catch (caught) {
      if (!mountedRef.current) return;
      setActionError(
        discoveryErrorMessage(caught, t, t("discovery.restoreFailed")),
      );
    } finally {
      if (mountedRef.current) setRestoring(null);
    }
  };

  const { items, totalCount, loading, error } = list;
  const more = totalCount !== null && items.length < totalCount;
  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("discovery.hiddenTitles")}</DialogTitle>
        <DialogDescription>
          {t("discovery.hiddenTitlesDescription")}
        </DialogDescription>
      </DialogHeader>
      {actionError ? (
        <p role="alert" className="text-sm text-[var(--scry-danger-text)]">
          {actionError}
        </p>
      ) : null}
      {items.length > 0 ? (
        <ul className="min-h-0 flex-1 divide-y divide-[var(--scry-border3)] overflow-y-auto">
          {items.map((item) => {
            const FacetIcon = facetById(item.facet)?.icon ?? null;
            return (
              <li
                key={item.targetKey}
                className="flex items-center gap-3 py-2 pr-1"
              >
                {FacetIcon ? (
                  <FacetIcon
                    className="h-4 w-4 shrink-0 text-[var(--scry-muted2)]"
                    aria-hidden="true"
                  />
                ) : null}
                <span className="min-w-0 flex-1 truncate text-sm">
                  {item.displayTitle}
                  {item.year ? (
                    <span className="text-muted-foreground"> {item.year}</span>
                  ) : null}
                </span>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={restoring !== null}
                  aria-label={t("discovery.restoreTitle", {
                    name: item.displayTitle,
                  })}
                  onClick={() => void restore(item)}
                >
                  {restoring?.all === false &&
                  restoring.targetKey === item.targetKey ? (
                    <LoadingMark className="h-4 w-4" />
                  ) : (
                    t("discovery.restore")
                  )}
                </Button>
              </li>
            );
          })}
        </ul>
      ) : null}
      {error ? (
        <div className="flex items-center justify-between gap-3 text-sm">
          <span role="alert" className="text-[var(--scry-danger-text)]">
            {error}
          </span>
          <Button
            type="button"
            size="sm"
            variant="outline"
            onClick={() => load(items.length)}
          >
            {t("label.retry")}
          </Button>
        </div>
      ) : loading ? (
        <div role="status" className="flex justify-center py-4">
          <LoadingMark className="h-5 w-5 text-[var(--scry-accent)]" />
          <span className="sr-only">{t("label.loading")}</span>
        </div>
      ) : totalCount === 0 ? (
        <p className="py-6 text-center text-sm text-muted-foreground">
          {t("discovery.hiddenTitlesEmpty")}
        </p>
      ) : (
        <div className="flex justify-between gap-3">
          {more ? (
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={restoring !== null}
              onClick={() => load(items.length)}
            >
              {t("label.loadMore")}
            </Button>
          ) : (
            <span />
          )}
          <Button
            type="button"
            size="sm"
            variant="outline"
            disabled={restoring !== null}
            onClick={() => void restore(null)}
          >
            {restoring?.all ? (
              <LoadingMark className="h-4 w-4" />
            ) : (
              t("discovery.restoreAll")
            )}
          </Button>
        </div>
      )}
    </>
  );
}
