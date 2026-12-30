import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import * as React from "react";
import { AlertTriangle } from "lucide-react";
import { useClient } from "urql";

import { CheckboxField } from "@/components/ui/checkbox";
import { useTranslate } from "@/lib/context/translate-context";
import { getGraphqlLanguage } from "@/lib/graphql/urql-client";
import type { Facet } from "@/lib/types/titles";
import {
  monitorSelectionMovieKey,
  normalizeMonitorSelection,
  type MonitorSelectionDraft,
  type MonitorSelectionMovieDraft,
} from "@/lib/utils/monitor-selection";
import {
  defaultMonitorSelection,
  loadSeriesMonitorChoices,
  seriesMonitorChoicesKey,
  seriesMonitorIdentityKey,
  type SeasonChoice,
  type SeriesMonitorChoices,
  type SeriesMovieChoice,
} from "@/lib/utils/series-monitor-choices";
import { selectorId } from "@/lib/utils/dom-ids";
import { cn } from "@/lib/utils";
import { LoadingMark } from "@/components/common/loading-mark";

type MonitorSelectionPickerProps = {
  facet: Facet;
  /** The series' SMG title id; preferred over the TVDB id when present. */
  smgId?: number | null;
  tvdbId: string;
  value: MonitorSelectionDraft;
  onChange: (value: MonitorSelectionDraft) => void;
  onLoadingChange?: (loading: boolean) => void;
  disabled?: boolean;
  idPrefix: string;
  className?: string;
  /**
   * Start with specials (season 0) selected when nothing is picked yet. Null
   * while the caller is still reading its specials setting: the defaults are
   * seeded only once it is known.
   */
  includeSpecialsByDefault?: boolean | null;
};

export function MonitorSelectionPicker({
  facet,
  smgId,
  tvdbId,
  value,
  onChange,
  onLoadingChange,
  disabled = false,
  idPrefix,
  className,
  includeSpecialsByDefault = false,
}: MonitorSelectionPickerProps) {
  const t = useTranslate();
  const client = useClient();
  const normalizedTvdbId = tvdbId.trim();
  const normalizedSmgId = smgId != null && smgId > 0 ? smgId : null;
  // A series TVDB does not have is identified by its SMG title id.
  const seriesIdentityKey = seriesMonitorIdentityKey(
    normalizedSmgId,
    normalizedTvdbId,
  );
  const [choices, setChoices] = React.useState<SeriesMonitorChoices | null>(
    null,
  );
  // The series and language the loaded choices belong to.
  const [choicesKey, setChoicesKey] = React.useState<string | null>(null);
  const [loading, setLoading] = React.useState(false);
  const [loadError, setLoadError] = React.useState<string | null>(null);
  const [retryCount, setRetryCount] = React.useState(0);
  // `onChange` identity changes with every parent render; keeping the callbacks
  // and the current draft in refs stops the load effect from re-running (and
  // re-seeding the defaults) on every keystroke elsewhere in the dialog.
  const onChangeRef = React.useRef(onChange);
  const onLoadingChangeRef = React.useRef(onLoadingChange);
  const seededSelectionRef = React.useRef<string | null>(null);
  const hasSelection =
    value.seasonNumbers.length > 0 || value.seriesMovies.length > 0;
  const hasSelectionRef = React.useRef(hasSelection);

  // Declared before the load effect so the refs are current whenever it re-runs.
  React.useEffect(() => {
    onChangeRef.current = onChange;
    onLoadingChangeRef.current = onLoadingChange;
    hasSelectionRef.current = hasSelection;
  });

  React.useEffect(() => {
    if (!seriesIdentityKey) {
      setChoices(null);
      setLoadError(null);
      setLoading(false);
      onLoadingChangeRef.current?.(false);
      return;
    }

    let active = true;
    const language = getGraphqlLanguage();
    const cacheKey = seriesMonitorChoicesKey(seriesIdentityKey, language);
    setChoicesKey(null);
    setLoading(true);
    setLoadError(null);
    onLoadingChangeRef.current?.(true);

    const pending = loadSeriesMonitorChoices(client, {
      smgId: normalizedSmgId,
      tvdbId: normalizedTvdbId,
      language,
    });

    void pending
      .then((loaded) => {
        if (!active) return;
        setChoices(loaded);
        setChoicesKey(cacheKey);
      })
      .catch((error: unknown) => {
        if (!active) return;
        setChoices(null);
        setLoadError(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
        );
      })
      .finally(() => {
        if (!active) return;
        setLoading(false);
        onLoadingChangeRef.current?.(false);
      });

    return () => {
      active = false;
    };
  }, [
    client,
    normalizedSmgId,
    normalizedTvdbId,
    retryCount,
    seriesIdentityKey,
    t,
  ]);

  // Seed the defaults once the choices are loaded and the caller knows its
  // specials setting. Only seed when the caller opened with nothing picked; a
  // prefilled draft (an existing request being approved or edited) is the
  // user's own selection and must survive.
  React.useEffect(() => {
    if (!choices || !choicesKey || includeSpecialsByDefault == null) return;
    if (hasSelectionRef.current || seededSelectionRef.current === choicesKey) {
      return;
    }
    seededSelectionRef.current = choicesKey;
    onChangeRef.current(
      defaultMonitorSelection(choices, includeSpecialsByDefault),
    );
  }, [choices, choicesKey, includeSpecialsByDefault]);

  const selectedSeasons = React.useMemo(
    () => new Set(value.seasonNumbers),
    [value.seasonNumbers],
  );
  const selectedMovieKeys = React.useMemo(
    () =>
      new Set(
        value.seriesMovies
          .map((movie) => monitorSelectionMovieKey(movie))
          .filter((key): key is string => key !== null),
      ),
    [value.seriesMovies],
  );

  const emit = React.useCallback((next: MonitorSelectionDraft) => {
    onChangeRef.current(normalizeMonitorSelection(next));
  }, []);

  const toggleSeason = (seasonNumber: number, checked: boolean) => {
    emit({
      ...value,
      seasonNumbers: checked
        ? [...value.seasonNumbers, seasonNumber]
        : value.seasonNumbers.filter((number) => number !== seasonNumber),
    });
  };

  const toggleMovie = (movie: SeriesMovieChoice, checked: boolean) => {
    const withoutMovie = value.seriesMovies.filter(
      (candidate) => monitorSelectionMovieKey(candidate) !== movie.key,
    );
    const nextMovie: MonitorSelectionMovieDraft = {
      name: movie.name,
      externalIds: movie.externalIds,
    };
    emit({
      ...value,
      seriesMovies: checked ? [...withoutMovie, nextMovie] : withoutMovie,
    });
  };

  const seasonLabel = (season: SeasonChoice): string => {
    if (season.number === 0) {
      return t("monitorSelection.specials");
    }
    return season.label
      ? t("monitorSelection.seasonNamed", {
          number: season.number,
          name: season.label,
        })
      : t("monitorSelection.season", { number: season.number });
  };

  const movieLabel = (movie: SeriesMovieChoice): string =>
    movie.year ? `${movie.name} (${movie.year})` : movie.name;

  if (!seriesIdentityKey) {
    return (
      <div
        id={`${idPrefix}-monitor-selection-unavailable`}
        className={cn(
          "flex items-start gap-2 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2 text-sm text-[var(--scry-muted)]",
          className,
        )}
      >
        <AlertTriangle className="mt-0.5 h-4 w-4 flex-none text-[var(--scry-warning-text)]" />
        <span>{t("monitorSelection.unavailable")}</span>
      </div>
    );
  }

  return (
    <div
      id={`${idPrefix}-monitor-selection`}
      className={cn(
        "space-y-4 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] p-3",
        className,
      )}
    >
      {loading ? (
        <div
          id={`${idPrefix}-monitor-selection-loading`}
          className="flex items-center gap-2 text-sm text-[var(--scry-muted)]"
        >
          <LoadingMark className="h-4 w-4 text-[var(--scry-accent)]" />
          <span>{t("monitorSelection.loading")}</span>
        </div>
      ) : null}

      {!loading && loadError ? (
        <div
          id={`${idPrefix}-monitor-selection-error`}
          className="flex flex-wrap items-center gap-2 text-sm text-[var(--scry-danger)]"
        >
          <AlertTriangle className="h-4 w-4 flex-none" />
          <span className="min-w-0 flex-1">
            {t("monitorSelection.loadFailed")}
          </span>
          <button
            type="button"
            id={`${idPrefix}-monitor-selection-retry`}
            className="touch-target text-xs font-medium text-[var(--scry-accent-text)] underline underline-offset-2"
            onClick={() => setRetryCount((count) => count + 1)}
          >
            {t("monitorSelection.retry")}
          </button>
        </div>
      ) : null}

      {!loading && !loadError && choices ? (
        <>
          <section className="space-y-2">
            <header className="flex items-center justify-between gap-3">
              <span className="text-xs font-semibold uppercase tracking-wide text-[var(--scry-faint)]">
                {t("monitorSelection.seasons")}
              </span>
              {choices.seasons.length > 0 ? (
                <span className="flex items-center gap-3">
                  <button
                    type="button"
                    id={`${idPrefix}-monitor-selection-seasons-all`}
                    className="touch-target text-xs font-medium text-[var(--scry-accent-text)] underline underline-offset-2 disabled:opacity-50"
                    disabled={disabled}
                    onClick={() =>
                      emit({
                        ...value,
                        seasonNumbers: choices.seasons.map(
                          (season) => season.number,
                        ),
                      })
                    }
                  >
                    {t("monitorSelection.selectAll")}
                  </button>
                  <button
                    type="button"
                    id={`${idPrefix}-monitor-selection-seasons-clear`}
                    className="touch-target text-xs font-medium text-[var(--scry-accent-text)] underline underline-offset-2 disabled:opacity-50"
                    disabled={disabled}
                    onClick={() => emit({ ...value, seasonNumbers: [] })}
                  >
                    {t("monitorSelection.clear")}
                  </button>
                </span>
              ) : null}
            </header>
            {choices.seasons.length === 0 ? (
              <p className="text-sm text-[var(--scry-muted)]">
                {t("monitorSelection.noSeasons")}
              </p>
            ) : (
              // CSS columns fill top-to-bottom, so seasons read 1, 2, 3 down the
              // first column rather than across the row.
              <div className="-mb-2 gap-x-2 sm:columns-2 lg:columns-3">
                {choices.seasons.map((season) => (
                  <CheckboxField
                    key={season.number}
                    id={selectorId(idPrefix, "season", String(season.number))}
                    size="compact"
                    className="mb-2 break-inside-avoid"
                    label={seasonLabel(season)}
                    checked={selectedSeasons.has(season.number)}
                    disabled={disabled}
                    onCheckedChange={(checked) =>
                      toggleSeason(season.number, checked === true)
                    }
                  />
                ))}
              </div>
            )}
          </section>

          {facet === "ANIME" && choices.seriesMovies.length > 0 ? (
            <section className="space-y-2">
              <header className="flex items-center justify-between gap-3">
                <span className="text-xs font-semibold uppercase tracking-wide text-[var(--scry-faint)]">
                  {t("monitorSelection.seriesMovies")}
                </span>
                <span className="flex items-center gap-3">
                  <button
                    type="button"
                    id={`${idPrefix}-monitor-selection-movies-all`}
                    className="touch-target text-xs font-medium text-[var(--scry-accent-text)] underline underline-offset-2 disabled:opacity-50"
                    disabled={disabled}
                    onClick={() =>
                      emit({
                        ...value,
                        seriesMovies: choices.seriesMovies.map((movie) => ({
                          name: movie.name,
                          externalIds: movie.externalIds,
                        })),
                      })
                    }
                  >
                    {t("monitorSelection.selectAll")}
                  </button>
                  <button
                    type="button"
                    id={`${idPrefix}-monitor-selection-movies-clear`}
                    className="touch-target text-xs font-medium text-[var(--scry-accent-text)] underline underline-offset-2 disabled:opacity-50"
                    disabled={disabled}
                    onClick={() => emit({ ...value, seriesMovies: [] })}
                  >
                    {t("monitorSelection.clear")}
                  </button>
                </span>
              </header>
              <div className="-mb-2 gap-x-2 sm:columns-2">
                {choices.seriesMovies.map((movie) => (
                  <CheckboxField
                    key={movie.key}
                    id={selectorId(idPrefix, "movie", movie.key)}
                    size="compact"
                    className="mb-2 break-inside-avoid"
                    label={movieLabel(movie)}
                    checked={selectedMovieKeys.has(movie.key)}
                    disabled={disabled}
                    onCheckedChange={(checked) =>
                      toggleMovie(movie, checked === true)
                    }
                  />
                ))}
              </div>
            </section>
          ) : null}

          {!hasSelection ? (
            <p
              id={`${idPrefix}-monitor-selection-empty`}
              className="text-sm text-[var(--scry-warning-text)]"
            >
              {t("monitorSelection.emptyHint")}
            </p>
          ) : null}
        </>
      ) : null}
    </div>
  );
}
