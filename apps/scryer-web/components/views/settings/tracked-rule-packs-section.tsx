import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import {
  joinMenuGroups,
  openMenuEntries,
} from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { cn } from "@/lib/utils";
import { useTranslate } from "@/lib/context/translate-context";
import * as React from "react";
import { ChevronRight, RefreshCw, CopyPlus, PackageMinus } from "lucide-react";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
import { Label } from "@/components/ui/label";
import { TextActionButton } from "@/components/ui/text-action-button";
import { RuleSetTestPanel } from "@/components/containers/settings/rule-set-test-panel";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { FacetSelect, FacetTags } from "@/components/common/facet-select";
import { TitleTagsPicker } from "@/components/common/title-tags-picker";
import { useFacets } from "@/lib/facets/use-facets";
import { useTitleTagDefinitions } from "@/lib/hooks/use-title-tag-definitions";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { formatUiDateTime } from "@/lib/utils/date-format";
import type { Facet } from "@/lib/types/titles";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  declaredFacets,
  effectiveFacets,
  facetToggle,
  packWideFacets,
  packWideSelection,
  toggledFacetScope,
  toggledPackFacetScopes,
  type FacetScopeChange,
} from "@/lib/utils/rule-pack-facet-scope";
import {
  STACKED_BODY_CLASS,
  STACKED_CELL_CLASS,
  STACKED_HEADER_CLASS,
  STACKED_ROW_CLASS,
  STACKED_SPAN_CELL_CLASS,
  STACKED_TABLE_CLASS,
  TABLE_FRAME_CLASS,
} from "@/lib/utils/panel-styles";

export type TrackedRulePackMember = {
  templateId: string;
  ruleSetId: string;
  removed: boolean;
  enabled: boolean | null;
  priority: number | null;
  name: string | null;
  description: string | null;
  appliedFacets: string[];
  facetScope: Facet[];
  managedTagFilter: string[] | null;
  tagFilterSupported: boolean;
};

export type TrackedRulePackRecord = {
  packId: string;
  name: string;
  version: string;
  digest: string;
  revision: number;
  availableVersion: string | null;
  autoUpdate: boolean;
  autoUpdateAvailable: boolean;
  lastError: string | null;
  lastUpdated: string | null;
  customizable?: boolean | null;
  members: TrackedRulePackMember[];
};

export type TrackedRulePackPreview = {
  version: string;
  digest: string;
  revision: number;
  addedTemplateIds: string[];
  changedTemplateIds: string[];
  removedTemplateIds: string[];
};

type TrackedRulePacksSectionProps = {
  packs: TrackedRulePackRecord[];
  canManage: boolean;
  mutatingPackId: string | null;
  mutatingRuleSetId: string | null;
  onPreviewUpdate: (
    pack: TrackedRulePackRecord,
  ) => Promise<TrackedRulePackPreview | null>;
  onApplyUpdate: (
    pack: TrackedRulePackRecord,
    preview: TrackedRulePackPreview,
  ) => Promise<void>;
  onSetAutoUpdate: (
    pack: TrackedRulePackRecord,
    enabled: boolean,
  ) => Promise<boolean>;
  onUninstall: (pack: TrackedRulePackRecord) => Promise<void>;
  onToggleMember: (
    pack: TrackedRulePackRecord,
    member: TrackedRulePackMember,
  ) => Promise<boolean>;
  onCopyMember: (member: TrackedRulePackMember) => void;
  onSetMemberTagFilter: (
    pack: TrackedRulePackRecord,
    member: TrackedRulePackMember,
    tags: string[],
  ) => Promise<boolean>;
  /** Saves the scopes; null when a rule would be left with no facet. */
  onSetFacetScopes: (
    pack: TrackedRulePackRecord,
    facetScopes: FacetScopeChange[] | null,
    member?: TrackedRulePackMember,
  ) => Promise<boolean>;
  defaultExpandedPackIds?: string[];
};

/**
 * Facet chips for a scope. A facet that is not shown keeps its state, and is
 * offered only when a saved scope already names it.
 */
function FacetScopeSelect({
  declared,
  saved,
  selected,
  label,
  idPrefix,
  disabled,
  onToggle,
}: {
  declared: readonly Facet[];
  saved: readonly Facet[];
  selected: readonly Facet[];
  label: string;
  idPrefix: string;
  disabled: boolean;
  onToggle: (facet: Facet, selected: boolean) => void;
}) {
  const { values } = useFacets();
  const offered = values([...new Set([...declared, ...saved])], saved);
  const shown = offered.filter((facet) => selected.includes(facet));
  return (
    <div role="group" aria-label={label}>
      <FacetSelect
        values={offered}
        selected={shown}
        disabled={disabled}
        idPrefix={idPrefix}
        className="gap-1"
        onChange={(next) => {
          const toggle = facetToggle(shown, next);
          if (toggle) onToggle(toggle.facet, toggle.selected);
        }}
      />
    </div>
  );
}

/** The facets one rule applies to, editable when it can be narrowed. */
function MemberFacets({
  member,
  editable,
  disabled,
  onChange,
}: {
  member: TrackedRulePackMember;
  editable: boolean;
  disabled: boolean;
  onChange: (facets: Facet[] | null) => void;
}) {
  const t = useTranslate();
  const declared = declaredFacets(member);
  const effective = effectiveFacets(member);
  const narrowed = member.facetScope.length > 0;
  return (
    <div className="space-y-1">
      {editable && (declared.length > 1 || narrowed) ? (
        <FacetScopeSelect
          declared={declared}
          saved={member.facetScope}
          selected={narrowed ? member.facetScope : declared}
          label={t("settings.rulePackFacetScopeRule", {
            name: member.name ?? member.templateId,
          })}
          idPrefix={selectorId(
            "settings-tracked-rule-pack-facet",
            member.templateId,
          )}
          disabled={disabled}
          onToggle={(facet, selected) =>
            onChange(toggledFacetScope(member, facet, selected))
          }
        />
      ) : effective.length > 0 ? (
        <FacetTags
          values={narrowed ? effective : member.appliedFacets}
          emptyLabel={t("settings.notificationScope.global")}
        />
      ) : null}
      {effective.length === 0 ? (
        <p className="text-xs text-[var(--scry-danger-text)]">
          {t("settings.rulePackFacetScopeNowhere")}
        </p>
      ) : null}
    </div>
  );
}

/** Narrows every rule of a pack at once when they declare the same facets. */
function PackFacets({
  pack,
  disabled,
  onChange,
}: {
  pack: TrackedRulePackRecord;
  disabled: boolean;
  onChange: (scopes: FacetScopeChange[] | null) => void;
}) {
  const t = useTranslate();
  const rules = pack.members.filter(
    (member) => !member.removed && !isRuleMissing(member),
  );
  const declared = packWideFacets(rules);
  if (declared.length === 0) return null;
  return (
    <div className="mb-3 flex flex-wrap items-center gap-3">
      <span className="text-sm font-medium">
        {t("settings.rulePackFacetScopeAll")}
      </span>
      <FacetScopeSelect
        declared={declared}
        saved={declared.filter((facet) =>
          rules.some((rule) => rule.facetScope.includes(facet)),
        )}
        selected={packWideSelection(rules)}
        label={t("settings.rulePackFacetScopeRule", { name: pack.name })}
        idPrefix={selectorId(
          "settings-tracked-rule-pack-all-facets",
          pack.packId,
        )}
        disabled={disabled}
        onToggle={(facet, selected) =>
          onChange(toggledPackFacetScopes(rules, facet, selected))
        }
      />
    </div>
  );
}

function ChangeSummary({ preview }: { preview: TrackedRulePackPreview }) {
  const t = useTranslate();
  const groups = [
    ["Added", preview.addedTemplateIds],
    ["Changed", preview.changedTemplateIds],
    ["Removed", preview.removedTemplateIds],
  ] as const;
  return (
    <div className="space-y-2 text-xs text-muted-foreground">
      <p>
        {t("label.version")} {preview.version} {t("uiText.isReadyToApply")}
      </p>
      {groups.map(([label, templateIds]) => (
        <div key={label}>
          <span className="font-medium text-foreground">
            {label} ({templateIds.length})
          </span>
          {templateIds.length > 0 ? (
            <p className="mt-1 break-words">{templateIds.join(", ")}</p>
          ) : null}
        </div>
      ))}
    </div>
  );
}

/** A pack's row, or one of its rules' rows, which sit inside the same table. */
type PackMenuRecord =
  | { kind: "pack"; pack: TrackedRulePackRecord }
  | {
      kind: "member";
      pack: TrackedRulePackRecord;
      member: TrackedRulePackMember;
    };

const packRecordId = (packId: string) => `pack:${packId}`;
const memberRecordId = (packId: string, templateId: string) =>
  `member:${packId}:${templateId}`;
const packMenuRecordId = (record: PackMenuRecord) =>
  record.kind === "pack"
    ? packRecordId(record.pack.packId)
    : memberRecordId(record.pack.packId, record.member.templateId);

/** Whether the rule a pack member stands for is not installed. */
const isRuleMissing = (member: TrackedRulePackMember) =>
  member.enabled === null || member.priority === null || member.name === null;

export function TrackedRulePacksSection({
  packs,
  canManage,
  mutatingPackId,
  mutatingRuleSetId,
  onPreviewUpdate,
  onApplyUpdate,
  onSetAutoUpdate,
  onUninstall,
  onToggleMember,
  onCopyMember,
  onSetMemberTagFilter,
  onSetFacetScopes,
  defaultExpandedPackIds,
}: TrackedRulePacksSectionProps) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const tagFilterPickable =
    canManage &&
    packs.some((pack) =>
      pack.members.some(
        (member) => !member.removed && member.tagFilterSupported,
      ),
    );
  const { definitions: tagDefinitions, loading: tagDefinitionsLoading } =
    useTitleTagDefinitions({ enabled: tagFilterPickable });
  const [preview, setPreview] = React.useState<{
    pack: TrackedRulePackRecord;
    changes: TrackedRulePackPreview;
  } | null>(null);
  const [pendingUninstall, setPendingUninstall] =
    React.useState<TrackedRulePackRecord | null>(null);
  const [expandedPackIds, setExpandedPackIds] = React.useState<Set<string>>(
    () => new Set(defaultExpandedPackIds ?? []),
  );
  const [testingMember, setTestingMember] = React.useState<{
    packId: string;
    templateId: string;
    ruleSetId: string;
  } | null>(null);

  React.useEffect(() => {
    setTestingMember(null);
  }, [packs]);

  const togglePack = (packId: string) =>
    setExpandedPackIds((current) => {
      const next = new Set(current);
      if (next.has(packId)) next.delete(packId);
      else next.add(packId);
      return next;
    });
  const checkPack = (pack: TrackedRulePackRecord) =>
    void onPreviewUpdate(pack).then((changes) => {
      if (changes) setPreview({ pack, changes });
    });
  const isTesting = (packId: string, member: TrackedRulePackMember) =>
    testingMember?.packId === packId &&
    testingMember.templateId === member.templateId;
  const toggleTest = (packId: string, member: TrackedRulePackMember) =>
    setTestingMember(
      isTesting(packId, member)
        ? null
        : {
            packId,
            templateId: member.templateId,
            ruleSetId: member.ruleSetId,
          },
    );

  const itemMenu = useItemMenu();
  const menuRecords = React.useMemo(
    () =>
      packs.flatMap((pack): PackMenuRecord[] => [
        { kind: "pack", pack },
        ...pack.members.map((member): PackMenuRecord => ({
          kind: "member",
          pack,
          member,
        })),
      ]),
    [packs],
  );
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: menuRecords,
    recordId: packMenuRecordId,
    contents: (record) => {
      const { pack } = record;
      const busy = mutatingPackId === pack.packId;
      if (record.kind === "pack") {
        return {
          name: pack.name,
          entries: joinMenuGroups([
            openMenuEntries(t, expandedPackIds.has(pack.packId), () =>
              togglePack(pack.packId),
            ),
            canManage
              ? [
                  {
                    kind: "action",
                    id: "check",
                    label: t("uiText.check"),
                    icon: RefreshCw,
                    disabled: busy,
                    onSelect: () => checkPack(pack),
                  },
                ]
              : [],
            canManage
              ? [
                  {
                    kind: "action",
                    id: "uninstall",
                    label: t("uiAttr.Uninstall"),
                    icon: PackageMinus,
                    tone: "danger",
                    disabled: busy,
                    onSelect: () => setPendingUninstall(pack),
                  },
                ]
              : [],
          ]),
        };
      }
      const { member } = record;
      const memberBusy = busy || mutatingRuleSetId === member.ruleSetId;
      const missingRule = isRuleMissing(member);
      const entries: ItemMenuEntry[] = [
        {
          kind: "action",
          id: "test",
          label: t("settings.proxyTest"),
          disabled:
            member.removed || missingRule || !member.ruleSetId || memberBusy,
          onSelect: () => toggleTest(pack.packId, member),
        },
      ];
      if (canManage && pack.customizable !== false) {
        entries.push({
          kind: "action",
          id: "copy",
          label: t("settings.ruleCopyAsCustom"),
          icon: CopyPlus,
          disabled: missingRule || memberBusy,
          onSelect: () => onCopyMember(member),
        });
      }
      return { name: member.name ?? member.templateId, entries };
    },
  });

  if (packs.length === 0) return null;

  return (
    <section id="settings-tracked-rule-packs" className="space-y-3">
      <div>
        <h3 className="text-base font-semibold">
          {t("uiText.installedRulePacks")}
        </h3>
      </div>
      <div className={`overflow-x-auto ${TABLE_FRAME_CLASS}`}>
        <Table
          layout="fixed"
          className={cn(STACKED_TABLE_CLASS, "sm:min-w-[1080px]")}
          aria-label={t("uiAttr.Installed_rule_packs")}
          {...menuGesture}
        >
          <TableHeader className={STACKED_HEADER_CLASS}>
            <TableRow>
              <TableHead>{t("uiText.pack")}</TableHead>
              <TableHead className="w-40">{t("label.version")}</TableHead>
              <TableHead className="w-20 text-center">
                {t("nav.rules")}
              </TableHead>
              <TableHead className="w-52">{t("uiText.lastUpdated")}</TableHead>
              <TableHead className="w-36 text-center">
                {t("uiText.autoUpdate")}
              </TableHead>
              <TableHead className="w-40 text-right">
                {t("label.actions")}
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody className={STACKED_BODY_CLASS}>
            {packs.map((pack) => {
              const busy = mutatingPackId === pack.packId;
              const customizable = pack.customizable !== false;
              const expanded = expandedPackIds.has(pack.packId);
              const detailId = selectorId(
                "settings-tracked-rule-pack-details",
                pack.packId,
              );
              const autoUpdateId = selectorId(
                "settings-tracked-rule-pack-auto-update",
                pack.packId,
              );
              return (
                <React.Fragment key={pack.packId}>
                  <TableRow
                    data-ui="settings-table-row"
                    {...recordMenuItem(packRecordId(pack.packId))}
                    className={cn(
                      "hover:bg-[var(--scry-rowHover)]",
                      STACKED_ROW_CLASS,
                      RECORD_MENU_CLASS,
                    )}
                  >
                    <TableCell
                      data-label={t("uiText.pack")}
                      className={cn(STACKED_CELL_CLASS, "py-0")}
                    >
                      <button
                        id={selectorId(
                          "settings-tracked-rule-pack-disclosure",
                          pack.packId,
                        )}
                        type="button"
                        className="flex w-full items-center gap-2 text-left sm:py-3"
                        aria-expanded={expanded}
                        aria-controls={detailId}
                        onClick={() => togglePack(pack.packId)}
                      >
                        <ChevronRight
                          className={`h-4 w-4 shrink-0 text-muted-foreground transition-transform ${expanded ? "rotate-90" : ""}`}
                        />
                        <span className="min-w-0">
                          <span className="block truncate font-medium">
                            {pack.name}
                          </span>
                          <span className="block truncate text-xs text-muted-foreground">
                            {pack.packId}
                          </span>
                          {!customizable ? (
                            <span className="block truncate text-xs text-muted-foreground">
                              {t("uiText.managedByThePackAuthor")}
                            </span>
                          ) : null}
                        </span>
                      </button>
                    </TableCell>
                    <TableCell
                      data-label={t("label.version")}
                      className={cn(
                        STACKED_CELL_CLASS,
                        "text-sm text-muted-foreground",
                      )}
                    >
                      <span className="block text-foreground">
                        {pack.version}
                      </span>
                      {pack.availableVersion ? (
                        <Badge tone="info" className="mt-1">
                          {t("label.update")} {pack.availableVersion}{" "}
                          {t("uiText.available")}
                        </Badge>
                      ) : null}
                      {pack.lastError ? (
                        <span className="block text-xs text-[var(--scry-danger-text)]">
                          {t("uiText.updateFailed")}
                        </span>
                      ) : null}
                    </TableCell>
                    <TableCell
                      data-label={t("nav.rules")}
                      className={cn(
                        STACKED_CELL_CLASS,
                        "text-center tabular-nums text-muted-foreground",
                      )}
                    >
                      {pack.members.length}
                    </TableCell>
                    <TableCell
                      data-label={t("uiText.lastUpdated")}
                      className={cn(
                        STACKED_CELL_CLASS,
                        "text-sm text-muted-foreground",
                      )}
                    >
                      {pack.lastUpdated ? (
                        <time dateTime={pack.lastUpdated}>
                          {formatUiDateTime(pack.lastUpdated, dateTimeFormat, {
                            fallback: "—",
                          })}
                        </time>
                      ) : (
                        "—"
                      )}
                    </TableCell>
                    <TableCell
                      data-label={t("uiText.autoUpdate")}
                      className={cn(STACKED_CELL_CLASS, "text-center")}
                    >
                      {canManage ? (
                        <div className="inline-flex items-center">
                          <Checkbox
                            id={autoUpdateId}
                            size="large"
                            checked={pack.autoUpdate}
                            disabled={busy}
                            onCheckedChange={(value) =>
                              void onSetAutoUpdate(pack, value === true)
                            }
                          />
                          <Label htmlFor={autoUpdateId} className="sr-only">
                            {t("uiText.autoUpdate")} {pack.name}
                          </Label>
                        </div>
                      ) : (
                        <span className="text-xs text-muted-foreground">
                          {pack.autoUpdate ? "On" : "Off"}
                        </span>
                      )}
                    </TableCell>
                    <TableCell
                      data-label={t("label.actions")}
                      className={cn(STACKED_CELL_CLASS, "text-right")}
                    >
                      {canManage ? (
                        <div className="flex gap-2 sm:justify-end">
                          <TextActionButton
                            id={selectorId(
                              "settings-tracked-rule-pack-update",
                              pack.packId,
                            )}
                            tone="accent"
                            disabled={busy}
                            onClick={() => checkPack(pack)}
                            leadingIcon={<RefreshCw className="h-4 w-4" />}
                          >
                            {t("uiText.check")}
                          </TextActionButton>
                          <IconButton
                            id={selectorId(
                              "settings-tracked-rule-pack-uninstall",
                              pack.packId,
                            )}
                            label={`Uninstall ${pack.name}`}
                            tone="delete"
                            disabled={busy}
                            onClick={() => setPendingUninstall(pack)}
                          >
                            <PackageMinus className="h-4 w-4" />
                          </IconButton>
                        </div>
                      ) : null}
                    </TableCell>
                  </TableRow>
                  {expanded ? (
                    <TableRow
                      id={detailId}
                      data-ui="settings-table-row"
                      className={STACKED_ROW_CLASS}
                    >
                      <TableCell
                        colSpan={6}
                        className={cn(
                          STACKED_SPAN_CELL_CLASS,
                          "p-4 max-sm:p-2",
                        )}
                      >
                        {pack.lastError ? (
                          <p className="mb-3 text-xs text-[var(--scry-danger-text)]">
                            {pack.lastError}
                          </p>
                        ) : null}
                        {canManage ? (
                          <PackFacets
                            pack={pack}
                            disabled={busy}
                            onChange={(scopes) =>
                              void onSetFacetScopes(pack, scopes)
                            }
                          />
                        ) : null}
                        <Table
                          layout="fixed"
                          density="dense"
                          aria-label={`${pack.name} rules`}
                          className={STACKED_TABLE_CLASS}
                          wrapperClassName={TABLE_FRAME_CLASS}
                        >
                          <TableHeader className={STACKED_HEADER_CLASS}>
                            <TableRow>
                              <TableHead className="w-[28%]">
                                {t("settings.lifecyclePreviewRuleSelect")}
                              </TableHead>
                              <TableHead>
                                {t("settings.ruleDescription")}
                              </TableHead>
                              <TableHead className="w-64">
                                {t("system.facetLabel")}
                              </TableHead>
                              <TableHead className="w-44">
                                {t("settings.rulePackTagFilter")}
                              </TableHead>
                              <TableHead className="w-20 text-center">
                                {t("label.enabled")}
                              </TableHead>
                              <TableHead className="w-32 text-right">
                                {t("label.actions")}
                              </TableHead>
                            </TableRow>
                          </TableHeader>
                          <TableBody className={STACKED_BODY_CLASS}>
                            {pack.members.map((member) => {
                              const memberBusy =
                                busy || mutatingRuleSetId === member.ruleSetId;
                              const missingRule = isRuleMissing(member);
                              const testing = isTesting(pack.packId, member);
                              return (
                                <React.Fragment key={member.templateId}>
                                  <TableRow
                                    data-ui="settings-table-row"
                                    {...recordMenuItem(
                                      memberRecordId(
                                        pack.packId,
                                        member.templateId,
                                      ),
                                    )}
                                    className={cn(
                                      STACKED_ROW_CLASS,
                                      RECORD_MENU_CLASS,
                                    )}
                                  >
                                    <TableCell
                                      data-label={t(
                                        "settings.lifecyclePreviewRuleSelect",
                                      )}
                                      className={cn(
                                        STACKED_CELL_CLASS,
                                        "font-medium",
                                      )}
                                    >
                                      {member.name ?? member.templateId}
                                      {member.removed ? (
                                        <Badge tone="neutral" className="ml-2">
                                          {t("uiText.removedUpstream")}
                                        </Badge>
                                      ) : null}
                                    </TableCell>
                                    <TableCell
                                      data-label={t("settings.ruleDescription")}
                                      className={cn(
                                        STACKED_CELL_CLASS,
                                        "text-muted-foreground",
                                      )}
                                    >
                                      {member.description || "—"}
                                    </TableCell>
                                    <TableCell
                                      data-label={t("system.facetLabel")}
                                      className={STACKED_CELL_CLASS}
                                    >
                                      <MemberFacets
                                        member={member}
                                        editable={
                                          canManage &&
                                          !member.removed &&
                                          !missingRule
                                        }
                                        disabled={memberBusy}
                                        onChange={(facets) =>
                                          void onSetFacetScopes(
                                            pack,
                                            facets && [
                                              {
                                                templateId: member.templateId,
                                                facets,
                                              },
                                            ],
                                            member,
                                          )
                                        }
                                      />
                                    </TableCell>
                                    <TableCell
                                      data-label={t(
                                        "settings.rulePackTagFilter",
                                      )}
                                      className={STACKED_CELL_CLASS}
                                    >
                                      {member.tagFilterSupported &&
                                      !member.removed &&
                                      !missingRule ? (
                                        <TitleTagsPicker
                                          idPrefix={selectorId(
                                            "settings-tracked-rule-pack-tag-filter",
                                            member.templateId,
                                          )}
                                          layout="compact"
                                          value={member.managedTagFilter}
                                          definitions={tagDefinitions}
                                          loading={tagDefinitionsLoading}
                                          disabled={!canManage || memberBusy}
                                          emptyValueText={t(
                                            "settings.rulePackTagFilterAll",
                                          )}
                                          onChange={(tags) =>
                                            void onSetMemberTagFilter(
                                              pack,
                                              member,
                                              tags,
                                            )
                                          }
                                        />
                                      ) : (
                                        <span className="text-muted-foreground">
                                          —
                                        </span>
                                      )}
                                    </TableCell>
                                    <TableCell
                                      data-label={t("label.enabled")}
                                      className={cn(
                                        STACKED_CELL_CLASS,
                                        "text-center",
                                      )}
                                    >
                                      <Checkbox
                                        aria-label={`Enabled: ${member.name ?? member.templateId}`}
                                        checked={member.enabled ?? false}
                                        disabled={
                                          !canManage ||
                                          member.removed ||
                                          missingRule ||
                                          memberBusy
                                        }
                                        onCheckedChange={() =>
                                          void onToggleMember(pack, member)
                                        }
                                      />
                                    </TableCell>
                                    <TableCell
                                      data-label={t("label.actions")}
                                      className={cn(
                                        STACKED_CELL_CLASS,
                                        "text-right",
                                      )}
                                    >
                                      <div className="flex gap-1 sm:justify-end">
                                        <Button
                                          id={selectorId(
                                            "settings-tracked-rule-pack-test",
                                            member.templateId,
                                          )}
                                          type="button"
                                          variant="secondary"
                                          size="sm"
                                          disabled={
                                            member.removed ||
                                            missingRule ||
                                            !member.ruleSetId ||
                                            memberBusy
                                          }
                                          onClick={() =>
                                            toggleTest(pack.packId, member)
                                          }
                                        >
                                          {t("settings.proxyTest")}
                                        </Button>
                                        {canManage && customizable ? (
                                          <IconButton
                                            id={selectorId(
                                              "settings-tracked-rule-pack-copy",
                                              member.templateId,
                                            )}
                                            label={`Copy ${member.name ?? member.templateId} as custom`}
                                            tone="neutral"
                                            disabled={missingRule || memberBusy}
                                            onClick={() => onCopyMember(member)}
                                          >
                                            <CopyPlus className="h-4 w-4" />
                                          </IconButton>
                                        ) : null}
                                      </div>
                                    </TableCell>
                                  </TableRow>
                                  {testing ? (
                                    <TableRow
                                      data-ui="settings-table-row"
                                      className={STACKED_ROW_CLASS}
                                    >
                                      <TableCell
                                        colSpan={6}
                                        className={cn(
                                          STACKED_SPAN_CELL_CLASS,
                                          "bg-muted/20 p-3",
                                        )}
                                      >
                                        <RuleSetTestPanel
                                          key={member.ruleSetId}
                                          draft={null}
                                          editRuleSetId={null}
                                          copySourceRuleSetId={null}
                                          testRuleSetId={member.ruleSetId}
                                          open
                                          onOpenChange={(nextOpen) => {
                                            if (!nextOpen)
                                              setTestingMember(null);
                                          }}
                                        />
                                      </TableCell>
                                    </TableRow>
                                  ) : null}
                                </React.Fragment>
                              );
                            })}
                          </TableBody>
                        </Table>
                      </TableCell>
                    </TableRow>
                  ) : null}
                </React.Fragment>
              );
            })}
          </TableBody>
        </Table>
      </div>
      <ConfirmDialog
        open={canManage && preview !== null}
        title={t("uiAttr.Apply_rule_pack_update")}
        description={
          preview
            ? `Review changes for ${preview.pack.name} before applying.`
            : ""
        }
        confirmLabel={t("uiAttr.Apply_update")}
        cancelLabel={t("uiAttr.Cancel")}
        confirmButtonVariant="primary"
        isBusy={preview !== null && mutatingPackId === preview.pack.packId}
        onCancel={() => setPreview(null)}
        onConfirm={async () => {
          if (!preview) return;
          await onApplyUpdate(preview.pack, preview.changes);
          setPreview(null);
        }}
      >
        {preview ? <ChangeSummary preview={preview.changes} /> : null}
      </ConfirmDialog>
      <ConfirmDialog
        open={canManage && pendingUninstall !== null}
        title={t("uiAttr.Uninstall_rule_pack")}
        description={
          pendingUninstall
            ? `Remove ${pendingUninstall.name} and its tracked rules? Custom copies remain.`
            : ""
        }
        confirmLabel={t("uiAttr.Uninstall")}
        cancelLabel={t("uiAttr.Cancel")}
        isBusy={
          pendingUninstall !== null &&
          mutatingPackId === pendingUninstall.packId
        }
        onCancel={() => setPendingUninstall(null)}
        onConfirm={async () => {
          if (!pendingUninstall) return;
          await onUninstall(pendingUninstall);
          setPendingUninstall(null);
        }}
      />
      {itemMenu.element}
    </section>
  );
}
