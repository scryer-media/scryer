// MOCKUP ONLY. Static, local-state controls that show a proposed granular
// filter builder inside the real filter panels. Nothing here reaches the
// server, and the text is not translated yet.
import * as React from "react";
import {
  Ban,
  BookmarkPlus,
  CalendarClock,
  Check,
  ChevronDown,
  Clapperboard,
  Globe2,
  HardDrive,
  Hash,
  LibraryBig,
  SlidersHorizontal,
  Type,
  Plus,
  Star,
  X,
} from "lucide-react";
import { Link } from "react-router";

import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  SUBTITLE_LANGUAGES,
  type SubtitleLanguage,
} from "@/lib/constants/subtitle-languages";
import { cn } from "@/lib/utils";

type ChipState = "off" | "include" | "exclude";

const NEXT_CHIP_STATE: Record<ChipState, ChipState> = {
  off: "include",
  include: "exclude",
  exclude: "off",
};

const RATING_SOURCES: Array<{ value: string; label: string; unit: string }> = [
  { value: "imdb", label: "IMDb", unit: "/ 10" },
  { value: "tomatoes", label: "Rotten Tomatoes", unit: "%" },
  { value: "audience", label: "Popcornmeter", unit: "%" },
  { value: "metacritic", label: "Metacritic", unit: "/ 100" },
  { value: "metacritic_user", label: "Metacritic User", unit: "/ 10" },
  { value: "letterboxd", label: "Letterboxd", unit: "/ 5" },
  { value: "tmdb", label: "TMDB", unit: "/ 10" },
  { value: "trakt", label: "Trakt", unit: "/ 10" },
  { value: "mdblist", label: "MDBList", unit: "/ 100" },
  { value: "mal", label: "MyAnimeList", unit: "/ 10" },
  { value: "anilist", label: "AniList", unit: "/ 100" },
  { value: "anidb", label: "AniDB", unit: "/ 10" },
];

type RatingRow = {
  id: number;
  source: string;
  op: "gte" | "lte" | "between";
  value: string;
  upper: string;
  votes: string | null;
};

const SMALL_SELECT =
  "h-8 w-full min-w-0 px-2.5 text-[12.5px] bg-[var(--scry-inset)]";
const SMALL_INPUT =
  "h-8 rounded-[9px] border-[var(--scry-border2)] bg-[var(--scry-inset)] px-2 text-center text-[12.5px] shadow-none";

function Section({
  icon,
  title,
  count,
  action,
  defaultOpen = true,
  children,
}: {
  icon: React.ReactNode;
  title: string;
  count: number;
  action?: React.ReactNode;
  defaultOpen?: boolean;
  children: React.ReactNode;
}) {
  const [open, setOpen] = React.useState(defaultOpen);
  return (
    <div className="border-t border-[var(--scry-border2)] py-3.5">
      <div className="flex items-center justify-between gap-2">
        <button
          type="button"
          onClick={() => setOpen((value) => !value)}
          className="flex min-w-0 items-center gap-1.5 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]"
        >
          {icon}
          <span className="truncate">{title}</span>
          {count > 0 ? (
            <span className="rounded-full bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 py-px text-[10.5px] font-bold text-[var(--scry-accent-text)]">
              {count}
            </span>
          ) : null}
          <ChevronDown
            className={cn(
              "h-3.5 w-3.5 shrink-0 transition",
              open ? "" : "-rotate-90",
            )}
          />
        </button>
        {open ? action : null}
      </div>
      {open ? <div className="mt-3">{children}</div> : null}
    </div>
  );
}

function MatchToggle() {
  const [any, setAny] = React.useState(false);
  return (
    <div className="flex overflow-hidden rounded-[8px] border border-[var(--scry-border2)] text-[11px] font-semibold">
      {[
        { key: false, label: "All" },
        { key: true, label: "Any" },
      ].map((option) => (
        <button
          key={option.label}
          type="button"
          aria-pressed={any === option.key}
          onClick={() => setAny(option.key)}
          className={cn(
            "px-2.5 py-1 transition",
            any === option.key
              ? "bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
              : "bg-[var(--scry-bg)] text-[var(--scry-muted)]",
          )}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

function RatingConditions({ initial }: { initial: RatingRow[] }) {
  const [rows, setRows] = React.useState(initial);
  const [hideUnrated, setHideUnrated] = React.useState(true);
  const update = (id: number, patch: Partial<RatingRow>) =>
    setRows((current) =>
      current.map((row) => (row.id === id ? { ...row, ...patch } : row)),
    );
  return (
    <Section
      icon={<Star className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
      title="Ratings"
      count={rows.length}
      action={<MatchToggle />}
    >
      <div className="grid gap-2">
        {rows.map((row) => {
          const source = RATING_SOURCES.find(
            (candidate) => candidate.value === row.source,
          );
          return (
            <div
              key={row.id}
              className="rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] p-2"
            >
              <div className="flex items-center gap-1.5">
                <Select
                  value={row.source}
                  onValueChange={(value) => update(row.id, { source: value })}
                >
                  <SelectTrigger size="compact" className={SMALL_SELECT}>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {RATING_SOURCES.map((option) => (
                      <SelectItem key={option.value} value={option.value}>
                        {option.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <button
                  type="button"
                  aria-label="Remove rating"
                  onClick={() =>
                    setRows((current) =>
                      current.filter((candidate) => candidate.id !== row.id),
                    )
                  }
                  className="flex size-8 shrink-0 items-center justify-center rounded-[8px] text-[var(--scry-muted2)] transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </div>
              <div className="mt-1.5 flex flex-wrap items-center gap-x-1.5 gap-y-1.5 text-[11.5px] text-[var(--scry-faint)]">
                <div className="w-[104px] shrink-0">
                  <Select
                    value={row.op}
                    onValueChange={(value) =>
                      update(row.id, { op: value as RatingRow["op"] })
                    }
                  >
                    <SelectTrigger size="compact" className={SMALL_SELECT}>
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="gte">at least</SelectItem>
                      <SelectItem value="lte">at most</SelectItem>
                      <SelectItem value="between">between</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <Input
                  value={row.value}
                  inputMode="decimal"
                  aria-label="Rating value"
                  onChange={(event) =>
                    update(row.id, { value: event.target.value })
                  }
                  className={cn(SMALL_INPUT, "w-12")}
                />
                {row.op === "between" ? (
                  <>
                    <span>to</span>
                    <Input
                      value={row.upper}
                      inputMode="decimal"
                      aria-label="Upper rating value"
                      onChange={(event) =>
                        update(row.id, { upper: event.target.value })
                      }
                      className={cn(SMALL_INPUT, "w-12")}
                    />
                  </>
                ) : null}
                <span>{source?.unit}</span>
                <span className="ml-auto inline-flex items-center gap-1.5">
                  {row.votes === null ? (
                    <button
                      type="button"
                      onClick={() => update(row.id, { votes: "1000" })}
                      className="inline-flex items-center gap-1 font-medium text-[var(--scry-accent-ring)]"
                    >
                      <Plus className="h-3 w-3" />
                      Min votes
                    </button>
                  ) : (
                    <>
                      <Input
                        value={row.votes}
                        inputMode="numeric"
                        aria-label="Minimum votes"
                        onChange={(event) =>
                          update(row.id, { votes: event.target.value })
                        }
                        className={cn(SMALL_INPUT, "w-[66px]")}
                      />
                      <span>+ votes</span>
                      <button
                        type="button"
                        aria-label="Remove vote minimum"
                        onClick={() => update(row.id, { votes: null })}
                        className="text-[var(--scry-muted2)]"
                      >
                        <X className="h-3 w-3" />
                      </button>
                    </>
                  )}
                </span>
              </div>
            </div>
          );
        })}
      </div>
      <button
        type="button"
        onClick={() =>
          setRows((current) => [
            ...current,
            {
              id: Date.now(),
              source:
                RATING_SOURCES.find(
                  (option) =>
                    !current.some((row) => row.source === option.value),
                )?.value ?? "tmdb",
              op: "gte",
              value: "7",
              upper: "9",
              votes: null,
            },
          ])
        }
        className="mt-2 flex h-8 w-full items-center justify-center gap-1.5 rounded-[9px] border border-dashed border-[var(--scry-border2)] text-xs font-semibold text-[var(--scry-accent-ring)] transition hover:border-[rgba(var(--scry-accent-rgb),0.48)]"
      >
        <Plus className="h-3.5 w-3.5" />
        Add rating source
      </button>
      <button
        type="button"
        aria-pressed={hideUnrated}
        onClick={() => setHideUnrated((value) => !value)}
        className="mt-2.5 flex items-center gap-2 text-left text-[11.5px] text-[var(--scry-text2)]"
      >
        <span
          className={cn(
            "flex h-4 w-4 shrink-0 items-center justify-center rounded-[5px] border",
            hideUnrated
              ? "border-[var(--scry-accent)] bg-[var(--scry-accent)]"
              : "border-[var(--scry-border2)]",
          )}
        >
          {hideUnrated ? <Check className="h-3 w-3 text-white" /> : null}
        </span>
        Hide titles a chosen source has not rated
      </button>
    </Section>
  );
}

type ListOption = SubtitleLanguage;

/**
 * A long list as a searchable multi-select, the same control the required
 * audio languages use, with a second one for what to leave out.
 */
export function ListFilterField({
  label,
  options,
  include,
  onIncludeChange,
  initialExclude = [],
  showCode = false,
  placeholder,
  icon,
}: {
  /** Shown before the label, which then takes the panel's heading style. */
  icon?: React.ReactNode;
  label: string;
  options: ListOption[];
  include: string[];
  onIncludeChange: (values: string[]) => void;
  initialExclude?: string[];
  showCode?: boolean;
  placeholder?: string;
}) {
  const [exclude, setExclude] = React.useState(initialExclude);
  const [showExclude, setShowExclude] = React.useState(
    initialExclude.length > 0,
  );
  return (
    <div className="mb-3.5 last:mb-0">
      <div className="mb-1.5 flex items-center justify-between gap-2">
        <span
          className={
            icon
              ? "flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]"
              : "text-[11.5px] font-semibold text-[var(--scry-text2)]"
          }
        >
          {icon}
          {label}
        </span>
        {showExclude ? null : (
          <button
            type="button"
            onClick={() => setShowExclude(true)}
            className="inline-flex items-center gap-1 text-[11.5px] font-medium text-[var(--scry-accent-ring)]"
          >
            <Ban className="h-3 w-3" />
            Exclude
          </button>
        )}
      </div>
      <SubtitleLanguagePicker
        value={include}
        onChange={onIncludeChange}
        languageOptions={options}
        showCode={showCode}
        searchPlaceholder={`Search ${label.toLowerCase()}...`}
        ariaLabel={label}
        placeholder={placeholder ?? "Any"}
      />
      {showExclude ? (
        <div className="mt-1.5 flex items-start gap-2">
          <span className="mt-2.5 inline-flex shrink-0 items-center gap-1 text-[11.5px] font-semibold text-[var(--scry-danger-text)]">
            <Ban className="h-3 w-3" />
            Not
          </span>
          <SubtitleLanguagePicker
            value={exclude}
            onChange={(values) => {
              setExclude(values);
              if (values.length === 0) setShowExclude(false);
            }}
            languageOptions={options}
            showCode={showCode}
            searchPlaceholder={`Search ${label.toLowerCase()}...`}
            tone="danger"
            ariaLabel={`${label}: exclude`}
            placeholder="Nothing excluded"
          />
        </div>
      ) : null}
    </div>
  );
}

function listOptions(names: string[]): ListOption[] {
  return names.map((name) => ({ code: name, name, nativeName: name }));
}

function MockListField({ field }: { field: ChipField }) {
  const options =
    field.listOptions ?? listOptions(field.options.map((o) => o.name));
  const codeOf = (name: string) =>
    options.find((option) => option.name === name)?.code ?? name;
  const [include, setInclude] = React.useState(() =>
    field.options
      .filter((option) => option.state === "include")
      .map((option) => codeOf(option.name)),
  );
  return (
    <ListFilterField
      label={field.label}
      options={options}
      include={include}
      onIncludeChange={setInclude}
      initialExclude={field.options
        .filter((option) => option.state === "exclude")
        .map((option) => codeOf(option.name))}
      showCode={field.listOptions !== undefined}
    />
  );
}

type ChipField = {
  /** Long lists render as the searchable multi-select instead of chips. */
  list?: boolean;
  listOptions?: ListOption[];
  label: string;
  options: Array<{ name: string; state?: ChipState }>;
  more?: number;
};

function TriStateField({ field }: { field: ChipField }) {
  const [states, setStates] = React.useState<Record<string, ChipState>>(() =>
    Object.fromEntries(
      field.options.map((option) => [option.name, option.state ?? "off"]),
    ),
  );
  return (
    <div className="mb-3 last:mb-0">
      <div className="mb-1.5 text-[11.5px] font-semibold text-[var(--scry-text2)]">
        {field.label}
      </div>
      <div className="flex flex-wrap gap-1.5">
        {field.options.map((option) => {
          const state = states[option.name];
          return (
            <button
              key={option.name}
              type="button"
              title={
                state === "off"
                  ? "Click to include"
                  : state === "include"
                    ? "Included. Click to exclude"
                    : "Excluded. Click to clear"
              }
              onClick={() =>
                setStates((current) => ({
                  ...current,
                  [option.name]: NEXT_CHIP_STATE[current[option.name]],
                }))
              }
              className={cn(
                "inline-flex max-w-full items-center gap-1 rounded-[8px] border px-2 py-1 text-xs font-semibold transition",
                state === "include" &&
                  "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]",
                state === "exclude" &&
                  "border-[rgba(255,112,112,0.4)] bg-[rgba(255,80,80,0.12)] text-[var(--scry-danger-text)]",
                state === "off" &&
                  "border-[var(--scry-border2)] bg-[var(--scry-bg)] text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
              )}
            >
              {state === "include" ? <Check className="h-3 w-3" /> : null}
              {state === "exclude" ? <Ban className="h-3 w-3" /> : null}
              <span
                className={cn(
                  "truncate",
                  state === "exclude" && "line-through",
                )}
              >
                {option.name}
              </span>
            </button>
          );
        })}
        {field.more ? (
          <button
            type="button"
            className="inline-flex items-center gap-1 rounded-[8px] border border-dashed border-[var(--scry-border2)] px-2 py-1 text-xs font-semibold text-[var(--scry-accent-ring)]"
          >
            <Plus className="h-3 w-3" />
            {field.more} more
          </button>
        ) : null}
      </div>
    </div>
  );
}

function chipFieldCount(fields: ChipField[]) {
  return fields.reduce(
    (total, field) =>
      total +
      field.options.filter((option) => option.state && option.state !== "off")
        .length,
    0,
  );
}

function ChipSection({
  icon,
  title,
  fields,
  hint,
}: {
  icon: React.ReactNode;
  title: string;
  fields: ChipField[];
  hint?: boolean;
}) {
  return (
    <Section icon={icon} title={title} count={chipFieldCount(fields)}>
      {hint ? (
        <div className="mb-3 flex items-center gap-3 text-[11px] text-[var(--scry-faint)]">
          <span className="inline-flex items-center gap-1 text-[var(--scry-accent-text)]">
            <Check className="h-3 w-3" /> include
          </span>
          <span className="inline-flex items-center gap-1 text-[var(--scry-danger-text)]">
            <Ban className="h-3 w-3" /> exclude
          </span>
          <span>click to cycle</span>
        </div>
      ) : null}
      {fields.map((field) =>
        field.list ? (
          <MockListField key={field.label} field={field} />
        ) : (
          <TriStateField key={field.label} field={field} />
        ),
      )}
    </Section>
  );
}

function DateConditions({
  kinds,
  initialOp = "next",
}: {
  kinds: string[];
  initialOp?: string;
}) {
  const [kind, setKind] = React.useState(kinds[0]);
  const [op, setOp] = React.useState(initialOp);
  const [days, setDays] = React.useState("30");
  return (
    <Section
      icon={
        <CalendarClock className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
      }
      title="Dates"
      count={1}
    >
      <div className="rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] p-2">
        <div className="flex items-center gap-1.5">
          <Select value={kind} onValueChange={setKind}>
            <SelectTrigger size="compact" className={SMALL_SELECT}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {kinds.map((option) => (
                <SelectItem key={option} value={option}>
                  {option}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <button
            type="button"
            aria-label="Remove date"
            className="flex size-8 shrink-0 items-center justify-center rounded-[8px] text-[var(--scry-muted2)]"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
        <div className="mt-1.5 flex items-center gap-1.5">
          <div className="w-[132px] shrink-0">
            <Select value={op} onValueChange={setOp}>
              <SelectTrigger size="compact" className={SMALL_SELECT}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="next">in the next</SelectItem>
                <SelectItem value="last">in the last</SelectItem>
                <SelectItem value="notnext">not in the next</SelectItem>
                <SelectItem value="notlast">not in the last</SelectItem>
                <SelectItem value="before">before</SelectItem>
                <SelectItem value="after">after</SelectItem>
                <SelectItem value="between">between</SelectItem>
              </SelectContent>
            </Select>
          </div>
          <Input
            value={days}
            inputMode="numeric"
            aria-label="Days"
            onChange={(event) => setDays(event.target.value)}
            className={cn(SMALL_INPUT, "w-12")}
          />
          <span className="text-[11.5px] text-[var(--scry-faint)]">days</span>
        </div>
      </div>
      <button
        type="button"
        className="mt-2 flex h-8 w-full items-center justify-center gap-1.5 rounded-[9px] border border-dashed border-[var(--scry-border2)] text-xs font-semibold text-[var(--scry-accent-ring)]"
      >
        <Plus className="h-3.5 w-3.5" />
        Add date
      </button>
    </Section>
  );
}

export type SavedFilterScope =
  | "Movies"
  | "Series"
  | "Anime"
  | "Discover"
  | "Wanted"
  | "Calendar"
  | "History";

type SavedFilter = {
  id: string;
  name: string;
  scope: SavedFilterScope;
  summary: string;
  count?: number;
  isDefault: boolean;
  withSort: boolean;
};

// Mock store standing in for the user's profile, shared by the filter panels
// and Settings > Profile so a filter saved in one shows up in the other.
let savedFilters: SavedFilter[] = [
  {
    id: "m1",
    name: "Critics' picks",
    scope: "Movies",
    summary:
      "Rotten Tomatoes at least 90% · IMDb at least 7.5 with 25,000 votes",
    count: 212,
    isDefault: true,
    withSort: true,
  },
  {
    id: "m2",
    name: "Waiting for release",
    scope: "Movies",
    summary: "Digital release in the next 30 days · Missing",
    count: 38,
    isDefault: false,
    withSort: false,
  },
  {
    id: "m3",
    name: "4K HDR, no Atmos",
    scope: "Movies",
    summary: "Resolution 2160p · HDR any · Audio not Atmos",
    count: 97,
    isDefault: false,
    withSort: false,
  },
  {
    id: "s1",
    name: "Korean drama",
    scope: "Series",
    summary: "Original language Korean · Genre Drama",
    count: 54,
    isDefault: false,
    withSort: true,
  },
  {
    id: "a1",
    name: "Top rated on AniDB",
    scope: "Anime",
    summary: "AniDB at least 8.0 · Status not Announced",
    count: 61,
    isDefault: false,
    withSort: true,
  },
  {
    id: "d1",
    name: "Well reviewed, not anime",
    scope: "Discover",
    summary: "IMDb at least 7.0 · Metacritic at least 70 · Movies, Series",
    isDefault: true,
    withSort: false,
  },
  {
    id: "d2",
    name: "Family night",
    scope: "Discover",
    summary: "Age rating G, PG · Genre not Horror, Reality",
    isDefault: false,
    withSort: false,
  },
];
savedFilters = [
  ...savedFilters,
  {
    id: "w1",
    name: "Well rated first",
    scope: "Wanted",
    summary: "IMDb at least 7.0 · Monitored · Released in the last 90 days",
    count: 41,
    isDefault: false,
    withSort: true,
  },
  {
    id: "c1",
    name: "Premieres only",
    scope: "Calendar",
    summary: "Episode is a season premiere · Genre not Reality",
    isDefault: true,
    withSort: false,
  },
  {
    id: "h1",
    name: "Failed imports this week",
    scope: "History",
    summary: "Event Import failed · In the last 7 days",
    count: 12,
    isDefault: false,
    withSort: false,
  },
];
const savedFilterListeners = new Set<() => void>();

function setSavedFilters(next: SavedFilter[]) {
  savedFilters = next;
  savedFilterListeners.forEach((listener) => listener());
}

function useSavedFilters(): SavedFilter[] {
  return React.useSyncExternalStore(
    (listener) => {
      savedFilterListeners.add(listener);
      return () => savedFilterListeners.delete(listener);
    },
    () => savedFilters,
  );
}

function makeDefault(id: string, scope: SavedFilterScope, on: boolean) {
  setSavedFilters(
    savedFilters.map((filter) =>
      filter.scope === scope
        ? { ...filter, isDefault: on && filter.id === id }
        : filter,
    ),
  );
}

const SAVED_CHIP_CLASS =
  "inline-flex max-w-full items-center gap-1.5 rounded-[8px] border px-2.5 py-1 text-xs font-semibold transition";
const SAVED_LINK_CLASS =
  "text-xs font-semibold text-[var(--scry-accent-ring)] hover:underline";

/** Saved filters for one catalog or Discover, kept on the user's profile. */
export function SavedViewsMock({ scope }: { scope: SavedFilterScope }) {
  const filters = useSavedFilters().filter((filter) => filter.scope === scope);
  const [active, setActive] = React.useState<string | null>(
    () => filters.find((filter) => filter.isDefault)?.id ?? null,
  );
  // The mock opens with one edit made, to show the "unsaved changes" state.
  const [dirty, setDirty] = React.useState(true);
  const [saveOpen, setSaveOpen] = React.useState(false);
  const [name, setName] = React.useState("");
  const [asDefault, setAsDefault] = React.useState(false);
  const [withSort, setWithSort] = React.useState(true);
  const activeFilter = filters.find((filter) => filter.id === active);
  const place =
    scope === "Movies" || scope === "Series" || scope === "Anime"
      ? `the ${scope} catalog`
      : scope;

  const save = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    const id = `new-${Date.now()}`;
    setSavedFilters([
      ...savedFilters.map((filter) =>
        asDefault && filter.scope === scope
          ? { ...filter, isDefault: false }
          : filter,
      ),
      {
        id,
        name: trimmed,
        scope,
        summary: "Current filters",
        isDefault: asDefault,
        withSort,
      },
    ]);
    setActive(id);
    setDirty(false);
    setSaveOpen(false);
    setName("");
    setAsDefault(false);
  };

  return (
    <div className="mb-4">
      <div className="mb-2 flex items-center justify-between gap-2">
        <span className="text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
          My saved filters
        </span>
        <Link
          to="/settings/profile#settings-profile-saved-filters"
          className={SAVED_LINK_CLASS}
        >
          Manage
        </Link>
      </div>
      <div className="flex flex-wrap gap-1.5">
        <button
          type="button"
          aria-pressed={active === null}
          onClick={() => {
            setActive(null);
            setDirty(false);
          }}
          className={cn(
            SAVED_CHIP_CLASS,
            active === null
              ? "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
              : "border-[var(--scry-border2)] bg-[var(--scry-bg)] text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
          )}
        >
          No filters
        </button>
        {filters.map((filter) => (
          <button
            key={filter.id}
            type="button"
            aria-pressed={active === filter.id}
            title={filter.summary}
            onClick={() => {
              setActive(filter.id);
              setDirty(false);
            }}
            className={cn(
              SAVED_CHIP_CLASS,
              active === filter.id
                ? "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
                : "border-[var(--scry-border2)] bg-[var(--scry-bg)] text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
            )}
          >
            {filter.isDefault ? (
              <Star className="h-3 w-3 shrink-0 fill-current" />
            ) : null}
            <span className="truncate">{filter.name}</span>
            {filter.count !== undefined ? (
              <span className="text-[10.5px] font-bold opacity-70">
                {filter.count}
              </span>
            ) : null}
          </button>
        ))}
        <Popover open={saveOpen} onOpenChange={setSaveOpen}>
          <PopoverTrigger asChild>
            <button
              type="button"
              className={cn(
                SAVED_CHIP_CLASS,
                "border-dashed border-[var(--scry-border2)] text-[var(--scry-accent-ring)]",
              )}
            >
              <BookmarkPlus className="h-3.5 w-3.5" />
              Save filter
            </button>
          </PopoverTrigger>
          <PopoverContent
            align="end"
            sideOffset={8}
            className="z-[90] w-[19rem] space-y-3 p-3.5"
          >
            <div>
              <div className="text-sm font-semibold text-[var(--scry-ink2)]">
                Save to my profile
              </div>
              <p className="mt-0.5 text-xs text-[var(--scry-muted3)]">
                Only you see it, on every device you sign in on.
              </p>
            </div>
            <Input
              autoFocus
              value={name}
              placeholder="Name this filter"
              onChange={(event) => setName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") save();
              }}
            />
            <label className="flex items-start gap-2.5 text-xs text-[var(--scry-body)]">
              <Checkbox
                checked={asDefault}
                onCheckedChange={(value) => setAsDefault(value === true)}
              />
              <span>Open {place} with this filter</span>
            </label>
            <label className="flex items-start gap-2.5 text-xs text-[var(--scry-body)]">
              <Checkbox
                checked={withSort}
                onCheckedChange={(value) => setWithSort(value === true)}
              />
              <span>Also remember the sort order and layout</span>
            </label>
            <div className="flex justify-end gap-2">
              <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={() => setSaveOpen(false)}
              >
                Cancel
              </Button>
              <Button
                type="button"
                size="sm"
                disabled={!name.trim()}
                onClick={save}
              >
                Save
              </Button>
            </div>
          </PopoverContent>
        </Popover>
      </div>
      {activeFilter && dirty ? (
        <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 rounded-[8px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] px-2.5 py-1.5 text-xs text-[var(--scry-muted3)]">
          <span className="min-w-0 flex-1">Unsaved changes</span>
          <button
            type="button"
            className={SAVED_LINK_CLASS}
            onClick={() => setDirty(false)}
          >
            Update
          </button>
          <button
            type="button"
            className={SAVED_LINK_CLASS}
            onClick={() => setSaveOpen(true)}
          >
            Save as new
          </button>
          <button
            type="button"
            className="text-xs font-semibold text-[var(--scry-text2)] hover:underline"
            onClick={() => setDirty(false)}
          >
            Revert
          </button>
        </div>
      ) : null}
    </div>
  );
}

const SAVED_SCOPES: SavedFilterScope[] = [
  "Movies",
  "Series",
  "Anime",
  "Discover",
  "Wanted",
  "Calendar",
  "History",
];

/** Settings > Profile card that lists and manages the user's saved filters. */
export function SavedFiltersProfileMock() {
  const filters = useSavedFilters();
  const [renaming, setRenaming] = React.useState<string | null>(null);
  const [draft, setDraft] = React.useState("");
  const [rememberLast, setRememberLast] = React.useState(true);

  const commitRename = () => {
    const trimmed = draft.trim();
    if (renaming && trimmed) {
      setSavedFilters(
        savedFilters.map((filter) =>
          filter.id === renaming ? { ...filter, name: trimmed } : filter,
        ),
      );
    }
    setRenaming(null);
  };

  return (
    <section
      id="settings-profile-saved-filters"
      className="space-y-4 rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] p-5 shadow-[0_10px_24px_rgba(0,0,0,0.16)]"
    >
      <div className="space-y-1">
        <h3 className="text-[15px] font-semibold text-[var(--scry-ink2)]">
          Saved filters
        </h3>
        <p className="text-sm text-[var(--scry-muted3)]">
          Filters you saved from a catalog, Discover, Wanted, Calendar or
          History. They belong to your account and follow you to every device.
        </p>
      </div>
      <label className="flex items-start gap-2.5 text-sm text-[var(--scry-body)]">
        <Checkbox
          checked={rememberLast}
          onCheckedChange={(value) => setRememberLast(value === true)}
        />
        <span>
          Where no default is set, reopen each catalog with the filters and sort
          order I last used
        </span>
      </label>
      {SAVED_SCOPES.map((scope) => {
        const rows = filters.filter((filter) => filter.scope === scope);
        if (rows.length === 0) return null;
        return (
          <div key={scope} className="space-y-2">
            <div className="text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
              {scope}
            </div>
            {rows.map((filter) => (
              <div
                key={filter.id}
                className="flex flex-col gap-3 rounded-[12px] border border-[var(--scry-line2)] bg-[var(--scry-card2)] p-4 md:flex-row md:items-center md:justify-between"
              >
                <div className="min-w-0 space-y-1">
                  {renaming === filter.id ? (
                    <Input
                      autoFocus
                      value={draft}
                      className="max-w-xs"
                      onChange={(event) => setDraft(event.target.value)}
                      onBlur={commitRename}
                      onKeyDown={(event) => {
                        if (event.key === "Enter") commitRename();
                        if (event.key === "Escape") setRenaming(null);
                      }}
                    />
                  ) : (
                    <div className="flex flex-wrap items-center gap-2 font-medium text-[var(--scry-ink2)]">
                      {filter.name}
                      {filter.isDefault ? (
                        <span className="inline-flex items-center gap-1 rounded-md bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 py-0.5 text-[11px] font-semibold text-[var(--scry-accent-text)]">
                          <Star className="h-3 w-3 fill-current" />
                          Default
                        </span>
                      ) : null}
                    </div>
                  )}
                  <div className="text-sm text-[var(--scry-muted3)]">
                    {filter.summary}
                    {filter.withSort ? " · keeps sort and layout" : ""}
                  </div>
                </div>
                <div className="flex shrink-0 flex-wrap gap-2">
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() =>
                      makeDefault(filter.id, filter.scope, !filter.isDefault)
                    }
                  >
                    {filter.isDefault ? "Clear default" : "Make default"}
                  </Button>
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => {
                      setDraft(filter.name);
                      setRenaming(filter.id);
                    }}
                  >
                    Rename
                  </Button>
                  <Button
                    type="button"
                    variant="destructive"
                    size="sm"
                    onClick={() =>
                      setSavedFilters(
                        savedFilters.filter((item) => item.id !== filter.id),
                      )
                    }
                  >
                    Delete
                  </Button>
                </div>
              </div>
            ))}
          </div>
        );
      })}
      {filters.length === 0 ? (
        <p className="text-sm text-[var(--scry-muted3)]">
          No saved filters yet. Open Filters in a catalog and choose Save
          filter.
        </p>
      ) : null}
    </section>
  );
}

function MoreFields({ fields }: { fields: string[] }) {
  return (
    <div className="border-t border-[var(--scry-border2)] pt-3.5">
      <div className="mb-2 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
        Add another filter
      </div>
      <div className="flex flex-wrap gap-1.5">
        {fields.map((field) => (
          <button
            key={field}
            type="button"
            className="inline-flex items-center gap-1 rounded-[8px] border border-dashed border-[var(--scry-border2)] px-2 py-1 text-xs font-semibold text-[var(--scry-text2)] hover:text-[var(--scry-accent-text)]"
          >
            <Plus className="h-3 w-3" />
            {field}
          </button>
        ))}
      </div>
    </div>
  );
}

type ConditionField = { label: string; unit?: string };
type ConditionOp = { value: string; label: string; range?: boolean };
type ConditionRow = {
  id: number;
  field: string;
  op: string;
  value: string;
  upper?: string;
};

const TEXT_OPS: ConditionOp[] = [
  { value: "contains", label: "contains" },
  { value: "not_contains", label: "does not contain" },
  { value: "starts", label: "starts with" },
  { value: "not_starts", label: "does not start with" },
  { value: "ends", label: "ends with" },
  { value: "not_ends", label: "does not end with" },
  { value: "is", label: "is exactly" },
  { value: "is_not", label: "is not" },
];

const NUMBER_OPS: ConditionOp[] = [
  { value: "gte", label: "at least" },
  { value: "lte", label: "at most" },
  { value: "eq", label: "exactly" },
  { value: "between", label: "between", range: true },
];

/**
 * Rows of field / operator / value, used for text matching and for sizes and
 * counts. Rows are combined with AND.
 */
function ConditionRows({
  icon,
  title,
  fields,
  ops,
  initial,
  addLabel,
  numeric = false,
}: {
  icon: React.ReactNode;
  title: string;
  fields: ConditionField[];
  ops: ConditionOp[];
  initial: Array<Omit<ConditionRow, "id">>;
  addLabel: string;
  numeric?: boolean;
}) {
  const [rows, setRows] = React.useState<ConditionRow[]>(() =>
    initial.map((row, index) => ({ ...row, id: index + 1 })),
  );
  const update = (id: number, patch: Partial<ConditionRow>) =>
    setRows((current) =>
      current.map((row) => (row.id === id ? { ...row, ...patch } : row)),
    );
  return (
    <Section icon={icon} title={title} count={rows.length}>
      <div className="grid gap-2">
        {rows.map((row) => {
          const field = fields.find((option) => option.label === row.field);
          const op = ops.find((option) => option.value === row.op);
          return (
            <div
              key={row.id}
              className="rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] p-2"
            >
              <div className="flex items-center gap-1.5">
                <Select
                  value={row.field}
                  onValueChange={(value) => update(row.id, { field: value })}
                >
                  <SelectTrigger size="compact" className={SMALL_SELECT}>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {fields.map((option) => (
                      <SelectItem key={option.label} value={option.label}>
                        {option.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <button
                  type="button"
                  aria-label="Remove condition"
                  onClick={() =>
                    setRows((current) =>
                      current.filter((candidate) => candidate.id !== row.id),
                    )
                  }
                  className="flex size-8 shrink-0 items-center justify-center rounded-[8px] text-[var(--scry-muted2)] transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </div>
              <div className="mt-1.5 flex items-center gap-1.5 text-[11.5px] text-[var(--scry-faint)]">
                <div
                  className={cn(
                    "shrink-0",
                    numeric ? "w-[104px]" : "w-[150px]",
                  )}
                >
                  <Select
                    value={row.op}
                    onValueChange={(value) => update(row.id, { op: value })}
                  >
                    <SelectTrigger size="compact" className={SMALL_SELECT}>
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      {ops.map((option) => (
                        <SelectItem key={option.value} value={option.value}>
                          {option.label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                <Input
                  value={row.value}
                  inputMode={numeric ? "decimal" : "text"}
                  aria-label={`${row.field} value`}
                  onChange={(event) =>
                    update(row.id, { value: event.target.value })
                  }
                  className={cn(
                    SMALL_INPUT,
                    numeric ? "w-14" : "min-w-0 flex-1 text-left",
                  )}
                />
                {op?.range ? (
                  <>
                    <span>to</span>
                    <Input
                      value={row.upper ?? ""}
                      inputMode="decimal"
                      aria-label={`${row.field} upper value`}
                      onChange={(event) =>
                        update(row.id, { upper: event.target.value })
                      }
                      className={cn(SMALL_INPUT, "w-14")}
                    />
                  </>
                ) : null}
                {field?.unit ? <span>{field.unit}</span> : null}
              </div>
            </div>
          );
        })}
      </div>
      <button
        type="button"
        onClick={() =>
          setRows((current) => [
            ...current,
            {
              id: Date.now(),
              field: fields[0].label,
              op: ops[0].value,
              value: "",
            },
          ])
        }
        className="mt-2 flex h-8 w-full items-center justify-center gap-1.5 rounded-[9px] border border-dashed border-[var(--scry-border2)] text-xs font-semibold text-[var(--scry-accent-ring)] transition hover:border-[rgba(var(--scry-accent-rgb),0.48)]"
      >
        <Plus className="h-3.5 w-3.5" />
        {addLabel}
      </button>
      {numeric ? null : (
        <p className="mt-2 text-[11px] text-[var(--scry-faint)]">
          Not case sensitive.
        </p>
      )}
    </Section>
  );
}

const TEXT_ICON = <Type className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />;
const NUMBER_ICON = (
  <Hash className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
);
const LIBRARY_ICON = (
  <LibraryBig className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
);

const QUALITY_PROFILE_FIELD: ChipField = {
  list: true,
  label: "Quality profile",
  options: [
    { name: "4K Remux" },
    { name: "1080p Web", state: "include" },
    { name: "Anime BD" },
    { name: "Any" },
  ],
};

export type FilterPage = "Wanted" | "Calendar" | "History";

/** The sections a page's filter builder offers, drawn from what it lists. */
function PageFilterSections({ page }: { page: FilterPage }) {
  if (page === "Wanted") {
    return (
      <>
        <ChipSection
          hint
          icon={LIBRARY_ICON}
          title="Wanted item"
          fields={[
            {
              label: "Reason",
              options: [
                { name: "Missing", state: "include" },
                { name: "Cutoff unmet" },
              ],
            },
            {
              label: "Type",
              options: [
                { name: "Movie" },
                { name: "Episode" },
                { name: "Special", state: "exclude" },
              ],
            },
            QUALITY_PROFILE_FIELD,
            {
              list: true,
              label: "Current quality",
              options: [
                { name: "WEBDL-1080p" },
                { name: "Bluray-1080p" },
                { name: "WEBDL-2160p" },
                { name: "HDTV-720p" },
              ],
            },
          ]}
        />
        <RatingConditions
          initial={[
            {
              id: 1,
              source: "imdb",
              op: "gte",
              value: "7.0",
              upper: "10",
              votes: null,
            },
          ]}
        />
        <DateConditions
          initialOp="last"
          kinds={["Released or aired", "Added", "Last searched", "Next search"]}
        />
        <ConditionRows
          icon={TEXT_ICON}
          title="Text"
          addLabel="Add text condition"
          fields={[
            { label: "Title" },
            { label: "Path" },
            { label: "Network or studio" },
          ]}
          ops={TEXT_OPS}
          initial={[{ field: "Path", op: "starts", value: "/media/4k" }]}
        />
        <MoreFields
          fields={[
            "Genre",
            "Original language",
            "Tag",
            "Runtime",
            "Search attempts",
          ]}
        />
      </>
    );
  }
  if (page === "Calendar") {
    return (
      <>
        <ChipSection
          hint
          icon={LIBRARY_ICON}
          title="Release"
          fields={[
            {
              label: "Release type",
              options: [
                { name: "Theatrical", state: "exclude" },
                { name: "Digital" },
                { name: "Physical" },
                { name: "Episode" },
              ],
            },
            {
              label: "Episode is",
              options: [
                { name: "Series premiere" },
                { name: "Season premiere", state: "include" },
                { name: "Season finale" },
                { name: "Special" },
              ],
            },
            {
              label: "On disk",
              options: [
                { name: "Downloaded" },
                { name: "Missing" },
                { name: "Not released yet" },
              ],
            },
            {
              list: true,
              label: "Genre",
              options: [
                { name: "Drama" },
                { name: "Comedy" },
                { name: "Documentary" },
                { name: "Reality", state: "exclude" },
                { name: "Animation" },
              ],
            },
            {
              list: true,
              label: "Network or studio",
              options: [
                { name: "HBO" },
                { name: "Netflix" },
                { name: "A24" },
                { name: "BBC One" },
              ],
            },
            QUALITY_PROFILE_FIELD,
          ]}
        />
        <RatingConditions
          initial={[
            {
              id: 1,
              source: "tomatoes",
              op: "gte",
              value: "75",
              upper: "100",
              votes: null,
            },
          ]}
        />
        <ConditionRows
          icon={TEXT_ICON}
          title="Text"
          addLabel="Add text condition"
          fields={[{ label: "Title" }, { label: "Episode title" }]}
          ops={TEXT_OPS}
          initial={[]}
        />
        <MoreFields
          fields={["Original language", "Tag", "Age rating", "Runtime"]}
        />
      </>
    );
  }
  return (
    <>
      <ChipSection
        hint
        icon={LIBRARY_ICON}
        title="Event"
        fields={[
          {
            list: true,
            label: "Indexer",
            options: [
              { name: "Indexer One", state: "include" },
              { name: "Indexer Two" },
              { name: "Indexer Three" },
            ],
          },
          {
            list: true,
            label: "Download client",
            options: [
              { name: "Weaver" },
              { name: "SABnzbd" },
              { name: "qBittorrent" },
            ],
          },
          {
            label: "Protocol",
            options: [{ name: "Usenet" }, { name: "Torrent" }],
          },
          {
            list: true,
            label: "Quality",
            options: [
              { name: "WEBDL-1080p" },
              { name: "Bluray-1080p" },
              { name: "WEBDL-2160p" },
              { name: "Remux-2160p" },
            ],
          },
          {
            label: "Started by",
            options: [
              { name: "Automatic search" },
              { name: "Manual grab" },
              { name: "RSS" },
              { name: "List" },
            ],
          },
        ]}
      />
      <DateConditions initialOp="last" kinds={["Event time"]} />
      <ConditionRows
        icon={TEXT_ICON}
        title="Text"
        addLabel="Add text condition"
        fields={[
          { label: "Release name" },
          { label: "Release group" },
          { label: "Title" },
          { label: "Failure reason" },
        ]}
        ops={TEXT_OPS}
        initial={[
          { field: "Release group", op: "is_not", value: "EXAMPLEGRP" },
          { field: "Release name", op: "contains", value: "REPACK" },
        ]}
      />
      <MoreFields fields={["Language", "Custom format score", "User"]} />
    </>
  );
}

/**
 * The same builder on Wanted, Calendar and History: a Filters button beside
 * the page's existing controls that opens the conditions and saved filters.
 */
export function PageFilterBuilderMock({
  page,
  count,
  className,
  compact = false,
}: {
  page: FilterPage;
  count: number;
  className?: string;
  /** Icon and count only, for toolbars with no room for the label. */
  compact?: boolean;
}) {
  return (
    <Popover>
      <PopoverTrigger asChild>
        <button
          type="button"
          title={compact ? "Filters" : undefined}
          className={cn(
            "inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-[10px] border border-[var(--scry-border2)] bg-[var(--scry-inset)] px-3 text-[13px] font-medium text-[var(--scry-body)] transition hover:border-[rgba(var(--scry-accent-rgb),0.48)]",
            className,
          )}
        >
          <SlidersHorizontal className="h-4 w-4" />
          {compact ? <span className="sr-only">Filters</span> : "Filters"}
          {count > 0 ? (
            <span className="rounded-full bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 py-px text-[10.5px] font-bold text-[var(--scry-accent-text)]">
              {count}
            </span>
          ) : null}
        </button>
      </PopoverTrigger>
      <PopoverContent
        align="start"
        sideOffset={8}
        className="z-[80] max-h-[min(72vh,680px)] w-[min(27rem,calc(100vw-2rem))] overflow-y-auto p-4"
      >
        <div className="mb-3 flex items-center justify-between gap-2">
          <span className="text-sm font-semibold text-[var(--scry-ink2)]">
            Filter {page}
          </span>
          <button
            type="button"
            className="text-xs font-semibold text-[var(--scry-accent-ring)] hover:underline"
          >
            Clear all
          </button>
        </div>
        <SavedViewsMock scope={page} />
        <PageFilterSections page={page} />
      </PopoverContent>
    </Popover>
  );
}

/** Proposed builder for a library catalog: every stored value is filterable. */
export function CatalogFilterBuilderMock({ series }: { series: boolean }) {
  return (
    <div>
      <RatingConditions
        initial={[
          {
            id: 1,
            source: "tomatoes",
            op: "gte",
            value: "90",
            upper: "100",
            votes: null,
          },
          {
            id: 2,
            source: "imdb",
            op: "gte",
            value: "7.5",
            upper: "10",
            votes: "25000",
          },
          {
            id: 3,
            source: "audience",
            op: "between",
            value: "60",
            upper: "85",
            votes: null,
          },
        ]}
      />
      <ChipSection
        hint
        icon={<Globe2 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
        title="About the title"
        fields={[
          {
            list: true,
            listOptions: SUBTITLE_LANGUAGES,
            label: "Original language",
            options: [
              { name: "Korean", state: "include" },
              { name: "English" },
              { name: "Japanese" },
              { name: "French" },
            ],
          },
          {
            list: true,
            label: "Country",
            options: [
              { name: "Canada" },
              { name: "France" },
              { name: "Germany" },
              { name: "Spain" },
              { name: "Italy" },
              { name: "Australia" },
              { name: "Mexico" },
              { name: "Brazil" },
              { name: "China" },
              { name: "Sweden" },
              { name: "Denmark" },

              { name: "India", state: "exclude" },
              { name: "United States" },
              { name: "South Korea" },
              { name: "United Kingdom" },
            ],
          },
          {
            list: true,
            label: series ? "Network" : "Studio",
            options: series
              ? [
                  { name: "HBO", state: "include" },
                  { name: "Netflix" },
                  { name: "tvN" },
                  { name: "BBC One" },
                ]
              : [
                  { name: "A24", state: "include" },
                  { name: "Neon" },
                  { name: "Warner Bros." },
                  { name: "Studio Ghibli" },
                ],
          },
          {
            label: "Status",
            options: series
              ? [
                  { name: "Announced" },
                  { name: "Continuing" },
                  { name: "Ended" },
                  { name: "Cancelled", state: "exclude" },
                ]
              : [
                  { name: "Announced" },
                  { name: "In cinemas" },
                  { name: "Released" },
                ],
          },
          {
            label: "Age rating",
            options: [
              { name: "G" },
              { name: "PG" },
              { name: "PG-13" },
              { name: "R" },
              { name: "NC-17", state: "exclude" },
            ],
          },
        ]}
      />
      <DateConditions
        kinds={
          series
            ? ["First aired", "Next episode airs", "Last aired", "Added"]
            : [
                "Digital release",
                "Theatrical release",
                "Physical release",
                "Search starts",
                "Added",
              ]
        }
      />
      <ChipSection
        icon={<HardDrive className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
        title="Files"
        fields={[
          {
            label: "Resolution",
            options: [
              { name: "2160p", state: "include" },
              { name: "1080p" },
              { name: "720p" },
              { name: "SD" },
            ],
          },
          {
            label: "HDR",
            options: [
              { name: "Dolby Vision", state: "include" },
              { name: "HDR10+", state: "include" },
              { name: "HDR10" },
              { name: "SDR" },
            ],
          },
          {
            list: true,
            label: "Audio",
            options: [
              { name: "Dolby Digital" },
              { name: "Dolby Digital Plus" },
              { name: "DTS" },
              { name: "DTS-HD MA" },
              { name: "FLAC" },
              { name: "Opus" },
              { name: "PCM" },

              { name: "Atmos", state: "exclude" },
              { name: "DTS:X" },
              { name: "TrueHD" },
              { name: "AAC" },
            ],
          },
        ]}
      />
      <ChipSection
        icon={LIBRARY_ICON}
        title="In my library"
        fields={[
          QUALITY_PROFILE_FIELD,
          ...(series
            ? [
                {
                  label: "Series type",
                  options: [
                    { name: "Standard" },
                    { name: "Daily", state: "exclude" as const },
                    { name: "Anime" },
                  ],
                },
                {
                  label: "Seasons monitored",
                  options: [
                    { name: "All" },
                    { name: "Some", state: "include" as const },
                    { name: "None" },
                  ],
                },
                {
                  label: "Episodes monitored",
                  options: [
                    { name: "All" },
                    { name: "Some" },
                    { name: "None" },
                  ],
                },
                {
                  label: "Has a missing season",
                  options: [
                    { name: "Yes", state: "include" as const },
                    { name: "No" },
                  ],
                },
              ]
            : [
                {
                  label: "Minimum availability",
                  options: [
                    { name: "Announced" },
                    { name: "In cinemas" },
                    { name: "Released", state: "include" as const },
                  ],
                },
                {
                  list: true,
                  label: "Collection",
                  options: [
                    { name: "Example Saga Collection" },
                    { name: "Sample Heist Collection" },
                    { name: "Placeholder Trilogy" },
                  ],
                },
              ]),
          {
            list: true,
            label: "Keywords",
            options: [
              { name: "time travel" },
              { name: "based on novel" },
              { name: "heist" },
              { name: "found footage", state: "exclude" as const },
              { name: "dystopia" },
            ],
          },
          {
            list: true,
            label: "Release group",
            options: [
              { name: "EXAMPLEGRP" },
              { name: "SAMPLEGRP" },
              { name: "DEMOGRP", state: "exclude" as const },
            ],
          },
        ]}
      />
      <ConditionRows
        numeric
        icon={NUMBER_ICON}
        title="Sizes and counts"
        addLabel="Add size or count"
        fields={
          series
            ? [
                { label: "Size on disk", unit: "GB" },
                { label: "Average size per episode", unit: "GB" },
                { label: "Season count" },
                { label: "Episode progress", unit: "%" },
                { label: "Runtime", unit: "min" },
              ]
            : [
                { label: "Size on disk", unit: "GB" },
                { label: "Runtime", unit: "min" },
              ]
        }
        ops={NUMBER_OPS}
        initial={
          series
            ? [
                { field: "Episode progress", op: "lte", value: "99" },
                { field: "Season count", op: "gte", value: "3" },
              ]
            : [
                { field: "Size on disk", op: "gte", value: "40" },
                {
                  field: "Runtime",
                  op: "between",
                  value: "90",
                  upper: "150",
                },
              ]
        }
      />
      <ConditionRows
        icon={TEXT_ICON}
        title="Text"
        addLabel="Add text condition"
        fields={[
          { label: "Title" },
          { label: "Original title" },
          { label: "Path" },
          { label: "Release group" },
          { label: "File name" },
        ]}
        ops={TEXT_OPS}
        initial={[
          { field: "Path", op: "starts", value: "/media/4k" },
          { field: "Release group", op: "not_contains", value: "DEMO" },
        ]}
      />
      <MoreFields
        fields={[
          "Monitor type",
          "Video codec",
          "Audio language",
          "Subtitle language",
        ]}
      />
    </div>
  );
}

/** Proposed builder for Discover: the same controls over what SMG knows. */
export function DiscoveryFilterBuilderMock() {
  return (
    <div className="mt-5">
      <RatingConditions
        initial={[
          {
            id: 1,
            source: "imdb",
            op: "gte",
            value: "7.0",
            upper: "10",
            votes: "10000",
          },
          {
            id: 2,
            source: "tomatoes",
            op: "gte",
            value: "80",
            upper: "100",
            votes: null,
          },
        ]}
      />
      <ChipSection
        hint
        icon={
          <Clapperboard className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
        }
        title="About the title"
        fields={[
          {
            list: true,
            label: "Country",
            options: [
              { name: "Canada" },
              { name: "France" },
              { name: "Germany" },
              { name: "Spain" },
              { name: "Italy" },
              { name: "Australia" },
              { name: "Mexico" },
              { name: "Brazil" },
              { name: "China" },
              { name: "Sweden" },
              { name: "Denmark" },

              { name: "Japan", state: "exclude" },
              { name: "India", state: "exclude" },
              { name: "United States" },
              { name: "South Korea" },
            ],
          },
          {
            list: true,
            listOptions: SUBTITLE_LANGUAGES,
            label: "Original language",
            options: [
              { name: "English" },
              { name: "Korean" },
              { name: "Spanish" },
            ],
          },
          {
            list: true,
            label: "Streaming service",
            options: [
              { name: "Apple TV+" },
              { name: "Hulu" },
              { name: "Paramount+" },
              { name: "Peacock" },
              { name: "Crunchyroll" },

              { name: "Netflix" },
              { name: "Max", state: "include" },
              { name: "Disney+" },
              { name: "Prime Video" },
            ],
          },
          {
            label: "Age rating",
            options: [
              { name: "G" },
              { name: "PG" },
              { name: "PG-13" },
              { name: "R" },
            ],
          },
        ]}
      />
      <ChipSection
        icon={LIBRARY_ICON}
        title="In my library"
        fields={[
          {
            label: "Already in my library",
            options: [{ name: "Yes" }, { name: "No", state: "include" }],
          },
          {
            label: "On my exclusion list",
            options: [{ name: "Yes" }, { name: "No", state: "include" }],
          },
        ]}
      />
      <ConditionRows
        icon={TEXT_ICON}
        title="Text"
        addLabel="Add text condition"
        fields={[{ label: "Title" }, { label: "Original title" }]}
        ops={TEXT_OPS}
        initial={[]}
      />
      <MoreFields
        fields={["Studio", "Network", "Theme", "Runtime", "Cast or crew"]}
      />
    </div>
  );
}
