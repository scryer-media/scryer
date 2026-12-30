import * as React from "react";
import { ListMinus, RefreshCw } from "lucide-react";

import { FacetTags } from "@/components/common/facet-select";
import { Badge } from "@/components/ui/badge";
import { Checkbox } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenuGesture,
  type ItemMenuEntry,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type {
  ListAccount,
  ListProviderManifest,
  ListSubscription,
} from "@/lib/types/lists";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  type ListSort,
  type ListSortKey,
  listAccountLabel,
  listModeLabelKey,
  listSyncStateLabelKey,
  listSyncStateTone,
  shownListSyncState,
  sortListSubscriptions,
} from "@/lib/utils/lists";

import { ListCoverageBar } from "./list-coverage-bar";
import { ProviderTile } from "./provider-tile";
import { SortableHead } from "./sortable-head";
import {
  STACKED_CONTROLS_HEADER_CLASS,
  TABLE_FRAME_CLASS,
} from "@/lib/utils/panel-styles";

/** The menu is a list's; the header keeps the browser's. */
const LIST_MENU_ITEMS = { items: "[data-list-subscription-id]" };

type ListTableProps = {
  subscriptions: ListSubscription[];
  providers: ListProviderManifest[];
  /** The member's linked accounts; given for personal lists, which then name the account each is read through. */
  accounts?: ListAccount[];
  canManageLists: boolean;
  busyIds: ReadonlySet<string>;
  onOpen: (subscription: ListSubscription) => void;
  onSetEnabled: (subscription: ListSubscription, enabled: boolean) => void;
  onSyncNow: (subscription: ListSubscription) => void;
  /** Asks before the list is unfollowed. */
  onUnfollow: (subscription: ListSubscription) => void;
  /** Opens the screen's one item menu; omitted = rows have no menu. */
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
};

export function ListTable({
  subscriptions,
  providers,
  accounts,
  canManageLists,
  busyIds,
  onOpen,
  onSetEnabled,
  onSyncNow,
  onUnfollow,
  onOpenItemMenu,
}: ListTableProps) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const providerByType = new Map(
    providers.map((provider) => [provider.providerType, provider]),
  );
  // Until a column is picked the lists keep the order they were loaded in.
  const [sort, setSort] = React.useState<ListSort | null>(null);
  const accountLabels = React.useMemo(
    () =>
      new Map(
        (accounts ?? []).map((account) => [
          account.id,
          listAccountLabel(account),
        ]),
      ),
    [accounts],
  );
  const sorted = React.useMemo(
    () =>
      sortListSubscriptions(
        subscriptions,
        sort,
        (subscription) =>
          (subscription.accountId
            ? accountLabels.get(subscription.accountId)
            : null) ?? "",
      ),
    [subscriptions, sort, accountLabels],
  );
  const subscriptionsById = React.useMemo(
    () =>
      new Map(
        subscriptions.map((subscription) => [subscription.id, subscription]),
      ),
    [subscriptions],
  );
  const menuGesture = useItemMenuGesture((ask) => {
    if (!onOpenItemMenu) return;
    const id = ask.target
      .closest("[data-list-subscription-id]")
      ?.getAttribute("data-list-subscription-id");
    const subscription = id ? subscriptionsById.get(id) : undefined;
    if (!subscription) return;
    const busy = busyIds.has(subscription.id);
    const entries: ItemMenuEntry[] = [
      {
        kind: "action",
        id: "open",
        label: t("title.menuOpen"),
        onSelect: () => onOpen(subscription),
      },
    ];
    if (canManageLists) {
      entries.push(
        {
          kind: "action",
          id: subscription.enabled ? "disable" : "enable",
          label: t(subscription.enabled ? "label.disable" : "label.enable"),
          disabled: busy,
          onSelect: () => onSetEnabled(subscription, !subscription.enabled),
        },
        {
          kind: "action",
          id: "sync-now",
          label: t("lists.action.syncNow"),
          icon: RefreshCw,
          disabled: busy || !subscription.enabled,
          onSelect: () => onSyncNow(subscription),
        },
        { kind: "separator" },
        {
          kind: "action",
          id: "unfollow",
          label: t("lists.action.unfollow"),
          icon: ListMinus,
          tone: "danger",
          disabled: busy,
          onSelect: () => onUnfollow(subscription),
        },
      );
    }
    onOpenItemMenu({
      heading: subscription.name,
      entries,
      label: t("title.menuActionsFor", { name: subscription.name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: document.getElementById(`list-open-${subscription.id}`),
    });
  }, LIST_MENU_ITEMS);
  const sortableHead = (key: ListSortKey, label: string) => {
    const active = sort?.key === key;
    return (
      <SortableHead
        id={`lists-table-sort-${key}`}
        label={label}
        active={active}
        descending={active && sort.descending}
        onSort={() =>
          setSort({ key, descending: active ? !sort.descending : false })
        }
      />
    );
  };

  return (
    <Table
      stacked
      id="lists-table"
      wrapperClassName={TABLE_FRAME_CLASS}
      {...(onOpenItemMenu ? menuGesture : undefined)}
    >
      <TableHeader className={STACKED_CONTROLS_HEADER_CLASS}>
        <TableRow>
          {sortableHead("name", t("lists.table.list"))}
          {accounts ? sortableHead("account", t("label.account")) : null}
          <TableHead className="hidden md:table-cell">
            {t("lists.table.coverage")}
          </TableHead>
          <TableHead className="hidden sm:table-cell">
            {t("lists.table.mode")}
          </TableHead>
          {canManageLists ? (
            <TableHead className="w-[1%] text-center">
              {t("label.enabled")}
            </TableHead>
          ) : null}
          {sortableHead("sync", t("lists.table.lastSync"))}
          {canManageLists ? (
            <TableHead className="w-[1%] text-right">
              {t("label.actions")}
            </TableHead>
          ) : null}
        </TableRow>
      </TableHeader>
      <TableBody>
        {sorted.map((subscription) => {
          const provider =
            providerByType.get(subscription.source.provider) ?? null;
          const busy = busyIds.has(subscription.id);
          const state = shownListSyncState(subscription);
          return (
            <TableRow
              key={subscription.id}
              id={`list-row-${subscription.id}`}
              data-ui="list-subscription-row"
              data-list-name={subscription.name}
              data-list-subscription-id={subscription.id}
              className={cn(
                "cursor-pointer hover:bg-[var(--scry-hover)]",
                onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
              )}
              onClick={() => onOpen(subscription)}
            >
              <TableCell>
                <div className="flex min-w-0 items-center gap-3">
                  <ProviderTile provider={provider} size="sm" />
                  <div className="min-w-0">
                    <button
                      id={`list-open-${subscription.id}`}
                      type="button"
                      className="touch-target block max-w-full truncate text-left max-sm:[overflow-wrap:anywhere] max-sm:whitespace-normal text-[14px] font-semibold text-[var(--scry-ink)] hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-focus)]"
                      onClick={(event) => {
                        event.stopPropagation();
                        onOpen(subscription);
                      }}
                    >
                      {subscription.name}
                    </button>
                    <div className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[12px] text-[var(--scry-muted)]">
                      {/* The logo names the provider on screen; this names it to a screen reader. */}
                      <span className="sr-only">
                        {provider?.name ?? subscription.source.provider}
                      </span>
                      {subscription.kinds.length > 0 ? (
                        <FacetTags
                          values={subscription.kinds}
                          emptyLabel={null}
                        />
                      ) : null}
                    </div>
                  </div>
                </div>
              </TableCell>
              {accounts ? (
                <TableCell
                  data-label={t("label.account")}
                  data-ui="list-subscription-account"
                  className={cn(
                    "text-[13px] text-[var(--scry-ink2)]",
                    !subscription.accountId && "max-sm:hidden",
                  )}
                >
                  {(subscription.accountId
                    ? accountLabels.get(subscription.accountId)
                    : null) ?? null}
                </TableCell>
              ) : null}
              <TableCell
                data-label={t("lists.table.coverage")}
                className="hidden w-36 md:table-cell"
              >
                <ListCoverageBar counts={subscription.counts} legend="hover" />
              </TableCell>
              <TableCell
                data-label={t("lists.table.mode")}
                className="hidden sm:table-cell"
              >
                <span className="text-[13px] text-[var(--scry-ink2)]">
                  {t(listModeLabelKey(subscription.mode))}
                </span>
              </TableCell>
              {canManageLists ? (
                <TableCell
                  data-label={t("label.enabled")}
                  className="text-center"
                  onClick={(event) => event.stopPropagation()}
                >
                  <Checkbox
                    id={`list-enabled-${subscription.id}`}
                    size="large"
                    checked={subscription.enabled}
                    disabled={busy}
                    aria-label={`${t("label.enabled")}: ${subscription.name}`}
                    onCheckedChange={(checked) =>
                      onSetEnabled(subscription, checked === true)
                    }
                  />
                </TableCell>
              ) : null}
              <TableCell data-label={t("lists.table.lastSync")}>
                <div className="flex flex-col items-start gap-1">
                  <Badge tone={listSyncStateTone(state)}>
                    {t(listSyncStateLabelKey(state, subscription.sync.lastAt))}
                  </Badge>
                  <span className="text-[11.5px] text-[var(--scry-muted)]">
                    {subscription.sync.lastAt
                      ? formatUiDateTime(
                          subscription.sync.lastAt,
                          dateTimeFormat,
                        )
                      : t("lists.table.neverSynced")}
                  </span>
                  {state === "FAIL" && subscription.sync.errorMessage ? (
                    <span className="max-w-[260px] text-[11.5px] max-sm:max-w-full text-[var(--scry-danger-text)]">
                      {subscription.sync.errorMessage}
                    </span>
                  ) : null}
                </div>
              </TableCell>
              {canManageLists ? (
                <TableCell
                  className="text-right"
                  onClick={(event) => event.stopPropagation()}
                >
                  <div className="flex items-center justify-end gap-2">
                    <IconButton
                      id={`list-sync-${subscription.id}`}
                      label={t("lists.action.syncNow")}
                      tone="accent"
                      disabled={busy || !subscription.enabled}
                      onClick={() => onSyncNow(subscription)}
                    >
                      <RefreshCw className="h-4 w-4" />
                    </IconButton>
                  </div>
                </TableCell>
              ) : null}
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}
