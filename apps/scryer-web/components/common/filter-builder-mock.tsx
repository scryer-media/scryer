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
  Plus,
  Star,
  X,
} from "lucide-react";

import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import { Input } from "@/components/ui/input";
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

function DateConditions({ kinds }: { kinds: string[] }) {
  const [kind, setKind] = React.useState(kinds[0]);
  const [op, setOp] = React.useState("next");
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
          <div className="w-[118px] shrink-0">
            <Select value={op} onValueChange={setOp}>
              <SelectTrigger size="compact" className={SMALL_SELECT}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="next">in the next</SelectItem>
                <SelectItem value="last">in the last</SelectItem>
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

export function SavedViewsMock({
  views,
  saveLabel = "Save current",
}: {
  views: Array<{ name: string; count?: number }>;
  saveLabel?: string;
}) {
  const [active, setActive] = React.useState(views[1]?.name ?? views[0]?.name);
  return (
    <div className="mb-4">
      <div className="mb-2 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
        Saved views
      </div>
      <div className="flex flex-wrap gap-1.5">
        {views.map((view) => (
          <button
            key={view.name}
            type="button"
            aria-pressed={active === view.name}
            onClick={() => setActive(view.name)}
            className={cn(
              "inline-flex max-w-full items-center gap-1.5 rounded-[8px] border px-2.5 py-1 text-xs font-semibold transition",
              active === view.name
                ? "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
                : "border-[var(--scry-border2)] bg-[var(--scry-bg)] text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
            )}
          >
            <span className="truncate">{view.name}</span>
            {view.count !== undefined ? (
              <span className="text-[10.5px] font-bold opacity-70">
                {view.count}
              </span>
            ) : null}
          </button>
        ))}
        <button
          type="button"
          className="inline-flex items-center gap-1.5 rounded-[8px] border border-dashed border-[var(--scry-border2)] px-2.5 py-1 text-xs font-semibold text-[var(--scry-accent-ring)]"
        >
          <BookmarkPlus className="h-3.5 w-3.5" />
          {saveLabel}
        </button>
      </div>
    </div>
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

export const CATALOG_SAVED_VIEWS = [
  { name: "All" },
  { name: "Critics' picks", count: 212 },
  { name: "Waiting for release", count: 38 },
  { name: "4K HDR, no Atmos", count: 97 },
  { name: "Korean drama", count: 54 },
];

export const DISCOVERY_SAVED_VIEWS = [
  { name: "Everything" },
  { name: "Well reviewed, not anime" },
  { name: "Family night" },
];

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
      <MoreFields
        fields={[
          "Quality profile",
          "Monitor type",
          "Minimum availability",
          "Size on disk",
          "Runtime",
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
      <MoreFields
        fields={["Studio", "Network", "Theme", "Runtime", "Cast or crew"]}
      />
    </div>
  );
}
