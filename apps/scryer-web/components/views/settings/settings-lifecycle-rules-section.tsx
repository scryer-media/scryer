import {
  formatRegoValidationError,
  regoDiagnostics,
} from "@/lib/utils/rego-diagnostics";
import { Panel } from "@/components/common/panel";
import { formatBytes } from "@/lib/utils/activity-utils";
import * as React from "react";
import { LifecycleSubjectPicker } from "@/components/common/lifecycle-subject-picker";
import {
  BookOpen,
  Edit,
  Eye,
  Plus,
  Sparkles,
  Trash2,
  CopyPlus,
} from "lucide-react";
import {
  GutterPanel,
  GutterPanelButton,
} from "@/components/common/gutter-panel";
import {
  RULE_REFERENCE_BODY_CLASS,
  RuleSidePanelHeader,
  useRuleSidePanels,
} from "@/components/views/settings/rule-side-panels";
import { AddNewButton } from "@/components/common/add-new-button";
import { HelpLabel } from "@/components/common/info-help";
import { LibrarySelect } from "@/components/common/facet-select";
import { RegoAiPromptDialog } from "@/components/common/rego-ai-prompt-dialog";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { IconButton } from "@/components/ui/icon-button";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { LibrarySingleSelect } from "@/components/common/library-single-select";
import { FilterableSelect } from "@/components/ui/filterable-select";
import { Label } from "@/components/ui/label";
import { LazyRegoEditor } from "@/components/common/lazy-rego-editor";
import { EditorValidationStatus } from "@/components/common/editor-validation-status";
import {
  LifecycleDecidedActionsSummary,
  LifecycleRuleSourceFindings,
} from "@/components/views/settings/lifecycle-action-summary";
import { SingleSelectField } from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { LifecycleRulesSection } from "@/components/root/types";
import { SortableHead } from "@/components/views/lists/sortable-head";
import { RuleTablePager } from "@/components/views/settings/rule-table-pager";
import {
  lifecycleRulePage,
  nextLifecycleRuleSort,
  sortLifecycleRules,
  type LifecycleRuleSort,
} from "@/lib/utils/lifecycle-rule-table";
import lifecycleInputContract from "@/lib/contracts/lifecycle-input-contract.json";
import {
  LIFECYCLE_RULE_TEMPLATES,
  lifecycleTemplateFacetLabelKey,
  type LifecycleRuleTemplate,
} from "@/lib/constants/lifecycle-rule-templates";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  LifecyclePreviewResult,
  LifecyclePreviewTitle,
  LifecycleTestSubject,
  LifecycleRuleSetDraft,
  LifecycleRuleSetRecord,
  LifecycleRuleState,
  LifecycleValidationResult,
} from "@/lib/types/lifecycle-rule-sets";
import {
  LIFECYCLE_PREVIEW_LIMIT_MAX,
  previewOutcomeBadgeTone,
  previewOutcomeLabelKey,
  ruleStateLabelKey,
  ruleStateOptionsFor,
  lifecycleLoadRefusalKey,
  lifecyclePreviewErrorText,
  LIFECYCLE_STARTER_SOURCE,
  LIFECYCLE_CREATE_ENABLED,
} from "@/lib/utils/lifecycle-rule-sets";
import { useRuleOutputDescriptors } from "@/lib/hooks/use-rule-builder-schema";
import {
  ruleOutputHeadHelp,
  ruleOutputHeadLabel,
  ruleOutputHeadNames,
  ruleOutputSyntax,
  templateRuleOutputs,
} from "@/lib/utils/rule-output-vocabulary";
import { selectorId } from "@/lib/utils/dom-ids";
import type { RuleBuilderOptions } from "@/components/views/settings/rule-builder";
import type { RuleBuilderSchema } from "@/lib/utils/rule-builder";
import type { RuleBuilderSchemaStatus } from "@/lib/hooks/use-rule-builder-schema";
import { RuleEditorSurface } from "@/components/views/settings/rule-editor-surface";
import type { RuleBuilderModel } from "@/lib/utils/rule-builder";
import type { RuleEditorMode } from "@/lib/utils/rule-builder-mode";
import {
  LifecycleRuleScheduleField,
  LifecycleRuleScheduleSummary,
} from "@/components/views/settings/lifecycle-rule-schedule";
import { toScriptScheduleInput } from "@/lib/utils/script-schedule";
import { LifecycleRulesTabs } from "@/components/views/settings/lifecycle-rules-tabs";
import {
  FORM_SHELL,
  PaneSection,
} from "@/components/views/settings/rule-pane-section";

export type LifecycleLibraryOption = {
  id: string;
  name: string;
  facet: string;
};

type SettingsLifecycleRulesSectionProps = {
  isEditorOpen: boolean;
  editingRuleSetId: string | null;
  ruleSetDraft: LifecycleRuleSetDraft;
  setRuleSetDraft: React.Dispatch<React.SetStateAction<LifecycleRuleSetDraft>>;
  /// Changes with every editor opening; controls that keep their own typing
  /// state are keyed on it.
  editorSessionKey: number;
  /// Which editor the rule form shows. Simple is only offered while the draft
  /// is still the builder's.
  editorMode: RuleEditorMode;
  setEditorMode: (mode: "simple" | "view") => void;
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
  /// Load a starter template into the create-rule editor. Nothing is created
  /// here: the container prefills the draft and the operator still saves it.
  applyTemplate: (template: LifecycleRuleTemplate) => void;
  ruleSetRecords: LifecycleRuleSetRecord[];
  libraries: LifecycleLibraryOption[];
  copyRuleSet: (record: LifecycleRuleSetRecord) => void;
  editRuleSet: (record: LifecycleRuleSetRecord) => void;
  deleteRuleSet: (record: LifecycleRuleSetRecord) => Promise<void> | void;
  validating: boolean;
  validationResult: LifecycleValidationResult | null;
  previewRuleSetId: string;
  setPreviewRuleSetId: (id: string) => void;
  previewLibraryId: string;
  setPreviewLibraryId: (id: string) => void;
  previewLimit: number;
  setPreviewLimit: (limit: number) => void;
  runPreview: (subject?: LifecycleTestSubject) => Promise<void> | void;
  previewing: boolean;
  previewResult: LifecyclePreviewResult | null;
  previewError: string | null;
  /// The two instance-wide switches, rendered by the container above every
  /// pane so what the instance may do is never scrolled past.
  instanceSwitches: React.ReactNode;
  setRuleState: (
    record: LifecycleRuleSetRecord,
    state: LifecycleRuleState,
  ) => void;
  /// Which pane of the lifecycle gutter is open. Only the rule list wants the
  /// editor, the preview and the side panels; the operational panes are a
  /// single panel each and read better across the full width.
  section: LifecycleRulesSection;
  /// Panels rendered under the rules table. They are passed in rather than
  /// rendered here so the container owns their queries and this view stays a
  /// pure rendering of what it is handed.
  operationsPanels: React.ReactNode;
  /// Import actions beside the rules table title, rendered by the container,
  /// which owns their permission check and their runs.
  importActions?: React.ReactNode;
};

type RefField = { field: string; type: string; descKey: string };

const LIFECYCLE_TEMPLATES_PANEL_ID = "settings-lifecycle-templates-panel";
const LIFECYCLE_REFERENCE_PANEL_ID = "settings-lifecycle-reference-panel";
type LifecycleSidePanel = "templates" | "reference";

type RefSectionDef = { titleKey: string; path: string; fields: RefField[] };
const REF_SECTIONS = lifecycleInputContract.sections as RefSectionDef[];

function RefFieldTable({ section }: { section: RefSectionDef }) {
  const t = useTranslate();
  return (
    <div>
      <h4 className="mb-1 font-semibold">
        <code data-code-font className="rounded bg-muted px-1.5 py-0.5 text-xs">
          {section.path}
        </code>{" "}
        <span className="font-normal text-muted-foreground">
          {t(section.titleKey)}
        </span>
      </h4>
      <div className="overflow-x-auto">
        <Table stacked>
          <TableHeader>
            <TableRow>
              <TableHead className="w-[260px]">
                {t("settings.refColField")}
              </TableHead>
              <TableHead className="w-[100px]">
                {t("settings.refColType")}
              </TableHead>
              <TableHead>{t("settings.refColDescription")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {section.fields.map((field) => (
              <TableRow key={field.field} data-ui="settings-table-row">
                <TableCell>
                  <code data-code-font className="text-xs">
                    {section.path}.{field.field}
                  </code>
                </TableCell>
                <TableCell data-label={t("settings.refColType")}>
                  <code
                    data-code-font
                    className="rounded bg-muted px-1 py-0.5 text-xs text-muted-foreground"
                  >
                    {field.type}
                  </code>
                </TableCell>
                <TableCell
                  data-label={t("settings.refColDescription")}
                  className="text-muted-foreground"
                >
                  {t(field.descKey)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
    </div>
  );
}

function LifecycleContextReference() {
  const t = useTranslate();
  const descriptors = useRuleOutputDescriptors("lifecycle");

  return (
    <div>
      <RuleSidePanelHeader
        icon={<BookOpen className="h-4 w-4" />}
        title={t("settings.refLifecycleTitle")}
      />
      <div
        id="settings-lifecycle-rules-reference"
        className={RULE_REFERENCE_BODY_CLASS}
      >
        <p className="text-muted-foreground">
          {t("settings.refLifecycleIntro")}
        </p>

        <div>
          <h4 className="mb-1 font-semibold">
            {t("settings.refLifecycleOutputTitle")}
          </h4>
          <p className="mb-2 text-muted-foreground">
            {t("settings.refLifecycleOutputIntro")}
          </p>
          <ul className="list-disc space-y-1.5 pl-5 text-muted-foreground">
            <li>{t("settings.refLifecycleOutputFlagHeads")}</li>
            <li>{t("settings.refLifecycleOutputValueHeads")}</li>
            <li>{t("settings.refLifecycleOutputHelpers")}</li>
            <li>{t("settings.refLifecycleOutputUnknown")}</li>
            <li>{t("settings.refLifecycleOutputReasons")}</li>
            <li>{t("settings.refLifecycleOutputNoPackage")}</li>
          </ul>
        </div>

        <div>
          <h4 className="mb-1 font-semibold">
            <HelpLabel
              label={t("settings.refLifecycleActionsTitle")}
              help={t("settings.refLifecycleActionsOrder", {
                order: ruleOutputHeadNames(descriptors),
              })}
            />
          </h4>
          <Table stacked id="settings-lifecycle-rules-reference-actions">
            <TableHeader>
              <TableRow>
                <TableHead className="w-[260px]">
                  {t("settings.refColField")}
                </TableHead>
                <TableHead>{t("settings.refColDescription")}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {descriptors.map((descriptor) => {
                const help = ruleOutputHeadHelp(t, descriptor);
                return (
                  <TableRow
                    key={descriptor.id}
                    id={selectorId(
                      "settings-lifecycle-rules-reference-action",
                      descriptor.id,
                    )}
                    data-ui="settings-table-row"
                  >
                    <TableCell>
                      <code data-code-font className="text-xs">
                        {ruleOutputSyntax(descriptor)}
                      </code>
                    </TableCell>
                    <TableCell
                      data-label={t("settings.refColDescription")}
                      className="text-muted-foreground"
                    >
                      {ruleOutputHeadLabel(t, descriptors, descriptor.id)}
                      {help ? (
                        <span className="block text-xs">{help}</span>
                      ) : null}
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
          <ul className="mt-2 list-disc space-y-1.5 pl-5 text-muted-foreground">
            <li>{t("settings.refLifecycleActionsDaysSince")}</li>
            <li>{t("settings.refLifecycleActionsNotify")}</li>
            <li>{t("settings.refLifecycleActionsConflicts")}</li>
          </ul>
        </div>

        <div>
          <h4 className="mb-1 font-semibold">
            {t("settings.refLifecycleTagActionsTitle")}
          </h4>
          <ul className="list-disc space-y-1.5 pl-5 text-muted-foreground">
            <li>{t("settings.refLifecycleTagActionsNote")}</li>
            <li>{t("settings.refLifecycleTagOscillationNote")}</li>
          </ul>
        </div>

        {REF_SECTIONS.map((section) => (
          <RefFieldTable key={section.path} section={section} />
        ))}
      </div>
    </div>
  );
}

/// One starter template as a card. Everything on it is static: the gallery is
/// not gated on any backend flag, so it renders the same on an instance that
/// has never run an evaluation as on one that runs them nightly.
function LifecycleTemplateCard({
  template,
  onApply,
}: {
  template: LifecycleRuleTemplate;
  onApply: (template: LifecycleRuleTemplate) => void;
}) {
  const t = useTranslate();
  const descriptors = useRuleOutputDescriptors("lifecycle");
  const heads = templateRuleOutputs(template.regoSource, descriptors);
  return (
    <button
      id={selectorId("settings-lifecycle-template", template.id)}
      type="button"
      data-lifecycle-template-destructive={
        template.destructive ? "true" : "false"
      }
      className="group flex flex-col rounded-lg border border-border bg-card/50 p-3 text-left transition-colors hover:border-primary/40 hover:bg-card"
      onClick={() => onApply(template)}
      title={t("settings.lifecycleTemplateApply")}
    >
      <p className="text-sm font-medium text-foreground group-hover:text-primary">
        {t(template.titleKey)}
      </p>
      <p className="mt-1 text-xs leading-5 text-muted-foreground">
        {t(template.descriptionKey)}
      </p>
      <div className="mt-2 flex flex-wrap items-center gap-1.5">
        {heads.map((head) => (
          <Badge
            key={head}
            tone="neutral"
            className="text-[10px] max-sm:text-[11px]"
          >
            {ruleOutputHeadLabel(t, descriptors, head)}
          </Badge>
        ))}
        {template.requiresTargetQualityProfile ? (
          <Badge tone="warning" className="text-[10px] max-sm:text-[11px]">
            {t("settings.lifecycleTemplateNeedsProfileBadge")}
          </Badge>
        ) : null}
        <Badge tone="neutral" className="text-[10px] max-sm:text-[11px]">
          {template.graceDays > 0
            ? t("settings.lifecycleTemplateGraceBadge", {
                count: template.graceDays,
              })
            : t("settings.lifecycleTemplateNoGraceBadge")}
        </Badge>
        {template.subjectFacets.map((facet) => (
          <Badge
            key={facet}
            tone="info"
            className="text-[10px] max-sm:text-[11px]"
          >
            {t(lifecycleTemplateFacetLabelKey(facet))}
          </Badge>
        ))}
      </div>
    </button>
  );
}

function LifecycleTemplateGallery({
  onApply,
}: {
  onApply: (template: LifecycleRuleTemplate) => void;
}) {
  const t = useTranslate();
  return (
    <div>
      <RuleSidePanelHeader
        icon={<Sparkles className="h-4 w-4" />}
        title={t("settings.lifecycleTemplateGallery")}
      />
      <div
        id="settings-lifecycle-template-gallery"
        className="grid grid-cols-1 gap-2 p-3"
      >
        {LIFECYCLE_RULE_TEMPLATES.map((template) => (
          <LifecycleTemplateCard
            key={template.id}
            template={template}
            onApply={onApply}
          />
        ))}
      </div>
    </div>
  );
}

function PreviewOutcomeCell({ title }: { title: LifecyclePreviewTitle }) {
  const t = useTranslate();
  if (title.error) {
    return (
      <Badge tone="negative">
        {t("settings.lifecyclePreviewOutcomeError")}
      </Badge>
    );
  }
  const labelKey = title.outcome ? previewOutcomeLabelKey(title.outcome) : null;
  return (
    <Badge tone={previewOutcomeBadgeTone(title.outcome)}>
      {labelKey ? t(labelKey) : (title.outcome ?? "—")}
    </Badge>
  );
}

function LifecyclePreviewPanel({
  ruleSetRecords,
  libraries,
  previewRuleSetId,
  setPreviewRuleSetId,
  previewLibraryId,
  setPreviewLibraryId,
  previewLimit,
  setPreviewLimit,
  runPreview,
  previewing,
  previewResult,
  previewError,
}: Pick<
  SettingsLifecycleRulesSectionProps,
  | "ruleSetRecords"
  | "libraries"
  | "previewRuleSetId"
  | "setPreviewRuleSetId"
  | "previewLibraryId"
  | "setPreviewLibraryId"
  | "previewLimit"
  | "setPreviewLimit"
  | "runPreview"
  | "previewing"
  | "previewResult"
  | "previewError"
>) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const [selectedSubject, setSelectedSubject] = React.useState<
    LifecycleTestSubject | undefined
  >();
  const [manualTarget, setManualTarget] = React.useState(false);
  React.useEffect(() => {
    setSelectedSubject(undefined);
    setManualTarget(false);
  }, [previewRuleSetId, previewLibraryId]);
  const canRun =
    !previewing &&
    Boolean(previewLibraryId || selectedSubject) &&
    Boolean(previewRuleSetId);

  return (
    <PaneSection
      id="settings-lifecycle-preview-section"
      title={t("settings.lifecyclePreviewTitle")}
      help={t("settings.lifecyclePreviewSubtitle")}
    >
      <div className={FORM_SHELL}>
        <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
          <div className="flex min-w-0 flex-col gap-1.5">
            <label
              htmlFor="settings-lifecycle-preview-rule"
              className="block text-sm font-medium text-[var(--scry-ink2)]"
            >
              {t("settings.lifecyclePreviewRuleSelect")}
            </label>
            <FilterableSelect
              id="settings-lifecycle-preview-rule"
              optionIdPrefix="settings-lifecycle-preview-rule"
              filterByValue={false}
              placeholder={t("settings.lifecyclePreviewRuleSelectPlaceholder")}
              value={previewRuleSetId}
              onValueChange={setPreviewRuleSetId}
              options={ruleSetRecords.map((record) => ({
                value: record.id,
                label: record.name,
              }))}
            />
          </div>
          <LibrarySingleSelect
            id="settings-lifecycle-preview-library"
            label={t("settings.lifecyclePreviewLibrary")}
            placeholder={t("settings.lifecyclePreviewLibraryPlaceholder")}
            value={previewLibraryId}
            onValueChange={setPreviewLibraryId}
            libraries={libraries}
          />
          <div className="flex min-w-0 flex-col gap-1.5">
            <label
              htmlFor="settings-lifecycle-preview-limit"
              className="flex min-h-5 items-center text-sm font-medium text-[var(--scry-ink2)]"
            >
              <HelpLabel
                label={t("settings.lifecyclePreviewLimit")}
                help={t("settings.lifecyclePreviewLimitHelp", {
                  max: LIFECYCLE_PREVIEW_LIMIT_MAX,
                })}
              />
            </label>
            <Input
              id="settings-lifecycle-preview-limit"
              {...integerInputProps}
              value={previewLimit}
              onChange={(event) =>
                setPreviewLimit(Number(sanitizeDigits(event.target.value)) || 0)
              }
            />
          </div>
        </div>

        <LifecycleSubjectPicker
          key={`${previewRuleSetId}:${previewLibraryId}`}
          onChange={(subject) => {
            setSelectedSubject(subject);
            setManualTarget(Boolean(subject));
          }}
        />
        {!manualTarget && previewResult?.titles.length ? (
          <SingleSelectField
            id="settings-lifecycle-preview-subject"
            label={t("settings.lifecyclePreviewSubject")}
            value={selectedSubject?.subjectId ?? "all"}
            onValueChange={(id) =>
              setSelectedSubject(
                previewResult.titles.find(
                  (subject) => subject.subjectId === id,
                ),
              )
            }
            options={[
              { value: "all", label: t("settings.lifecyclePreviewSample") },
              ...previewResult.titles.map((subject) => ({
                value: subject.subjectId,
                label:
                  subject.subjectKind === "title"
                    ? subject.titleName
                    : `${subject.titleName} · ${subject.subjectLabel}`,
              })),
            ]}
          />
        ) : null}
        <Button
          id="settings-lifecycle-preview-run"
          type="button"
          variant="secondary"
          onClick={() => void runPreview(selectedSubject)}
          disabled={!canRun}
        >
          {previewing
            ? t("settings.lifecyclePreviewRunning")
            : t("settings.lifecyclePreviewRun")}
        </Button>

        {previewError ? (
          <pre className="overflow-x-auto whitespace-pre-wrap rounded-[9px] border border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] p-3 font-mono text-[12px] leading-5 text-[var(--scry-danger-text)]">
            {previewError}
          </pre>
        ) : null}

        {previewResult ? (
          <div className="space-y-2">
            <p className="text-xs text-muted-foreground">
              {t("settings.lifecyclePreviewMeta", {
                time: formatUiDateTime(
                  previewResult.evaluatedAt,
                  dateTimeFormat,
                ),
                hash: previewResult.sourceContentHash.slice(0, 12),
              })}
            </p>
            <div className="overflow-x-auto">
              <Table stacked id="settings-lifecycle-preview-results">
                <TableHeader>
                  <TableRow>
                    <TableHead>{t("label.title")}</TableHead>
                    <TableHead className="w-[140px]">
                      {t("settings.lifecyclePreviewColOutcome")}
                    </TableHead>
                    <TableHead>{t("settings.lifecycleRuleAction")}</TableHead>
                    <TableHead>
                      {t("settings.lifecyclePreviewColReasons")}
                    </TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {previewResult.titles.map((title) => (
                    <TableRow
                      key={`${title.subjectKind}:${title.subjectId}`}
                      data-ui="settings-table-row"
                      id={selectorId(
                        "settings-lifecycle-preview-row",
                        title.subjectId,
                      )}
                    >
                      <TableCell className="font-medium">
                        {title.titleName}
                        {title.subjectKind !== "title" && (
                          <div className="text-sm text-muted-foreground">
                            {title.subjectLabel}
                          </div>
                        )}
                        <div className="text-xs text-muted-foreground">
                          {t("settings.lifecycleFileSummary", {
                            count: title.fileCount,
                            size: formatBytes(title.totalSizeBytes),
                          })}
                        </div>
                      </TableCell>
                      <TableCell
                        data-label={t("settings.lifecyclePreviewColOutcome")}
                      >
                        <PreviewOutcomeCell title={title} />
                        {title.excluded && (
                          <div>
                            <Badge tone="warning">
                              {t("settings.lifecyclePreviewExcluded")}
                            </Badge>
                          </div>
                        )}
                        {title.dueAt && (
                          <div className="mt-1 text-xs text-muted-foreground">
                            {t(
                              title.dueAtIsEstimate
                                ? "settings.lifecyclePreviewEstimatedDue"
                                : "settings.lifecyclePreviewDue",
                              {
                                time: formatUiDateTime(
                                  title.dueAt,
                                  dateTimeFormat,
                                ),
                              },
                            )}
                          </div>
                        )}
                      </TableCell>
                      <TableCell data-label={t("settings.lifecycleRuleAction")}>
                        {title.actions ? (
                          <LifecycleDecidedActionsSummary
                            actions={title.actions}
                            idPrefix={selectorId(
                              "settings-lifecycle-preview-action",
                              title.subjectId,
                            )}
                          />
                        ) : (
                          <span className="text-muted-foreground">—</span>
                        )}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.lifecyclePreviewColReasons")}
                        className="text-muted-foreground"
                      >
                        {title.error ? (
                          <span className="text-[var(--scry-danger-text)]">
                            {lifecyclePreviewErrorText(title, t)}
                          </span>
                        ) : title.reasonCodes.length > 0 ? (
                          <div className="flex flex-wrap gap-1">
                            {title.reasonCodes.map((code) => (
                              <code
                                key={code}
                                data-code-font
                                className="rounded bg-muted px-1 py-0.5 text-xs"
                              >
                                {code}
                              </code>
                            ))}
                          </div>
                        ) : (
                          "—"
                        )}
                        {title.facts ? (
                          <PreviewFacts facts={title.facts} />
                        ) : null}
                      </TableCell>
                    </TableRow>
                  ))}
                  {previewResult.titles.length === 0 ? (
                    <TableRow>
                      <TableCell colSpan={4} className="text-muted-foreground">
                        {t("settings.lifecyclePreviewNoTitles")}
                      </TableCell>
                    </TableRow>
                  ) : null}
                </TableBody>
              </Table>
            </div>
          </div>
        ) : null}
      </div>
    </PaneSection>
  );
}

/// The fact document the rule read for one subject, collapsed until asked
/// for so a long preview stays scannable.
function PreviewFacts({ facts }: { facts: Record<string, unknown> }) {
  const t = useTranslate();
  return (
    <details className="mt-1 whitespace-normal text-foreground">
      <summary className="cursor-pointer text-xs">
        {t("settings.lifecyclePreviewFacts")}
      </summary>
      <pre
        data-code-font
        className="mt-1 max-h-80 max-w-xl overflow-auto rounded bg-muted p-2 text-xs"
      >
        {JSON.stringify(facts, null, 2)}
      </pre>
    </details>
  );
}

const ruleSetId = (record: LifecycleRuleSetRecord) => record.id;

/** The states a rule can be put in, for the row's field and its menu. */
function ruleStateChoices(
  record: LifecycleRuleSetRecord,
  t: ReturnType<typeof useTranslate>,
) {
  return ruleStateOptionsFor(record).map((state) => {
    const key = ruleStateLabelKey(state);
    return { value: state, label: key ? t(key) : state };
  });
}

export function SettingsLifecycleRulesSection({
  isEditorOpen,
  editingRuleSetId,
  ruleSetDraft,
  setRuleSetDraft,
  editorSessionKey,
  editorMode,
  setEditorMode,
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
  applyTemplate,
  ruleSetRecords,
  libraries,
  copyRuleSet,
  editRuleSet,
  deleteRuleSet,
  validating,
  validationResult,
  instanceSwitches,
  setRuleState,
  section,
  operationsPanels,
  importActions,
  ...previewProps
}: SettingsLifecycleRulesSectionProps) {
  const t = useTranslate();
  const editingRecord = editingRuleSetId
    ? ruleSetRecords.find((record) => record.id === editingRuleSetId)
    : undefined;
  const editingSystemOwned = editingRecord?.systemOwned === true;
  // The saved next run describes the saved schedule, so it shows only while
  // the editor still holds that schedule.
  const editingNextRunAt =
    editingRecord &&
    JSON.stringify(toScriptScheduleInput(editingRecord.schedule)) ===
      JSON.stringify(toScriptScheduleInput(ruleSetDraft.schedule))
      ? editingRecord.nextRunAt
      : null;
  const validationStatus = (
    <EditorValidationStatus
      id="settings-lifecycle-rule-validation"
      checking={validating}
      result={validationResult}
      formatError={(error) =>
        formatRegoValidationError(error, ruleSetDraft.regoSource)
      }
    />
  );
  // The rule list arrives whole; sorting and paging stay in the page.
  const [ruleSort, setRuleSort] = React.useState<LifecycleRuleSort>({
    key: "name",
    descending: false,
  });
  const [rulePageIndex, setRulePageIndex] = React.useState(0);
  const sortedRules = React.useMemo(
    () => sortLifecycleRules(ruleSetRecords, ruleSort),
    [ruleSetRecords, ruleSort],
  );
  const rulePage = lifecycleRulePage(sortedRules, rulePageIndex);

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: ruleSetRecords,
    recordId: ruleSetId,
    contents: (record) => {
      const mutating = mutatingRuleSetId === record.id;
      const states = ruleStateChoices(record, t);
      const state: ItemMenuEntry = {
        kind: "choice",
        id: "state",
        label: t("settings.lifecycleRuleState"),
        disabled: mutating,
        current: record.state,
        options: states,
        onSelect: (value) => {
          const next = states.find((option) => option.value === value);
          if (next) setRuleState(record, next.value);
        },
      };
      if (record.systemOwned) {
        return {
          name: record.name,
          entries: [
            state,
            {
              kind: "action",
              id: "view",
              label: t("settings.lifecycleRuleView"),
              icon: Eye,
              onSelect: () => editRuleSet(record),
            },
          ],
        };
      }
      return {
        name: record.name,
        entries: joinMenuGroups([
          [
            state,
            {
              kind: "action",
              id: "copy",
              label: t("settings.lifecycleRuleCopy"),
              icon: CopyPlus,
              onSelect: () => copyRuleSet(record),
            },
            {
              kind: "action",
              id: "edit",
              label: t("label.edit"),
              icon: Edit,
              onSelect: () => editRuleSet(record),
            },
          ],
          [
            {
              kind: "action",
              id: "delete",
              label: t("label.delete"),
              icon: Trash2,
              tone: "danger",
              disabled: mutating,
              onSelect: () => void deleteRuleSet(record),
            },
          ],
        ]),
      };
    },
  });

  // Starter templates and the input reference slide out from the right edge
  // of the page, closed until clicked.
  const {
    rootRef: sidePanelRootRef,
    columnRef: sidePanelColumnRef,
    buttonProps: sidePanelButtonProps,
    panelProps: sidePanelProps,
    close: closeSidePanel,
  } = useRuleSidePanels<LifecycleSidePanel>(section === "rules");

  // The instance switches govern every tab, so they sit above the tab strip,
  // and the tabs sit directly on the pane they open. Both stay inside the
  // pane's own column, as on the Lists page, rather than spanning the page.
  const pageHead = (
    <div className="space-y-5">
      {instanceSwitches}
      <LifecycleRulesTabs
        activeSection={section}
        actions={
          section === "rules" ? (
            <>
              <GutterPanelButton
                panelId={LIFECYCLE_TEMPLATES_PANEL_ID}
                label={t("settings.lifecycleTemplateGallery")}
                icon={<Sparkles className="h-4 w-4" />}
                {...sidePanelButtonProps("templates")}
              />
              <GutterPanelButton
                panelId={LIFECYCLE_REFERENCE_PANEL_ID}
                label={t("settings.refLifecycleTitle")}
                icon={<BookOpen className="h-4 w-4" />}
                {...sidePanelButtonProps("reference")}
              />
            </>
          ) : null
        }
      />
    </div>
  );

  // Trying a rule, candidates and history are one pane each, in the same
  // column width as the rule list so the tabs do not move when switching
  // between them. A draft open in the rule editor stays open, so it can still
  // be tried here.
  if (section !== "rules") {
    return (
      <div id="settings-lifecycle-rules-section" className="text-sm">
        <div className="mx-auto w-full max-w-[1280px] space-y-6">
          {pageHead}
          {section === "try" ? (
            <LifecyclePreviewPanel
              ruleSetRecords={ruleSetRecords}
              libraries={libraries}
              {...previewProps}
            />
          ) : (
            <div className="space-y-8">{operationsPanels}</div>
          )}
        </div>
      </div>
    );
  }

  return (
    <div
      ref={sidePanelRootRef}
      id="settings-lifecycle-rules-section"
      className="space-y-4 text-sm"
    >
      <div
        ref={sidePanelColumnRef}
        className="mx-auto w-full max-w-[1280px] space-y-4"
      >
        <div className="pb-2">{pageHead}</div>
        <Panel
          title={t("settings.lifecycleRules")}
          actions={
            <>
              <div className="flex flex-wrap items-center gap-2 pointer-coarse:gap-y-3">
                <RegoAiPromptDialog
                  id="settings-lifecycle-rules-ai-prompt"
                  ruleKind="lifecycle"
                  inputContract={lifecycleInputContract}
                  outputContract={
                    'Actions: unmonitor, monitor, search, fetch_subtitles, delete_files, delete_title if { ... }; string literals set_quality_profile := "name", move_to_library := "name", move_to_root := "/path", notify := "text"; add_tags, remove_tags := ["tag"]. delete_title and move_* act on whole titles. Series season (input.season): monitor_season, unmonitor_season, delete_season_files, fetch_season_subtitles if { ... }, notify_season := "text". Episode (input.episode): same with _episode. Other names are your helpers. Built-in days_since(ts): whole days since RFC3339 ts; do not redefine. Optional reasons contains "id" if { ... }; unknown if { ... } holds the subject.'
                  }
                />
                {importActions}
              </div>
              <AddNewButton
                id="settings-lifecycle-rule-create"
                size="header"
                icon={Plus}
                label={t("settings.lifecycleRuleCreateNew")}
                onClick={startCreateRuleSet}
                disabled={mutatingRuleSetId !== null}
              />
            </>
          }
          flush
        >
          <div className="overflow-x-auto">
            <Table stacked className="min-w-[min(900px,100%)]" {...menuGesture}>
              <TableHeader>
                <TableRow>
                  {(
                    [
                      ["name", t("label.name"), undefined, undefined],
                      [
                        "description",
                        t("settings.ruleDescription"),
                        undefined,
                        undefined,
                      ],
                      [
                        "graceDays",
                        t("settings.lifecycleRuleGraceDays"),
                        "text-center",
                        undefined,
                      ],
                      [
                        "schedule",
                        t("jobs.column.schedule"),
                        undefined,
                        t("settings.lifecycleRuleScheduleHelp"),
                      ],
                      [
                        "state",
                        t("settings.lifecycleRuleState"),
                        "w-[240px]",
                        t("settings.lifecycleRuleStateHelp"),
                      ],
                    ] as const
                  ).map(([key, label, className, help]) => (
                    <SortableHead
                      key={key}
                      id={selectorId("settings-lifecycle-rules-sort", key)}
                      label={label}
                      className={className}
                      help={help}
                      active={ruleSort.key === key}
                      descending={ruleSort.descending}
                      onSort={() => {
                        setRuleSort((current) =>
                          nextLifecycleRuleSort(current, key),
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
                {rulePage.rows.map((record) => {
                  return (
                    <TableRow
                      data-ui="settings-table-row"
                      key={record.id}
                      id={selectorId("settings-lifecycle-rule-row", record.id)}
                      {...recordMenuItem(record.id)}
                      className={RECORD_MENU_CLASS}
                    >
                      <TableCell className="font-medium">
                        <span
                          id={selectorId(
                            "settings-lifecycle-rule-name",
                            record.name,
                          )}
                        >
                          {record.name}
                        </span>
                        {record.systemOwned ? (
                          <Badge
                            tone="neutral"
                            className="ml-2 text-[10px] max-sm:text-[11px]"
                          >
                            {t("settings.lifecycleRuleSystemOwned")}
                          </Badge>
                        ) : null}
                        {record.loadRefusal ? (
                          <p
                            id={selectorId(
                              "settings-lifecycle-rule-load-refusal",
                              record.id,
                            )}
                            className="mt-1 text-xs text-[var(--scry-danger-text)]"
                          >
                            {t(lifecycleLoadRefusalKey(record.loadRefusal))}
                          </p>
                        ) : null}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.ruleDescription")}
                        className="max-w-[200px] truncate text-muted-foreground"
                      >
                        {record.description || "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("settings.lifecycleRuleGraceDays")}
                        className="text-center"
                      >
                        {record.graceDays}
                      </TableCell>
                      <TableCell
                        data-label={t("jobs.column.schedule")}
                        className="min-w-[10rem] text-muted-foreground"
                      >
                        <LifecycleRuleScheduleSummary
                          record={record}
                          idPrefix={selectorId(
                            "settings-lifecycle-rule-schedule",
                            record.id,
                          )}
                        />
                      </TableCell>
                      <TableCell data-label={t("settings.lifecycleRuleState")}>
                        <div className="space-y-1">
                          <SingleSelectField
                            id={selectorId(
                              "settings-lifecycle-rule-state",
                              record.id,
                            )}
                            size="sm"
                            value={record.state}
                            disabled={mutatingRuleSetId === record.id}
                            onValueChange={(value) =>
                              setRuleState(record, value as LifecycleRuleState)
                            }
                            options={ruleStateChoices(record, t).map(
                              (option) => ({
                                ...option,
                                ariaLabel: option.value,
                              }),
                            )}
                          />
                          {record.editedSinceEnabled ? (
                            <p
                              id={selectorId(
                                "settings-lifecycle-rule-edited-since-enabled",
                                record.id,
                              )}
                              className="rounded border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-2 py-1 text-xs text-[var(--scry-warning-text)]"
                            >
                              {t("settings.lifecycleRuleEditedSinceEnabled")}
                            </p>
                          ) : null}
                        </div>
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex justify-end gap-1">
                          {/* A built-in rule is viewed and its state set from
                              this row; it is never copied, edited or deleted. */}
                          {record.systemOwned ? (
                            <IconButton
                              id={selectorId(
                                "settings-lifecycle-rule-view",
                                record.id,
                              )}
                              label={t("settings.lifecycleRuleView")}
                              tone="neutral"
                              onClick={() => editRuleSet(record)}
                            >
                              <Eye className="h-4 w-4" />
                            </IconButton>
                          ) : (
                            <>
                              <IconButton
                                id={selectorId(
                                  "settings-lifecycle-rule-copy",
                                  record.id,
                                )}
                                label={t("settings.lifecycleRuleCopy")}
                                tone="neutral"
                                onClick={() => copyRuleSet(record)}
                              >
                                <CopyPlus className="h-4 w-4" />
                              </IconButton>
                              <IconButton
                                id={selectorId(
                                  "settings-lifecycle-rule-edit",
                                  record.id,
                                )}
                                label={t("label.edit")}
                                tone="edit"
                                onClick={() => editRuleSet(record)}
                              >
                                <Edit className="h-4 w-4" />
                              </IconButton>
                            </>
                          )}
                          {record.systemOwned ? null : (
                            <IconButton
                              id={selectorId(
                                "settings-lifecycle-rule-delete",
                                record.id,
                              )}
                              label={t("label.delete")}
                              tone="delete"
                              onClick={() => void deleteRuleSet(record)}
                              disabled={mutatingRuleSetId === record.id}
                            >
                              <Trash2 className="h-4 w-4" />
                            </IconButton>
                          )}
                        </div>
                      </TableCell>
                    </TableRow>
                  );
                })}
                {ruleSetRecords.length === 0 ? (
                  <TableRow>
                    <TableCell colSpan={6} className="text-muted-foreground">
                      {t("settings.noLifecycleRulesFound")}
                    </TableCell>
                  </TableRow>
                ) : null}
              </TableBody>
            </Table>
          </div>
          <RuleTablePager
            idPrefix="settings-lifecycle-rules"
            page={rulePage}
            onPageChange={setRulePageIndex}
          />
        </Panel>

        {isEditorOpen ? (
          <Card id="settings-lifecycle-rule-editor">
            <CardHeader>
              <CardTitle className="text-base">
                {editingSystemOwned
                  ? t("settings.lifecycleRuleViewTitle")
                  : editingRuleSetId
                    ? t("settings.lifecycleRuleUpdate")
                    : t("settings.lifecycleRuleCreate")}
              </CardTitle>
            </CardHeader>
            <CardContent>
              <form
                id="settings-lifecycle-rule-form"
                className="space-y-3 pointer-coarse:space-y-4"
                onSubmit={(event) => {
                  if (editingSystemOwned) {
                    event.preventDefault();
                    return;
                  }
                  submitRuleSet(event);
                }}
              >
                {editingSystemOwned ? (
                  <p
                    id="settings-lifecycle-rule-system-owned-note"
                    className="rounded border border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground"
                  >
                    {t("settings.lifecycleRuleSystemOwnedNote")}
                  </p>
                ) : null}
                {/* A built-in rule opens read-only: every field below is
                    shown but disabled, and there is nothing to save. */}
                <fieldset
                  disabled={editingSystemOwned}
                  // On touch, room for each info icon's tap area above its label.
                  className="min-w-0 space-y-3 pointer-coarse:space-y-6"
                >
                  <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                    <label>
                      <Label className="mb-2 block">{t("label.name")}</Label>
                      <Input
                        id="settings-lifecycle-rule-name"
                        value={ruleSetDraft.name}
                        readOnly={editingSystemOwned}
                        onChange={(event) =>
                          setRuleSetDraft((prev) => ({
                            ...prev,
                            name: event.target.value,
                          }))
                        }
                        required
                        placeholder="stale_unmonitored_titles"
                      />
                    </label>
                    <label>
                      <Label className="mb-2 block">
                        {t("settings.ruleDescription")}
                      </Label>
                      <Input
                        id="settings-lifecycle-rule-description"
                        value={ruleSetDraft.description}
                        onChange={(event) =>
                          setRuleSetDraft((prev) => ({
                            ...prev,
                            description: event.target.value,
                          }))
                        }
                      />
                    </label>
                  </div>

                  {!editingRuleSetId ? (
                    <SingleSelectField
                      id="settings-lifecycle-rule-template"
                      label={t("settings.lifecycleRuleTemplate")}
                      placeholder={t(
                        "settings.lifecycleRuleTemplatePlaceholder",
                      )}
                      value=""
                      onValueChange={(id) => {
                        const template = LIFECYCLE_RULE_TEMPLATES.find(
                          (candidate) => candidate.id === id,
                        );
                        if (template) applyTemplate(template);
                      }}
                      options={LIFECYCLE_RULE_TEMPLATES.map((template) => ({
                        value: template.id,
                        label: t(template.titleKey),
                      }))}
                    />
                  ) : null}

                  <RuleEditorSurface
                    idPrefix="settings-lifecycle-rule"
                    schema={builderSchema}
                    builderStatus={builderStatus}
                    variant={null}
                    mode={editorMode}
                    onModeChange={setEditorMode}
                    available={!editingSystemOwned}
                    onEditAsRego={editAsRego}
                    model={ruleSetDraft.builderModel}
                    onModelChange={setBuilderModel}
                    options={builderOptions}
                    generatedSource={ruleSetDraft.regoSource}
                    feedback={validationStatus}
                    starterSource={LIFECYCLE_STARTER_SOURCE}
                    editor={(readOnly, source) => (
                      <LazyRegoEditor
                        ruleFamily="lifecycle"
                        ruleVariant={null}
                        id="settings-lifecycle-rule-rego-source"
                        value={source}
                        readOnly={editingSystemOwned || readOnly}
                        onChange={editRegoSource}
                        diagnostics={regoDiagnostics(
                          ruleSetDraft.regoSource,
                          validationResult,
                          t,
                        )}
                        feedback={validationStatus}
                        minLines={12}
                        maxLines={35}
                      />
                    )}
                  />

                  <LifecycleRuleSourceFindings
                    source={ruleSetDraft.regoSource}
                    checked={
                      !validating &&
                      validationResult !== null &&
                      !validationResult.unavailable
                    }
                    warnings={validationResult?.warnings ?? []}
                  />

                  <div className="grid grid-cols-1 gap-4 pointer-coarse:gap-y-6 sm:grid-cols-2">
                    <label className="block">
                      <Label className="mb-2 block">
                        <HelpLabel
                          label={t("settings.lifecycleRuleGraceDays")}
                          help={t("settings.lifecycleRuleGraceDaysHelp")}
                        />
                      </Label>
                      <Input
                        id="settings-lifecycle-rule-grace-days"
                        {...integerInputProps}
                        min={0}
                        value={ruleSetDraft.graceDays}
                        onChange={(event) =>
                          setRuleSetDraft((prev) => ({
                            ...prev,
                            graceDays:
                              Number(sanitizeDigits(event.target.value)) || 0,
                          }))
                        }
                        placeholder="0"
                      />
                    </label>

                    <label className="block">
                      <Label className="mb-2 block">
                        <HelpLabel
                          label={t("settings.lifecycleRuleMaxTitlesPerRun")}
                          help={t("settings.lifecycleRuleMaxTitlesPerRunHelp")}
                        />
                      </Label>
                      <Input
                        id="settings-lifecycle-rule-max-titles-per-run"
                        {...integerInputProps}
                        min={1}
                        required={
                          validationResult?.declaredActions?.destructive ===
                          true
                        }
                        value={ruleSetDraft.maxTitlesPerRun ?? ""}
                        onChange={(event) => {
                          const digits = sanitizeDigits(event.target.value);
                          setRuleSetDraft((prev) => ({
                            ...prev,
                            maxTitlesPerRun:
                              digits === "" ? null : Number(digits),
                          }));
                        }}
                        placeholder={t(
                          "settings.lifecycleRuleMaxTitlesPerRunNone",
                        )}
                      />
                    </label>
                  </div>

                  <LifecycleRuleScheduleField
                    key={editorSessionKey}
                    idPrefix="settings-lifecycle-rule-form-schedule"
                    value={ruleSetDraft.schedule}
                    onChange={(schedule) =>
                      setRuleSetDraft((prev) => ({ ...prev, schedule }))
                    }
                    nextRunAt={editingNextRunAt}
                  />

                  <div>
                    <Label className="mb-2 block">
                      {t("settings.lifecycleRuleLibraries")}
                    </Label>
                    <p className="mb-2 text-xs text-muted-foreground">
                      {t("settings.lifecycleRuleLibrariesHelp")}
                    </p>
                    <LibrarySelect
                      idPrefix="settings-lifecycle-rule-library"
                      libraries={libraries}
                      selected={ruleSetDraft.libraryIds}
                      emptyLabel={t("settings.lifecycleRuleLibrariesAll")}
                      onChange={(libraryIds) =>
                        setRuleSetDraft((prev) => ({ ...prev, libraryIds }))
                      }
                    />
                  </div>
                </fieldset>

                <div className="flex flex-wrap gap-2 pointer-coarse:gap-y-3">
                  {editingSystemOwned ? null : editingRuleSetId ? (
                    <Button
                      id="settings-lifecycle-rule-save"
                      type="submit"
                      disabled={mutatingRuleSetId !== null || validating}
                    >
                      {mutatingRuleSetId !== null
                        ? t("label.saving")
                        : t("settings.lifecycleRuleUpdate")}
                    </Button>
                  ) : (
                    <>
                      <Button
                        id="settings-lifecycle-rule-save"
                        type="submit"
                        value={LIFECYCLE_CREATE_ENABLED}
                        disabled={mutatingRuleSetId !== null || validating}
                      >
                        {mutatingRuleSetId !== null
                          ? t("label.saving")
                          : t("label.createEnabled")}
                      </Button>
                      <Button
                        id="settings-lifecycle-rule-save-disabled"
                        type="submit"
                        variant="outline"
                        disabled={mutatingRuleSetId !== null || validating}
                      >
                        {t("label.createDisabled")}
                      </Button>
                    </>
                  )}
                  <Button
                    id="settings-lifecycle-rule-cancel"
                    type="button"
                    variant="secondary"
                    onClick={resetRuleSetDraft}
                  >
                    {editingSystemOwned ? t("label.close") : t("label.cancel")}
                  </Button>
                </div>
              </form>
            </CardContent>
          </Card>
        ) : null}

        {operationsPanels}
      </div>
      <GutterPanel
        id={LIFECYCLE_TEMPLATES_PANEL_ID}
        label={t("settings.lifecycleTemplateGallery")}
        {...sidePanelProps("templates")}
      >
        <LifecycleTemplateGallery
          onApply={(template) => {
            applyTemplate(template);
            closeSidePanel();
          }}
        />
      </GutterPanel>
      <GutterPanel
        id={LIFECYCLE_REFERENCE_PANEL_ID}
        label={t("settings.refLifecycleTitle")}
        {...sidePanelProps("reference")}
      >
        <LifecycleContextReference />
      </GutterPanel>
      {itemMenu.element}
    </div>
  );
}
