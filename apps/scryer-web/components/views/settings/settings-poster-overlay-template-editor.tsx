import * as React from "react";
import { ChevronDown, Plus, Shuffle, CircleMinus } from "lucide-react";

import { ColorField } from "@/components/common/color-picker-popover";
import { InfoHelp } from "@/components/common/info-help";
import { LazyCodeEditor } from "@/components/common/lazy-code-editor";
import { LoadingMark } from "@/components/common/loading-mark";
import { TemplateTokenInput } from "@/components/common/template-token-input";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { Translate } from "@/components/root/types";
import { countryName } from "@/lib/constants/countries";
import { useTranslate } from "@/lib/context/translate-context";
import { useFacets } from "@/lib/facets/use-facets";
import type {
  OverlayOverview,
  OverlayPreviewFacet,
  OverlayPreviewState,
  OverlaySample,
  OverlaySampleOption,
  OverlaySampleOptions,
  OverlayTemplateDraft,
  OverlayTemplateValidation,
  PosterCountdownStyle,
} from "@/lib/types/poster-overlays";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  matchOverlayFields,
  overlayFieldAtCursor,
  splitOverlayText,
} from "@/lib/utils/overlay-text-template";
import {
  BIT_DEPTHS,
  CODE_CONDITION_FIELDS,
  NAME_CONDITION_FIELDS,
  RATING_SOURCES,
  badgeKind,
  badgeKindsFor,
  canvasSize,
  clampElement,
  codeToken,
  conditionFieldsFor,
  contentRatingCountry,
  contentRatingToken,
  editionToken,
  genreToken,
  elementBounds,
  formatBadgeCondition,
  isContentRatingField,
  narrowedConditions,
  newElement,
  parseBadgeCondition,
  parseOverlay,
  ratingField,
  serializeOverlay,
  type BadgeCondition,
  type ConditionField,
  type OverlayBadgeKind,
  type OverlayCanvasShape,
  type OverlayElement,
  type OverlayRatingLayout,
  type OverlayRatings,
  type OverlayStackDirection,
  type OverlayTextAlign,
  type RatingSourceToken,
} from "@/lib/utils/poster-overlay-builder";
import { ratingSourceInfo } from "@/lib/utils/title-ratings";

/** Radix Select forbids an empty value, so "no value" needs a token. */
const NONE_VALUE = "__none__";

const MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";
const SUBPANEL_CLASS =
  "rounded-[12px] border border-[var(--scry-border3)] bg-[rgba(255,255,255,0.02)] p-3";

/** Index-based keys keep the selection stable across re-parses of the SVG. */
function indexKeys(): () => string {
  let next = 0;
  return () => String(next++);
}

/** The name of each built-in countdown style. */
export const COUNTDOWN_STYLE_KEYS: Record<PosterCountdownStyle, string> = {
  CORNER_RIBBON: "settings.overlays.countdownStyle.cornerRibbon",
  CORNER_RIBBON_LEFT: "settings.overlays.countdownStyle.cornerRibbonLeft",
  FLAG: "settings.overlays.countdownStyle.flag",
  BOOKMARK: "settings.overlays.countdownStyle.bookmark",
  BADGE: "settings.overlays.countdownStyle.badge",
};

/** The name of each countdown style as an episode template draws it, along the landscape image. */
export const EPISODE_COUNTDOWN_STYLE_KEYS: Record<
  PosterCountdownStyle,
  string
> = {
  ...COUNTDOWN_STYLE_KEYS,
  CORNER_RIBBON: "settings.overlays.episodeCountdownStyle.band",
  CORNER_RIBBON_LEFT:
    "settings.overlays.episodeCountdownStyle.cornerRibbonLeft",
};

type SettingsPosterOverlayTemplateEditorProps = {
  overview: OverlayOverview;
  draft: OverlayTemplateDraft;
  setDraft: React.Dispatch<React.SetStateAction<OverlayTemplateDraft | null>>;
  busy: boolean;
  onSave: (event: React.FormEvent<HTMLFormElement>) => void;
  onValidate: () => void;
  validation: OverlayTemplateValidation | null;
  preview: OverlayPreviewState;
  previewFacet: OverlayPreviewFacet;
  onPreviewFacetChange: (facet: OverlayPreviewFacet) => void;
  onShufflePreview: () => void;
  sample: OverlaySample;
  setSample: React.Dispatch<React.SetStateAction<OverlaySample>>;
  /** Puts the shipped SVG and countdown of the default episode template in the draft. */
  onResetToShipped: () => void;
};

export function SettingsPosterOverlayTemplateEditor({
  overview,
  draft,
  setDraft,
  busy,
  onSave,
  onValidate,
  validation,
  preview,
  previewFacet,
  onPreviewFacetChange,
  onShufflePreview,
  sample,
  setSample,
  onResetToShipped,
}: SettingsPosterOverlayTemplateEditorProps) {
  const t = useTranslate();
  const shape: OverlayCanvasShape = draft.shape ?? "POSTER";
  const elements = React.useMemo(
    () => parseOverlay(draft.svg, indexKeys(), shape),
    [draft.svg, shape],
  );
  const [selected, setSelected] = React.useState(0);
  const [svgOpen, setSvgOpen] = React.useState(false);
  const [addOpen, setAddOpen] = React.useState(false);
  // The name is checked once a save is tried, and the field says so.
  const [saveTried, setSaveTried] = React.useState(false);
  const nameInputRef = React.useRef<HTMLInputElement>(null);
  const nameMissing = saveTried && !draft.name.trim();
  const submit = (event: React.FormEvent<HTMLFormElement>) => {
    setSaveTried(true);
    if (!draft.name.trim()) {
      event.preventDefault();
      nameInputRef.current?.focus();
      return;
    }
    onSave(event);
  };

  const selectedIndex =
    elements && elements.length > 0
      ? Math.min(selected, elements.length - 1)
      : -1;
  const selectedElement =
    selectedIndex >= 0 ? (elements?.[selectedIndex] ?? null) : null;

  const writeElements = React.useCallback(
    (next: OverlayElement[]) => {
      setDraft((current) =>
        current ? { ...current, svg: serializeOverlay(next, shape) } : current,
      );
    },
    [setDraft, shape],
  );

  const updateElement = React.useCallback(
    (index: number, patch: Partial<OverlayElement>, clamp = false) => {
      if (!elements) {
        return;
      }
      writeElements(
        elements.map((element, position) => {
          if (position !== index) {
            return element;
          }
          const next = { ...element, ...patch };
          return clamp ? clampElement(next, shape) : next;
        }),
      );
    },
    [elements, shape, writeElements],
  );

  const addElement = (kind: OverlayBadgeKind) => {
    const next = [
      ...(elements ?? []),
      newElement(kind, String(elements?.length ?? 0), shape),
    ];
    writeElements(next);
    setSelected(next.length - 1);
  };

  const removeElement = (index: number) => {
    if (!elements) {
      return;
    }
    writeElements(elements.filter((_, position) => position !== index));
    setSelected(Math.max(0, index - 1));
  };

  const chipTextFields = React.useMemo(
    () =>
      describeTextFields(
        overview.templateFields,
        shape,
        overview.sampleOptions,
        sample,
        t,
      ),
    [overview.sampleOptions, overview.templateFields, sample, shape, t],
  );

  const kindLabel = (kind: OverlayBadgeKind): string => {
    switch (kind) {
      case "resolution":
        return t("settings.overlays.badgeKindResolution");
      case "hdr":
        return t("settings.overlays.badgeKindHdr");
      case "audio":
        return t("settings.overlays.badgeKindAudio");
      case "edition":
        return t("settings.overlays.badgeKindEdition");
      case "genre":
        return t("settings.overlays.badgeKindGenre");
      case "contentRating":
        return t("settings.overlays.badgeKindContentRating");
      case "network":
        return t("settings.overlays.badgeKindNetwork");
      case "studio":
        return t("settings.overlays.badgeKindStudio");
      case "streamingOriginal":
        return t("settings.overlays.badgeKindStreamingOriginal");
      case "aspectRatio":
        return t("settings.overlays.badgeKindAspectRatio");
      case "frameRate":
        return t("settings.overlays.badgeKindFrameRate");
      case "bitDepth":
        return t("settings.overlays.badgeKindBitDepth");
      case "status":
        return t("settings.overlays.badgeKindStatus");
      case "codec":
        return t("settings.overlays.badgeKindCodec");
      case "source":
        return t("settings.overlays.badgeKindSource");
      case "ratings":
        return t("settings.overlays.badgeKindRatings");
      default:
        return t("settings.overlays.badgeKindCustom");
    }
  };

  return (
    <form
      id="settings-poster-overlays-template-form"
      className="space-y-4 border-t border-[var(--scry-border3)] p-4"
      onSubmit={submit}
      noValidate
    >
      <div className="flex flex-wrap items-start gap-4">
        <div className="min-w-[220px] flex-1 space-y-1.5">
          <Label htmlFor="settings-poster-overlays-template-name">
            {t("settings.overlays.templateName")}
          </Label>
          <Input
            id="settings-poster-overlays-template-name"
            ref={nameInputRef}
            value={draft.name}
            disabled={busy}
            aria-invalid={nameMissing || undefined}
            aria-describedby={
              nameMissing
                ? "settings-poster-overlays-template-name-error"
                : undefined
            }
            onChange={(event) =>
              setDraft((current) =>
                current ? { ...current, name: event.target.value } : current,
              )
            }
          />
          {nameMissing ? (
            <p
              id="settings-poster-overlays-template-name-error"
              className="text-sm text-destructive"
            >
              {t("settings.overlays.templateNameRequired")}
            </p>
          ) : null}
        </div>
        {/* Poster and episode templates each draw a countdown of their own. */}
        <div className="w-full space-y-1.5 sm:w-[240px]">
          <div className="flex items-center gap-1">
            <Label htmlFor="settings-poster-overlays-template-countdown">
              {t("settings.overlays.countdownTitle")}
            </Label>
            <InfoHelp
              text={t("settings.overlays.templateCountdownHelp")}
              ariaLabel={t("settings.overlays.countdownTitle")}
            />
          </div>
          <Select
            value={
              draft.countdownStyle ?? overview.countdownStyles[0]?.style ?? ""
            }
            disabled={busy}
            onValueChange={(value) =>
              setDraft((current) =>
                current
                  ? {
                      ...current,
                      countdownStyle: value as PosterCountdownStyle,
                    }
                  : current,
              )
            }
          >
            <SelectTrigger id="settings-poster-overlays-template-countdown">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {overview.countdownStyles.map(({ style }) => (
                <SelectItem
                  key={style}
                  id={`settings-poster-overlays-template-countdown-option-${style.toLowerCase()}`}
                  value={style}
                >
                  {t(
                    (shape === "EPISODE"
                      ? EPISODE_COUNTDOWN_STYLE_KEYS
                      : COUNTDOWN_STYLE_KEYS)[style],
                  )}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(260px,340px)]">
        <div className="min-w-0 space-y-4">
          {elements ? (
            <>
              <div className="space-y-2">
                <ul
                  id="settings-poster-overlays-badges"
                  className="flex flex-wrap items-center gap-2"
                  aria-label={t("settings.overlays.badges")}
                >
                  {elements.map((element, index) => (
                    <li key={element.key}>
                      <button
                        type="button"
                        id={selectorId(
                          "settings-poster-overlays-badge",
                          String(index),
                        )}
                        aria-pressed={index === selectedIndex}
                        className={`rounded-[10px] border px-3 py-1.5 text-left text-xs transition-colors ${
                          index === selectedIndex
                            ? "border-[var(--scry-accent,#5b64ff)] bg-[rgba(91,100,255,0.16)] text-[var(--scry-ink2)]"
                            : "border-[var(--scry-border3)] text-[var(--scry-muted3)] hover:text-[var(--scry-ink2)]"
                        }`}
                        onClick={() => setSelected(index)}
                      >
                        <span className="font-semibold">
                          {kindLabel(badgeKind(element))}
                        </span>
                        <BadgeChipDetail
                          element={element}
                          sampleOptions={overview.sampleOptions}
                          textFields={chipTextFields}
                        />
                      </button>
                    </li>
                  ))}
                  <li>
                    <Popover open={addOpen} onOpenChange={setAddOpen}>
                      <PopoverTrigger asChild>
                        <button
                          type="button"
                          id="settings-poster-overlays-add-badge"
                          disabled={busy}
                          className="touch-target inline-flex items-center gap-1.5 rounded-[10px] border border-dashed border-[var(--scry-border3)] px-3 py-1.5 text-xs font-semibold text-[var(--scry-accent)] transition-colors hover:border-[var(--scry-accent)] hover:bg-[rgba(var(--scry-accent-rgb),0.08)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)] disabled:pointer-events-none disabled:opacity-50"
                        >
                          <Plus className="size-3.5" />
                          {t("settings.overlays.addBadge")}
                        </button>
                      </PopoverTrigger>
                      <PopoverContent align="start" className="w-56 p-1">
                        <ul
                          className="flex flex-col"
                          aria-label={t("settings.overlays.addBadge")}
                        >
                          {badgeKindsFor(shape).map((kind) => (
                            <li key={kind}>
                              <button
                                type="button"
                                id={selectorId(
                                  "settings-poster-overlays-add-badge",
                                  kind,
                                )}
                                className="flex w-full items-center gap-2 rounded-md px-2.5 py-2 text-left text-sm text-[var(--scry-ink2)] transition-colors hover:bg-[var(--scry-hover)] focus-visible:bg-[var(--scry-hover)] focus-visible:outline-none"
                                onClick={() => {
                                  addElement(kind);
                                  setAddOpen(false);
                                }}
                              >
                                <Plus className="size-3.5 text-[var(--scry-accent)]" />
                                {kindLabel(kind)}
                              </button>
                            </li>
                          ))}
                        </ul>
                      </PopoverContent>
                    </Popover>
                  </li>
                </ul>
                {elements.length === 0 ? (
                  <p className={MUTED_TEXT_CLASS}>
                    {t("settings.overlays.noBadges")}
                  </p>
                ) : null}
              </div>

              {selectedElement ? (
                <BadgeFields
                  key={selectedElement.key}
                  element={selectedElement}
                  index={selectedIndex}
                  busy={busy}
                  title={kindLabel(badgeKind(selectedElement))}
                  sampleOptions={overview.sampleOptions}
                  templateFields={overview.templateFields}
                  shape={shape}
                  sample={sample}
                  conditionFields={conditionFieldsFor(shape)}
                  onChange={(patch, clamp) =>
                    updateElement(selectedIndex, patch, clamp)
                  }
                  onRemove={() => removeElement(selectedIndex)}
                />
              ) : null}
            </>
          ) : (
            <div
              id="settings-poster-overlays-unsupported"
              className={`${SUBPANEL_CLASS} space-y-2`}
            >
              <p>{t("settings.overlays.unsupportedTemplate")}</p>
              <Button
                id="settings-poster-overlays-reset-shipped"
                type="button"
                variant="secondary"
                size="sm"
                disabled={busy}
                // Starts again from its shape's default template as it
                // ships, which is read when it is needed.
                onClick={onResetToShipped}
              >
                {t("settings.overlays.resetToShipped")}
              </Button>
            </div>
          )}

          <Collapsible open={svgOpen || !elements} onOpenChange={setSvgOpen}>
            {elements ? (
              <CollapsibleTrigger asChild>
                <button
                  id="settings-poster-overlays-svg-toggle"
                  type="button"
                  className={`flex items-center gap-1 text-xs ${MUTED_TEXT_CLASS} hover:text-[var(--scry-ink2)]`}
                >
                  <ChevronDown
                    className={`size-3.5 transition-transform ${svgOpen ? "" : "-rotate-90"}`}
                  />
                  {t("settings.overlays.editAsSvg")}
                </button>
              </CollapsibleTrigger>
            ) : null}
            <CollapsibleContent className="mt-2 space-y-3">
              <div className="space-y-1.5">
                <Label htmlFor="settings-poster-overlays-template-svg-content">
                  {t("settings.overlays.templateSvg")}
                </Label>
                <LazyCodeEditor
                  id="settings-poster-overlays-template-svg"
                  language="xml"
                  value={draft.svg}
                  readOnly={busy}
                  minLines={14}
                  maxLines={32}
                  onChange={(svg) =>
                    setDraft((current) =>
                      current ? { ...current, svg } : current,
                    )
                  }
                />
                <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
                  {t("settings.overlays.templateFormatVersion", {
                    version: overview.templateSpecVersion,
                  })}
                </p>
              </div>
              <div className="space-y-1.5">
                <span className="text-xs font-medium text-[var(--scry-ink2)]">
                  {t("settings.overlays.templateFieldsTitle")}
                </span>
                <ul
                  id="settings-poster-overlays-template-fields"
                  className="flex flex-wrap gap-1.5"
                >
                  {overview.templateFields.map((field) => (
                    <li key={field}>
                      <code className="rounded-md border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-1.5 py-0.5 font-[family-name:var(--font-code)] text-[11px] text-[var(--scry-muted2)]">
                        {`{{${field}}}`}
                      </code>
                    </li>
                  ))}
                </ul>
              </div>
            </CollapsibleContent>
          </Collapsible>
        </div>

        <PreviewPanel
          elements={elements}
          selectedIndex={selectedIndex}
          onSelect={setSelected}
          onMove={(index, x, y) => updateElement(index, { x, y }, true)}
          preview={preview}
          previewFacet={previewFacet}
          onPreviewFacetChange={onPreviewFacetChange}
          onShufflePreview={onShufflePreview}
          sample={sample}
          setSample={setSample}
          overview={overview}
          shape={shape}
          busy={busy}
        />
      </div>

      {validation ? (
        <p
          id="settings-poster-overlays-template-validation"
          className={validation.valid ? "text-emerald-500" : "text-destructive"}
        >
          {validation.valid
            ? t("settings.overlays.templateValid")
            : validation.error}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-2">
        <Button
          id="settings-poster-overlays-template-save"
          type="submit"
          disabled={busy}
        >
          {t("label.save")}
        </Button>
        <Button
          id="settings-poster-overlays-template-validate"
          type="button"
          variant="secondary"
          disabled={busy}
          onClick={onValidate}
        >
          {t("settings.overlays.validate")}
        </Button>
        {draft.isDefault ? (
          <Button
            id="settings-poster-overlays-template-reset-shipped"
            type="button"
            variant="secondary"
            disabled={busy}
            onClick={onResetToShipped}
          >
            {t("settings.overlays.resetToShipped")}
          </Button>
        ) : null}
        <Button
          id="settings-poster-overlays-template-cancel"
          type="button"
          variant="ghost"
          disabled={busy}
          onClick={() => setDraft(null)}
        >
          {t("label.cancel")}
        </Button>
      </div>
    </form>
  );
}

type OverlayTextField = {
  field: string;
  label: string;
  /** What the field writes for the sample, or its name when nothing does. */
  sampleText: string;
};

/** What tells two badges of the same kind apart: a custom badge's text as the
 *  sample fills it, a content rating's country, or the values a condition is
 *  narrowed to. */
function BadgeChipDetail({
  element,
  sampleOptions,
  textFields,
}: {
  element: OverlayElement;
  sampleOptions: OverlaySampleOptions;
  textFields: readonly OverlayTextField[];
}) {
  const t = useTranslate();
  const kind = badgeKind(element);
  const detail =
    kind === "custom"
      ? overlayTextWithSamples(element.text, textFields)
      : [
          ...(kind === "contentRating" ? contentRatingCountries(element) : []),
          ...narrowedConditions(element.showWhen).flatMap(({ field, values }) =>
            values.map(
              (value) =>
                conditionOptions(field, sampleOptions, t)?.find(
                  (option) => option.value === value,
                )?.name ?? (field === "country" ? regionLabel(value) : value),
            ),
          ),
        ].join(", ");
  return detail ? <span className="ml-1.5 opacity-80">{detail}</span> : null;
}

/** A country code from a condition as the interface language names it. */
function regionLabel(code: string): string {
  return /^[a-z]{2}$/i.test(code)
    ? countryName(
        code.toUpperCase(),
        document.documentElement.lang || undefined,
      )
    : code;
}

/** The country whose rating a content rating badge shows. */
function contentRatingCountries(element: OverlayElement): string[] {
  const field = element.showWhen.split(/[=;]/, 1)[0]?.trim() ?? "";
  return isContentRatingField(field)
    ? [regionLabel(contentRatingCountry(field))]
    : [];
}

/** A badge's text with each placeholder replaced by what it stands for. */
function overlayTextWithSamples(
  text: string,
  textFields: readonly OverlayTextField[],
): string {
  const samples = new Map(
    textFields.map((entry) => [entry.field, entry.sampleText]),
  );
  return splitOverlayText(text, new Set(samples.keys()))
    .map((segment) =>
      segment.isToken
        ? (samples.get(segment.text.slice(2, -2).trim()) ?? segment.text)
        : segment.text,
    )
    .join("");
}

/**
 * The fields a badge's text can show in a template of `shape`, each described
 * by what it is and what it writes for the sample, or for its best value where
 * the sample leaves it empty. An episode has no status, ratings or deletion
 * countdown of its own.
 */
function describeTextFields(
  templateFields: readonly string[],
  shape: OverlayCanvasShape,
  options: OverlaySampleOptions,
  sample: OverlaySample,
  t: Translate,
): OverlayTextField[] {
  const pick = (values: readonly OverlaySampleOption[], token: string) =>
    values.find((value) => value.token === token) ?? values[0];
  const pair = (
    name: string,
    labelName: string,
    kind: string,
    option: OverlaySampleOption | undefined,
  ): [string, [string, string | undefined]][] => [
    [labelName, [kind, option?.label]],
    [name, [kind, option?.token]],
  ];
  const edition = sample.edition.trim() || "Extended";
  const days = sample.lifecycleDaysLeft || "3";
  const countdown = t("settings.overlays.badgeKindCountdown");
  const described = new Map<string, [kind: string, example?: string]>([
    ...pair(
      "resolution",
      "resolution_label",
      t("settings.overlays.badgeKindResolution"),
      pick(options.resolutions, sample.resolution),
    ),
    ...pair(
      "hdr",
      "hdr_label",
      t("settings.overlays.badgeKindHdr"),
      pick(options.hdr, sample.hdr),
    ),
    ...pair(
      "audio_codec",
      "audio_label",
      t("settings.overlays.badgeKindAudio"),
      pick(options.audio, sample.audio),
    ),
    [
      "audio_channels",
      [
        t("settings.overlays.sampleChannels"),
        sample.audioChannels || options.audioChannels[0],
      ],
    ],
    ...pair(
      "video_codec",
      "video_codec_label",
      t("settings.overlays.badgeKindCodec"),
      pick(options.videoCodec, sample.videoCodec),
    ),
    ...pair(
      "source",
      "source_label",
      t("settings.overlays.badgeKindSource"),
      pick(options.source, sample.source),
    ),
    ...pair(
      "edition",
      "edition_label",
      t("settings.overlays.badgeKindEdition"),
      { token: editionToken(edition), label: edition.toUpperCase() },
    ),
    ...pair(
      "aspect_ratio",
      "aspect_ratio_label",
      t("settings.overlays.badgeKindAspectRatio"),
      pick(options.aspectRatio, "2.39"),
    ),
    ["frame_rate", [t("settings.overlays.badgeKindFrameRate"), "23.976"]],
    ["bit_depth", [t("settings.overlays.badgeKindBitDepth"), "10"]],
  ]);
  if (shape === "POSTER") {
    for (const [field, value] of pair(
      "series_status",
      "series_status_label",
      t("settings.overlays.badgeKindStatus"),
      pick(options.seriesStatus, sample.seriesStatus),
    )) {
      described.set(field, value);
    }
    for (const source of RATING_SOURCES) {
      described.set(ratingField(source.token), [
        `${t("settings.overlays.badgeKindRatings")} · ${source.label}`,
      ]);
    }
    const genres = sample.genre
      .split(",")
      .map((name) => name.trim())
      .filter((name) => genreToken(name).length > 0);
    const genreKind = t("settings.overlays.badgeKindGenre");
    described.set("genre_label", [genreKind, genres[0]]);
    described.set("genres_label", [genreKind, genres.slice(0, 3).join(" / ")]);
    described.set("genre", [genreKind, genres.map(genreToken).join(",")]);
    const contentRating = t("settings.overlays.badgeKindContentRating");
    for (const field of templateFields) {
      if (isContentRatingField(field)) {
        const country = regionLabel(contentRatingCountry(field));
        described.set(field, [`${contentRating} · ${country}`]);
      }
    }
    const network = t("settings.overlays.badgeKindNetwork");
    described.set("network_label", [network, "Example TV"]);
    described.set("network", [network, "example-tv"]);
    const studio = t("settings.overlays.badgeKindStudio");
    described.set("studio_label", [studio, "Example Studios"]);
    described.set("studio", [studio, "example-studios"]);
    for (const [field, value] of pair(
      "streaming_original",
      "streaming_original_label",
      t("settings.overlays.badgeKindStreamingOriginal"),
      pick(options.streamingOriginal, "netflix"),
    )) {
      described.set(field, value);
    }
    described.set("original_language", [
      t("settings.overlays.conditionFieldOriginalLanguage"),
      "en",
    ]);
    described.set("country", [
      t("settings.overlays.conditionFieldCountry"),
      "us",
    ]);
    described.set("user_tag", [
      t("settings.overlays.conditionFieldUserTag"),
      "favorite",
    ]);
    described.set("list", [
      t("settings.overlays.conditionFieldList"),
      "top-250",
    ]);
    described.set("lifecycle_days_text", [countdown, countdownText(days)]);
    described.set("lifecycle_days_left", [countdown, days]);
    described.set("lifecycle_date", [countdown, "YYYY-MM-DD"]);
  }
  return [...described]
    .filter(([field]) => templateFields.includes(field))
    .map(([field, [kind, example]]) => ({
      field,
      label: example ? `${kind} · ${example}` : kind,
      sampleText: example || kind,
    }));
}

/** The countdown as the server writes it on a poster. */
function countdownText(days: string): string {
  if (days === "0") return "Leaving today";
  if (days === "1") return "Leaving tomorrow";
  return `Leaving in ${days} days`;
}

type BadgeFieldsProps = {
  element: OverlayElement;
  index: number;
  busy: boolean;
  title: string;
  sampleOptions: OverlaySampleOptions;
  /** Every field the server fills in. */
  templateFields: readonly string[];
  shape: OverlayCanvasShape;
  sample: OverlaySample;
  /** The fields a condition can test in this template's shape. */
  conditionFields: readonly ConditionField[];
  onChange: (patch: Partial<OverlayElement>, clamp?: boolean) => void;
  onRemove: () => void;
};

function BadgeFields({
  element,
  index,
  busy,
  title,
  sampleOptions,
  templateFields,
  shape,
  sample,
  conditionFields,
  onChange,
  onRemove,
}: BadgeFieldsProps) {
  const t = useTranslate();
  const knownFields = React.useMemo(
    () => new Set(templateFields),
    [templateFields],
  );
  const textFields = React.useMemo(
    () => describeTextFields(templateFields, shape, sampleOptions, sample, t),
    [templateFields, shape, sampleOptions, sample, t],
  );
  const id = (field: string) =>
    selectorId("settings-poster-overlays-badge-field", `${index}-${field}`);

  return (
    <div
      id="settings-poster-overlays-badge-editor"
      className={`${SUBPANEL_CLASS} space-y-3`}
    >
      <div className="flex items-center justify-between gap-2">
        <h4 className="font-semibold text-[var(--scry-ink2)]">{title}</h4>
        <IconButton
          id="settings-poster-overlays-badge-remove"
          label={t("settings.overlays.removeBadge")}
          tone="delete"
          disabled={busy}
          onClick={onRemove}
        >
          <CircleMinus className="h-4 w-4" />
        </IconButton>
      </div>

      {element.ratings ? (
        <RatingsFields
          ratings={element.ratings}
          busy={busy}
          id={id}
          onChange={(ratings) => onChange({ ratings })}
        />
      ) : (
        <>
          <div className="space-y-1.5">
            <Label htmlFor={id("text")}>
              {t("settings.overlays.badgeText")}
            </Label>
            <TemplateTokenInput
              id={id("text")}
              value={element.text}
              disabled={busy}
              spellCheck={false}
              getSegments={(text) => splitOverlayText(text, knownFields)}
              getSuggestions={(text, cursor) => {
                const typed = overlayFieldAtCursor(text, cursor);
                if (!typed) return null;
                return {
                  key: `${typed.open}:${typed.query}`,
                  items: matchOverlayFields(textFields, typed.query).map(
                    ({ field, label }) => ({
                      key: field,
                      code: `{{${field}}}`,
                      label,
                      insert: {
                        text: `{{${field}}}`,
                        start: typed.start,
                        end: typed.end,
                      },
                    }),
                  ),
                };
              }}
              onChange={(event) => onChange({ text: event.target.value })}
            />
            <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
              {t("settings.overlays.badgeTextHelp", {
                example: "{{audio_label}}",
              })}
            </p>
          </div>

          <BadgeConditionFields
            element={element}
            sampleOptions={sampleOptions}
            fields={conditionFields}
            busy={busy}
            id={id}
            onChange={onChange}
          />
        </>
      )}

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <NumberField
          id={id("x")}
          label={t("settings.overlays.positionX")}
          value={element.x}
          busy={busy}
          onChange={(x, done) => onChange({ x }, done)}
        />
        <NumberField
          id={id("y")}
          label={t("settings.overlays.positionY")}
          value={element.y}
          busy={busy}
          onChange={(y, done) => onChange({ y }, done)}
        />
        <NumberField
          id={id("width")}
          label={t("settings.overlays.width")}
          value={element.width}
          busy={busy}
          onChange={(width, done) => onChange({ width }, done)}
        />
        <NumberField
          id={id("height")}
          label={t("settings.overlays.height")}
          value={element.height}
          busy={busy}
          onChange={(height, done) => onChange({ height }, done)}
        />
        <NumberField
          id={id("font-size")}
          label={t("settings.overlays.fontSize")}
          value={element.fontSize}
          busy={busy}
          onChange={(fontSize, done) => onChange({ fontSize }, done)}
        />
        <NumberField
          id={id("letter-spacing")}
          label={t("settings.overlays.letterSpacing")}
          value={element.letterSpacing}
          busy={busy}
          onChange={(letterSpacing, done) => onChange({ letterSpacing }, done)}
        />
        <NumberField
          id={id("radius")}
          label={t("settings.overlays.cornerRadius")}
          value={element.radius}
          busy={busy}
          onChange={(radius, done) => onChange({ radius }, done)}
        />
        <NumberField
          id={id("opacity")}
          label={t("settings.overlays.backgroundOpacity")}
          value={Math.round(element.backgroundOpacity * 100)}
          busy={busy}
          onChange={(percent, done) =>
            onChange({ backgroundOpacity: percent / 100 }, done)
          }
        />
      </div>

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
        <div className="space-y-1.5">
          <Label htmlFor={id("text-color")}>
            {t("settings.overlays.textColor")}
          </Label>
          <ColorField
            id={id("text-color")}
            label={t("settings.overlays.textColor")}
            value={element.textColor}
            disabled={busy}
            onChange={(textColor) => onChange({ textColor })}
          />
        </div>
        <div className="space-y-1.5">
          <Label htmlFor={id("background")}>
            {t("settings.overlays.backgroundColor")}
          </Label>
          <ColorField
            id={id("background")}
            label={t("settings.overlays.backgroundColor")}
            value={element.background}
            disabled={busy}
            onChange={(background) => onChange({ background })}
          />
        </div>
        <div className={`space-y-1.5 ${element.ratings ? "hidden" : ""}`}>
          <Label htmlFor={id("fit")}>{t("settings.overlays.textFit")}</Label>
          <Select
            value={String(element.fitLines)}
            disabled={busy}
            onValueChange={(value) => onChange({ fitLines: Number(value) })}
          >
            <SelectTrigger id={id("fit")} className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="0">
                {t("settings.overlays.textFitOff")}
              </SelectItem>
              <SelectItem value="1">
                {t("settings.overlays.textFitShrink")}
              </SelectItem>
              <SelectItem value="2">
                {t("settings.overlays.textFitWrap", { lines: 2 })}
              </SelectItem>
              <SelectItem value="3">
                {t("settings.overlays.textFitWrap", { lines: 3 })}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
        <div
          className={`col-span-2 space-y-1.5 sm:col-span-1 ${element.ratings ? "hidden" : ""}`}
        >
          <Label htmlFor={id("align")}>
            {t("settings.overlays.textAlign")}
          </Label>
          <Select
            value={element.align}
            disabled={busy}
            onValueChange={(align) =>
              onChange({ align: align as OverlayTextAlign })
            }
          >
            <SelectTrigger id={id("align")} className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="start">
                {t("settings.overlays.alignLeft")}
              </SelectItem>
              <SelectItem value="middle">
                {t("settings.overlays.alignCenter")}
              </SelectItem>
              <SelectItem value="end">
                {t("settings.overlays.alignRight")}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>

      {element.ratings ? null : (
        <label className="flex items-center gap-2 text-[13px] text-[var(--scry-ink2)]">
          <Checkbox
            id={id("logos")}
            checked={element.logos}
            disabled={busy}
            onCheckedChange={(checked) => onChange({ logos: checked === true })}
          />
          {t("settings.overlays.formatLogos")}
        </label>
      )}
    </div>
  );
}

type RatingsFieldsProps = {
  ratings: OverlayRatings;
  busy: boolean;
  id: (field: string) => string;
  onChange: (ratings: OverlayRatings) => void;
};

/** Sources, logo placement and stacking for a ratings badge. */
function RatingsFields({ ratings, busy, id, onChange }: RatingsFieldsProps) {
  const t = useTranslate();
  const options = RATING_SOURCES.map((source) => {
    const logo = ratingSourceInfo(source.token).logoSrc;
    return {
      value: source.token,
      label: (
        <span className="inline-flex items-center gap-2">
          {logo ? (
            <img
              src={logo}
              alt=""
              className="h-4 w-auto max-w-8 object-contain"
            />
          ) : null}
          {source.label}
        </span>
      ),
    };
  });
  // Tiles follow the display order, whatever order they were ticked in.
  const ordered = (tokens: string[]): RatingSourceToken[] =>
    RATING_SOURCES.map((source) => source.token).filter((token) =>
      tokens.includes(token),
    );
  const summary =
    ratings.sources.length === 0
      ? t("settings.overlays.ratingSourcesNone")
      : ratings.sources
          .map(
            (token) =>
              RATING_SOURCES.find((source) => source.token === token)?.label ??
              token,
          )
          .join(", ");

  return (
    <div className="space-y-3">
      <div className="space-y-1.5">
        <Label htmlFor={id("rating-sources")}>
          {t("settings.overlays.ratingSources")}
        </Label>
        <MultiSelectDropdown
          id={id("rating-sources")}
          options={options}
          selectedValues={ratings.sources}
          onSelectedValuesChange={(values) =>
            onChange({ ...ratings, sources: ordered(values) })
          }
          triggerLabel={summary}
          disabled={busy}
          optionIdPrefix={`${id("rating-sources")}-option`}
        />
        <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
          {t("settings.overlays.ratingsHelp")}
        </p>
      </div>
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
        <div className="space-y-1.5">
          <Label htmlFor={id("rating-layout")}>
            {t("settings.overlays.ratingLayout")}
          </Label>
          <Select
            value={ratings.layout}
            disabled={busy}
            onValueChange={(layout) =>
              onChange({ ...ratings, layout: layout as OverlayRatingLayout })
            }
          >
            <SelectTrigger id={id("rating-layout")} className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="above">
                {t("settings.overlays.ratingLayoutAbove")}
              </SelectItem>
              <SelectItem value="beside">
                {t("settings.overlays.ratingLayoutBeside")}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
        <div className="space-y-1.5">
          <Label htmlFor={id("rating-direction")}>
            {t("settings.overlays.stackDirection")}
          </Label>
          <Select
            value={ratings.direction}
            disabled={busy}
            onValueChange={(direction) =>
              onChange({
                ...ratings,
                direction: direction as OverlayStackDirection,
              })
            }
          >
            <SelectTrigger id={id("rating-direction")} className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="down">
                {t("settings.overlays.stackDown")}
              </SelectItem>
              <SelectItem value="up">
                {t("settings.overlays.stackUp")}
              </SelectItem>
              <SelectItem value="right">
                {t("settings.overlays.stackRight")}
              </SelectItem>
              <SelectItem value="left">
                {t("settings.overlays.stackLeft")}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
        <NumberField
          id={id("rating-gap")}
          label={t("settings.overlays.stackGap")}
          value={ratings.gap}
          busy={busy}
          onChange={(gap) => onChange({ ...ratings, gap: Math.max(0, gap) })}
        />
      </div>
    </div>
  );
}

/** Countdowns the preview offers; a title can be any number of days out. */
const SAMPLE_COUNTDOWN_DAYS = [0, 1, 3, 7, 30] as const;
/** The day the preview's countdown starts on when it is turned on. */
const PREVIEW_COUNTDOWN_DAYS = 3;

/** Radix Select forbids an empty value, so "no field" needs a token. */
const NO_FIELD_VALUE = "__always__";

/** `label` is what the dropdown lists; `name` is the value by itself. */
type ConditionOption = { value: string; label: string; name: string };

/** Values each field can take, labelled as the badge prints them. */
function conditionOptions(
  field: ConditionField,
  sampleOptions: OverlaySampleOptions,
  t: Translate,
): ConditionOption[] | null {
  const labelled = (options: { token: string; label: string }[]) =>
    options.map((option) => ({
      value: option.token,
      label: `${option.label} (${option.token})`,
      name: option.label,
    }));
  switch (field) {
    case "resolution":
      return labelled(sampleOptions.resolutions);
    case "hdr":
      return labelled(sampleOptions.hdr);
    case "audio_codec":
      return labelled(sampleOptions.audio);
    case "audio_channels":
      return sampleOptions.audioChannels.map((layout) => ({
        value: layout,
        label: layout,
        name: layout,
      }));
    case "series_status":
      return labelled(sampleOptions.seriesStatus);
    case "video_codec":
      return labelled(sampleOptions.videoCodec);
    case "source":
      return labelled(sampleOptions.source);
    case "frame_rate":
      return sampleOptions.frameRate.map((option) => ({
        value: option.token,
        label: `${option.label} fps`,
        name: `${option.label} fps`,
      }));
    case "aspect_ratio":
      return labelled(sampleOptions.aspectRatio);
    case "streaming_original":
      return labelled(sampleOptions.streamingOriginal);
    case "bit_depth":
      return BIT_DEPTHS.map((depth) => ({
        value: depth,
        label: `${depth}-bit`,
        name: `${depth}-bit`,
      }));
    case "lifecycle_days_left":
      return labelled([
        { token: "0", label: t("settings.overlays.countdownToday") },
        { token: "1", label: t("settings.overlays.countdownTomorrow") },
      ]);
    default:
      return null;
  }
}

type BadgeConditionFieldsProps = {
  element: OverlayElement;
  sampleOptions: OverlaySampleOptions;
  /** Fields offered; a field the badge already tests stays listed. */
  fields: readonly ConditionField[];
  busy: boolean;
  id: (field: string) => string;
  onChange: (patch: Partial<OverlayElement>) => void;
};

/**
 * Show when / Hide when as dropdowns: pick the field, then the values to show
 * for ("All" means any value) and the values to hide for. Hide wins. Conditions
 * the dropdowns cannot express stay editable as text.
 */
function BadgeConditionFields({
  element,
  sampleOptions,
  fields,
  busy,
  id,
  onChange,
}: BadgeConditionFieldsProps) {
  const t = useTranslate();
  const condition = parseBadgeCondition(element.showWhen, element.hideWhen);

  if (!condition) {
    return (
      <div className="space-y-1.5">
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div className="space-y-1.5">
            <Label htmlFor={id("show")}>
              {t("settings.overlays.showWhen")}
            </Label>
            <Input
              id={id("show")}
              value={element.showWhen}
              disabled={busy}
              spellCheck={false}
              className="font-mono text-xs"
              onChange={(event) => onChange({ showWhen: event.target.value })}
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor={id("hide")}>
              {t("settings.overlays.hideWhen")}
            </Label>
            <Input
              id={id("hide")}
              value={element.hideWhen}
              disabled={busy}
              spellCheck={false}
              className="font-mono text-xs"
              onChange={(event) => onChange({ hideWhen: event.target.value })}
            />
          </div>
        </div>
        <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
          {t("settings.overlays.conditionTextOnly")}
        </p>
      </div>
    );
  }

  const write = (next: BadgeCondition) => onChange(formatBadgeCondition(next));
  const fieldLabel = (field: ConditionField): string => {
    if (isContentRatingField(field)) {
      return `${t("settings.overlays.badgeKindContentRating")} · ${regionLabel(contentRatingCountry(field))}`;
    }
    switch (field) {
      case "resolution":
        return t("settings.overlays.badgeKindResolution");
      case "hdr":
        return t("settings.overlays.badgeKindHdr");
      case "audio_codec":
        return t("settings.overlays.badgeKindAudio");
      case "audio_channels":
        return t("settings.overlays.sampleChannels");
      case "series_status":
        return t("settings.overlays.badgeKindStatus");
      case "video_codec":
        return t("settings.overlays.badgeKindCodec");
      case "source":
        return t("settings.overlays.badgeKindSource");
      case "lifecycle_days_left":
        return t("settings.overlays.badgeKindCountdown");
      case "genre":
        return t("settings.overlays.badgeKindGenre");
      case "network":
        return t("settings.overlays.badgeKindNetwork");
      case "studio":
        return t("settings.overlays.badgeKindStudio");
      case "streaming_original":
        return t("settings.overlays.badgeKindStreamingOriginal");
      case "original_language":
        return t("settings.overlays.conditionFieldOriginalLanguage");
      case "country":
        return t("settings.overlays.conditionFieldCountry");
      case "user_tag":
        return t("settings.overlays.conditionFieldUserTag");
      case "list":
        return t("settings.overlays.conditionFieldList");
      case "bit_depth":
        return t("settings.overlays.badgeKindBitDepth");
      case "frame_rate":
        return t("settings.overlays.badgeKindFrameRate");
      case "aspect_ratio":
        return t("settings.overlays.badgeKindAspectRatio");
      case "edition":
        return t("settings.overlays.badgeKindEdition");
    }
  };
  const options = condition.field
    ? conditionOptions(condition.field, sampleOptions, t)
    : null;
  // Fields typed as text: each entry becomes its condition value.
  const valueToken: ((value: string) => string) | null =
    condition.field === "edition"
      ? editionToken
      : condition.field && NAME_CONDITION_FIELDS.has(condition.field)
        ? genreToken
        : condition.field && CODE_CONDITION_FIELDS.has(condition.field)
          ? codeToken
          : condition.field && isContentRatingField(condition.field)
            ? contentRatingToken
            : null;
  const summarise = (values: string[], empty: string) =>
    values.length === 0
      ? empty
      : values
          .map(
            (value) =>
              options?.find((option) => option.value === value)?.label ?? value,
          )
          .join(", ");

  return (
    <div className="space-y-3">
      <div className="space-y-1.5">
        <Label htmlFor={id("condition-field")}>
          {t("settings.overlays.conditionField")}
        </Label>
        <Select
          value={condition.field ?? NO_FIELD_VALUE}
          disabled={busy}
          onValueChange={(value) =>
            write({
              field:
                value === NO_FIELD_VALUE ? null : (value as ConditionField),
              show: "all",
              hide: [],
            })
          }
        >
          <SelectTrigger id={id("condition-field")} className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={NO_FIELD_VALUE}>
              {t("settings.overlays.conditionFieldNone")}
            </SelectItem>
            {(condition.field && !fields.includes(condition.field)
              ? [...fields, condition.field]
              : fields
            ).map((field) => (
              <SelectItem key={field} value={field}>
                {fieldLabel(field)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      {condition.field && options ? (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div className="space-y-1.5">
            <Label htmlFor={id("show")}>
              {t("settings.overlays.showWhen")}
            </Label>
            <MultiSelectDropdown
              id={id("show")}
              options={options}
              selectedValues={condition.show === "all" ? [] : condition.show}
              onSelectedValuesChange={(values) =>
                write({
                  ...condition,
                  show: values.length > 0 ? values : "all",
                })
              }
              allOption={{
                label: t("settings.overlays.conditionAll"),
                selected: condition.show === "all",
                onSelect: () => write({ ...condition, show: "all" }),
                id: `${id("show")}-all`,
              }}
              triggerLabel={
                condition.show === "all"
                  ? t("settings.overlays.conditionAll")
                  : summarise(
                      condition.show,
                      t("settings.overlays.conditionAll"),
                    )
              }
              disabled={busy}
              optionIdPrefix={`${id("show")}-option`}
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor={id("hide")}>
              {t("settings.overlays.hideWhen")}
            </Label>
            <MultiSelectDropdown
              id={id("hide")}
              options={options}
              selectedValues={condition.hide}
              onSelectedValuesChange={(values) =>
                write({ ...condition, hide: values })
              }
              triggerLabel={summarise(
                condition.hide,
                t("settings.overlays.conditionNever"),
              )}
              disabled={busy}
              optionIdPrefix={`${id("hide")}-option`}
            />
          </div>
        </div>
      ) : null}

      {valueToken ? (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <EditionValuesField
            toToken={valueToken}
            id={id("show")}
            label={t("settings.overlays.showWhen")}
            placeholder={t("settings.overlays.conditionAll")}
            values={condition.show === "all" ? [] : condition.show}
            busy={busy}
            onChange={(values) =>
              write({ ...condition, show: values.length > 0 ? values : "all" })
            }
          />
          <EditionValuesField
            toToken={valueToken}
            id={id("hide")}
            label={t("settings.overlays.hideWhen")}
            placeholder={t("settings.overlays.conditionNever")}
            values={condition.hide}
            busy={busy}
            onChange={(values) => write({ ...condition, hide: values })}
          />
        </div>
      ) : null}

      <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
        {condition.field === "edition"
          ? t("settings.overlays.editionValuesHelp")
          : condition.field === "genre"
            ? t("settings.overlays.genreValuesHelp")
            : condition.field && NAME_CONDITION_FIELDS.has(condition.field)
              ? t("settings.overlays.namesValuesHelp")
              : condition.field && CODE_CONDITION_FIELDS.has(condition.field)
                ? t("settings.overlays.codeValuesHelp")
                : condition.field && isContentRatingField(condition.field)
                  ? t("settings.overlays.contentRatingValuesHelp")
                  : t("settings.overlays.conditionHelp")}
      </p>
    </div>
  );
}

type EditionValuesFieldProps = {
  /** The condition value for one typed name. */
  toToken: (name: string) => string;
  id: string;
  label: string;
  placeholder: string;
  values: string[];
  busy: boolean;
  onChange: (values: string[]) => void;
};

/**
 * Edition or genre names, comma separated. Converted to condition values when
 * the box loses focus, so typing "Director's" is not rewritten under the
 * cursor.
 */
function EditionValuesField({
  toToken,
  id,
  label,
  placeholder,
  values,
  busy,
  onChange,
}: EditionValuesFieldProps) {
  const [text, setText] = React.useState(values.join(", "));
  const [focused, setFocused] = React.useState(false);
  const joined = values.join(", ");
  React.useEffect(() => {
    if (!focused) {
      setText(joined);
    }
  }, [focused, joined]);

  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Input
        id={id}
        value={text}
        placeholder={placeholder}
        disabled={busy}
        onFocus={() => setFocused(true)}
        onChange={(event) => setText(event.target.value)}
        onBlur={() => {
          setFocused(false);
          onChange([
            ...new Set(
              text
                .split(",")
                .map(toToken)
                .filter((value) => value.length > 0),
            ),
          ]);
        }}
      />
    </div>
  );
}

type NumberFieldProps = {
  id: string;
  label: string;
  value: number;
  busy: boolean;
  /** `done` is true on blur, when the value is also clamped to the poster. */
  onChange: (value: number, done: boolean) => void;
};

/**
 * Number input that keeps what the user is typing (an empty box, a lone `-`)
 * and only reports values that parse. Clamping waits for blur so typing
 * "300" is not pushed around after the "3".
 */
function NumberField({ id, label, value, busy, onChange }: NumberFieldProps) {
  const [text, setText] = React.useState(String(value));
  const [focused, setFocused] = React.useState(false);
  React.useEffect(() => {
    if (!focused) {
      setText(String(value));
    }
  }, [focused, value]);

  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Input
        id={id}
        type="number"
        inputMode="decimal"
        value={text}
        disabled={busy}
        onFocus={() => setFocused(true)}
        onChange={(event) => {
          setText(event.target.value);
          const parsed = Number.parseFloat(event.target.value);
          if (Number.isFinite(parsed)) {
            onChange(parsed, false);
          }
        }}
        onBlur={() => {
          setFocused(false);
          const parsed = Number.parseFloat(text);
          onChange(Number.isFinite(parsed) ? parsed : value, true);
        }}
      />
    </div>
  );
}

type PreviewPanelProps = {
  elements: OverlayElement[] | null;
  selectedIndex: number;
  onSelect: (index: number) => void;
  onMove: (index: number, x: number, y: number) => void;
  preview: OverlayPreviewState;
  previewFacet: OverlayPreviewFacet;
  onPreviewFacetChange: (facet: OverlayPreviewFacet) => void;
  onShufflePreview: () => void;
  sample: OverlaySample;
  setSample: React.Dispatch<React.SetStateAction<OverlaySample>>;
  overview: OverlayOverview;
  shape: OverlayCanvasShape;
  busy: boolean;
};

type DragState = {
  index: number;
  pointerId: number;
  startX: number;
  startY: number;
  originX: number;
  originY: number;
};

/** The poster kinds a template can be previewed on. Offered through
 *  `useFacets()`, so a hidden facet is left out unless it is selected. */
// eslint-disable-next-line no-restricted-syntax -- fixed option values, filtered through useFacets().values
const PREVIEW_FACETS = ["movie", "series", "anime"] as const;
/** The kinds an episode template can be previewed on: those with episodes. */
// eslint-disable-next-line no-restricted-syntax -- fixed option values, filtered through useFacets().values
const EPISODE_PREVIEW_FACETS = ["series", "anime"] as const;
const PREVIEW_FACET_LABELS: Record<OverlayPreviewFacet, string> = {
  movie: "settings.overlays.previewOnMovies",
  series: "settings.overlays.previewOnSeries",
  anime: "settings.overlays.previewOnAnime",
};

function PreviewPanel({
  elements,
  selectedIndex,
  onSelect,
  onMove,
  preview,
  previewFacet,
  onPreviewFacetChange,
  onShufflePreview,
  sample,
  setSample,
  overview,
  shape,
  busy,
}: PreviewPanelProps) {
  const t = useTranslate();
  const { values: visibleFacetValues } = useFacets();
  const episode = shape === "EPISODE";
  const canvas = canvasSize(shape);
  const previewFacets: readonly OverlayPreviewFacet[] = episode
    ? visibleFacetValues(EPISODE_PREVIEW_FACETS, [previewFacet])
    : visibleFacetValues(PREVIEW_FACETS, [previewFacet]);
  const surface = React.useRef<SVGSVGElement>(null);
  const drag = React.useRef<DragState | null>(null);
  const options = overview.sampleOptions;

  /** Pointer position in template units. */
  const toCanvas = (
    event: React.PointerEvent,
  ): { x: number; y: number } | null => {
    const bounds = surface.current?.getBoundingClientRect();
    if (!bounds || bounds.width === 0 || bounds.height === 0) {
      return null;
    }
    return {
      x: ((event.clientX - bounds.left) / bounds.width) * canvas.width,
      y: ((event.clientY - bounds.top) / bounds.height) * canvas.height,
    };
  };

  const setSampleField = (field: keyof OverlaySample) => (value: string) =>
    setSample((current) => ({
      ...current,
      [field]: value === NONE_VALUE ? "" : value,
    }));

  return (
    <div className="space-y-3 lg:sticky lg:top-4 lg:self-start">
      <div className="flex items-center justify-between gap-2">
        <span className="font-medium text-[var(--scry-ink2)]">
          {t("settings.overlays.preview")}
        </span>
        {preview.loading ? (
          <LoadingMark
            className="h-4 w-4"
            label={t("settings.overlays.previewRendering")}
          />
        ) : null}
      </div>
      <div className="flex items-center gap-2">
        <Select
          value={previewFacet}
          onValueChange={(value) =>
            onPreviewFacetChange(value as OverlayPreviewFacet)
          }
        >
          <SelectTrigger
            id="settings-poster-overlays-preview-facet"
            className="h-8 flex-1 text-xs"
            aria-label={t(
              episode
                ? "settings.overlays.previewOnEpisodes"
                : "settings.overlays.previewOn",
            )}
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {previewFacets.map((facet) => (
              <SelectItem key={facet} value={facet}>
                {t(PREVIEW_FACET_LABELS[facet])}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Button
          id="settings-poster-overlays-preview-shuffle"
          type="button"
          variant="secondary"
          size="sm"
          onClick={onShufflePreview}
        >
          <Shuffle className="size-3.5" />
          {t("settings.overlays.previewShuffle")}
        </Button>
      </div>
      <div
        id="settings-poster-overlays-preview-frame"
        className={`relative mx-auto w-full overflow-hidden rounded-[10px] border border-[var(--scry-border3)] bg-[#141823] ${episode ? "aspect-video max-w-[480px]" : "aspect-[2/3] max-w-[340px]"}`}
      >
        {preview.image && preview.backgroundUrl ? (
          <img
            id="settings-poster-overlays-preview-background"
            src={preview.backgroundUrl}
            alt=""
            className="absolute inset-0 size-full select-none object-cover"
            draggable={false}
          />
        ) : null}
        {preview.image ? (
          <img
            id="settings-poster-overlays-preview-image"
            src={preview.image}
            alt={t("settings.overlays.preview")}
            className="absolute inset-0 size-full select-none object-cover"
            draggable={false}
          />
        ) : null}
        {elements ? (
          <svg
            ref={surface}
            viewBox={`0 0 ${canvas.width} ${canvas.height}`}
            className="absolute inset-0 size-full touch-none"
            aria-hidden="true"
          >
            {elements.map((element, index) => (
              <rect
                key={element.key}
                {...elementBounds(element)}
                fill="transparent"
                stroke={index === selectedIndex ? "#38bdf8" : "transparent"}
                strokeWidth={6}
                strokeDasharray="18 10"
                className={busy ? "" : "cursor-move"}
                onPointerDown={(event) => {
                  if (busy) {
                    return;
                  }
                  const point = toCanvas(event);
                  if (!point) {
                    return;
                  }
                  // Commit the badge field being typed in before selecting
                  // another badge. Its blur would otherwise land after the
                  // selection change and write into the new badge.
                  const active = document.activeElement;
                  if (active instanceof HTMLElement) {
                    active.blur();
                  }
                  event.currentTarget.setPointerCapture(event.pointerId);
                  onSelect(index);
                  drag.current = {
                    index,
                    pointerId: event.pointerId,
                    startX: point.x,
                    startY: point.y,
                    originX: element.x,
                    originY: element.y,
                  };
                }}
                onPointerMove={(event) => {
                  const state = drag.current;
                  const point = toCanvas(event);
                  if (!state || state.pointerId !== event.pointerId || !point) {
                    return;
                  }
                  onMove(
                    state.index,
                    Math.round(state.originX + point.x - state.startX),
                    Math.round(state.originY + point.y - state.startY),
                  );
                }}
                onPointerUp={() => {
                  drag.current = null;
                }}
                onPointerCancel={() => {
                  drag.current = null;
                }}
              />
            ))}
          </svg>
        ) : null}
      </div>
      {preview.error ? (
        <p
          id="settings-poster-overlays-preview-error"
          className="text-xs text-destructive"
        >
          {preview.error}
        </p>
      ) : (
        <p className={`text-xs ${MUTED_TEXT_CLASS}`}>
          {episode
            ? preview.libraryPoster && preview.posterTitleName
              ? t("settings.overlays.previewLibraryPosterTitle", {
                  title: preview.posterTitleName,
                })
              : t("settings.overlays.previewEpisodePlaceholder")
            : preview.backgroundUrl && preview.posterTitleName
              ? t("settings.overlays.previewCatalogPosterTitle", {
                  title: preview.posterTitleName,
                })
              : preview.libraryPoster && preview.posterTitleName
                ? t("settings.overlays.previewLibraryPosterTitle", {
                    title: preview.posterTitleName,
                  })
                : preview.libraryPoster
                  ? t("settings.overlays.previewLibraryPoster")
                  : t("settings.overlays.previewPlaceholder")}
        </p>
      )}

      <div className={`${SUBPANEL_CLASS} space-y-2.5`}>
        <span className="text-xs font-semibold uppercase tracking-wide text-[var(--scry-muted3)]">
          {t("settings.overlays.sampleTitle")}
        </span>
        <div className="grid grid-cols-2 gap-2.5">
          <SampleSelect
            id="settings-poster-overlays-sample-resolution"
            label={t("settings.overlays.badgeKindResolution")}
            value={sample.resolution}
            options={options.resolutions.map((option) => ({
              value: option.token,
              label: option.label,
            }))}
            onChange={setSampleField("resolution")}
          />
          <SampleSelect
            id="settings-poster-overlays-sample-hdr"
            label={t("settings.overlays.badgeKindHdr")}
            value={sample.hdr}
            options={options.hdr.map((option) => ({
              value: option.token,
              label: option.label,
            }))}
            onChange={setSampleField("hdr")}
          />
          <SampleSelect
            id="settings-poster-overlays-sample-audio"
            label={t("settings.overlays.badgeKindAudio")}
            value={sample.audio}
            options={options.audio.map((option) => ({
              value: option.token,
              label: option.label,
            }))}
            onChange={setSampleField("audio")}
          />
          <SampleSelect
            id="settings-poster-overlays-sample-channels"
            label={t("settings.overlays.sampleChannels")}
            value={sample.audioChannels}
            options={options.audioChannels.map((layout) => ({
              value: layout,
              label: layout,
            }))}
            onChange={setSampleField("audioChannels")}
          />
          {episode ? null : (
            <SampleSelect
              id="settings-poster-overlays-sample-status"
              label={t("settings.overlays.badgeKindStatus")}
              value={sample.seriesStatus}
              options={options.seriesStatus.map((option) => ({
                value: option.token,
                label: option.label,
              }))}
              onChange={setSampleField("seriesStatus")}
            />
          )}
          <SampleSelect
            id="settings-poster-overlays-sample-codec"
            label={t("settings.overlays.badgeKindCodec")}
            value={sample.videoCodec}
            options={options.videoCodec.map((option) => ({
              value: option.token,
              label: option.label,
            }))}
            onChange={setSampleField("videoCodec")}
          />
          <SampleSelect
            id="settings-poster-overlays-sample-source"
            label={t("settings.overlays.badgeKindSource")}
            value={sample.source}
            options={options.source.map((option) => ({
              value: option.token,
              label: option.label,
            }))}
            onChange={setSampleField("source")}
          />
          {episode ? null : (
            <SampleCountdown
              value={sample.lifecycleDaysLeft}
              onChange={setSampleField("lifecycleDaysLeft")}
            />
          )}
        </div>
        <div className="space-y-1.5">
          <Label
            htmlFor="settings-poster-overlays-sample-edition"
            className="text-xs"
          >
            {t("settings.overlays.badgeKindEdition")}
          </Label>
          <Input
            id="settings-poster-overlays-sample-edition"
            value={sample.edition}
            maxLength={80}
            placeholder={t("settings.overlays.sampleNone")}
            onChange={(event) => setSampleField("edition")(event.target.value)}
          />
        </div>
        {episode ? null : (
          <div className="space-y-1.5">
            <Label
              htmlFor="settings-poster-overlays-sample-genre"
              className="text-xs"
            >
              {t("settings.overlays.badgeKindGenre")}
            </Label>
            <Input
              id="settings-poster-overlays-sample-genre"
              value={sample.genre}
              maxLength={80}
              placeholder={t("settings.overlays.sampleNone")}
              onChange={(event) => setSampleField("genre")(event.target.value)}
            />
          </div>
        )}
      </div>
    </div>
  );
}

/**
 * The preview's deletion countdown: a field like its neighbours, whose row
 * holds the switch and the days left. Off keeps the days chosen for when it
 * comes back on.
 */
function SampleCountdown({
  value,
  onChange,
}: {
  value: string;
  onChange: (value: string) => void;
}) {
  const t = useTranslate();
  const shown = value !== "";
  const [days, setDays] = React.useState(
    shown ? value : String(PREVIEW_COUNTDOWN_DAYS),
  );
  React.useEffect(() => {
    if (value !== "") setDays(value);
  }, [value]);
  return (
    <div className="space-y-1.5">
      <Label
        htmlFor="settings-poster-overlays-sample-countdown"
        className="text-xs"
      >
        {t("settings.overlays.countdownTitle")}
      </Label>
      <div className="flex h-8 items-center gap-2">
        <Checkbox
          id="settings-poster-overlays-sample-countdown-shown"
          size="compact"
          aria-label={t("settings.overlays.sampleShowCountdown")}
          title={t("settings.overlays.sampleShowCountdown")}
          checked={shown}
          onCheckedChange={(checked) => onChange(checked === true ? days : "")}
        />
        <Select value={days} disabled={!shown} onValueChange={onChange}>
          <SelectTrigger
            id="settings-poster-overlays-sample-countdown"
            className="h-8 min-w-0 flex-1 text-xs"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {SAMPLE_COUNTDOWN_DAYS.map((option) => (
              <SelectItem key={option} value={String(option)}>
                {option === 0
                  ? t("settings.overlays.countdownToday")
                  : option === 1
                    ? t("settings.overlays.countdownTomorrow")
                    : t("settings.overlays.countdownInDays", { count: option })}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}

type SampleSelectProps = {
  id: string;
  label: string;
  value: string;
  options: { value: string; label: string }[];
  onChange: (value: string) => void;
};

function SampleSelect({
  id,
  label,
  value,
  options,
  onChange,
}: SampleSelectProps) {
  const t = useTranslate();
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id} className="text-xs">
        {label}
      </Label>
      <Select value={value || NONE_VALUE} onValueChange={onChange}>
        <SelectTrigger id={id} className="h-8 w-full text-xs">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NONE_VALUE}>
            {t("settings.overlays.sampleNone")}
          </SelectItem>
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
