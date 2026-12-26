import * as React from "react";
import { Check, ImageOff } from "lucide-react";
import { useClient } from "urql";

import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/components/ui/dialog";
import { Skeleton } from "@/components/ui/skeleton";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useTranslate } from "@/lib/context/translate-context";
import {
  clearTitleArtworkChoiceMutation,
  setTitleArtworkMutation,
} from "@/lib/graphql/mutations";
import { titleArtworkQuery } from "@/lib/graphql/queries";
import type {
  TitleArtworkKind,
  TitleArtworkOptionRecord,
  TitleArtworkPayloadRecord,
} from "@/lib/types/title-artwork";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { formatLanguage } from "@/lib/utils/media-info-format";
import {
  TITLE_ARTWORK_ALL_LANGUAGES,
  TITLE_ARTWORK_NO_TEXT,
  canApplyTitleArtworkSelection,
  effectiveTitleArtworkLanguageFilter,
  filterTitleArtworkOptions,
  initialTitleArtworkSelection,
  titleArtworkLanguageChips,
  titleArtworkLanguageKey,
  titleArtworkOptionState,
  titleArtworkResolution,
} from "@/lib/utils/title-artwork";
import {
  titleArtworkErrorMessage,
  titleArtworkRefusalReason,
} from "@/lib/utils/title-artwork-error-message";

const KINDS: readonly TitleArtworkKind[] = ["POSTER", "BACKGROUND"];

/** Refusals after which the list on screen no longer matches the server's. */
const STALE_LIST_REASONS = new Set([
  "TITLE_ARTWORK_UNAVAILABLE",
  "TITLE_ARTWORK_NOT_FOUND",
]);

type TabState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "loaded"; payload: TitleArtworkPayloadRecord };

type PerKind<T> = Partial<Record<TitleArtworkKind, T>>;

/**
 * Lets the user pick the title's poster or background from every artwork the
 * metadata offers, or go back to the automatic one. A pick applies at once.
 */
export function TitleArtworkPicker({
  open,
  onOpenChange,
  titleId,
  titleName,
  initialKind = "POSTER",
  onChanged,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  titleId: string;
  titleName: string;
  initialKind?: TitleArtworkKind;
  /** Called after a pick or a return to Automatic has been saved. */
  onChanged: (kind: TitleArtworkKind, hasChoice: boolean) => void;
}) {
  const [busy, setBusy] = React.useState(false);

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!busy) onOpenChange(next);
      }}
    >
      <DialogContent
        id="title-artwork-picker"
        data-ui="title-artwork-picker"
        className="flex w-[calc(100vw-2rem)] max-sm:w-[calc(100vw-1rem)] flex-col gap-0 overflow-hidden rounded-[16px] border-[var(--scry-border2)] bg-[var(--scry-card2)] p-0 sm:max-w-[880px]"
      >
        {open ? (
          <TitleArtworkPickerBody
            titleId={titleId}
            titleName={titleName}
            initialKind={initialKind}
            onBusyChange={setBusy}
            onDone={(kind, hasChoice) => {
              onOpenChange(false);
              onChanged(kind, hasChoice);
            }}
            onCancel={() => onOpenChange(false)}
          />
        ) : null}
      </DialogContent>
    </Dialog>
  );
}

function TitleArtworkPickerBody({
  titleId,
  titleName,
  initialKind,
  onBusyChange,
  onDone,
  onCancel,
}: {
  titleId: string;
  titleName: string;
  initialKind: TitleArtworkKind;
  onBusyChange: (busy: boolean) => void;
  onDone: (kind: TitleArtworkKind, hasChoice: boolean) => void;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const [kind, setKind] = React.useState<TitleArtworkKind>(initialKind);
  const [tabs, setTabs] = React.useState<PerKind<TabState>>({});
  const [pending, setPending] = React.useState<PerKind<string | null>>({});
  const [filters, setFilters] = React.useState<PerKind<string>>({});
  const [busy, setBusy] = React.useState<"apply" | "clear" | null>(null);
  const [actionError, setActionError] = React.useState<string | null>(null);
  const mountedRef = React.useRef(true);
  React.useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
    };
  }, []);

  React.useEffect(() => {
    onBusyChange(busy !== null);
  }, [busy, onBusyChange]);
  React.useEffect(() => () => onBusyChange(false), [onBusyChange]);

  const load = React.useCallback(
    async (target: TitleArtworkKind) => {
      setTabs((current) => ({ ...current, [target]: { status: "loading" } }));
      const { data, error } = await client
        .query<{ titleArtwork?: TitleArtworkPayloadRecord | null }>(
          titleArtworkQuery,
          { titleId, kind: target },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (!mountedRef.current) return;
      const payload = data?.titleArtwork;
      if (error || !payload) {
        setTabs((current) => ({
          ...current,
          [target]: {
            status: "error",
            message: titleArtworkErrorMessage(
              error,
              t,
              t("titleArtwork.loadFailed"),
            ),
          },
        }));
        return;
      }
      setTabs((current) => ({
        ...current,
        [target]: { status: "loaded", payload },
      }));
      setPending((current) => ({
        ...current,
        [target]: initialTitleArtworkSelection(payload),
      }));
    },
    [client, t, titleId],
  );

  // Each kind loads the first time its tab is shown, and stays loaded while
  // the picker is open.
  const activeTab = tabs[kind];
  React.useEffect(() => {
    if (activeTab === undefined) {
      void load(kind);
    }
  }, [activeTab, kind, load]);

  const payload = activeTab?.status === "loaded" ? activeTab.payload : null;
  const pendingId = pending[kind] ?? null;
  const canApply =
    payload !== null && canApplyTitleArtworkSelection(payload, pendingId);

  const runAction = async (action: "apply" | "clear") => {
    if (busy) return;
    const artworkId = pendingId;
    if (action === "apply" && artworkId === null) return;
    setBusy(action);
    setActionError(null);
    const { error } =
      action === "apply"
        ? await client
            .mutation(setTitleArtworkMutation, {
              input: { titleId, kind, artworkId },
            })
            .toPromise()
        : await client
            .mutation(clearTitleArtworkChoiceMutation, {
              input: { titleId, kind },
            })
            .toPromise();
    if (!mountedRef.current) return;
    setBusy(null);
    if (error) {
      setActionError(
        titleArtworkErrorMessage(error, t, t("titleArtwork.saveFailed")),
      );
      const reason = titleArtworkRefusalReason(error);
      if (reason !== null && STALE_LIST_REASONS.has(reason)) {
        void load(kind);
      }
      return;
    }
    onDone(kind, action === "apply");
  };

  return (
    <>
      <div className="flex shrink-0 flex-col gap-3 border-b border-[var(--scry-border)] px-5 pb-3 pt-4 sm:flex-row sm:items-start sm:pr-14">
        <div className="min-w-0 flex-1">
          <DialogTitle className="text-[17px] font-bold text-[var(--scry-ink3)]">
            {t("titleArtwork.dialogTitle")}
          </DialogTitle>
          <DialogDescription className="mt-1 truncate text-[13px]">
            {titleName}
          </DialogDescription>
        </div>
        <Button
          id="title-artwork-use-automatic"
          type="button"
          variant="outline"
          size="sm"
          className="self-start"
          disabled={busy !== null || payload === null || !payload.hasChoice}
          onClick={() => void runAction("clear")}
        >
          {busy === "clear" ? <LoadingMark className="size-3.5" /> : null}
          {t("titleArtwork.useAutomatic")}
        </Button>
      </div>

      <Tabs
        value={kind}
        onValueChange={(value) => {
          setKind(value as TitleArtworkKind);
          setActionError(null);
        }}
        className="flex min-h-0 flex-1 flex-col"
      >
        <div className="shrink-0 px-5 pt-3">
          <TabsList aria-label={t("titleArtwork.dialogTitle")}>
            {KINDS.map((entry) => (
              <TabsTrigger
                key={entry}
                id={
                  entry === "POSTER"
                    ? "title-artwork-tab-poster"
                    : "title-artwork-tab-background"
                }
                value={entry}
                disabled={busy !== null}
              >
                {entry === "POSTER"
                  ? t("titleArtwork.poster")
                  : t("titleArtwork.background")}
              </TabsTrigger>
            ))}
          </TabsList>
        </div>
        {/* The div scrolls: a fieldset does not clip its positioned children. */}
        <div className="min-h-0 min-w-0 flex-1 overflow-y-auto px-5 py-3">
          <fieldset
            disabled={busy !== null}
            aria-busy={activeTab?.status === "loading"}
            className="min-w-0"
          >
            <TitleArtworkTabBody
              kind={kind}
              tab={activeTab}
              pendingId={pendingId}
              filter={filters[kind] ?? TITLE_ARTWORK_ALL_LANGUAGES}
              onFilterChange={(filter) =>
                setFilters((current) => ({ ...current, [kind]: filter }))
              }
              onSelect={(id) => {
                setActionError(null);
                setPending((current) => ({ ...current, [kind]: id }));
              }}
              onRetry={() => void load(kind)}
            />
          </fieldset>
        </div>
      </Tabs>

      <div className="flex shrink-0 flex-col gap-2 border-t border-[var(--scry-border)] px-5 py-3">
        {actionError ? (
          <p
            role="alert"
            className="text-[13px] text-[var(--scry-danger-text)]"
          >
            {actionError}
          </p>
        ) : null}
        <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
          <Button
            id="title-artwork-cancel"
            type="button"
            variant="outline"
            size="sm"
            disabled={busy !== null}
            onClick={onCancel}
          >
            {t("label.cancel")}
          </Button>
          <Button
            id="title-artwork-apply"
            type="button"
            variant="primary"
            size="sm"
            disabled={busy !== null || !canApply}
            onClick={() => void runAction("apply")}
          >
            {busy === "apply" ? <LoadingMark className="size-3.5" /> : null}
            {kind === "POSTER"
              ? t("titleArtwork.usePoster")
              : t("titleArtwork.useBackground")}
          </Button>
        </div>
      </div>
    </>
  );
}

function TitleArtworkTabBody({
  kind,
  tab,
  pendingId,
  filter,
  onFilterChange,
  onSelect,
  onRetry,
}: {
  kind: TitleArtworkKind;
  tab: TabState | undefined;
  pendingId: string | null;
  filter: string;
  onFilterChange: (filter: string) => void;
  onSelect: (id: string) => void;
  onRetry: () => void;
}) {
  const t = useTranslate();
  const options = React.useMemo(
    () => (tab?.status === "loaded" ? tab.payload.options : []),
    [tab],
  );
  const chips = React.useMemo(
    () => titleArtworkLanguageChips(options),
    [options],
  );
  const activeFilter = effectiveTitleArtworkLanguageFilter(chips, filter);
  const visible = React.useMemo(
    () => filterTitleArtworkOptions(options, activeFilter),
    [activeFilter, options],
  );
  const gridClass =
    kind === "POSTER"
      ? "grid grid-cols-2 gap-3 min-[480px]:grid-cols-3 sm:grid-cols-4 md:grid-cols-5"
      : "grid grid-cols-1 gap-3 min-[480px]:grid-cols-2 md:grid-cols-3";

  if (tab === undefined || tab.status === "loading") {
    return (
      <div role="status">
        <span className="sr-only">{t("label.loading")}</span>
        <div className={gridClass} aria-hidden="true">
          {Array.from({ length: kind === "POSTER" ? 10 : 6 }, (_, index) => (
            <Skeleton
              key={index}
              className={cn(
                "w-full rounded-[10px]",
                kind === "POSTER" ? "aspect-[2/3]" : "aspect-video",
              )}
            />
          ))}
        </div>
      </div>
    );
  }

  if (tab.status === "error") {
    return (
      <div className="flex flex-col items-center gap-3 py-10 text-center">
        <p role="alert" className="text-sm text-[var(--scry-danger-text)]">
          {tab.message}
        </p>
        <Button type="button" variant="outline" size="sm" onClick={onRetry}>
          {t("label.retry")}
        </Button>
      </div>
    );
  }

  if (options.length === 0) {
    return (
      <p className="py-10 text-center text-sm text-muted-foreground">
        {t("titleArtwork.empty")}
      </p>
    );
  }

  const languageLabel = (key: string) =>
    key === TITLE_ARTWORK_NO_TEXT
      ? t("titleArtwork.noText")
      : formatLanguage(key);

  return (
    <div className="space-y-3">
      {chips.length > 1 ? (
        <div
          role="group"
          aria-label={t("titleArtwork.languageFilter")}
          className="flex flex-wrap gap-1.5"
        >
          <LanguageChip
            label={t("label.all")}
            count={options.length}
            active={activeFilter === TITLE_ARTWORK_ALL_LANGUAGES}
            onClick={() => onFilterChange(TITLE_ARTWORK_ALL_LANGUAGES)}
          />
          {chips.map((chip) => (
            <LanguageChip
              key={chip.key}
              label={languageLabel(chip.key)}
              count={chip.count}
              active={activeFilter === chip.key}
              onClick={() => onFilterChange(chip.key)}
            />
          ))}
        </div>
      ) : null}
      <div className={gridClass}>
        {visible.map((option) => (
          <TitleArtworkTile
            key={option.id}
            kind={kind}
            option={option}
            pendingId={pendingId}
            languageLabel={languageLabel(
              titleArtworkLanguageKey(option.language),
            )}
            onSelect={onSelect}
          />
        ))}
      </div>
    </div>
  );
}

function LanguageChip({
  label,
  count,
  active,
  onClick,
}: {
  label: string;
  count: number;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={cn(
        "touch-target inline-flex h-7 items-center gap-1.5 rounded-full border px-3 text-xs font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)] disabled:opacity-50",
        active
          ? "border-[var(--scry-baccent)] bg-[rgba(var(--scry-accent-rgb),0.16)] text-[var(--scry-accent-text)]"
          : "border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[var(--scry-muted2)] hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]",
      )}
    >
      {label}
      <span className="tabular-nums opacity-70">{count}</span>
    </button>
  );
}

function TitleArtworkTile({
  kind,
  option,
  pendingId,
  languageLabel,
  onSelect,
}: {
  kind: TitleArtworkKind;
  option: TitleArtworkOptionRecord;
  pendingId: string | null;
  languageLabel: string;
  onSelect: (id: string) => void;
}) {
  const t = useTranslate();
  const [failed, setFailed] = React.useState(false);
  const state = titleArtworkOptionState(option, pendingId);
  const resolution = titleArtworkResolution(option);
  const source = option.source.toUpperCase();
  const id = selectorId("title-artwork-option", option.id);
  const label = resolution
    ? t("titleArtwork.optionLabelWithSize", {
        source,
        language: languageLabel,
        width: resolution.width,
        height: resolution.height,
      })
    : t("titleArtwork.optionLabel", { source, language: languageLabel });

  return (
    <button
      id={id}
      type="button"
      aria-pressed={state.selected}
      aria-disabled={!state.selectable || undefined}
      aria-label={label}
      aria-describedby={`${id}-status`}
      onClick={() => {
        if (state.selectable) onSelect(option.id);
      }}
      className={cn(
        "group relative flex min-w-0 flex-col overflow-hidden rounded-[10px] border bg-[var(--scry-inset)] text-left transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--scry-card2)] disabled:cursor-not-allowed",
        state.selected
          ? "border-[var(--scry-accent)] after:pointer-events-none after:absolute after:inset-0 after:z-10 after:rounded-[9px] after:shadow-[inset_0_0_0_2px_var(--scry-accent)] after:content-['']"
          : "border-[var(--scry-border2)]",
        state.selectable
          ? "cursor-pointer hover:border-[var(--scry-baccent)]"
          : "cursor-not-allowed",
      )}
    >
      <span
        className={cn(
          "relative block w-full overflow-hidden bg-[var(--scry-well,var(--scry-bg))]",
          kind === "POSTER" ? "aspect-[2/3]" : "aspect-video",
        )}
      >
        {failed ? (
          <span className="absolute inset-0 flex items-center justify-center text-[var(--scry-muted3)]">
            <ImageOff aria-hidden="true" className="size-5" />
          </span>
        ) : (
          <img
            src={option.thumbnailUrl}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            onError={() => setFailed(true)}
            className={cn(
              "absolute inset-0 h-full w-full object-cover",
              state.unavailable && "opacity-35 grayscale",
            )}
          />
        )}
        {state.selected ? (
          <span className="absolute right-1.5 top-1.5 flex size-6 items-center justify-center rounded-full bg-[var(--scry-accent)] text-primary-foreground shadow-[0_2px_8px_rgba(0,0,0,0.45)]">
            <Check aria-hidden="true" className="size-4" strokeWidth={3} />
          </span>
        ) : null}
      </span>
      <span
        id={`${id}-status`}
        className="flex min-w-0 flex-col gap-1 px-2 py-1.5 text-[11px] leading-tight"
      >
        <span className="flex min-w-0 flex-wrap items-center gap-1">
          <Badge tone="neutral" className="px-1.5 py-0 text-[10px]">
            {source}
          </Badge>
          <span className="min-w-0 truncate text-[var(--scry-ink2)]">
            {languageLabel}
          </span>
          {resolution ? (
            <span className="tabular-nums text-[var(--scry-muted3)]">
              {t("titleArtwork.resolution", resolution)}
            </span>
          ) : null}
        </span>
        {state.automatic || state.unavailable || state.noLongerListed ? (
          <span className="flex min-w-0 flex-wrap items-center gap-1">
            {state.automatic ? (
              <Badge tone="accent" className="px-1.5 py-0 text-[10px]">
                {t("titleArtwork.automatic")}
              </Badge>
            ) : null}
            {state.unavailable ? (
              <Badge tone="negative" className="px-1.5 py-0 text-[10px]">
                {t("titleArtwork.unavailable")}
              </Badge>
            ) : null}
            {state.noLongerListed ? (
              <span className="text-[var(--scry-warning-text)]">
                {t("titleArtwork.noLongerListed")}
              </span>
            ) : null}
          </span>
        ) : null}
      </span>
    </button>
  );
}
