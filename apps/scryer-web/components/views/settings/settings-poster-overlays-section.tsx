import * as React from "react";
import { Tooltip as TooltipPrimitive } from "radix-ui";
import { Copy, Edit, Plus, RefreshCw, Trash2, Undo2 } from "lucide-react";

import { AddNewButton } from "@/components/common/add-new-button";
import { FacetTags } from "@/components/common/facet-select";
import { LoadingMark } from "@/components/common/loading-mark";
import { SettingsPosterOverlayTemplateEditor } from "@/components/views/settings/settings-poster-overlay-template-editor";
import { SettingsCollectionPosters } from "@/components/views/settings/settings-collection-posters";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import {
  Tooltip,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useTranslate } from "@/lib/context/translate-context";
import { useFacets } from "@/lib/facets/use-facets";
import { usePosterOverlayEpisodeMasters } from "@/lib/hooks/use-poster-overlays";
import { episodeStillFailureKey } from "@/lib/utils/overlay-error-message";
import type {
  PosterCountdownChoice,
  PosterCountdownStyle,
  OverlayLibrary,
  OverlayOverview,
  OverlayPreviewFacet,
  OverlayPreviewState,
  OverlaySample,
  OverlaySwitch,
  OverlayTemplate,
  OverlayTemplateDraft,
  OverlayTemplateShape,
  OverlayTemplateValidation,
  PosterPushTarget,
} from "@/lib/types/poster-overlays";
import { selectorId } from "@/lib/utils/dom-ids";

/** Radix Select forbids an empty value, so the built-in template needs a token. */
export const BUILTIN_TEMPLATE_VALUE = "__builtin__";

/** Built-in countdown styles share the select with custom templates. */
const COUNTDOWN_STYLE_PREFIX = "__style__:";

const COUNTDOWN_STYLE_KEYS: Record<PosterCountdownStyle, string> = {
  CORNER_RIBBON: "settings.overlays.countdownStyle.cornerRibbon",
  CORNER_RIBBON_LEFT: "settings.overlays.countdownStyle.cornerRibbonLeft",
  FLAG: "settings.overlays.countdownStyle.flag",
  BOOKMARK: "settings.overlays.countdownStyle.bookmark",
  BADGE: "settings.overlays.countdownStyle.badge",
};

const PANEL_CLASS =
  "overflow-hidden rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] shadow-[0_10px_24px_rgba(0,0,0,0.16)]";
const PANEL_HEADER_CLASS =
  "flex flex-wrap items-center justify-between gap-2 border-b border-[var(--scry-border3)] bg-[linear-gradient(180deg,rgba(255,255,255,0.035),rgba(255,255,255,0))] px-4 py-3";
const PANEL_TITLE_CLASS = "text-[15px] font-semibold text-[var(--scry-ink2)]";
// Same side padding as the header, so a panel's text lines up with its title.
const PANEL_BODY_CLASS = "p-4";
// One setting per row: what it does on the left, its control on the right.
const SETTING_ROW_CLASS = "flex justify-between gap-x-8 gap-y-3 px-4 py-3.5";
const SETTING_TEXT_CLASS = "min-w-0 max-w-[640px] space-y-1";
const MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";

/** The page's subpages: library templates, list collections, and sync settings. */
export type PosterOverlaysPane = "templates" | "collections" | "sync";

type SettingsPosterOverlaysSectionProps = {
  pane: PosterOverlaysPane;
  overview: OverlayOverview | null;
  loading: boolean;
  loadError: boolean;
  busy: boolean;
  canManage: boolean;
  onSetLibrary: (
    libraryId: string,
    enabled: boolean,
    templateId: string | null,
    episodesEnabled?: boolean,
    episodeTemplateId?: string | null,
  ) => void;
  /** Turning a switch on first shows its disk estimate and warning. */
  onRequestEnable: (library: OverlayLibrary, which: OverlaySwitch) => void;
  settingsDraft: { reconcileHours: string };
  setSettingsDraft: React.Dispatch<
    React.SetStateAction<{ reconcileHours: string }>
  >;
  onSaveSettings: (event: React.FormEvent<HTMLFormElement>) => void;
  onSetShowDeletionDates: (show: boolean) => void;
  pushTargets: PosterPushTarget[] | null;
  pushLoadError: boolean;
  pushBusy: boolean;
  onSetPush: (target: PosterPushTarget, enabled: boolean) => void;
  onRebuild: () => void;
  onRequestRevertAll: () => void;
  templateDraft: OverlayTemplateDraft | null;
  setTemplateDraft: React.Dispatch<
    React.SetStateAction<OverlayTemplateDraft | null>
  >;
  onStartTemplate: (shape: OverlayTemplateShape) => void;
  /** Edit the countdown in use: its saved template, or a copy of its style. */
  onCustomizeCountdown: () => void;
  onSetCountdown: (choice: PosterCountdownChoice) => void;
  onEditTemplate: (templateId: string) => void;
  /** Opens a new template with the SVG of `templateId`. */
  onDuplicateTemplate: (templateId: string) => void;
  onRequestDeleteTemplate: (templateId: string) => void;
  onSaveTemplate: (event: React.FormEvent<HTMLFormElement>) => void;
  onValidateTemplate: () => void;
  validation: OverlayTemplateValidation | null;
  preview: OverlayPreviewState;
  previewFacet: OverlayPreviewFacet;
  onPreviewFacetChange: (facet: OverlayPreviewFacet) => void;
  onShufflePreview: () => void;
  sample: OverlaySample;
  setSample: React.Dispatch<React.SetStateAction<OverlaySample>>;
  /** Each saved template drawn small, by id. */
  thumbnails: ReadonlyMap<string, string>;
};

export function SettingsPosterOverlaysSection({
  pane,
  overview,
  loading,
  loadError,
  busy,
  canManage,
  onSetLibrary,
  onRequestEnable,
  settingsDraft,
  setSettingsDraft,
  onSaveSettings,
  onSetShowDeletionDates,
  pushTargets,
  pushLoadError,
  pushBusy,
  onSetPush,
  onRebuild,
  onRequestRevertAll,
  templateDraft,
  setTemplateDraft,
  onStartTemplate,
  onCustomizeCountdown,
  onSetCountdown,
  onEditTemplate,
  onDuplicateTemplate,
  onRequestDeleteTemplate,
  onSaveTemplate,
  onValidateTemplate,
  validation,
  preview,
  previewFacet,
  onPreviewFacetChange,
  onShufflePreview,
  sample,
  thumbnails,
  setSample,
}: SettingsPosterOverlaysSectionProps) {
  const t = useTranslate();
  const { isVisible } = useFacets();

  // Collection posters load their own data, so they don't wait on the overview.
  if (pane === "collections") {
    return (
      <div id="settings-poster-overlays-section" className="space-y-5 text-sm">
        <SettingsCollectionPosters
          panelClass={PANEL_CLASS}
          headerClass={PANEL_HEADER_CLASS}
          titleClass={PANEL_TITLE_CLASS}
          bodyClass={PANEL_BODY_CLASS}
          mutedClass={MUTED_TEXT_CLASS}
        />
      </div>
    );
  }

  if (loading) {
    return <p className={MUTED_TEXT_CLASS}>{t("label.loading")}</p>;
  }
  if (loadError || !overview) {
    return (
      <p id="settings-poster-overlays-load-error" className="text-destructive">
        {t("settings.overlays.loadError")}
      </p>
    );
  }

  const { counts, libraries, templates, pass } = overview;
  const disabled = busy || !canManage;
  // A switch already on stays shown so it can be turned off.
  const showsEpisodeSwitch = (library: OverlayLibrary) =>
    library.episodesOffered || library.episodesEnabled;
  const episodesOffered = libraries.some(showsEpisodeSwitch);
  const posterTemplates = templates.filter(
    (template) => template.shape !== "EPISODE",
  );
  const episodeTemplates = templates.filter(
    (template) => template.shape === "EPISODE",
  );
  // Episode templates are offered while a facet with episodes is shown; a
  // library that already chose one keeps it listed.
  const episodeTemplatesOffered =
    isVisible("series") ||
    isVisible("anime") ||
    libraries.some((library) => library.episodeTemplateId !== null);
  const draftShape: OverlayTemplateShape | null = templateDraft
    ? (templateDraft.shape ?? "POSTER")
    : null;
  const editor = templateDraft ? (
    <SettingsPosterOverlayTemplateEditor
      overview={overview}
      draft={templateDraft}
      setDraft={setTemplateDraft}
      busy={busy}
      onSave={onSaveTemplate}
      onValidate={onValidateTemplate}
      validation={validation}
      preview={preview}
      previewFacet={previewFacet}
      onPreviewFacetChange={onPreviewFacetChange}
      onShufflePreview={onShufflePreview}
      sample={sample}
      setSample={setSample}
    />
  ) : null;

  return (
    <div id="settings-poster-overlays-section" className="space-y-5 text-sm">
      {pane === "sync" ? (
        <>
          <section className={PANEL_CLASS}>
            <div className={PANEL_HEADER_CLASS}>
              <h3 className={PANEL_TITLE_CLASS}>
                {t("settings.overlays.statusTitle")}
              </h3>
              <div className="flex flex-wrap gap-2">
                <Button
                  id="settings-poster-overlays-rebuild"
                  variant="secondary"
                  size="sm"
                  disabled={disabled}
                  onClick={onRebuild}
                >
                  <RefreshCw className="h-4 w-4" />
                  {t("settings.overlays.rebuild")}
                </Button>
                <Button
                  id="settings-poster-overlays-revert-all"
                  variant="destructive"
                  size="sm"
                  disabled={disabled || counts.rendered === 0}
                  onClick={onRequestRevertAll}
                >
                  <Undo2 className="h-4 w-4" />
                  {t("settings.overlays.revertAll")}
                </Button>
              </div>
            </div>
            <div className={PANEL_BODY_CLASS}>
              <p id="settings-poster-overlays-counts">
                {t("settings.overlays.counts", {
                  rendered: counts.rendered,
                  total: counts.enabledTitles,
                })}
                {counts.failed > 0 ? (
                  <span className="ml-2 text-destructive">
                    {t("settings.overlays.failedCount", {
                      count: counts.failed,
                    })}
                  </span>
                ) : null}
                {counts.noArtwork > 0 ? (
                  <span
                    id="settings-poster-overlays-no-artwork"
                    className={`ml-2 ${MUTED_TEXT_CLASS}`}
                  >
                    {t("settings.overlays.noArtworkCount", {
                      count: counts.noArtwork,
                    })}
                  </span>
                ) : null}
              </p>
              {pass.running ? (
                <p
                  id="settings-poster-overlays-pass"
                  className={`mt-1 ${MUTED_TEXT_CLASS}`}
                >
                  {t("settings.overlays.passRunning", {
                    processed: pass.processed,
                    total: pass.total,
                    rendered: pass.rendered,
                  })}
                </p>
              ) : pass.queued ? (
                <p
                  id="settings-poster-overlays-pass"
                  className={`mt-1 ${MUTED_TEXT_CLASS}`}
                >
                  {t("settings.overlays.passQueued")}
                </p>
              ) : null}
            </div>
          </section>

          <section className={PANEL_CLASS}>
            <div className={PANEL_HEADER_CLASS}>
              <h3 className={PANEL_TITLE_CLASS}>
                {t("settings.overlays.renderingTitle")}
              </h3>
            </div>
            <div
              className={`${SETTING_ROW_CLASS} items-center border-b border-[var(--scry-border3)]`}
            >
              <div className={SETTING_TEXT_CLASS}>
                <Label htmlFor="settings-poster-overlays-show-deletion-dates">
                  {t("settings.overlays.showDeletionDates")}
                </Label>
                <p className={`text-xs text-pretty ${MUTED_TEXT_CLASS}`}>
                  {t("settings.overlays.showDeletionDatesHelp")}
                </p>
              </div>
              <Switch
                id="settings-poster-overlays-show-deletion-dates"
                checked={overview.settings.showDeletionDates}
                disabled={disabled}
                onCheckedChange={onSetShowDeletionDates}
              />
            </div>
            <form
              id="settings-poster-overlays-settings-form"
              className={`${SETTING_ROW_CLASS} flex-col sm:flex-row sm:items-center`}
              onSubmit={onSaveSettings}
            >
              <div className={SETTING_TEXT_CLASS}>
                <Label htmlFor="settings-poster-overlays-reconcile">
                  {t("settings.overlays.reconcileHours")}
                </Label>
                <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
                  {t("settings.overlays.reconcileHelp")}
                </p>
              </div>
              <div className="flex shrink-0 items-center gap-2">
                <Input
                  id="settings-poster-overlays-reconcile"
                  type="number"
                  className="w-24"
                  min={0.25}
                  step={0.25}
                  value={settingsDraft.reconcileHours}
                  disabled={disabled}
                  onChange={(event) =>
                    setSettingsDraft((draft) => ({
                      ...draft,
                      reconcileHours: event.target.value,
                    }))
                  }
                />
                <Button
                  id="settings-poster-overlays-settings-save"
                  type="submit"
                  disabled={disabled}
                >
                  {t("label.save")}
                </Button>
              </div>
            </form>
          </section>

          <PushTargetsPanel
            targets={pushTargets}
            loadError={pushLoadError}
            disabled={disabled || pushBusy}
            onSetPush={onSetPush}
          />
        </>
      ) : (
        <>
          <section
            id="settings-poster-overlays-libraries"
            className={PANEL_CLASS}
          >
            <div className={PANEL_HEADER_CLASS}>
              <h3 className={PANEL_TITLE_CLASS}>
                {t("settings.overlays.librariesTitle")}
              </h3>
            </div>
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{t("settings.overlays.library")}</TableHead>
                  <TableHead>{t("settings.overlays.template")}</TableHead>
                  <TableHead className="w-[1%] whitespace-nowrap text-center">
                    {t("settings.overlays.enabled")}
                  </TableHead>
                  {episodesOffered ? (
                    <TableHead className="w-[1%] whitespace-nowrap text-center">
                      {t("settings.overlays.episodes")}
                    </TableHead>
                  ) : null}
                  {episodesOffered && episodeTemplatesOffered ? (
                    <TableHead>
                      {t("settings.overlays.episodeTemplate")}
                    </TableHead>
                  ) : null}
                </TableRow>
              </TableHeader>
              <TableBody>
                {libraries.map((library) => (
                  <TableRow
                    data-ui="settings-table-row"
                    key={library.libraryId}
                    id={selectorId(
                      "settings-poster-overlays-library",
                      library.libraryId,
                    )}
                  >
                    <TableCell>
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="font-medium text-[var(--scry-ink2)]">
                          {library.libraryName}
                        </span>
                        <FacetTags values={[library.facet]} emptyLabel={null} />
                      </div>
                    </TableCell>
                    <TableCell>
                      <Select
                        value={library.templateId ?? BUILTIN_TEMPLATE_VALUE}
                        disabled={disabled}
                        onValueChange={(value) =>
                          onSetLibrary(
                            library.libraryId,
                            library.enabled,
                            value === BUILTIN_TEMPLATE_VALUE ? null : value,
                          )
                        }
                      >
                        <SelectTrigger
                          id={selectorId(
                            "settings-poster-overlays-template",
                            library.libraryId,
                          )}
                          className="w-full max-w-[260px]"
                        >
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          <SelectItem
                            id={selectorId(
                              "settings-poster-overlays-template-option",
                              library.libraryId,
                              BUILTIN_TEMPLATE_VALUE,
                            )}
                            value={BUILTIN_TEMPLATE_VALUE}
                          >
                            {t("settings.overlays.builtinTemplate")}
                          </SelectItem>
                          {posterTemplates.map((template) => (
                            <SelectItem
                              key={template.id}
                              id={selectorId(
                                "settings-poster-overlays-template-option",
                                library.libraryId,
                                template.id,
                              )}
                              value={template.id}
                            >
                              {template.name}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </TableCell>
                    <TableCell className="text-center">
                      <Checkbox
                        id={selectorId(
                          "settings-poster-overlays-enabled",
                          library.libraryId,
                        )}
                        size="large"
                        aria-label={t("settings.overlays.enableFor", {
                          library: library.libraryName,
                        })}
                        checked={library.enabled}
                        disabled={disabled}
                        onCheckedChange={(checked) =>
                          checked === true
                            ? onRequestEnable(library, "posters")
                            : onSetLibrary(
                                library.libraryId,
                                false,
                                library.templateId,
                              )
                        }
                      />
                    </TableCell>
                    {episodesOffered ? (
                      <TableCell className="text-center">
                        {showsEpisodeSwitch(library) ? (
                          <Checkbox
                            id={selectorId(
                              "settings-poster-overlays-episodes",
                              library.libraryId,
                            )}
                            size="large"
                            aria-label={t("settings.overlays.episodesFor", {
                              library: library.libraryName,
                            })}
                            checked={library.episodesEnabled}
                            disabled={disabled}
                            onCheckedChange={(checked) =>
                              checked === true
                                ? onRequestEnable(library, "episodes")
                                : onSetLibrary(
                                    library.libraryId,
                                    library.enabled,
                                    library.templateId,
                                    false,
                                  )
                            }
                          />
                        ) : null}
                      </TableCell>
                    ) : null}
                    {episodesOffered && episodeTemplatesOffered ? (
                      <TableCell>
                        {showsEpisodeSwitch(library) ? (
                          <Select
                            value={
                              library.episodeTemplateId ??
                              BUILTIN_TEMPLATE_VALUE
                            }
                            disabled={disabled}
                            onValueChange={(value) =>
                              onSetLibrary(
                                library.libraryId,
                                library.enabled,
                                library.templateId,
                                undefined,
                                value === BUILTIN_TEMPLATE_VALUE ? null : value,
                              )
                            }
                          >
                            <SelectTrigger
                              id={selectorId(
                                "settings-poster-overlays-library-episode-template",
                                library.libraryId,
                              )}
                              aria-label={t(
                                "settings.overlays.episodeTemplateFor",
                                { library: library.libraryName },
                              )}
                              className="w-full max-w-[260px]"
                            >
                              <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                              <SelectItem
                                id={selectorId(
                                  "settings-poster-overlays-library-episode-template-option",
                                  library.libraryId,
                                  BUILTIN_TEMPLATE_VALUE,
                                )}
                                value={BUILTIN_TEMPLATE_VALUE}
                              >
                                {t("settings.overlays.builtinTemplate")}
                              </SelectItem>
                              {episodeTemplates.map((template) => (
                                <SelectItem
                                  key={template.id}
                                  id={selectorId(
                                    "settings-poster-overlays-library-episode-template-option",
                                    library.libraryId,
                                    template.id,
                                  )}
                                  value={template.id}
                                >
                                  {template.name}
                                </SelectItem>
                              ))}
                            </SelectContent>
                          </Select>
                        ) : null}
                      </TableCell>
                    ) : null}
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </section>

          <EpisodeStillsPanel libraries={libraries} />

          <section
            id="settings-poster-overlays-countdown"
            className={PANEL_CLASS}
          >
            <div className={PANEL_HEADER_CLASS}>
              <h3 className={PANEL_TITLE_CLASS}>
                {t("settings.overlays.countdownTitle")}
              </h3>
            </div>
            <div className={`${PANEL_BODY_CLASS} space-y-1.5`}>
              <Label htmlFor="settings-poster-overlays-countdown-template">
                {t("settings.overlays.countdownTemplate")}
              </Label>
              <div className="flex flex-wrap items-center gap-2">
                <Select
                  value={
                    overview.settings.countdownTemplateId ??
                    `${COUNTDOWN_STYLE_PREFIX}${overview.settings.countdownStyle}`
                  }
                  disabled={disabled}
                  onValueChange={(value) =>
                    onSetCountdown(
                      value.startsWith(COUNTDOWN_STYLE_PREFIX)
                        ? {
                            style: value.slice(
                              COUNTDOWN_STYLE_PREFIX.length,
                            ) as PosterCountdownStyle,
                          }
                        : { templateId: value },
                    )
                  }
                >
                  <SelectTrigger
                    id="settings-poster-overlays-countdown-template"
                    className="w-full max-w-[260px]"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {overview.countdownStyles.map(({ style }) => (
                      <SelectItem
                        key={style}
                        value={`${COUNTDOWN_STYLE_PREFIX}${style}`}
                      >
                        {t(COUNTDOWN_STYLE_KEYS[style])}
                      </SelectItem>
                    ))}
                    {posterTemplates.map((template) => (
                      <SelectItem key={template.id} value={template.id}>
                        {template.name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                {canManage ? (
                  <Button
                    id="settings-poster-overlays-countdown-customize"
                    variant="secondary"
                    size="sm"
                    disabled={disabled || templateDraft !== null}
                    onClick={onCustomizeCountdown}
                  >
                    <Edit className="h-4 w-4" />
                    {t("settings.overlays.customizeCountdown")}
                  </Button>
                ) : null}
              </div>
              <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
                {t("settings.overlays.countdownTemplateHelp")}
              </p>
            </div>
          </section>

          <TemplateListPanel
            shape="POSTER"
            templates={posterTemplates}
            thumbnails={thumbnails}
            canManage={canManage}
            disabled={disabled}
            drafting={templateDraft !== null}
            editor={draftShape === "POSTER" ? editor : null}
            onStart={() => onStartTemplate("POSTER")}
            onEdit={onEditTemplate}
            onDuplicate={onDuplicateTemplate}
            onRequestDelete={onRequestDeleteTemplate}
          />
          {episodeTemplatesOffered ? (
            <TemplateListPanel
              shape="EPISODE"
              templates={episodeTemplates}
              thumbnails={thumbnails}
              canManage={canManage}
              disabled={disabled}
              drafting={templateDraft !== null}
              editor={draftShape === "EPISODE" ? editor : null}
              onStart={() => onStartTemplate("EPISODE")}
              onEdit={onEditTemplate}
              onDuplicate={onDuplicateTemplate}
              onRequestDelete={onRequestDeleteTemplate}
            />
          ) : null}
        </>
      )}
    </div>
  );
}

type TemplateListPanelProps = {
  shape: OverlayTemplateShape;
  templates: readonly OverlayTemplate[];
  thumbnails: ReadonlyMap<string, string>;
  canManage: boolean;
  disabled: boolean;
  /** A template of either shape is open in the editor. */
  drafting: boolean;
  /** The editor, when the open template has this panel's shape. */
  editor: React.ReactNode;
  onStart: () => void;
  onEdit: (templateId: string) => void;
  onDuplicate: (templateId: string) => void;
  onRequestDelete: (templateId: string) => void;
};

/** The custom templates of one shape, with the editor when one is open. */
function TemplateListPanel({
  shape,
  templates,
  thumbnails,
  canManage,
  disabled,
  drafting,
  editor,
  onStart,
  onEdit,
  onDuplicate,
  onRequestDelete,
}: TemplateListPanelProps) {
  const t = useTranslate();
  const episode = shape === "EPISODE";
  const prefix = episode
    ? "settings-poster-overlays-episode-template"
    : "settings-poster-overlays-template";
  return (
    <section id={`${prefix}s`} className={PANEL_CLASS}>
      <div className={PANEL_HEADER_CLASS}>
        <h3 className={PANEL_TITLE_CLASS}>
          {t(
            episode
              ? "settings.overlays.episodeTemplatesTitle"
              : "settings.overlays.templatesTitle",
          )}
        </h3>
        {canManage && !drafting ? (
          <AddNewButton
            id={`${prefix}-new`}
            icon={Plus}
            label={t(
              episode
                ? "settings.overlays.newEpisodeTemplate"
                : "settings.overlays.newTemplate",
            )}
            onClick={onStart}
          />
        ) : null}
      </div>
      {templates.length > 0 ? (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>{t("settings.overlays.templateName")}</TableHead>
              <TableActionsHead />
            </TableRow>
          </TableHeader>
          <TableBody>
            {templates.map((template) => (
              <TableRow
                data-ui="settings-table-row"
                key={template.id}
                id={selectorId(`${prefix}-row`, template.id)}
                className={disabled ? undefined : "cursor-pointer"}
                onClick={(event) => {
                  if (
                    disabled ||
                    (event.target instanceof Element &&
                      event.target.closest(
                        "button, a, input, select, textarea, [role='button']",
                      ))
                  ) {
                    return;
                  }
                  onEdit(template.id);
                }}
              >
                <TableCell>
                  <div className="flex items-center gap-3">
                    <TemplateThumbnail
                      image={thumbnails.get(template.id)}
                      episode={episode}
                      name={template.name}
                    />
                    <span>{template.name}</span>
                  </div>
                </TableCell>
                <TableActionsCell>
                  <div className="flex items-center justify-center gap-1">
                    <IconButton
                      id={selectorId(`${prefix}-edit`, template.id)}
                      label={t("label.edit")}
                      tone="edit"
                      disabled={disabled}
                      onClick={() => onEdit(template.id)}
                    >
                      <Edit className="h-4 w-4" />
                    </IconButton>
                    <IconButton
                      id={selectorId(`${prefix}-duplicate`, template.id)}
                      label={t("settings.overlays.duplicateTemplate")}
                      tone="neutral"
                      disabled={disabled || drafting}
                      onClick={() => onDuplicate(template.id)}
                    >
                      <Copy className="h-4 w-4" />
                    </IconButton>
                    <IconButton
                      id={selectorId(`${prefix}-delete`, template.id)}
                      label={t("label.delete")}
                      tone="delete"
                      disabled={disabled}
                      onClick={() => onRequestDelete(template.id)}
                    >
                      <Trash2 className="h-4 w-4" />
                    </IconButton>
                  </div>
                </TableActionsCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      ) : editor ? null : (
        <p className={`${PANEL_BODY_CLASS} ${MUTED_TEXT_CLASS}`}>
          {t(
            episode
              ? "settings.overlays.noEpisodeTemplates"
              : "settings.overlays.noTemplates",
          )}
        </p>
      )}
      {editor}
    </section>
  );
}

/**
 * A saved template drawn small, enlarged while hovered or focused, or an
 * empty frame of its shape until it is drawn.
 */
function TemplateThumbnail({
  image,
  episode,
  name,
}: {
  image: string | undefined;
  episode: boolean;
  name: string;
}) {
  const frame = `shrink-0 overflow-hidden rounded-[4px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] ${
    episode ? "h-[54px] w-24" : "h-[60px] w-10"
  }`;
  if (!image) {
    return <span aria-hidden className={`block ${frame}`} />;
  }
  return (
    <TooltipProvider delayDuration={150}>
      <Tooltip>
        <TooltipTrigger asChild>
          <img
            src={image}
            alt={name}
            tabIndex={0}
            className={`${frame} cursor-zoom-in object-cover`}
          />
        </TooltipTrigger>
        <TooltipPrimitive.Portal>
          <TooltipPrimitive.Content
            side="right"
            align="center"
            sideOffset={12}
            collisionPadding={16}
            className="z-[90] overflow-hidden rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] shadow-2xl animate-in fade-in-0 zoom-in-95 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95"
          >
            <img
              src={image}
              alt=""
              className={
                episode ? "block h-[216px] w-[384px]" : "block h-[360px] w-60"
              }
            />
          </TooltipPrimitive.Content>
        </TooltipPrimitive.Portal>
      </Tooltip>
    </TooltipProvider>
  );
}

/**
 * Episode still progress for the libraries with episode overlays on. Mounted
 * only while the library pane is open and such a library exists, so the
 * failures are read then and never polled. The per-episode counts are read
 * only when the operator presses Count, once per press.
 */
function EpisodeStillsPanel({
  libraries,
}: {
  libraries: readonly OverlayLibrary[];
}) {
  const { filter } = useFacets();
  const switchedOn = React.useMemo(
    () =>
      filter(
        libraries.filter((library) => library.episodesEnabled),
        (library) => library.facet,
      ),
    [filter, libraries],
  );
  if (switchedOn.length === 0) {
    return null;
  }
  return <EpisodeStillsProgress libraries={switchedOn} />;
}

function EpisodeStillsProgress({
  libraries,
}: {
  libraries: readonly OverlayLibrary[];
}) {
  const t = useTranslate();
  const libraryIds = React.useMemo(
    () => libraries.map((library) => library.libraryId),
    [libraries],
  );
  const { failures, failuresError, counts, counting, countsError, count } =
    usePosterOverlayEpisodeMasters(libraryIds);
  return (
    <section
      id="settings-poster-overlays-episode-stills"
      className={PANEL_CLASS}
    >
      <div className={PANEL_HEADER_CLASS}>
        <h3 className={PANEL_TITLE_CLASS}>
          {t("settings.overlays.episodeStillsTitle")}
        </h3>
        <Button
          id="settings-poster-overlays-episode-stills-count"
          variant="secondary"
          size="sm"
          disabled={counting}
          aria-busy={counting}
          onClick={() => void count()}
        >
          {counting ? (
            <LoadingMark className="h-4 w-4" />
          ) : (
            <RefreshCw className="h-4 w-4" />
          )}
          {t(
            counting
              ? "settings.overlays.episodeStillsCounting"
              : "settings.overlays.episodeStillsCount",
          )}
        </Button>
      </div>
      <div className={`${PANEL_BODY_CLASS} space-y-3`}>
        {failuresError ? (
          <p className="text-destructive">
            {t("settings.overlays.episodeStillsLoadError")}
          </p>
        ) : null}
        {countsError ? (
          <p className="text-destructive">
            {t("settings.overlays.episodeStillsCountError")}
          </p>
        ) : null}
        <ul className="divide-y divide-[var(--scry-border3)]">
          {libraries.map((library) => {
            const failed = failures.get(library.libraryId);
            const counted = counts?.get(library.libraryId);
            return (
              <li
                key={library.libraryId}
                id={selectorId(
                  "settings-poster-overlays-episode-stills",
                  library.libraryId,
                )}
                className="space-y-0.5 py-2"
              >
                <span className="font-medium text-[var(--scry-ink2)]">
                  {library.libraryName}
                </span>
                {failed && failed.failed > 0 ? (
                  <p className="text-xs text-destructive">
                    {t("settings.overlays.episodeStillsFailed", {
                      count: failed.failed,
                      reason: t(
                        episodeStillFailureKey(failed.topFailureReason),
                      ),
                    })}
                  </p>
                ) : failed ? (
                  <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
                    {t("settings.overlays.episodeStillsNoFailures")}
                  </p>
                ) : null}
                {counted ? (
                  <p className="text-xs">
                    {t("settings.overlays.episodeStillsCounts", {
                      withFile: counted.withFile,
                      ready: counted.ready,
                      pending: counted.pending,
                    })}
                  </p>
                ) : null}
              </li>
            );
          })}
        </ul>
      </div>
    </section>
  );
}

const PUSH_PROVIDER_NAMES: Record<PosterPushTarget["provider"], string> = {
  PLEX: "Plex",
  JELLYFIN: "Jellyfin",
  EMBY: "Emby",
};

/** One push switch per media server connection, with how many posters are
 *  current there, changed there, or failed. */
function PushTargetsPanel({
  targets,
  loadError,
  disabled,
  onSetPush,
}: {
  targets: PosterPushTarget[] | null;
  loadError: boolean;
  disabled: boolean;
  onSetPush: (target: PosterPushTarget, enabled: boolean) => void;
}) {
  const t = useTranslate();
  return (
    <section id="settings-poster-overlays-push" className={PANEL_CLASS}>
      <div className={PANEL_HEADER_CLASS}>
        <h3 className={PANEL_TITLE_CLASS}>
          {t("settings.overlays.pushTitle")}
        </h3>
      </div>
      <div className={`${PANEL_BODY_CLASS} space-y-3`}>
        {targets && targets.length > 0 ? (
          <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
            {t("settings.overlays.pushHelp")}
          </p>
        ) : null}
        {loadError ? (
          <p
            id="settings-poster-overlays-push-load-error"
            className="text-destructive"
          >
            {t("settings.overlays.pushLoadError")}
          </p>
        ) : targets === null ? (
          <p className={MUTED_TEXT_CLASS}>{t("label.loading")}</p>
        ) : targets.length === 0 ? (
          <p
            id="settings-poster-overlays-push-empty"
            className={MUTED_TEXT_CLASS}
          >
            {t("settings.overlays.pushNoServers")}
          </p>
        ) : (
          <ul className="divide-y divide-[var(--scry-border3)]">
            {targets.map((target) => (
              <li
                key={target.connectionId}
                id={selectorId(
                  "settings-poster-overlays-push-target",
                  target.connectionId,
                )}
                className="flex flex-wrap items-center justify-between gap-3 py-2"
              >
                <div className="min-w-0 space-y-0.5">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-medium text-[var(--scry-ink2)]">
                      {target.displayName}
                    </span>
                    <span className={MUTED_TEXT_CLASS}>
                      {PUSH_PROVIDER_NAMES[target.provider]}
                    </span>
                    {target.silo ? (
                      <Badge tone="positive">
                        {t("settings.overlays.pushSilo")}
                      </Badge>
                    ) : null}
                  </div>
                  {!target.available ? (
                    <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
                      {t("settings.overlays.pushUnavailable")}
                    </p>
                  ) : null}
                  {target.enabled ||
                  target.pushed + target.changed + target.failed > 0 ? (
                    <p
                      id={selectorId(
                        "settings-poster-overlays-push-counts",
                        target.connectionId,
                      )}
                      className="text-xs"
                    >
                      {t("settings.overlays.pushCounts", {
                        count: target.pushed,
                      })}
                      {target.changed > 0 ? (
                        <span className={`ml-2 ${MUTED_TEXT_CLASS}`}>
                          {t("settings.overlays.pushChangedCount", {
                            count: target.changed,
                          })}
                        </span>
                      ) : null}
                      {target.failed > 0 ? (
                        <span className="ml-2 text-destructive">
                          {t("settings.overlays.pushFailedCount", {
                            count: target.failed,
                          })}
                        </span>
                      ) : null}
                    </p>
                  ) : null}
                  {target.itemBadges.map((items) => (
                    <p
                      key={items.kind}
                      id={selectorId(
                        "settings-poster-overlays-push-items",
                        `${target.connectionId}-${items.kind.toLowerCase()}`,
                      )}
                      className="text-xs"
                    >
                      <span className={MUTED_TEXT_CLASS}>
                        {t(
                          items.kind === "SEASON"
                            ? "settings.overlays.pushItemSeasons"
                            : "settings.overlays.pushItemEpisodes",
                        )}
                      </span>{" "}
                      {t("settings.overlays.pushItemBadged", {
                        count: items.badged,
                      })}
                      {items.unsupported > 0 ? (
                        <span className={`ml-2 ${MUTED_TEXT_CLASS}`}>
                          {t("settings.overlays.pushItemUnsupported", {
                            count: items.unsupported,
                          })}
                        </span>
                      ) : null}
                      {items.skipped > 0 ? (
                        <span className={`ml-2 ${MUTED_TEXT_CLASS}`}>
                          {t("settings.overlays.pushItemSkipped", {
                            count: items.skipped,
                          })}
                        </span>
                      ) : null}
                      {items.changed > 0 ? (
                        <span className={`ml-2 ${MUTED_TEXT_CLASS}`}>
                          {t("settings.overlays.pushChangedCount", {
                            count: items.changed,
                          })}
                        </span>
                      ) : null}
                      {items.failed > 0 ? (
                        <span className="ml-2 text-destructive">
                          {t("settings.overlays.pushFailedCount", {
                            count: items.failed,
                          })}
                        </span>
                      ) : null}
                    </p>
                  ))}
                </div>
                <label className="flex shrink-0 items-center gap-3">
                  <Checkbox
                    id={selectorId(
                      "settings-poster-overlays-push",
                      target.connectionId,
                    )}
                    size="large"
                    aria-label={t("settings.overlays.pushFor", {
                      server: target.displayName,
                    })}
                    checked={target.enabled}
                    disabled={
                      disabled || (!target.enabled && !target.available)
                    }
                    onCheckedChange={(checked) =>
                      onSetPush(target, checked === true)
                    }
                  />
                  <span className="text-sm font-medium text-[var(--scry-ink2)]">
                    {t("label.enabled")}
                  </span>
                </label>
              </li>
            ))}
          </ul>
        )}
      </div>
    </section>
  );
}
