import * as React from "react";
import {
  Check,
  ChevronLeft,
  Cpu,
  Folder,
  FolderPlus,
  HardDrive,
  Network,
  Plus,
  Server,
  Usb,
  type LucideIcon,
} from "lucide-react";

import { useTranslate } from "@/lib/context/translate-context";
// eslint-disable-next-line no-restricted-imports -- setup offers every media type so that one left out can be picked
import { FACET_REGISTRY } from "@/lib/facets/registry";
import { publicAssetUrl } from "@/lib/runtime-config";
import type { Facet } from "@/lib/types/titles";
import { formatBytes } from "@/lib/utils/activity-utils";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import {
  SETUP_MEDIA_PATH_FIELDS,
  type SetupMediaPathField,
} from "@/lib/utils/setup-media-paths";
import {
  filmsThatFit,
  isSmallStorage,
  LIBRARY_FOLDER_NAME,
  LIBRARY_FOLDER_NAMES,
  parentPath,
  pathLeaf,
  pathTrail,
  recommendedStorage,
  TV_QUALITY_CHOICES,
  typicalFilmBytes,
  type StorageLocation,
  type TvQualityChoice,
} from "@/lib/utils/tv-setup";
import { SETUP_FAN_SIZE, SETUP_WALL_SIZE } from "@/lib/utils/tv-setup-posters";

import {
  Bullet,
  Choice,
  Frame,
  Hints,
  Title,
  TvBrand,
  TvButton,
  TvRow,
  useLanding,
} from "./tv-kit";
import { PairCard, type PairingReach } from "./tv-setup-pairing";
import { useTvSetupPosters } from "./use-tv-setup-posters";

const art = (name: string) => publicAssetUrl(`/tv-setup/${name}.webp`);

/** The media types setup offers, with the folder field each one fills. */
export type SetupFacet = {
  facet: Facet;
  field: SetupMediaPathField;
  labelKey: string;
  icon: LucideIcon;
};

const FIELD_FACETS: Record<SetupMediaPathField, Facet> = {
  movies: "MOVIE",
  series: "SERIES",
  anime: "ANIME",
};

export const SETUP_FACETS: SetupFacet[] = SETUP_MEDIA_PATH_FIELDS.flatMap(
  (field) => {
    const entry = FACET_REGISTRY.find(
      (candidate) => candidate.id === FIELD_FACETS[field],
    );
    return entry
      ? [
          {
            facet: entry.id,
            field,
            labelKey: entry.navLabelKey,
            icon: entry.icon,
          },
        ]
      : [];
  },
);

const FACET_NOTE_KEYS: Record<SetupMediaPathField, string> = {
  movies: "tvSetup.collectMoviesNote",
  series: "tvSetup.collectSeriesNote",
  anime: "tvSetup.collectAnimeNote",
};

const FACET_ART: Record<SetupMediaPathField, [string, string, string]> = {
  movies: ["salt-road", "glass-harbor", "low-orbit"],
  series: ["copper-county", "marrow-lane", "night-ferry"],
  anime: ["lantern-brigade", "hollow-star", "skyline-courier"],
};

const WALL = [
  "salt-road",
  "lantern-brigade",
  "glass-harbor",
  "low-orbit",
  "copper-county",
  "marrow-lane",
  "hollow-star",
  "north-of-nothing",
  "ember-season",
  "skyline-courier",
  "halcyon-drive",
  "tidewater",
  "meridian",
  "night-ferry",
  "ninth-tide",
  "kestrel",
  "red-shift",
  "cartographers",
  "understory",
  "vesper-street",
];

/**
 * One poster in setup's art: a real one when discovery gave it, and the drawn
 * one in its place until it loads, or if it never does.
 */
function SetupPoster({
  real,
  drawn,
  style,
}: {
  real: string | undefined;
  drawn: string;
  style?: React.CSSProperties;
}) {
  const [failed, setFailed] = React.useState<string | null>(null);
  const src = real ? selectPosterVariantUrl(real, "w250") : null;
  return src && failed !== src ? (
    <img src={src} alt="" style={style} onError={() => setFailed(src)} />
  ) : (
    <img src={art(drawn)} alt="" style={style} />
  );
}

// ── Welcome ─────────────────────────────────────────────────────────────

/**
 * The first screen. Setup is quickest with a keyboard, so the code a phone or
 * laptop joins with is up front; doing it on the TV is the other way in.
 */
export function WelcomeScreen({
  reach,
  onHere,
}: {
  reach: PairingReach;
  onHere: () => void;
}) {
  const t = useTranslate();
  // The one thing to press first comes and goes with what the server says.
  const asking = reach.offer != null && reach.offer.addresses.length === 0;
  useLanding(`welcome:${asking && reach.canAllow}`);
  const posters = useTvSetupPosters();
  // A wall of some real posters and some drawn ones would look like neither.
  const wall =
    posters && posters.wall.length >= SETUP_WALL_SIZE ? posters.wall : null;
  const steps: [string, string][] = [
    ["tvSetup.phoneStep1", "tvSetup.phoneStep1Note"],
    ["tvSetup.phoneStep2", "tvSetup.phoneStep2Note"],
    ["tvSetup.phoneStep3", "tvSetup.phoneStep3Note"],
  ];
  return (
    <>
      <div className="tvs-wall is-back" aria-hidden="true">
        {WALL.map((name, index) => (
          <SetupPoster
            key={name}
            real={wall?.[index]}
            drawn={name}
            style={{ marginTop: (index % 5) * 46 }}
          />
        ))}
      </div>
      <div className="tvs-wall-fade" aria-hidden="true" />
      <main className="tvs-main">
        <div className="tvs-head">
          <TvBrand />
        </div>
        <div className="tvs-two">
          <div className="tvs-two-main">
            <h1 className="tvs-h tvs-h-big">{t("tvSetup.welcomeTitle")}</h1>
            <p className="tvs-p" style={{ marginTop: 16, maxWidth: 900 }}>
              {t("tvSetup.phoneBody")}
            </p>
            <ol className="tvs-numbered">
              {steps.map(([title, note], index) => (
                <li key={title}>
                  <span className="tvs-number">{index + 1}</span>
                  <div style={{ paddingTop: 4 }}>
                    <strong>{t(title)}</strong>
                    <p>{t(note)}</p>
                  </div>
                </li>
              ))}
            </ol>
            <div className="tvs-grow" />
            <div className="tvs-row-flex">
              <TvButton first={!(asking && reach.canAllow)} onClick={onHere}>
                {t("tvSetup.phoneHere")}
              </TvButton>
            </div>
          </div>
          <PairCard reach={reach} lead />
        </div>
        <div className="tvs-grow" />
        <Hints
          hints={[
            { keys: "ok", does: t("tvSetup.hintChoose") },
            { keys: "sides", does: t("tvSetup.hintMove") },
          ]}
        />
      </main>
    </>
  );
}

// ── 1. What you collect ─────────────────────────────────────────────────

export function CollectScreen({
  disabledFacets,
  error,
  onToggle,
  onContinue,
}: {
  disabledFacets: readonly Facet[] | null;
  error: string | null;
  onToggle: (facet: Facet) => void;
  onContinue: () => void;
}) {
  const t = useTranslate();
  useLanding(disabledFacets == null ? "collect-loading" : "collect");
  const posters = useTvSetupPosters();
  const chosen = SETUP_FACETS.filter(
    (entry) => !disabledFacets?.includes(entry.facet),
  );
  return (
    <Frame
      progress={0}
      hints={[
        { keys: "ok", does: t("tvSetup.hintToggle") },
        { keys: "sides", does: t("tvSetup.hintMove") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <Title sub={t("tvSetup.collectBody")}>{t("tvSetup.collectTitle")}</Title>
      <div className="tvs-facets">
        {disabledFacets == null
          ? null
          : SETUP_FACETS.map((entry, index) => {
              const on = !disabledFacets.includes(entry.facet);
              const Icon = entry.icon;
              return (
                <Choice
                  key={entry.facet}
                  first={index === 0}
                  className="tvs-facet"
                  role="switch"
                  aria-checked={on}
                  // The last one stays on: Scryer has to collect something.
                  unavailable={on && chosen.length <= 1}
                  onClick={() => onToggle(entry.facet)}
                >
                  <span className="tvs-fan" aria-hidden="true">
                    {FACET_ART[entry.field].map((name, slot) => {
                      const real = posters?.byField[entry.field];
                      return (
                        <SetupPoster
                          key={name}
                          real={
                            real && real.length >= SETUP_FAN_SIZE
                              ? real[slot]
                              : undefined
                          }
                          drawn={name}
                        />
                      );
                    })}
                  </span>
                  <span className="tvs-facet-foot">
                    <span className="tvs-grow">
                      <span className="tvs-facet-name">
                        <Icon size={38} strokeWidth={1.8} aria-hidden="true" />
                        {t(entry.labelKey)}
                      </span>
                      <span
                        className="tvs-facet-sub"
                        style={{ display: "block" }}
                      >
                        {t(FACET_NOTE_KEYS[entry.field])}
                      </span>
                    </span>
                    <span className="tvs-check">
                      <Check size={34} strokeWidth={3} aria-hidden="true" />
                    </span>
                  </span>
                </Choice>
              );
            })}
      </div>
      <div className="tvs-row-flex" style={{ marginTop: 36, gap: 20 }}>
        <TvButton kind="primary" onClick={onContinue}>
          {t("setup.continue")}
        </TvButton>
        {error ? (
          <span className="tvs-alert" role="alert">
            {error}
          </span>
        ) : null}
      </div>
    </Frame>
  );
}

// ── 2. Where it lives ───────────────────────────────────────────────────

const STORAGE_ICONS: Record<StorageLocation["kind"], LucideIcon> = {
  OWN_FOLDER: Folder,
  INTERNAL: Cpu,
  ATTACHED: Usb,
  NETWORK_SHARE: Network,
};

/** What a location is called on screen. */
export function useStorageName() {
  const t = useTranslate();
  return React.useCallback(
    (location: Pick<StorageLocation, "path" | "kind">) => {
      switch (location.kind) {
        case "OWN_FOLDER":
          return t("tvSetup.storageOwn");
        case "INTERNAL":
          return t("tvSetup.storageInternal");
        case "ATTACHED":
          return pathTrail(location.path.replace(/^\/storage\//, "/"));
        case "NETWORK_SHARE":
          return pathTrail(location.path.replace(/^\/smb\//, "/"));
      }
    },
    [t],
  );
}

function useRoomText() {
  const t = useTranslate();
  return (location: StorageLocation) =>
    location.availableBytes == null || location.totalBytes == null
      ? t("tvSetup.storageRoomUnknown")
      : t("tvSetup.storageRoom", {
          available: formatBytes(location.availableBytes),
          total: formatBytes(location.totalBytes),
        });
}

export function StorageScreen({
  locations,
  fields,
  busy,
  error,
  onUse,
  onChooseFolders,
  onAddShare,
  leadPath,
}: {
  locations: StorageLocation[] | null;
  fields: readonly SetupMediaPathField[];
  busy: boolean;
  error: string | null;
  onUse: (location: StorageLocation) => void;
  onChooseFolders: () => void;
  onAddShare: () => void;
  /** A location to point at in place of the recommended one. */
  leadPath?: string | null;
}) {
  const t = useTranslate();
  const nameOf = useStorageName();
  const roomOf = useRoomText();
  const recommended = React.useMemo(
    () => (locations ? recommendedStorage(locations) : null),
    [locations],
  );
  const lead =
    locations?.find((location) => location.path === leadPath) ?? recommended;
  const [selectedPath, setSelectedPath] = React.useState<string | null>(null);
  const selected =
    locations?.find((location) => location.path === selectedPath) ?? lead;
  useLanding(
    locations == null ? "storage-loading" : `storage:${lead?.path ?? ""}`,
  );

  const fits = selected ? filmsThatFit(selected.availableBytes, "1080p") : null;
  const used =
    selected?.availableBytes != null && selected.totalBytes
      ? Math.min(
          100,
          Math.max(
            0,
            100 - (selected.availableBytes / selected.totalBytes) * 100,
          ),
        )
      : null;

  return (
    <Frame
      progress={1}
      hints={[
        { keys: "ok", does: t("tvSetup.hintChoose") },
        { keys: "updown", does: t("tvSetup.hintMove") },
        { keys: "right", does: t("tvSetup.hintItsFolders") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <Title>{t("tvSetup.storageTitle")}</Title>
      <div className="tvs-split">
        <div className="tvs-list">
          {locations?.map((location) => {
            const small = isSmallStorage(location);
            return (
              <TvRow
                key={location.path}
                first={location.path === lead?.path}
                icon={STORAGE_ICONS[location.kind]}
                name={nameOf(location)}
                note={roomOf(location)}
                end={
                  small
                    ? t("tvSetup.storageSmall")
                    : location.path === recommended?.path
                      ? t("tvSetup.recommended")
                      : undefined
                }
                endTone={small ? "warn" : undefined}
                chosen={location.path === selected?.path}
                unavailable={busy}
                onFocus={() => setSelectedPath(location.path)}
                onClick={() => onUse(location)}
              />
            );
          })}
          {locations?.length === 0 ? (
            <p className="tvs-p">{t("tvSetup.storageNone")}</p>
          ) : null}
          {locations ? (
            <TvRow
              icon={Plus}
              name={t("networkShares.add")}
              note={t("networkShares.title")}
              unavailable={busy}
              onClick={onAddShare}
            />
          ) : null}
          {error ? (
            <p className="tvs-alert" role="alert">
              {error}
            </p>
          ) : null}
        </div>
        <aside className="tvs-card tvs-aside" style={{ height: 660 }}>
          {selected ? (
            <>
              <div className="tvs-aside-title">
                {t("tvSetup.storagePlanTitle", { name: nameOf(selected) })}
              </div>
              <div className="tvs-tree">
                <span className="is-root">
                  {nameOf(selected)} /
                  {selected.kind === "OWN_FOLDER"
                    ? ""
                    : ` ${LIBRARY_FOLDER_NAME} /`}
                </span>
                {fields.map((field) => (
                  <span key={field} className="is-leaf">
                    {LIBRARY_FOLDER_NAMES[field]}
                  </span>
                ))}
              </div>
              {used != null ? (
                <span className="tvs-meter" aria-hidden="true">
                  <span style={{ width: `${used}%` }} />
                </span>
              ) : null}
              {fits != null ? (
                <div className="tvs-note">
                  {t("tvSetup.storageFits", { count: String(fits) })}
                </div>
              ) : null}
              <Bullet>{t("tvSetup.storageKeepsTo")}</Bullet>
              {/* A share is read from the server it is on, not from this TV. */}
              {selected.kind === "NETWORK_SHARE" ? null : (
                <Bullet>
                  {t(
                    selected.kind === "OWN_FOLDER"
                      ? "tvSetup.storageOwnPrivate"
                      : "tvSetup.storageShared",
                  )}
                </Bullet>
              )}
            </>
          ) : null}
          <div className="tvs-grow" />
          <div className="tvs-row-flex" style={{ gap: 14 }}>
            {selected ? (
              <TvButton
                kind="primary"
                style={{ flexGrow: 1 }}
                unavailable={busy}
                onClick={() => onUse(selected)}
              >
                {t(busy ? "label.saving" : "tvSetup.storageUse")}
              </TvButton>
            ) : null}
            <TvButton
              kind="solid"
              icon={Folder}
              first={locations?.length === 0}
              unavailable={busy}
              onClick={onChooseFolders}
            >
              {t("tvSetup.chooseFolders")}
            </TvButton>
          </div>
        </aside>
      </div>
    </Frame>
  );
}

// ── 2b. Choose the folders ──────────────────────────────────────────────

/** More folders than this in one place are not listed: nobody scrolls that far with a remote. */
const FOLDER_LIST_LIMIT = 300;

export type FolderEntry = { name: string; path: string };

export function FoldersScreen({
  facets,
  locations,
  initial,
  busy,
  error,
  listFolders,
  makeFolder,
  onContinue,
}: {
  facets: readonly SetupFacet[];
  locations: readonly StorageLocation[];
  initial: Partial<Record<SetupMediaPathField, string>>;
  busy: boolean;
  error: string | null;
  listFolders: (path: string) => Promise<FolderEntry[]>;
  /** Makes `name` in `parent`, or finds it there; the folder's path. */
  makeFolder: (parent: string, name: string) => Promise<string>;
  onContinue: (picked: Record<SetupMediaPathField, string | undefined>) => void;
}) {
  const t = useTranslate();
  const nameOf = useStorageName();
  const [picked, setPicked] = React.useState(initial);
  const [active, setActive] = React.useState<SetupMediaPathField | null>(
    () => facets.find((entry) => !initial[entry.field])?.field ?? null,
  );
  /** The folder the browser is in; null at the list of storage. */
  const [dir, setDir] = React.useState<string | null>(null);
  const [entries, setEntries] = React.useState<FolderEntry[] | null>(null);
  const [browseError, setBrowseError] = React.useState<string | null>(null);
  const browser = React.useRef<HTMLElement | null>(null);
  const continueButton = React.useRef<HTMLDivElement | null>(null);

  React.useEffect(() => {
    if (dir == null) return;
    let cancelled = false;
    setEntries(null);
    setBrowseError(null);
    listFolders(dir).then(
      (listed) => {
        if (!cancelled) setEntries(listed);
      },
      (failure: unknown) => {
        if (cancelled) return;
        setEntries([]);
        setBrowseError(
          failure instanceof Error
            ? failure.message
            : t("status.failedToUpdate"),
        );
      },
    );
    return () => {
      cancelled = true;
    };
  }, [dir, listFolders, t]);

  // The browser is where the remote belongs while a folder is being chosen.
  React.useEffect(() => {
    const frame = window.requestAnimationFrame(() => {
      const target = active
        ? browser.current?.querySelector<HTMLElement>("button[data-tvf]")
        : continueButton.current?.querySelector<HTMLElement>("button");
      target?.focus({ preventScroll: true });
    });
    return () => window.cancelAnimationFrame(frame);
  }, [active, dir, entries]);

  const allPicked = facets.every((entry) => picked[entry.field]);
  const activeFacet = facets.find((entry) => entry.field === active) ?? null;
  const atStorage = dir != null && locations.some((l) => l.path === dir);

  const use = (path: string) => {
    if (!active) return;
    const next = { ...picked, [active]: path };
    setPicked(next);
    setDir(null);
    setActive(facets.find((entry) => !next[entry.field])?.field ?? null);
  };

  const makeHere = async () => {
    if (!active || dir == null) return;
    setBrowseError(null);
    try {
      setDir(await makeFolder(dir, LIBRARY_FOLDER_NAMES[active]));
    } catch (failure) {
      setBrowseError(
        failure instanceof Error ? failure.message : t("status.failedToUpdate"),
      );
    }
  };

  const shown = entries?.slice(0, FOLDER_LIST_LIMIT) ?? [];

  return (
    <Frame
      progress={1}
      hints={[
        { keys: "ok", does: t("tvSetup.hintOpenFolder") },
        { keys: "updown", does: t("tvSetup.hintMove") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <Title sub={t("tvSetup.foldersBody")}>{t("tvSetup.foldersTitle")}</Title>
      <div className="tvs-split" style={{ marginTop: 34 }}>
        <div className="tvs-slots">
          {facets.map((entry) => {
            const path = picked[entry.field];
            const choosing = entry.field === active;
            return (
              <TvRow
                key={entry.field}
                icon={entry.icon}
                name={t(entry.labelKey)}
                note={path ? pathTrail(path, 3) : t("tvSetup.foldersChoose")}
                end={
                  choosing
                    ? t("tvSetup.foldersChoosing")
                    : path
                      ? t("tvSetup.foldersChosen")
                      : undefined
                }
                endTone={!choosing && path ? "ok" : undefined}
                chosen={choosing}
                onClick={() => {
                  setDir(null);
                  setActive(entry.field);
                }}
              />
            );
          })}
          <div
            ref={continueButton}
            className="tvs-row-flex"
            style={{ marginTop: 14, gap: 14 }}
          >
            <TvButton
              kind={allPicked ? "primary" : "solid"}
              unavailable={!allPicked || busy}
              onClick={() =>
                onContinue({
                  movies: picked.movies,
                  series: picked.series,
                  anime: picked.anime,
                })
              }
            >
              {t(busy ? "label.saving" : "setup.continue")}
            </TvButton>
            <span className={error ? "tvs-alert" : "tvs-note"}>
              {error ?? (allPicked ? "" : t("tvSetup.foldersLeft"))}
            </span>
          </div>
        </div>
        <aside ref={browser} className="tvs-card tvs-browser">
          {activeFacet ? (
            <>
              <div className="tvs-crumb">
                <Server size={26} aria-hidden="true" />
                {dir == null
                  ? t("tvSetup.foldersFor", { name: t(activeFacet.labelKey) })
                  : pathTrail(dir.replace(/^\/storage\//, "/"))}
              </div>
              <div className="tvs-dirs" data-tvf-scroll="">
                {dir == null ? (
                  locations.map((location) => (
                    <Choice
                      key={location.path}
                      className="tvs-dir"
                      onClick={() => setDir(location.path)}
                    >
                      <HardDrive
                        size={30}
                        strokeWidth={1.8}
                        aria-hidden="true"
                      />
                      <span>{nameOf(location)}</span>
                    </Choice>
                  ))
                ) : (
                  <>
                    <Choice
                      className="tvs-dir"
                      onClick={() => setDir(atStorage ? null : parentPath(dir))}
                    >
                      <ChevronLeft
                        size={30}
                        strokeWidth={1.8}
                        aria-hidden="true"
                      />
                      <span>{t("tvSetup.foldersUp")}</span>
                    </Choice>
                    {shown.map((entry) => (
                      <Choice
                        key={entry.path}
                        className="tvs-dir"
                        onClick={() => setDir(entry.path)}
                      >
                        <Folder
                          size={30}
                          strokeWidth={1.8}
                          aria-hidden="true"
                        />
                        <span>{entry.name}</span>
                      </Choice>
                    ))}
                  </>
                )}
              </div>
              {browseError ? (
                <p
                  className="tvs-alert"
                  role="alert"
                  style={{ margin: "0 22px" }}
                >
                  {browseError}
                </p>
              ) : entries && entries.length > FOLDER_LIST_LIMIT ? (
                <p className="tvs-note" style={{ margin: "0 22px" }}>
                  {t("tvSetup.foldersTooMany", {
                    count: String(FOLDER_LIST_LIMIT),
                  })}
                </p>
              ) : null}
              {dir != null ? (
                <div
                  className="tvs-row-flex"
                  style={{ gap: 14, padding: "8px 6px 0" }}
                >
                  <TvButton
                    kind="primary"
                    icon={Check}
                    style={{ flexGrow: 1, minWidth: 0 }}
                    onClick={() => use(dir)}
                  >
                    {t("tvSetup.foldersUse", { name: pathLeaf(dir) })}
                  </TvButton>
                  <TvButton kind="solid" icon={FolderPlus} onClick={makeHere}>
                    {t("tvSetup.foldersNew", {
                      name: LIBRARY_FOLDER_NAMES[activeFacet.field],
                    })}
                  </TvButton>
                </div>
              ) : null}
            </>
          ) : (
            <p className="tvs-p" style={{ padding: 22 }}>
              {t("tvSetup.foldersAllChosen")}
            </p>
          )}
        </aside>
      </div>
    </Frame>
  );
}

// ── 3. How good it looks ────────────────────────────────────────────────

const QUALITY_NAMES: Record<TvQualityChoice, string> = {
  "1080p": "1080p",
  "4k": "4K",
};

const QUALITY_LINE_KEYS: Record<TvQualityChoice, string> = {
  "1080p": "tvSetup.quality1080Line",
  "4k": "tvSetup.quality4kLine",
};

export function qualityName(quality: TvQualityChoice): string {
  return QUALITY_NAMES[quality];
}

export function QualityScreen({
  storage,
  busy,
  error,
  onPick,
}: {
  /** Where the library is, when it is one of the storage locations. */
  storage: StorageLocation | null;
  busy: boolean;
  error: string | null;
  onPick: (quality: TvQualityChoice) => void;
}) {
  const t = useTranslate();
  const nameOf = useStorageName();
  useLanding("quality");
  return (
    <Frame
      progress={2}
      hints={[
        { keys: "ok", does: t("tvSetup.hintChoose") },
        { keys: "sides", does: t("tvSetup.hintMove") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <Title sub={t("tvSetup.qualityBody")}>{t("tvSetup.qualityTitle")}</Title>
      <div className="tvs-split">
        {TV_QUALITY_CHOICES.map((quality) => {
          const fits = filmsThatFit(storage?.availableBytes ?? null, quality);
          return (
            <Choice
              key={quality}
              first={quality === "1080p"}
              className="tvs-quality"
              unavailable={busy}
              onClick={() => onPick(quality)}
            >
              <span className="tvs-quality-top">
                <span className="tvs-quality-name">
                  {QUALITY_NAMES[quality]}
                </span>
                {quality === "1080p" ? (
                  <span className="tvs-badge">{t("tvSetup.qualityMost")}</span>
                ) : null}
              </span>
              <span className="tvs-quality-line">
                {t(QUALITY_LINE_KEYS[quality])}
              </span>
              <span className="tvs-grow" />
              <span className="tvs-quality-facts">
                <span>
                  <small>{t("tvSetup.qualityFilmSize")}</small>
                  <b>{formatBytes(typicalFilmBytes(quality))}</b>
                </span>
                {fits != null ? (
                  <span>
                    <small>{t("tvSetup.qualityFits")}</small>
                    <b>{fits}</b>
                  </span>
                ) : null}
              </span>
            </Choice>
          );
        })}
      </div>
      <div
        className={error ? "tvs-alert" : "tvs-note"}
        style={{ marginTop: 30 }}
      >
        {error ??
          (storage?.availableBytes != null
            ? t("tvSetup.qualityCounted", {
                available: formatBytes(storage.availableBytes),
                name: nameOf(storage),
              })
            : t("tvSetup.qualityLater"))}
      </div>
    </Frame>
  );
}
