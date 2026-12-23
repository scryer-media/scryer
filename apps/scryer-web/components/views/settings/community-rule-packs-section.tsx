import * as React from "react";
import { useClient } from "urql";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { useItemMenu, type ItemMenu } from "@/components/ui/item-menu";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { TableDisclosureButton } from "@/components/ui/table-disclosure-button";
import { openMenuEntries } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import {
  rulePackRegistryQuery,
  rulePackTemplatesQuery,
} from "@/lib/graphql/queries";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { TABLE_FRAME_CLASS } from "@/lib/utils/panel-styles";

type CommunityPack = {
  id: string;
  name: string;
  description: string;
  author: string;
  version: string;
  customizable?: boolean | null;
};

type CommunityTemplate = {
  id: string;
  title: string;
  description: string;
  category: string;
  appliedFacets: string[];
};

const packId = (pack: CommunityPack) => pack.id;
const templateId = (template: CommunityTemplate) => template.id;

type PackTemplates =
  { status: "loading" } | { status: "ready"; templates: CommunityTemplate[] };

/**
 * The registry's scoring rule packs that are not installed yet. Opening a row
 * lists the pack's rules, each with its own Install, which installs the pack
 * with that rule enabled.
 */
export function CommunityRulePacksSection({
  installedPackIds,
  canManage,
  installingPackId,
  onInstall,
}: {
  installedPackIds: readonly string[];
  canManage: boolean;
  installingPackId: string | null;
  onInstall: (packId: string, templateIds: string[]) => Promise<void> | void;
}) {
  const t = useTranslate();
  const client = useClient();
  const [packs, setPacks] = React.useState<CommunityPack[]>([]);
  const [loaded, setLoaded] = React.useState(false);
  const [expandedPackIds, setExpandedPackIds] = React.useState<Set<string>>(
    () => new Set(),
  );
  const [templatesByPack, setTemplatesByPack] = React.useState<
    Map<string, PackTemplates>
  >(() => new Map());

  React.useEffect(() => {
    let cancelled = false;
    client
      .query(rulePackRegistryQuery, {})
      .toPromise()
      .then(({ data }) => {
        if (cancelled) return;
        setPacks(data?.rulePackRegistry ?? []);
        setLoaded(true);
      })
      .catch(() => {
        if (!cancelled) setLoaded(true);
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const loadTemplates = React.useCallback(
    (packId: string) => {
      if (templatesByPack.has(packId)) return;
      setTemplatesByPack((current) =>
        new Map(current).set(packId, { status: "loading" }),
      );
      client
        .query(rulePackTemplatesQuery, { packId })
        .toPromise()
        .then(({ data }) => data?.rulePackTemplates ?? [])
        .catch(() => [])
        .then((templates: CommunityTemplate[]) =>
          setTemplatesByPack((current) =>
            new Map(current).set(packId, { status: "ready", templates }),
          ),
        );
    },
    [client, templatesByPack],
  );

  const setExpanded = (packId: string, expanded: boolean) => {
    if (expanded) loadTemplates(packId);
    setExpandedPackIds((current) => {
      const next = new Set(current);
      if (expanded) next.add(packId);
      else next.delete(packId);
      return next;
    });
  };

  const installed = new Set(installedPackIds);
  const available = packs.filter((pack) => !installed.has(pack.id));
  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: packs,
    recordId: packId,
    contents: (pack) => ({
      name: pack.name,
      entries: openMenuEntries(t, expandedPackIds.has(pack.id), () =>
        setExpanded(pack.id, true),
      ),
    }),
  });

  return (
    <section id="settings-community-rule-packs" className="space-y-3">
      <div>
        <h3 className="text-base font-semibold">
          {t("settings.communityRulePacks")}
        </h3>
      </div>
      <div className={`overflow-x-auto ${TABLE_FRAME_CLASS}`}>
        <Table
          stacked
          layout="fixed"
          className="min-w-[860px]"
          aria-label={t("settings.communityRulePacks")}
          {...menuGesture}
        >
          <TableHeader>
            <TableRow>
              <TableHead className="w-10" />
              <TableHead>{t("uiText.pack")}</TableHead>
              <TableHead className="w-44">
                {t("settings.rulePackAuthor")}
              </TableHead>
              <TableHead className="w-28">{t("label.version")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {!loaded ? (
              <TableRow>
                <TableCell colSpan={4} className="text-muted-foreground">
                  {t("label.loading")}
                </TableCell>
              </TableRow>
            ) : available.length === 0 ? (
              <TableRow>
                <TableCell colSpan={4} className="text-muted-foreground">
                  {packs.length === 0
                    ? t("settings.ruleLibraryCommunityEmpty")
                    : t("settings.communityRulePacksAllInstalled")}
                </TableCell>
              </TableRow>
            ) : (
              available.map((pack) => (
                <CommunityPackRow
                  key={pack.id}
                  pack={pack}
                  expanded={expandedPackIds.has(pack.id)}
                  onExpandedChange={(next) => setExpanded(pack.id, next)}
                  templates={templatesByPack.get(pack.id)}
                  canManage={canManage}
                  installing={installingPackId === pack.id}
                  installDisabled={installingPackId !== null}
                  onInstall={onInstall}
                  menu={itemMenu}
                />
              ))
            )}
          </TableBody>
        </Table>
      </div>
      {itemMenu.element}
    </section>
  );
}

function CommunityPackRow({
  pack,
  expanded,
  onExpandedChange,
  templates,
  canManage,
  installing,
  installDisabled,
  onInstall,
  menu,
}: {
  pack: CommunityPack;
  expanded: boolean;
  onExpandedChange: (expanded: boolean) => void;
  templates: PackTemplates | undefined;
  canManage: boolean;
  installing: boolean;
  installDisabled: boolean;
  onInstall: (packId: string, templateIds: string[]) => Promise<void> | void;
  menu: Pick<ItemMenu, "open">;
}) {
  const t = useTranslate();
  const rowId = selectorId("settings-community-rule-pack", pack.id);
  const detailId = `${rowId}-details`;
  const customizable = pack.customizable !== false;
  const ready = templates?.status === "ready" ? templates.templates : null;
  // The rule whose Install was pressed, so only its card says "Installing…".
  const [installingTemplateId, setInstallingTemplateId] = React.useState<
    string | null
  >(null);
  React.useEffect(() => {
    if (!installing) setInstallingTemplateId(null);
  }, [installing]);

  return (
    <>
      <TableRow
        id={rowId}
        data-ui="settings-table-row"
        // An open pack has nothing further to offer.
        {...(expanded ? undefined : recordMenuItem(pack.id))}
        className={cn(
          "cursor-pointer hover:bg-[var(--scry-rowHover)] [&>td]:align-middle",
          !expanded && RECORD_MENU_CLASS,
        )}
        onClick={() => onExpandedChange(!expanded)}
      >
        <TableCell stack="lead">
          <TableDisclosureButton
            id={`${rowId}-toggle`}
            expanded={expanded}
            aria-controls={detailId}
            aria-label={pack.name}
            onClick={(event) => {
              // The row toggles too; one click must not toggle twice.
              event.stopPropagation();
              onExpandedChange(!expanded);
            }}
          />
        </TableCell>
        <TableCell>
          <span className="flex items-center gap-2">
            <span className="truncate font-medium">{pack.name}</span>
            {!customizable ? (
              <Badge
                tone="neutral"
                className="shrink-0 text-[10px] max-sm:text-[11px]"
              >
                {t("settings.managedIndexerBadge")}
              </Badge>
            ) : null}
          </span>
          {pack.description ? (
            <span className="mt-0.5 block text-xs text-muted-foreground line-clamp-2">
              {pack.description}
            </span>
          ) : null}
        </TableCell>
        <TableCell
          data-label={t("settings.rulePackAuthor")}
          className="truncate text-muted-foreground"
        >
          {pack.author || "—"}
        </TableCell>
        <TableCell
          data-label={t("label.version")}
          className="tabular-nums text-muted-foreground"
        >
          {pack.version}
        </TableCell>
      </TableRow>
      {expanded ? (
        <TableRow id={detailId} data-ui="settings-table-row">
          <TableCell colSpan={4} className="p-4">
            <div className="@container space-y-3">
              {ready === null ? (
                <p className="text-sm text-muted-foreground">
                  {t("label.loading")}
                </p>
              ) : (
                <CommunityTemplateGrid
                  templates={ready}
                  canManage={canManage}
                  installingTemplateId={
                    installing ? installingTemplateId : null
                  }
                  installDisabled={installDisabled}
                  onInstall={(id) => {
                    setInstallingTemplateId(id);
                    void onInstall(pack.id, [id]);
                  }}
                  menu={menu}
                />
              )}
            </div>
          </TableCell>
        </TableRow>
      ) : null}
    </>
  );
}

/** An opened pack's rules, each with its own Install. */
function CommunityTemplateGrid({
  templates,
  canManage,
  installingTemplateId,
  installDisabled,
  onInstall,
  menu,
}: {
  templates: readonly CommunityTemplate[];
  canManage: boolean;
  installingTemplateId: string | null;
  installDisabled: boolean;
  onInstall: (templateId: string) => void;
  menu: Pick<ItemMenu, "open">;
}) {
  const t = useTranslate();
  const menuGesture = useRecordMenuGesture({
    menu,
    records: templates,
    recordId: templateId,
    contents: (template) => ({
      name: template.title,
      entries: [
        {
          kind: "action",
          id: "install",
          label: t(
            installingTemplateId === template.id
              ? "settings.rulePackInstalling"
              : "settings.rulePackInstall",
          ),
          disabled: installDisabled,
          onSelect: () => onInstall(template.id),
        },
      ],
    }),
  });
  return (
    <div
      className="grid grid-cols-1 gap-2 @[560px]:grid-cols-2 @[900px]:grid-cols-3"
      {...(canManage ? menuGesture : undefined)}
    >
      {templates.map((template) => (
        <div
          key={template.id}
          id={selectorId("settings-community-rule-pack-template", template.id)}
          {...recordMenuItem(template.id)}
          className={cn(
            "flex flex-col gap-3 rounded-lg border border-border bg-card/50 p-3",
            canManage && RECORD_MENU_CLASS,
          )}
        >
          <div className="min-w-0 flex-1">
            <p className="text-sm font-medium">{template.title}</p>
            <p className="mt-1 text-xs text-muted-foreground line-clamp-2">
              {template.description}
            </p>
            <div className="mt-2 flex flex-wrap gap-1">
              <Badge tone="neutral" className="text-[10px] max-sm:text-[11px]">
                {template.category}
              </Badge>
              {template.appliedFacets.map((facet) => (
                <Badge
                  key={facet}
                  tone="info"
                  className="text-[10px] max-sm:text-[11px]"
                >
                  {facet}
                </Badge>
              ))}
            </div>
          </div>
          {canManage ? (
            <div className="flex justify-end">
              <Button
                id={selectorId(
                  "settings-rules-library-template-install",
                  template.id,
                )}
                type="button"
                size="sm"
                disabled={installDisabled}
                onClick={() => onInstall(template.id)}
              >
                {installingTemplateId === template.id
                  ? t("settings.rulePackInstalling")
                  : t("settings.rulePackInstall")}
              </Button>
            </div>
          ) : null}
        </div>
      ))}
    </div>
  );
}
