import * as React from "react";
import { Columns3, Search, X } from "lucide-react";

import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import { Button } from "@/components/ui/button";
import { Checkbox, CheckboxField } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import {
  MultiSelectDropdown,
  type MultiSelectOption,
} from "@/components/ui/multi-select-dropdown";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { SingleSelectField } from "@/components/ui/select";
import { mediaFileRoleLabelKey } from "@/components/views/library-files/library-file-cells";
import { useTranslate } from "@/lib/context/translate-context";
import type { LibraryRecord } from "@/lib/types";
import type {
  LibraryMediaFileFilterOptions,
  MediaFileRole,
} from "@/lib/types/library-files";
import {
  MEDIA_FILE_ROLES,
  type LibraryFilesUrlState,
} from "@/lib/utils/library-files-url";
import {
  OPTIONAL_LIBRARY_FILE_COLUMNS,
  type OptionalLibraryFileColumn,
} from "@/lib/utils/library-files-columns";

const TRIGGER_CLASS =
  "h-10 w-full rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[13px] text-[var(--scry-body)] shadow-none max-md:h-11 sm:w-[180px]";

const ALL_SEASONS = "all";
const SEARCH_DELAY_MS = 300;

const COLUMN_LABEL_KEY = {
  video: "transcoding.profile.video",
  audio: "transcoding.profile.audio",
  added: "mediaInfo.added",
} satisfies Record<OptionalLibraryFileColumn, string>;

/** The text filter, applied a moment after typing stops. */
export function LibraryFilesSearch({
  search,
  onSearchChange,
}: {
  search: string;
  onSearchChange: (search: string) => void;
}) {
  const t = useTranslate();
  const [draft, setDraft] = React.useState(search);
  // The last search seen in the address and the last one sent to it: a change
  // that is not an echo of the typing (Back, Clear filters) replaces the draft.
  const [seen, setSeen] = React.useState(search);
  const [sent, setSent] = React.useState(search);
  if (search !== seen) {
    setSeen(search);
    if (search !== sent) {
      setDraft(search);
      setSent(search);
    }
  }
  React.useEffect(() => {
    const next = draft.trim();
    if (next === search) return;
    const timer = window.setTimeout(() => {
      setSent(next);
      onSearchChange(next);
    }, SEARCH_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, [draft, onSearchChange, search]);

  const label = t("settings.ruleTestStoredFileFilter");
  return (
    <div className="relative min-w-0 flex-1 sm:max-w-sm">
      <Search
        aria-hidden="true"
        className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-[var(--scry-faint)]"
      />
      <Input
        id="library-files-search"
        type="search"
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        placeholder={label}
        aria-label={label}
        className="h-10 pl-9 max-md:h-11"
      />
    </div>
  );
}

/** Shows and hides the columns that may be hidden. */
export function LibraryFilesColumnsButton({
  hiddenColumns,
  onColumnVisibleChange,
}: {
  hiddenColumns: ReadonlySet<OptionalLibraryFileColumn>;
  onColumnVisibleChange: (
    column: OptionalLibraryFileColumn,
    visible: boolean,
  ) => void;
}) {
  const t = useTranslate();
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          id="library-files-columns"
          type="button"
          variant="outline"
          className="h-10 rounded-[10px] border !border-[rgba(var(--scry-accent-rgb),0.55)] bg-[var(--scry-inset)] px-3 text-[13px] text-[var(--scry-muted2)] shadow-none transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]"
        >
          <Columns3 className="!size-4" />
          {t("title.columns")}
        </Button>
      </PopoverTrigger>
      <PopoverContent
        align="end"
        className="w-[236px] rounded-[11px] border border-[var(--scry-border2)] bg-[var(--scry-soft)] p-[7px] shadow-[0_18px_44px_rgba(0,0,0,0.55)]"
      >
        <p className="px-2 pb-1 pt-1 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-faint2)]">
          {t("title.toggleColumns")}
        </p>
        {OPTIONAL_LIBRARY_FILE_COLUMNS.map((column) => {
          const label = t(COLUMN_LABEL_KEY[column]);
          return (
            <label
              key={column}
              className="flex cursor-pointer items-center gap-2.5 rounded-[8px] px-2 py-[7px] text-[13px] text-[var(--scry-text2)] transition hover:bg-[var(--scry-hover)]"
            >
              <Checkbox
                id={`library-files-column-${column}`}
                size="compact"
                checked={!hiddenColumns.has(column)}
                onCheckedChange={(checked) =>
                  onColumnVisibleChange(column, checked === true)
                }
                aria-label={label}
              />
              <span className="min-w-0 truncate">{label}</span>
            </label>
          );
        })}
      </PopoverContent>
    </Popover>
  );
}

/** What a filter's button reads: its name, then what is picked. */
function filterTriggerLabel(name: string, picked: string[]): string {
  return picked.length > 2
    ? `${name} (${picked.length})`
    : `${name}: ${picked.join(", ")}`;
}

function ValueFilter({
  id,
  name,
  options,
  selected,
  onChange,
}: {
  id: string;
  name: string;
  options: readonly string[];
  selected: string[];
  onChange: (values: string[]) => void;
}) {
  // A picked value stays listed when no file has it any more, so it can be
  // unpicked.
  const listed = React.useMemo<MultiSelectOption[]>(
    () =>
      [...new Set([...options, ...selected])].map((value) => ({
        value,
        label: value,
      })),
    [options, selected],
  );
  return (
    <MultiSelectDropdown
      id={id}
      options={listed}
      selectedValues={selected}
      onSelectedValuesChange={onChange}
      triggerLabel={filterTriggerLabel(name, selected)}
      placeholder={name}
      disabled={listed.length === 0}
      optionIdPrefix={id}
      triggerClassName={TRIGGER_CLASS}
      contentClassName="min-w-[220px]"
    />
  );
}

export function LibraryFilesFilterRow({
  state,
  onChange,
  options,
  libraries,
  hasEpisodes,
  showReleaseGroup,
  titleName,
  seasons,
}: {
  state: LibraryFilesUrlState;
  onChange: (change: Partial<LibraryFilesUrlState>) => void;
  options: LibraryMediaFileFilterOptions;
  libraries: LibraryRecord[];
  hasEpisodes: boolean;
  /** Whether to offer release groups; one already chosen can still be undone. */
  showReleaseGroup: boolean;
  /** The title the page is narrowed to, or null when it shows them all. */
  titleName: string | null;
  seasons: readonly number[];
}) {
  const t = useTranslate();
  const roleOptions = React.useMemo(
    () =>
      MEDIA_FILE_ROLES.map((role) => ({
        value: role,
        label: t(mediaFileRoleLabelKey(role)),
      })),
    [t],
  );
  const seasonOptions = React.useMemo(
    () => [
      { value: ALL_SEASONS, label: t("libraryFiles.allSeasons") },
      ...[
        ...new Set([
          ...seasons,
          ...(state.season === null ? [] : [state.season]),
        ]),
      ]
        .sort((left, right) => left - right)
        .map((season) => ({
          value: String(season),
          label:
            season === 0
              ? t("title.specials")
              : t("title.seasonNumber", { number: season }),
        })),
    ],
    [seasons, state.season, t],
  );

  return (
    <div className="flex flex-col gap-2 sm:flex-row sm:flex-wrap sm:items-center">
      {titleName === null ? null : (
        <span
          id="library-files-title-filter"
          className="inline-flex h-10 max-w-full items-center gap-1 self-start rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-chip)] pl-3 pr-1 text-[13px] text-[var(--scry-ink2)] max-md:h-11 sm:max-w-[320px]"
        >
          <span className="min-w-0 truncate">{titleName}</span>
          <IconButton
            id="library-files-title-filter-remove"
            appearance="ghost"
            label={t("dashboard.layout.removePanel", { name: titleName })}
            onClick={() => onChange({ titleId: null })}
            className="max-md:size-11"
            tooltipUseProvider={false}
          >
            <X className="size-4" />
          </IconButton>
        </span>
      )}
      {titleName !== null && hasEpisodes ? (
        <SingleSelectField
          id="library-files-season"
          aria-label={t("grabDialog.season")}
          options={seasonOptions}
          value={state.season === null ? ALL_SEASONS : String(state.season)}
          onValueChange={(value) =>
            onChange({ season: value === ALL_SEASONS ? null : Number(value) })
          }
          triggerClassName={TRIGGER_CLASS}
        />
      ) : null}
      <ValueFilter
        id="library-files-quality"
        name={t("episode.quality")}
        options={options.qualityLabels}
        selected={state.qualityLabels}
        onChange={(qualityLabels) => onChange({ qualityLabels })}
      />
      {showReleaseGroup || state.releaseGroups.length > 0 ? (
        <ValueFilter
          id="library-files-release-group"
          name={t("mediaInfo.releaseGroup")}
          options={options.releaseGroups}
          selected={state.releaseGroups}
          onChange={(releaseGroups) => onChange({ releaseGroups })}
        />
      ) : null}
      <MultiSelectDropdown
        id="library-files-version"
        options={roleOptions}
        selectedValues={state.roles}
        onSelectedValuesChange={(values) =>
          onChange({
            roles: MEDIA_FILE_ROLES.filter((role: MediaFileRole) =>
              values.includes(role),
            ),
          })
        }
        triggerLabel={filterTriggerLabel(
          t("label.version"),
          state.roles.map((role) => t(mediaFileRoleLabelKey(role))),
        )}
        placeholder={t("label.version")}
        optionIdPrefix="library-files-version"
        triggerClassName={TRIGGER_CLASS}
      />
      {libraries.length > 1 ? (
        <LibraryMultiSelect
          triggerId="library-files-library"
          libraries={libraries}
          selectedLibraryIds={state.libraryIds}
          onSelectedLibraryIdsChange={(libraryIds) => onChange({ libraryIds })}
          triggerClassName={TRIGGER_CLASS}
          contentClassName="min-w-[220px]"
        />
      ) : null}
      {hasEpisodes ? (
        <CheckboxField
          id="library-files-unassigned"
          label={t("libraryFiles.unassignedOnly")}
          checked={state.unassignedOnly}
          onCheckedChange={(checked) =>
            onChange({ unassignedOnly: checked === true })
          }
          className="min-h-10 items-center gap-2 px-1 max-md:min-h-11"
          checkboxClassName="mt-0"
          labelClassName="whitespace-nowrap text-[13px]"
        />
      ) : null}
    </div>
  );
}
