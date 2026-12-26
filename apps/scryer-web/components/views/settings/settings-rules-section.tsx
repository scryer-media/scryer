import {
  formatRegoValidationError,
  regoDiagnostics,
} from "@/lib/utils/rego-diagnostics";
import { Panel } from "@/components/common/panel";
import * as React from "react";
import {
  BookOpen,
  ChevronDown,
  Edit,
  Library,
  Plus,
  Power,
  Trash2,
  CopyPlus,
} from "lucide-react";
import { AddNewButton } from "@/components/common/add-new-button";
import { FacetSelect, FacetTags } from "@/components/common/facet-select";
import { InfoHelp } from "@/components/common/info-help";
import {
  GutterPanel,
  GutterPanelButton,
} from "@/components/common/gutter-panel";
import {
  RULE_REFERENCE_BODY_CLASS,
  RuleSidePanelHeader,
  useRuleSidePanels,
} from "@/components/views/settings/rule-side-panels";
import { RegoAiPromptDialog } from "@/components/common/rego-ai-prompt-dialog";
import { LOWERCASE_FACET_IDS } from "@/lib/facets/selection";
import {
  RULE_TEMPLATES,
  RULE_TEMPLATE_CATEGORIES,
  type RuleTemplate,
} from "@/lib/constants/rule-templates";
import { CommunityRulePacksSection } from "@/components/views/settings/community-rule-packs-section";
import { ScoringRulesTabs } from "@/components/views/settings/scoring-rules-tabs";
import { RuleTablePager } from "@/components/views/settings/rule-table-pager";
import { SortableHead } from "@/components/views/lists/sortable-head";
import {
  nextRuleTableSort,
  ruleTablePage,
  sortScoringRules,
  type RuleTableSort,
  type ScoringRuleSortKey,
} from "@/lib/utils/rule-table";
import type { ScoringRulesSection } from "@/components/root/types";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import { IconButton } from "@/components/ui/icon-button";
import { TextActionButton } from "@/components/ui/text-action-button";
import { cn } from "@/lib/utils";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { LazyRegoEditor } from "@/components/common/lazy-rego-editor";
import { EditorValidationStatus } from "@/components/common/editor-validation-status";
import { RenderBooleanIcon } from "@/components/common/boolean-icon";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { useExternalRuleImport } from "@/lib/hooks/use-external-rule-import";
import type { ArrCustomFormatDraft } from "@/components/views/settings/arr-custom-format-import-dialog";
import type {
  RuleSetRecord,
  RuleSetDraft,
  RuleValidationResult,
} from "@/lib/types/rule-sets";
import ruleInputContract from "@/lib/contracts/rule-input-contract.json";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  isUserOwnedRuleSet,
  SCORING_STARTER_SOURCE,
} from "@/lib/utils/rule-sets";
import type { RuleBuilderOptions } from "@/components/views/settings/rule-builder";
import type { RuleBuilderSchema } from "@/lib/utils/rule-builder";
import type { RuleBuilderSchemaStatus } from "@/lib/hooks/use-rule-builder-schema";
import { RuleEditorSurface } from "@/components/views/settings/rule-editor-surface";
import type { RuleBuilderModel } from "@/lib/utils/rule-builder";
import type { RuleEditorMode } from "@/lib/utils/rule-builder-mode";
import { ruleDisabledReasonMessage } from "@/lib/utils/rule-disabled-reason";
import { trashLocalePacks } from "@/lib/utils/trash-packs";
import { productLogoUrl } from "@/components/setup/import/import-instance-pill";

type SettingsRulesSectionProps = {
  canManageTrackedPacks: boolean;
  isEditorOpen: boolean;
  editorMode: "create" | "edit" | "copy";
  editingRuleSetId: string | null;
  ruleSetDraft: RuleSetDraft;
  setRuleSetDraft: React.Dispatch<React.SetStateAction<RuleSetDraft>>;
  /// Which source editor the form shows. Simple is only offered while the
  /// draft is still the builder's.
  builderMode: RuleEditorMode;
  setBuilderMode: (mode: "simple" | "view") => void;
  /// A hand edit of the source; the container decides whether it detaches
  /// the rule from the builder.
  editRegoSource: (source: string) => void;
  setBuilderModel: (model: RuleBuilderModel) => void;
  /// Set once a hand edit in this editor session detached the rule.
  editAsRego: () => void;
  builderOptions: RuleBuilderOptions;
  /// Null until the served outputs are read, and after a failed read.
  builderSchema: RuleBuilderSchema | null;
  builderStatus: RuleBuilderSchemaStatus;
  submitRuleSet: (
    event: React.FormEvent<HTMLFormElement>,
  ) => Promise<void> | void;
  mutatingRuleSetId: string | null;
  resetRuleSetDraft: () => void;
  startCreateRuleSet: () => void;
  ruleSetRecords: RuleSetRecord[];
  copyRuleSet: (record: RuleSetRecord) => void;
  editRuleSet: (record: RuleSetRecord) => void;
  toggleRuleSetEnabled: (record: RuleSetRecord) => Promise<void> | void;
  deleteRuleSet: (record: RuleSetRecord) => Promise<void> | void;
  validating: boolean;
  validationResult: RuleValidationResult | null;
  applyTemplate: (template: {
    title: string;
    description: string;
    regoSource: string;
    appliedFacets?: string[];
  }) => void;
  importCustomFormats: (draft: ArrCustomFormatDraft) => void;
  /** Reloads the rule list, after a connected import saved rules. */
  refreshRuleSets: () => Promise<void> | void;
  translationDiagnostics: string[];
  focusEditor: boolean;
  onEditorFocused: () => void;
  testScoring?: (options: {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }) => React.ReactNode;
  trackedRulePacks?: React.ReactNode;
  /** Packs already installed, which the Community pane leaves out of the
   * packs on offer. */
  installedRulePackIds: readonly string[];
  installTrackedRulePack: (
    packId: string,
    templateIds: string[],
  ) => Promise<void> | void;
  installingRulePackId: string | null;
  /** Which pane of the Scoring Rules page is open. */
  section?: ScoringRulesSection;
};

const ArrCustomFormatImportDialog = React.lazy(
  () => import("@/components/views/settings/arr-custom-format-import-dialog"),
);

type RefField = { field: string; type: string; descKey: string };

type RefSectionDef = { titleKey: string; path: string; fields: RefField[] };
const REF_SECTIONS = ruleInputContract.sections as RefSectionDef[];
function RefFieldTable({ section }: { section: RefSectionDef }) {
  const t = useTranslate();
  return (
    <div>
      <h4 className="mb-1 font-semibold">
        <code data-code-font className="rounded bg-muted px-1.5 py-0.5 text-xs">
          {section.path}
        </code>{" "}
        <span className="text-muted-foreground font-normal">
          {t(section.titleKey)}
        </span>
      </h4>
      <div className="overflow-x-auto">
        <Table stacked>
          <TableHeader>
            <TableRow>
              <TableHead className="w-[220px]">
                {t("settings.refColField")}
              </TableHead>
              <TableHead className="w-[100px]">
                {t("settings.refColType")}
              </TableHead>
              <TableHead>{t("settings.refColDescription")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {section.fields.map((f) => (
              <TableRow key={f.field} data-ui="settings-table-row">
                <TableCell>
                  <code data-code-font className="text-xs">
                    {section.path}.{f.field}
                  </code>
                </TableCell>
                <TableCell data-label={t("settings.refColType")}>
                  <code
                    data-code-font
                    className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                  >
                    {f.type}
                  </code>
                </TableCell>
                <TableCell
                  data-label={t("settings.refColDescription")}
                  className="text-muted-foreground"
                >
                  {t(f.descKey)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
    </div>
  );
}

const RULE_OUTPUT_EXAMPLE = `package scryer.rules.user.<rule_id>
import rego.v1

# Return a map of score codes to point deltas.
# Positive values boost the release, negative values penalize it.
# scryer.block_score() contributes -10000; other rules can offset it.
# Mandatory profile requirements still apply.

score_entry["dual_audio_bonus"] := 500 if {
    input.release.is_dual_audio
}

score_entry["too_old"] := scryer.block_score() if {
    input.release.age_days > 365
}

score_entry["too_few_chapters"] := scryer.block_score() if {
    input.file != null
    input.file.num_chapters < 2
}

score_entry["japanese_audio_bonus"] := 300 if {
    input.file != null
    some lang in input.file.audio_languages
    scryer.lang_matches(lang, "ja")
}`;

const ignoreRulesReferenceCodeChange = (_value: string) => undefined;

const SCORING_LIBRARY_PANEL_ID = "settings-rules-library-panel";
const SCORING_REFERENCE_PANEL_ID = "settings-rules-reference-panel";
type ScoringSidePanel = "library" | "reference";

function RulesContextReference() {
  const t = useTranslate();

  return (
    <div>
      <RuleSidePanelHeader
        icon={<BookOpen className="h-4 w-4" />}
        title={t("settings.refTitle")}
      />
      <div className={RULE_REFERENCE_BODY_CLASS}>
        <p className="text-xs text-muted-foreground">
          {t("settings.refSubtitle")}
        </p>
        <p className="text-muted-foreground">{t("settings.refIntro")}</p>

        <div>
          <h4 className="mb-2 font-semibold">
            {t("settings.refSectionSandbox")}
          </h4>
          <p className="mb-2 text-muted-foreground">
            {t("settings.refSandboxIntro")}
          </p>
          <ul className="list-disc space-y-1.5 pl-5 text-muted-foreground">
            <li>{t("settings.refSandboxNoIO")}</li>
            <li>{t("settings.refSandboxPkgIsolation")}</li>
            <li>{t("settings.refSandboxReadOnly")}</li>
            <li>{t("settings.refSandboxOutputRestricted")}</li>
            <li>{t("settings.refSandboxIntegerOnly")}</li>
            <li>{t("settings.refSandboxValidation")}</li>
            <li>{t("settings.refSandboxErrorIsolation")}</li>
          </ul>
        </div>

        {REF_SECTIONS.map((section) => (
          <RefFieldTable key={section.path} section={section} />
        ))}

        <div>
          <h4 className="mb-1 font-semibold">
            {t("settings.refSectionBuiltins")}
          </h4>
          <p className="mb-2 text-muted-foreground">
            {t("settings.refBuiltinsIntro")}
          </p>
          <div className="overflow-x-auto">
            <Table stacked>
              <TableHeader>
                <TableRow>
                  <TableHead className="w-[280px]">
                    {t("settings.refColFunction")}
                  </TableHead>
                  <TableHead className="w-[100px]">
                    {t("settings.refColReturns")}
                  </TableHead>
                  <TableHead>{t("settings.refColDescription")}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow data-ui="settings-table-row">
                  <TableCell>
                    <code data-code-font className="text-xs">
                      scryer.block_score()
                    </code>
                  </TableCell>
                  <TableCell data-label={t("settings.refColReturns")}>
                    <code
                      data-code-font
                      className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                    >
                      number
                    </code>
                  </TableCell>
                  <TableCell
                    data-label={t("settings.refColDescription")}
                    className="text-muted-foreground"
                  >
                    {t("settings.refFnBlockScore")}
                  </TableCell>
                </TableRow>
                <TableRow data-ui="settings-table-row">
                  <TableCell>
                    <code data-code-font className="text-xs">
                      scryer.size_gib(bytes)
                    </code>
                  </TableCell>
                  <TableCell data-label={t("settings.refColReturns")}>
                    <code
                      data-code-font
                      className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                    >
                      float
                    </code>
                  </TableCell>
                  <TableCell
                    data-label={t("settings.refColDescription")}
                    className="text-muted-foreground"
                  >
                    {t("settings.refFnSizeGib")}
                  </TableCell>
                </TableRow>
                <TableRow data-ui="settings-table-row">
                  <TableCell>
                    <code data-code-font className="text-xs">
                      scryer.lang_matches(code, pattern)
                    </code>
                  </TableCell>
                  <TableCell data-label={t("settings.refColReturns")}>
                    <code
                      data-code-font
                      className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                    >
                      bool
                    </code>
                  </TableCell>
                  <TableCell
                    data-label={t("settings.refColDescription")}
                    className="text-muted-foreground"
                  >
                    {t("settings.refFnLangMatches")}
                  </TableCell>
                </TableRow>
                <TableRow data-ui="settings-table-row">
                  <TableCell>
                    <code data-code-font className="text-xs">
                      scryer.normalize_source(raw)
                    </code>
                  </TableCell>
                  <TableCell data-label={t("settings.refColReturns")}>
                    <code
                      data-code-font
                      className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                    >
                      string
                    </code>
                  </TableCell>
                  <TableCell
                    data-label={t("settings.refColDescription")}
                    className="text-muted-foreground"
                  >
                    {t("settings.refFnNormalizeSource")}
                  </TableCell>
                </TableRow>
                <TableRow data-ui="settings-table-row">
                  <TableCell>
                    <code data-code-font className="text-xs">
                      scryer.normalize_codec(raw)
                    </code>
                  </TableCell>
                  <TableCell data-label={t("settings.refColReturns")}>
                    <code
                      data-code-font
                      className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                    >
                      string
                    </code>
                  </TableCell>
                  <TableCell
                    data-label={t("settings.refColDescription")}
                    className="text-muted-foreground"
                  >
                    {t("settings.refFnNormalizeCodec")}
                  </TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </div>
        </div>

        <div>
          <h4 className="mb-1 font-semibold">
            {t("settings.refSectionOutput")}
          </h4>
          <p className="mb-2 text-muted-foreground">
            {t("settings.refOutputIntro")}
          </p>
          <LazyRegoEditor
            ruleFamily="release"
            id="settings-rules-output-format-example"
            value={RULE_OUTPUT_EXAMPLE}
            onChange={ignoreRulesReferenceCodeChange}
            readOnly
            minLines={25}
            maxLines={25}
          />
        </div>
      </div>
    </div>
  );
}

/**
 * Parse a managed-rule key like "convenience:required-audio:anime"
 * into a human-readable label like "Required Audio · Anime".
 */
function managedRuleLabel(key: string): string {
  const parts = key.split(":");
  // Skip the first segment ("convenience") — it's the namespace, not useful to show.
  const labelParts = parts.slice(1).map((segment) =>
    segment
      .split("-")
      .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
      .join(" "),
  );
  return labelParts.join(" \u00B7 ");
}

function ManagedBadge({ managedKey }: { managedKey: string }) {
  return (
    <Badge
      tone="info"
      className="ml-2 rounded-full text-[10px] max-sm:text-[11px]"
    >
      {managedRuleLabel(managedKey)}
    </Badge>
  );
}

function wrapLocalePackTooltipText(text: string): React.ReactNode {
  const maximumLineLength = 24;
  if (text.length <= maximumLineLength) return text;

  const breakIndex = text.lastIndexOf(" ", maximumLineLength);
  if (breakIndex <= 0) return text;

  return (
    <>
      {text.slice(0, breakIndex)}
      <br />
      {wrapLocalePackTooltipText(text.slice(breakIndex + 1))}
    </>
  );
}

function trashLocalePackTooltip(
  description: string,
  t: ReturnType<typeof useTranslate>,
) {
  const prefix = "Managed TRaSH Guides score-only locale pack for ";
  if (!description.startsWith(prefix)) {
    return wrapLocalePackTooltipText(description);
  }

  return (
    <>
      {t("uiText.managedTRaSHGuides")}
      <br />
      {t("uiText.scoreOnlyLocalePackFor")}
      <br />
      {wrapLocalePackTooltipText(description.slice(prefix.length))}
    </>
  );
}

function TrashLocalePacksCard({
  ruleSetRecords,
  mutatingRuleSetId,
  toggleRuleSetEnabled,
}: {
  ruleSetRecords: RuleSetRecord[];
  mutatingRuleSetId: string | null;
  toggleRuleSetEnabled: (record: RuleSetRecord) => Promise<void> | void;
}) {
  const t = useTranslate();
  const packs = trashLocalePacks(ruleSetRecords);
  if (packs.length === 0) return null;
  const enabledCount = packs.filter((record) => record.enabled).length;

  return (
    <Collapsible id="settings-trash-packs" defaultOpen={false}>
      <Card>
        <CardHeader className="flex items-center gap-3">
          <CollapsibleTrigger
            type="button"
            className="group flex min-w-0 flex-1 items-center gap-2 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2"
          >
            <div className="min-w-0 flex-1">
              <CardTitle className="text-base">
                {t("settings.trashPacksTitle")}
              </CardTitle>
            </div>
            <ChevronDown
              aria-hidden="true"
              className="h-4 w-4 shrink-0 text-muted-foreground transition-transform group-data-[state=open]:rotate-180"
            />
          </CollapsibleTrigger>
          <InfoHelp
            text={t("settings.trashPacksHelp")}
            ariaLabel={t("settings.trashPacksTitle")}
          />
          <Badge tone="neutral">
            {enabledCount}/{packs.length} {t("label.enabled")}
          </Badge>
        </CardHeader>
        <CollapsibleContent>
          <CardContent className="grid grid-cols-1 gap-2 md:grid-cols-2">
            {packs.map((record) => (
              <div
                key={record.id}
                id={selectorId(
                  "settings-trash-pack-row",
                  record.managedKey ?? record.id,
                )}
                className="flex items-start gap-3 rounded-md border border-border p-3"
              >
                <Checkbox
                  id={selectorId(
                    "settings-trash-pack-toggle",
                    record.managedKey ?? record.id,
                  )}
                  checked={record.enabled}
                  onCheckedChange={() => void toggleRuleSetEnabled(record)}
                  disabled={mutatingRuleSetId === record.id}
                  aria-label={`${t("label.enabled")}: ${record.name}`}
                />
                <div className="flex min-w-0 items-center gap-1.5">
                  <Label
                    htmlFor={selectorId(
                      "settings-trash-pack-toggle",
                      record.managedKey ?? record.id,
                    )}
                    className="min-w-0 cursor-pointer font-medium"
                  >
                    {record.name}
                  </Label>
                  <InfoHelp
                    text={trashLocalePackTooltip(record.description, t)}
                    ariaLabel={record.name}
                  />
                </div>
              </div>
            ))}
          </CardContent>
        </CollapsibleContent>
      </Card>
    </Collapsible>
  );
}

function RuleLibrary({
  onApply,
}: {
  onApply: (template: RuleTemplate) => void;
}) {
  const t = useTranslate();
  const [categoryFilter, setCategoryFilter] = React.useState<string>("All");

  const filtered =
    categoryFilter === "All"
      ? RULE_TEMPLATES
      : RULE_TEMPLATES.filter((tpl) => tpl.category === categoryFilter);

  return (
    <div>
      <RuleSidePanelHeader
        icon={<Library className="h-4 w-4" />}
        title={t("settings.ruleLibrary")}
      />
      <div id="settings-rules-library" className="@container p-3">
        <p className="mb-3 text-xs text-muted-foreground">
          {t("settings.ruleLibraryDescription")}
        </p>
        <div className="mb-3 flex flex-wrap gap-1">
          {[t("settings.ruleLibraryAll"), ...RULE_TEMPLATE_CATEGORIES].map(
            (cat) => {
              const isAll = cat === t("settings.ruleLibraryAll");
              const active = isAll
                ? categoryFilter === "All"
                : categoryFilter === cat;
              return (
                <button
                  id={selectorId(
                    "settings-rules-library-category",
                    isAll ? "all" : cat,
                  )}
                  key={t(`rules.category.${cat}`)}
                  type="button"
                  className={cn(
                    "rounded-full px-3 py-1 text-xs font-medium transition-colors",
                    active
                      ? "bg-primary text-primary-foreground"
                      : "bg-muted text-muted-foreground hover:bg-muted/80",
                  )}
                  onClick={() => setCategoryFilter(isAll ? "All" : cat)}
                >
                  {t(`rules.category.${cat}`)}
                </button>
              );
            },
          )}
        </div>
        <TemplateGrid templates={filtered} onApply={onApply} />
      </div>
    </div>
  );
}

function TemplateGrid({
  templates,
  onApply,
}: {
  templates: RuleTemplate[];
  onApply: (template: RuleTemplate) => void;
}) {
  const t = useTranslate();
  return (
    <div className="grid grid-cols-1 gap-2 @[420px]:grid-cols-2 @[640px]:grid-cols-3">
      {templates.map((tpl) => (
        <button
          id={selectorId("settings-rules-library-template", tpl.id)}
          key={tpl.id}
          type="button"
          className="group rounded-lg border border-border bg-card/50 p-3 text-left transition-colors hover:border-primary/40 hover:bg-card"
          onClick={() => onApply(tpl)}
        >
          <p className="text-sm font-medium text-foreground group-hover:text-primary">
            {t(`rules.template.${tpl.id}.title`)}
          </p>
          <p className="mt-1 text-xs text-muted-foreground line-clamp-2">
            {t(`rules.template.${tpl.id}.description`)}
          </p>
          <div className="mt-2 flex items-center gap-2">
            <Badge tone="neutral" className="text-[10px] max-sm:text-[11px]">
              {t(`rules.category.${tpl.category}`)}
            </Badge>
            {tpl.appliedFacets
              ?.filter((f) => f.toLowerCase() !== tpl.category.toLowerCase())
              .map((f) => (
                <Badge
                  key={f}
                  tone="info"
                  className="text-[10px] max-sm:text-[11px]"
                >
                  {f}
                </Badge>
              ))}
          </div>
        </button>
      ))}
    </div>
  );
}

const ruleSetId = (record: RuleSetRecord) => record.id;

export function SettingsRulesSection({
  canManageTrackedPacks,
  isEditorOpen,
  editorMode,
  editingRuleSetId,
  ruleSetDraft,
  setRuleSetDraft,
  builderMode,
  setBuilderMode,
  editRegoSource,
  setBuilderModel,
  editAsRego,
  builderOptions,
  builderSchema,
  builderStatus,
  submitRuleSet,
  mutatingRuleSetId,
  resetRuleSetDraft,
  startCreateRuleSet,
  ruleSetRecords,
  copyRuleSet,
  editRuleSet,
  toggleRuleSetEnabled,
  deleteRuleSet,
  validating,
  validationResult,
  applyTemplate,
  importCustomFormats,
  refreshRuleSets,
  translationDiagnostics,
  focusEditor,
  onEditorFocused,
  testScoring,
  trackedRulePacks,
  installedRulePackIds,
  installTrackedRulePack,
  installingRulePackId,
  section = "rules",
}: SettingsRulesSectionProps) {
  const t = useTranslate();
  const {
    rootRef: sidePanelRootRef,
    columnRef: sidePanelColumnRef,
    buttonProps: sidePanelButtonProps,
    panelProps: sidePanelProps,
    close: closeSidePanel,
  } = useRuleSidePanels<ScoringSidePanel>();
  const editingRuleSet = ruleSetRecords.find(
    (record) => record.id === editingRuleSetId,
  );
  const editingDisabledReason = editingRuleSet
    ? ruleDisabledReasonMessage(editingRuleSet, t)
    : null;
  const [isArrImportOpen, setIsArrImportOpen] = React.useState(false);
  // Held here rather than in the lazy dialog, so a connected import keeps its
  // run and refreshes the rule list even after the dialog closes.
  const arrConnectImport = useExternalRuleImport({
    onTerminal: () => void refreshRuleSets(),
  });
  const [isTestScoringOpen, setIsTestScoringOpen] = React.useState(false);
  // The rule list arrives whole; sorting and paging stay in the page.
  const [ruleSort, setRuleSort] = React.useState<
    RuleTableSort<ScoringRuleSortKey>
  >({ key: "name", descending: false });
  const [rulePageIndex, setRulePageIndex] = React.useState(0);
  const userRules = React.useMemo(
    () => sortScoringRules(ruleSetRecords.filter(isUserOwnedRuleSet), ruleSort),
    [ruleSetRecords, ruleSort],
  );
  const rulePage = ruleTablePage(userRules, rulePageIndex);
  const validationDiagnostics = React.useMemo(
    () => regoDiagnostics(ruleSetDraft.regoSource, validationResult, t),
    [ruleSetDraft.regoSource, validationResult, t],
  );
  const validationStatus = (
    <EditorValidationStatus
      checking={validating}
      result={validationResult}
      formatError={(error) =>
        formatRegoValidationError(error, ruleSetDraft.regoSource)
      }
    />
  );

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: rulePage.rows,
    recordId: ruleSetId,
    contents: (record) => {
      const mutating = mutatingRuleSetId === record.id;
      const actions: ItemMenuEntry[] = [
        {
          kind: "action",
          id: "toggle",
          label: t(record.enabled ? "label.disable" : "label.enable"),
          icon: Power,
          disabled:
            mutating || (!record.enabled && Boolean(record.disabledReason)),
          onSelect: () => void toggleRuleSetEnabled(record),
        },
      ];
      const remove: ItemMenuEntry[] = [];
      if (record.isManaged) {
        actions.push({
          kind: "action",
          id: "copy",
          label: t("settings.ruleCopyAsCustom"),
          icon: CopyPlus,
          onSelect: () => copyRuleSet(record),
        });
      } else if (isUserOwnedRuleSet(record)) {
        actions.push({
          kind: "action",
          id: "edit",
          label: t("label.edit"),
          icon: Edit,
          onSelect: () => editRuleSet(record),
        });
        remove.push({
          kind: "action",
          id: "delete",
          label: t("label.delete"),
          icon: Trash2,
          tone: "danger",
          disabled: mutating,
          onSelect: () => void deleteRuleSet(record),
        });
      }
      return { name: record.name, entries: joinMenuGroups([actions, remove]) };
    },
  });

  return (
    <div
      ref={sidePanelRootRef}
      id="settings-rules-section"
      className="space-y-4 text-sm"
    >
      <div
        ref={sidePanelColumnRef}
        id="settings-rules-content"
        className="mx-auto w-full max-w-[1280px] space-y-4"
      >
        {/* The library and reference only help write rules, so their buttons
          sit on the tab strip only while the rule list is open. */}
        <ScoringRulesTabs
          activeSection={section}
          actions={
            section === "rules" ? (
              <>
                <GutterPanelButton
                  panelId={SCORING_LIBRARY_PANEL_ID}
                  label={t("settings.ruleLibrary")}
                  icon={<Library className="h-4 w-4" />}
                  {...sidePanelButtonProps("library")}
                />
                <GutterPanelButton
                  panelId={SCORING_REFERENCE_PANEL_ID}
                  label={t("settings.refTitle")}
                  icon={<BookOpen className="h-4 w-4" />}
                  {...sidePanelButtonProps("reference")}
                />
              </>
            ) : null
          }
        />
        {section === "community" ? (
          <>
            {trackedRulePacks}
            <CommunityRulePacksSection
              installedPackIds={installedRulePackIds}
              canManage={canManageTrackedPacks}
              installingPackId={installingRulePackId}
              onInstall={installTrackedRulePack}
            />
          </>
        ) : (
          <>
            <Panel
              title={t("settings.rules")}
              actions={
                <>
                  <div className="flex items-center gap-2">
                    <RegoAiPromptDialog
                      id="settings-rules-ai-prompt"
                      ruleKind="scoring"
                      inputContract={ruleInputContract}
                      outputContract={
                        'One or more score_entry["stable_id"] := 100 if { ... }'
                      }
                    />
                    <TextActionButton
                      id="settings-rules-arr-custom-format-import"
                      tone="accentBright"
                      size="default"
                      onClick={() => setIsArrImportOpen(true)}
                      disabled={mutatingRuleSetId !== null}
                      leadingIcon={
                        <span aria-hidden className="flex items-center gap-1">
                          <img
                            src={productLogoUrl("SONARR") ?? undefined}
                            alt=""
                            className="h-4 w-4"
                          />
                          <img
                            src={productLogoUrl("RADARR") ?? undefined}
                            alt=""
                            className="h-4 w-4"
                          />
                        </span>
                      }
                      label={t("settings.arrImportAction")}
                    />
                  </div>
                  {!isEditorOpen || editorMode === "edit" ? (
                    <AddNewButton
                      id="settings-rule-create"
                      size="header"
                      icon={Plus}
                      label={t("settings.ruleCreateNew")}
                      onClick={startCreateRuleSet}
                      disabled={mutatingRuleSetId !== null}
                    />
                  ) : null}
                </>
              }
              flush
            >
              <div className="overflow-x-auto">
                <Table stacked {...menuGesture}>
                  <TableHeader>
                    <TableRow>
                      {(
                        [
                          ["name", t("label.name"), undefined],
                          [
                            "description",
                            t("settings.ruleDescription"),
                            undefined,
                          ],
                          [
                            "appliedFacets",
                            t("settings.ruleAppliedFacets"),
                            undefined,
                          ],
                          ["enabled", t("label.enabled"), "text-center"],
                        ] as const
                      ).map(([key, label, className]) => (
                        <SortableHead
                          key={key}
                          id={selectorId("settings-rules-sort", key)}
                          label={label}
                          className={className}
                          active={ruleSort.key === key}
                          descending={ruleSort.descending}
                          onSort={() => {
                            setRuleSort((current) =>
                              nextRuleTableSort(current, key),
                            );
                            setRulePageIndex(0);
                          }}
                        />
                      ))}
                      <TableHead className="text-right">
                        {t("label.actions")}
                      </TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {rulePage.rows.map((record) => (
                      <TableRow
                        data-ui="settings-table-row"
                        key={record.id}
                        id={selectorId("settings-rule-row", record.id)}
                        {...recordMenuItem(record.id)}
                        className={RECORD_MENU_CLASS}
                      >
                        <TableCell className="font-medium">
                          <span
                            id={selectorId("settings-rule-name", record.name)}
                          >
                            {record.name}
                          </span>
                          {ruleDisabledReasonMessage(record, t) ? (
                            <p className="mt-1 max-w-md text-sm font-normal text-amber-400">
                              {ruleDisabledReasonMessage(record, t)}
                            </p>
                          ) : null}
                          {record.isManaged && record.managedKey ? (
                            <ManagedBadge managedKey={record.managedKey} />
                          ) : null}
                        </TableCell>
                        <TableCell
                          data-label={t("settings.ruleDescription")}
                          className="max-w-[200px] truncate text-muted-foreground"
                        >
                          {record.description || "—"}
                        </TableCell>
                        <TableCell data-label={t("settings.ruleAppliedFacets")}>
                          <FacetTags
                            values={record.appliedFacets}
                            emptyLabel={
                              record.disabledReasonCode === "FACETS_UNREADABLE"
                                ? "—"
                                : t("uiAttr.Global")
                            }
                          />
                        </TableCell>
                        <TableCell
                          data-label={t("label.enabled")}
                          className="text-center"
                        >
                          <RenderBooleanIcon
                            value={record.enabled}
                            label={`${t("label.enabled")}: ${record.name}`}
                          />
                        </TableCell>
                        <TableCell className="text-right">
                          <div className="flex justify-end gap-1">
                            <IconButton
                              id={selectorId("settings-rule-toggle", record.id)}
                              label={
                                record.enabled
                                  ? t("label.disable")
                                  : t("label.enable")
                              }
                              tone={record.enabled ? "disabled" : "enabled"}
                              onClick={() => void toggleRuleSetEnabled(record)}
                              disabled={
                                mutatingRuleSetId === record.id ||
                                (!record.enabled &&
                                  Boolean(record.disabledReason))
                              }
                            >
                              <Power className="h-4 w-4" />
                            </IconButton>
                            {record.isManaged ? (
                              <IconButton
                                id={selectorId("settings-rule-copy", record.id)}
                                label={t("settings.ruleCopyAsCustom")}
                                tone="neutral"
                                onClick={() => copyRuleSet(record)}
                              >
                                <CopyPlus className="h-4 w-4" />
                              </IconButton>
                            ) : isUserOwnedRuleSet(record) ? (
                              <>
                                <IconButton
                                  id={selectorId(
                                    "settings-rule-edit",
                                    record.id,
                                  )}
                                  label={t("label.edit")}
                                  tone="edit"
                                  onClick={() => editRuleSet(record)}
                                >
                                  <Edit className="h-4 w-4" />
                                </IconButton>
                                <IconButton
                                  id={selectorId(
                                    "settings-rule-delete",
                                    record.id,
                                  )}
                                  label={t("label.delete")}
                                  tone="delete"
                                  onClick={() => void deleteRuleSet(record)}
                                  disabled={mutatingRuleSetId === record.id}
                                >
                                  <Trash2 className="h-4 w-4" />
                                </IconButton>
                              </>
                            ) : null}
                          </div>
                        </TableCell>
                      </TableRow>
                    ))}
                    {userRules.length === 0 ? (
                      <TableRow>
                        <TableCell
                          colSpan={5}
                          className="text-muted-foreground"
                        >
                          {t("settings.noRulesFound")}
                        </TableCell>
                      </TableRow>
                    ) : null}
                  </TableBody>
                </Table>
              </div>
              <RuleTablePager
                idPrefix="settings-rules"
                page={rulePage}
                onPageChange={setRulePageIndex}
              />
            </Panel>

            {isEditorOpen ? (
              <>
                <Card>
                  <CardHeader className="flex items-center justify-between gap-3">
                    <CardTitle className="text-base">
                      {editorMode === "copy"
                        ? t("settings.ruleCopyAsCustom")
                        : editingRuleSetId
                          ? t("settings.ruleUpdate")
                          : t("settings.ruleCreate")}
                    </CardTitle>
                    {/* A copy is always created enabled, so the toggle would be a
                  control over nothing. */}
                    {editorMode !== "copy" ? (
                      <label className="flex shrink-0 items-center gap-3">
                        <Checkbox
                          id="settings-rule-enabled"
                          size="large"
                          checked={ruleSetDraft.enabled}
                          onCheckedChange={(value) =>
                            setRuleSetDraft((prev) => ({
                              ...prev,
                              enabled: value === true,
                            }))
                          }
                        />
                        <span className="text-sm">{t("label.enabled")}</span>
                      </label>
                    ) : null}
                  </CardHeader>
                  <CardContent>
                    <form
                      id="settings-rule-form"
                      className="space-y-3"
                      onSubmit={submitRuleSet}
                    >
                      {editingDisabledReason ? (
                        <p
                          role="status"
                          className="rounded-md border border-amber-500/30 p-3 text-sm text-amber-400"
                        >
                          {editingDisabledReason}
                        </p>
                      ) : null}
                      <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                        <label>
                          <Label className="mb-2 block">
                            {t("label.name")}
                          </Label>
                          <Input
                            id="settings-rule-name"
                            value={ruleSetDraft.name}
                            onChange={(e) =>
                              setRuleSetDraft((prev) => ({
                                ...prev,
                                name: e.target.value,
                              }))
                            }
                            required
                            placeholder="my_rule"
                          />
                        </label>
                        <label>
                          <Label className="mb-2 block">
                            {t("settings.ruleDescription")}
                          </Label>
                          <Input
                            id="settings-rule-description"
                            value={ruleSetDraft.description}
                            onChange={(e) =>
                              setRuleSetDraft((prev) => ({
                                ...prev,
                                description: e.target.value,
                              }))
                            }
                            placeholder={t(
                              "uiAttr.Block_releases_over_100_GiB",
                            )}
                          />
                        </label>
                      </div>

                      <div>
                        {translationDiagnostics.length ? (
                          <div className="mb-2 rounded border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-3 py-2 text-sm text-[var(--scry-warning-text)]">
                            <p className="font-medium">
                              {t("settings.arrImportDiagnostics")}
                            </p>
                            <ul className="mt-1 list-disc space-y-1 pl-5 text-xs">
                              {translationDiagnostics.map(
                                (diagnostic, index) => (
                                  <li key={index}>{diagnostic}</li>
                                ),
                              )}
                            </ul>
                          </div>
                        ) : null}
                        <RuleEditorSurface
                          idPrefix="settings-rule"
                          schema={builderSchema}
                          builderStatus={builderStatus}
                          variant={null}
                          mode={builderMode}
                          onModeChange={setBuilderMode}
                          available
                          onEditAsRego={editAsRego}
                          model={ruleSetDraft.builderModel}
                          onModelChange={setBuilderModel}
                          options={builderOptions}
                          generatedSource={ruleSetDraft.regoSource}
                          feedback={validationStatus}
                          starterSource={SCORING_STARTER_SOURCE}
                          editor={(readOnly, source) => (
                            <LazyRegoEditor
                              ruleFamily="release"
                              id="settings-rule-rego-source"
                              autoFocus={focusEditor}
                              onAutoFocus={onEditorFocused}
                              value={source}
                              readOnly={readOnly}
                              onChange={editRegoSource}
                              diagnostics={validationDiagnostics}
                              feedback={validationStatus}
                              minLines={10}
                              maxLines={35}
                            />
                          )}
                        />
                      </div>

                      <div>
                        <Label className="mb-2 block">
                          {t("settings.ruleAppliedFacets")}
                        </Label>
                        <p className="mb-2 text-xs text-muted-foreground">
                          {t("settings.ruleAppliedFacetsHelp")}
                        </p>
                        <FacetSelect
                          idPrefix="settings-rule-facet"
                          values={LOWERCASE_FACET_IDS}
                          selected={ruleSetDraft.appliedFacets}
                          onChange={(next) => {
                            setRuleSetDraft((prev) => ({
                              ...prev,
                              appliedFacets: next,
                            }));
                          }}
                        />
                      </div>

                      <div className="flex flex-wrap gap-2">
                        <Button
                          id="settings-rule-save"
                          type="submit"
                          disabled={mutatingRuleSetId !== null || validating}
                        >
                          {mutatingRuleSetId !== null
                            ? t("label.saving")
                            : editorMode === "copy"
                              ? t("settings.ruleCopyAsCustom")
                              : editingRuleSetId
                                ? t("settings.ruleUpdate")
                                : t("settings.ruleCreate")}
                        </Button>
                        {testScoring ? (
                          <Button
                            id="settings-rule-test"
                            type="button"
                            variant="secondary"
                            onClick={() =>
                              setIsTestScoringOpen((open) => !open)
                            }
                          >
                            {t("settings.proxyTest")}
                          </Button>
                        ) : null}
                        <Button
                          id="settings-rule-cancel"
                          type="button"
                          variant="secondary"
                          onClick={resetRuleSetDraft}
                        >
                          {t("label.cancel")}
                        </Button>
                      </div>
                    </form>
                    {testScoring?.({
                      open: isTestScoringOpen,
                      onOpenChange: setIsTestScoringOpen,
                    })}
                  </CardContent>
                </Card>
              </>
            ) : null}
            <TrashLocalePacksCard
              ruleSetRecords={ruleSetRecords}
              mutatingRuleSetId={mutatingRuleSetId}
              toggleRuleSetEnabled={toggleRuleSetEnabled}
            />
          </>
        )}
      </div>
      <GutterPanel
        id={SCORING_LIBRARY_PANEL_ID}
        label={t("settings.ruleLibrary")}
        {...sidePanelProps("library")}
      >
        <RuleLibrary
          onApply={(template) => {
            applyTemplate(template);
            closeSidePanel();
          }}
        />
      </GutterPanel>
      <GutterPanel
        id={SCORING_REFERENCE_PANEL_ID}
        label={t("settings.refTitle")}
        {...sidePanelProps("reference")}
      >
        <RulesContextReference />
      </GutterPanel>
      {isArrImportOpen ? (
        <React.Suspense fallback={null}>
          <ArrCustomFormatImportDialog
            open={isArrImportOpen}
            onOpenChange={setIsArrImportOpen}
            onApply={(draft) => {
              importCustomFormats(draft);
              setIsArrImportOpen(false);
            }}
            connectImport={arrConnectImport}
          />
        </React.Suspense>
      ) : null}
      {itemMenu.element}
    </div>
  );
}
