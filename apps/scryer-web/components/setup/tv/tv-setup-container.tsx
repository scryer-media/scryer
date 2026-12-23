import * as React from "react";
import { useNavigate, useSearchParams } from "react-router";
import { useClient } from "urql";

import { DEFAULT_DOWNLOAD_CLIENT_DRAFT } from "@/lib/constants/download-clients";
import { useRefreshInstanceFeatures } from "@/lib/context/instance-features-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  completeSetupMutation,
  createDownloadClientMutation,
  createFolderMutation,
  startWeaverLinkMutation,
  unlinkWeaverMutation,
  updateLibraryMutation,
  updateServiceSettingsMutation,
  updateSetupVisibilitySettingsMutation,
} from "@/lib/graphql/mutations";
import {
  browsePathQuery,
  downloadClientsQuery,
  librariesQuery,
  setupStatusQuery,
  setupVisibilitySettingsQuery,
  storageLocationsQuery,
  tlsSettingsQuery,
  weaverLinkQuery,
} from "@/lib/graphql/queries";
import { useDevicePairingOffer } from "@/lib/hooks/use-device-pairing-offer";
import { useNetworkRestart } from "@/lib/hooks/use-network-restart";
import type {
  DownloadClientRecord,
  WeaverLink,
} from "@/lib/types/download-clients";
import type { ServiceSettings } from "@/lib/types/settings";
import type { Facet, LibraryRecord } from "@/lib/types/titles";
import {
  buildDownloadClientDraftFromRecord,
  buildDownloadClientSaveFields,
  normalizeDownloadClientType,
} from "@/lib/utils/download-clients";
import { NETWORK_HOST } from "@/lib/utils/network-bind";
import type { SetupMediaPathField } from "@/lib/utils/setup-media-paths";
import { saveSetupQualityPrefs } from "@/lib/utils/setup-quality";
import {
  parseTvSetupMemo,
  pathTrail,
  plannedLibraryFolders,
  rootsWithLibraryFolder,
  storageForPath,
  storageLocations,
  TV_SETUP_MEMO_KEY,
  TV_SETUP_RESUME_KEY,
  TV_SETUP_STEP_PARAM,
  tvSetupStepFromParam,
  WEAVER_ADDRESS_REQUEST_PATH,
  WEAVER_ORIGIN_PARAM,
  WEAVER_PROBLEM_PARAM,
  weaverAddressFromOrigin,
  weaverAddressProblemFromParam,
  type StorageLocation,
  type TvQualityChoice,
  type TvSetupMemo,
  type TvSetupStep,
} from "@/lib/utils/tv-setup";
import {
  readWeaverLinkReturn,
  weaverLinkRefusalKey,
} from "@/lib/utils/weaver-link";

import { TvShareSetup } from "@/components/tv/tv-share-setup";
import { Frame, TvStageProvider, useRemoteFocus } from "./tv-kit";
import {
  DownloaderScreen,
  ReadyScreen,
  type DownloaderState,
  type ReadyLine,
} from "./tv-setup-downloader";
import {
  CollectScreen,
  FoldersScreen,
  QualityScreen,
  qualityName,
  SETUP_FACETS,
  StorageScreen,
  useStorageName,
  WelcomeScreen,
  type FolderEntry,
} from "./tv-setup-library";
import {
  IndexerScreen,
  PhoneScreen,
  type PairingReach,
} from "./tv-setup-pairing";
import "./tv-setup.css";

const STAGE_WIDTH = 1920;
const STAGE_HEIGHT = 1080;
/** How often a screen that waits on a phone asks the server how far it got. */
const WATCH_MS = 4000;

type SetupStatus = {
  setupComplete: boolean;
  hasDownloadClients: boolean;
  hasIndexers: boolean;
};

type LibraryRow = Pick<
  LibraryRecord,
  "id" | "facet" | "isDefault" | "isBootstrapDefaultRootSet" | "roots"
>;

type WeaverClient = { id: string; onThisTv: boolean };

function readMemo(): TvSetupMemo {
  return parseTvSetupMemo(window.sessionStorage.getItem(TV_SETUP_MEMO_KEY));
}

function writeMemo(memo: TvSetupMemo) {
  window.sessionStorage.setItem(TV_SETUP_MEMO_KEY, JSON.stringify(memo));
}

function stageFit() {
  const scale = Math.min(
    window.innerWidth / STAGE_WIDTH,
    window.innerHeight / STAGE_HEIGHT,
  );
  const x = (window.innerWidth - STAGE_WIDTH * scale) / 2;
  const y = (window.innerHeight - STAGE_HEIGHT * scale) / 2;
  return `translate(${x}px, ${y}px) scale(${scale})`;
}

function refusedBecause(error: unknown, reason: string): boolean {
  const entries =
    typeof error === "object" && error !== null && "graphQLErrors" in error
      ? (error as { graphQLErrors?: unknown }).graphQLErrors
      : null;
  return (
    Array.isArray(entries) &&
    entries.some(
      (entry: { extensions?: { reason?: unknown } } | null) =>
        entry?.extensions?.reason === reason,
    )
  );
}

function defaultLibrary(libraries: readonly LibraryRow[], facet: Facet) {
  return libraries.find((entry) => entry.isDefault && entry.facet === facet);
}

/** Setup, as a television shows it: every step is driven with the remote. */
export function TvSetupContainer({ language }: { language: string }) {
  const client = useClient();
  const t = useTranslate();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const refreshInstanceFeatures = useRefreshInstanceFeatures();
  const nameOf = useStorageName();
  const step = tvSetupStepFromParam(searchParams.get(TV_SETUP_STEP_PARAM));

  const stage = React.useRef<HTMLDivElement | null>(null);
  useRemoteFocus(stage);
  const [fit, setFit] = React.useState(stageFit);
  React.useEffect(() => {
    const onResize = () => setFit(stageFit());
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  const go = React.useCallback(
    (next: TvSetupStep, replace = false) =>
      navigate(`/setup?${TV_SETUP_STEP_PARAM}=${next}`, { replace }),
    [navigate],
  );
  const back = React.useCallback(() => navigate(-1), [navigate]);

  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  React.useEffect(() => {
    setError(null);
    setBusy(false);
  }, [step]);

  const fail = React.useCallback(
    (cause: unknown) =>
      setError(
        userFacingGraphQlErrorMessage(
          cause,
          t("error.fallback.failedToSave"),
          t,
        ),
      ),
    [t],
  );

  // ── What is collected ─────────────────────────────────────────────────
  const [disabledFacets, setDisabledFacets] = React.useState<Facet[] | null>(
    null,
  );
  React.useEffect(() => {
    let cancelled = false;
    void client
      .query<{ generalSettings?: { disabledFacets: Facet[] } | null }>(
        setupVisibilitySettingsQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!cancelled) {
          setDisabledFacets(data?.generalSettings?.disabledFacets ?? []);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const facets = React.useMemo(
    () =>
      SETUP_FACETS.filter((entry) => !disabledFacets?.includes(entry.facet)),
    [disabledFacets],
  );
  const fields = React.useMemo(
    () => facets.map((entry) => entry.field),
    [facets],
  );

  const toggleFacet = async (facet: Facet) => {
    if (disabledFacets == null) return;
    const previous = disabledFacets;
    const next = previous.includes(facet)
      ? previous.filter((entry) => entry !== facet)
      : [...previous, facet];
    setDisabledFacets(next);
    setError(null);
    const { error: failure } = await client
      .mutation(updateSetupVisibilitySettingsMutation, {
        input: { disabledFacets: next },
      })
      .toPromise();
    if (failure) {
      setDisabledFacets(previous);
      fail(failure);
      return;
    }
    await refreshInstanceFeatures();
  };

  // ── Where it lives ────────────────────────────────────────────────────
  const [locations, setLocations] = React.useState<StorageLocation[] | null>(
    null,
  );
  const [libraries, setLibraries] = React.useState<LibraryRow[] | null>(null);

  const loadLibraries = React.useCallback(async () => {
    const { data, error: failure } = await client
      .query<{ libraries: LibraryRow[] }>(
        librariesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (failure) throw failure;
    const rows = data?.libraries ?? [];
    setLibraries(rows);
    return rows;
  }, [client]);

  const loadLocations = React.useCallback(
    () =>
      client
        .query<{
          browsePath: Parameters<typeof storageLocations>[0];
        }>(
          storageLocationsQuery,
          { path: "/" },
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then(({ data }) => storageLocations(data?.browsePath ?? [])),
    [client],
  );
  /** The share added a moment ago, which the storage step points at. */
  const [addedSharePath, setAddedSharePath] = React.useState<string | null>(
    null,
  );

  React.useEffect(() => {
    let cancelled = false;
    void loadLocations().then((found) => {
      if (!cancelled) setLocations(found);
    });
    void loadLibraries().catch(() => {
      // Shown when a step tries to save.
    });
    return () => {
      cancelled = true;
    };
  }, [loadLocations, loadLibraries]);

  /** The folder each media type files into, once someone has chosen one. */
  const chosenPaths = React.useMemo(() => {
    const paths: Partial<Record<SetupMediaPathField, string>> = {};
    for (const entry of SETUP_FACETS) {
      const library = libraries && defaultLibrary(libraries, entry.facet);
      if (!library || library.isBootstrapDefaultRootSet) continue;
      const root =
        library.roots.find((candidate) => candidate.isDefault) ??
        library.roots[0];
      if (root) paths[entry.field] = root.path;
    }
    return paths;
  }, [libraries]);

  const libraryPath = facets
    .map((entry) => chosenPaths[entry.field])
    .find((path) => path != null);
  const libraryStorage = storageForPath(locations ?? [], libraryPath ?? null);

  /** Makes `name` in `parent` unless it is there already; the folder's path. */
  const ensureFolder = React.useCallback(
    async (parent: string, name: string) => {
      const { data, error: failure } = await client
        .mutation<{ createFolder: { path: string } }>(createFolderMutation, {
          parentPath: parent,
          name,
        })
        .toPromise();
      if (failure && !refusedBecause(failure, "FOLDER_CREATE_ALREADY_EXISTS")) {
        throw failure;
      }
      return data?.createFolder.path ?? `${parent.replace(/\/+$/, "")}/${name}`;
    },
    [client],
  );

  const saveRoots = async (
    paths: Partial<Record<SetupMediaPathField, string>>,
  ) => {
    const rows = await loadLibraries();
    for (const entry of SETUP_FACETS) {
      const path = paths[entry.field];
      const library = defaultLibrary(rows, entry.facet);
      if (!path || !library) continue;
      const current = library.roots.map(
        ({ id, path: rootPath, isDefault }) => ({
          ...(id ? { id } : {}),
          path: rootPath,
          isDefault,
        }),
      );
      const next = rootsWithLibraryFolder(
        current,
        library.isBootstrapDefaultRootSet === true,
        path,
      );
      if (JSON.stringify(next) === JSON.stringify(current)) continue;
      const { error: failure } = await client
        .mutation(updateLibraryMutation, {
          input: { libraryId: library.id, roots: next },
        })
        .toPromise();
      if (failure) throw failure;
    }
    await loadLibraries();
  };

  const libraryOn = async (location: StorageLocation) => {
    setBusy(true);
    setError(null);
    try {
      const made = new Set<string>();
      const paths: Partial<Record<SetupMediaPathField, string>> = {};
      for (const folder of plannedLibraryFolders(location, fields)) {
        for (const { parent, name } of folder.create) {
          const key = `${parent}/${name}`;
          if (made.has(key)) continue;
          await ensureFolder(parent, name);
          made.add(key);
        }
        paths[folder.field] = folder.path;
      }
      await saveRoots(paths);
      go("quality");
    } catch (cause) {
      fail(cause);
      setBusy(false);
    }
  };

  const listFolders = React.useCallback(
    async (path: string): Promise<FolderEntry[]> => {
      const { data, error: failure } = await client
        .query<{ browsePath: (FolderEntry & { isDirectory: boolean })[] }>(
          browsePathQuery,
          { path },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (failure) {
        throw new Error(
          userFacingGraphQlErrorMessage(failure, t("status.failedToUpdate"), t),
        );
      }
      return (data?.browsePath ?? [])
        .filter((entry) => entry.isDirectory)
        .map(({ name, path: entryPath }) => ({ name, path: entryPath }));
    },
    [client, t],
  );

  const makeFolder = React.useCallback(
    async (parent: string, name: string) => {
      try {
        return await ensureFolder(parent, name);
      } catch (cause) {
        throw new Error(
          userFacingGraphQlErrorMessage(
            cause,
            t("error.fallback.failedToSave"),
            t,
          ),
          { cause },
        );
      }
    },
    [ensureFolder, t],
  );

  const saveFolders = async (
    picked: Partial<Record<SetupMediaPathField, string>>,
  ) => {
    setBusy(true);
    setError(null);
    try {
      await saveRoots(picked);
      go("quality");
    } catch (cause) {
      fail(cause);
      setBusy(false);
    }
  };

  // ── How good it looks ─────────────────────────────────────────────────
  const pickQuality = async (quality: TvQualityChoice) => {
    setBusy(true);
    setError(null);
    try {
      const prefs = { quality, persona: "BALANCED" } as const;
      await saveSetupQualityPrefs(client, {
        MOVIE: prefs,
        SERIES: prefs,
        ANIME: prefs,
      });
      writeMemo({ ...readMemo(), quality });
      go("downloader");
    } catch (cause) {
      fail(cause);
      setBusy(false);
    }
  };

  // ── What downloads it ─────────────────────────────────────────────────
  const [downloader, setDownloader] = React.useState<DownloaderState>({
    kind: "loading",
  });
  const [weaver, setWeaver] = React.useState<WeaverClient | null>(null);
  const [linkError, setLinkError] = React.useState<string | null>(null);

  /**
   * Where the downloader step stands. With `ask`, a setup that does not know
   * where Weaver runs asks the app, once; the app answers by loading this
   * page again with the address or the reason there is none.
   */
  const refreshDownloader = React.useCallback(
    async (ask: boolean) => {
      const memo = readMemo();
      const address = weaverAddressFromOrigin(memo.weaverOrigin ?? null);
      const { data } = await client
        .query<{ downloadClientConfigs: DownloadClientRecord[] }>(
          downloadClientsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const weavers = (data?.downloadClientConfigs ?? []).filter(
        (entry) => normalizeDownloadClientType(entry.clientType) === "weaver",
      );
      const here = address
        ? weavers.find((entry) => {
            const draft = buildDownloadClientDraftFromRecord(entry);
            return draft.host === address.host && draft.port === address.port;
          })
        : undefined;
      const candidate = here ?? (address ? undefined : weavers[0]);
      setWeaver(
        candidate ? { id: candidate.id, onThisTv: here != null } : null,
      );
      if (candidate) {
        const linked = await client
          .query<{ weaverLink: WeaverLink | null }>(
            weaverLinkQuery,
            { clientId: candidate.id },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        const link = linked.data?.weaverLink;
        if (link && !link.problem) {
          setDownloader({ kind: "connected", scope: link.scope });
          return;
        }
      }
      if (address) {
        setDownloader({ kind: "found" });
      } else if (memo.weaverProblem) {
        setDownloader({ kind: "problem", problem: memo.weaverProblem });
      } else if (ask && !memo.asked) {
        writeMemo({ ...memo, asked: true });
        setDownloader({ kind: "loading" });
        window.location.assign(WEAVER_ADDRESS_REQUEST_PATH);
      } else {
        setDownloader({ kind: "problem", problem: "NO_ADDRESS" });
      }
    },
    [client],
  );

  React.useEffect(() => {
    if (step !== "downloader" && step !== "ready") return;
    if (step === "downloader") {
      window.sessionStorage.removeItem(TV_SETUP_RESUME_KEY);
      const origin = searchParams.get(WEAVER_ORIGIN_PARAM);
      const problem = weaverAddressProblemFromParam(
        searchParams.get(WEAVER_PROBLEM_PARAM),
      );
      const answer = readWeaverLinkReturn(`?${searchParams.toString()}`);
      if (origin != null || problem != null || answer != null) {
        // The app's answer, or Weaver's: keep it, then clear the address.
        if (origin != null || problem != null) {
          const { quality } = readMemo();
          writeMemo({
            ...(quality ? { quality } : {}),
            asked: true,
            ...(problem
              ? { weaverProblem: problem }
              : origin
                ? { weaverOrigin: origin }
                : {}),
          });
        }
        if (answer?.refusal) {
          setLinkError(t(weaverLinkRefusalKey(answer.refusal)));
        }
        go("downloader", true);
        return;
      }
    }
    void refreshDownloader(step === "downloader");
  }, [go, refreshDownloader, searchParams, step, t]);

  const lookAgain = () => {
    const { quality } = readMemo();
    writeMemo(quality ? { quality } : {});
    setLinkError(null);
    void refreshDownloader(true);
  };

  const connectWeaver = async () => {
    const address = weaverAddressFromOrigin(readMemo().weaverOrigin ?? null);
    if (!address) return;
    setBusy(true);
    setLinkError(null);
    try {
      let clientId = weaver?.onThisTv ? weaver.id : null;
      if (clientId == null) {
        const { draft, ...saved } = buildDownloadClientSaveFields(
          {
            ...DEFAULT_DOWNLOAD_CLIENT_DRAFT,
            clientType: "weaver",
            ...address,
          },
          [],
        );
        const created = await client
          .mutation<{ createDownloadClientConfig: { id: string } }>(
            createDownloadClientMutation,
            {
              input: {
                name: saved.name,
                clientType: saved.clientType,
                config: saved.config,
                isEnabled: draft.isEnabled,
              },
            },
          )
          .toPromise();
        if (created.error) throw created.error;
        clientId = created.data?.createDownloadClientConfig.id ?? null;
        if (clientId == null)
          throw new Error(t("error.reason.WEAVER_LINK_FAILED"));
      }
      const started = await client
        .mutation<{ startWeaverLink: { authorizationUrl: string } }>(
          startWeaverLinkMutation,
          { clientId },
        )
        .toPromise();
      if (started.error) throw started.error;
      if (!started.data) throw new Error(t("error.reason.WEAVER_LINK_FAILED"));
      // Weaver's answer comes back to the app's shell, which returns it here.
      window.sessionStorage.setItem(TV_SETUP_RESUME_KEY, "1");
      window.location.assign(started.data.startWeaverLink.authorizationUrl);
    } catch (cause) {
      setLinkError(
        userFacingGraphQlErrorMessage(
          cause,
          t("error.reason.WEAVER_LINK_FAILED"),
          t,
        ),
      );
      setBusy(false);
      void refreshDownloader(false);
    }
  };

  const disconnectWeaver = async () => {
    if (!weaver) return;
    setBusy(true);
    setLinkError(null);
    const { error: failure } = await client
      .mutation(unlinkWeaverMutation, { clientId: weaver.id })
      .toPromise();
    if (failure) {
      setLinkError(
        userFacingGraphQlErrorMessage(failure, t("status.failedToUpdate"), t),
      );
    }
    setBusy(false);
    await refreshDownloader(true);
  };

  // ── A phone or laptop ─────────────────────────────────────────────────
  const pairingShown = step === "phone" || step === "indexer";
  const pairing = useDevicePairingOffer(pairingShown);
  const restart = useNetworkRestart();
  const [service, setService] = React.useState<ServiceSettings | null>(null);
  const [allowing, setAllowing] = React.useState(false);
  const [reachError, setReachError] = React.useState<string | null>(null);

  React.useEffect(() => {
    if (!pairingShown || service != null) return;
    let cancelled = false;
    void client
      .query<{ serviceSettings: ServiceSettings }>(
        tlsSettingsQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!cancelled && data) setService(data.serviceSettings);
      });
    return () => {
      cancelled = true;
    };
  }, [client, pairingShown, service]);

  const allowNetwork = async () => {
    setAllowing(true);
    setReachError(null);
    const { error: failure } = await client
      .mutation(updateServiceSettingsMutation, {
        input: { bindHost: NETWORK_HOST },
      })
      .toPromise();
    if (failure) {
      setReachError(
        userFacingGraphQlErrorMessage(
          failure,
          t("settings.networkSaveError"),
          t,
        ),
      );
      setAllowing(false);
      return;
    }
    await restart.restart();
    setAllowing(false);
  };

  const reach: PairingReach = {
    offer: pairing.offer,
    remaining: pairing.remaining,
    error: reachError ?? restart.error ?? pairing.error,
    canAllow: service?.bindEditable ?? false,
    allowing,
    restart: restart.phase,
    onAllow: () => void allowNetwork(),
  };

  // ── What the server says while a phone does the work ──────────────────
  const [status, setStatus] = React.useState<SetupStatus | null>(null);
  const watching = pairingShown || step === "ready";
  /** Whether setup was unfinished when this screen first asked. */
  const [wasUnfinished, setWasUnfinished] = React.useState(false);
  React.useEffect(() => {
    if (!watching) return;
    let cancelled = false;
    let timer: number | null = null;
    const ask = async () => {
      const { data } = await client
        .query<{ setupStatus: SetupStatus }>(
          setupStatusQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (cancelled || !data) return;
      setStatus(data.setupStatus);
      if (!data.setupStatus.setupComplete) setWasUnfinished(true);
    };
    const stop = () => {
      if (timer != null) window.clearInterval(timer);
      timer = null;
    };
    const start = () => {
      stop();
      void ask();
      timer = window.setInterval(() => void ask(), WATCH_MS);
    };
    const onVisibility = () => {
      if (document.hidden) stop();
      else start();
    };
    if (!document.hidden) start();
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      cancelled = true;
      stop();
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [client, watching]);

  // Setup was finished on the phone: this screen follows it into the app.
  const finishedElsewhere =
    step === "phone" && wasUnfinished && status?.setupComplete === true;
  React.useEffect(() => {
    if (finishedElsewhere) navigate("/", { replace: true });
  }, [finishedElsewhere, navigate]);

  // ── Ready ─────────────────────────────────────────────────────────────
  const openScryer = async () => {
    setBusy(true);
    try {
      await client.mutation(completeSetupMutation, {}).toPromise();
    } finally {
      window.sessionStorage.removeItem(TV_SETUP_MEMO_KEY);
      navigate("/", { replace: true });
    }
  };

  const readyLines = (): ReadyLine[] => {
    const memo = readMemo();
    const lines: ReadyLine[] = [
      {
        label: t("tvSetup.readyCollecting"),
        value: new Intl.ListFormat(language.replace("_", "-"), {
          type: "conjunction",
        }).format(facets.map((entry) => t(entry.labelKey))),
      },
    ];
    if (libraryPath) {
      lines.push({
        label: t("tvSetup.progressStorage"),
        value: libraryStorage ? nameOf(libraryStorage) : pathTrail(libraryPath),
      });
    }
    if (memo.quality) {
      lines.push({
        label: t("tvSetup.progressQuality"),
        value: qualityName(memo.quality),
      });
    }
    const hasDownloader =
      downloader.kind === "connected" || status?.hasDownloadClients === true;
    lines.push({
      label: t("tvSetup.progressDownloader"),
      value:
        downloader.kind === "connected"
          ? weaver?.onThisTv
            ? t("tvSetup.readyWeaverHere")
            : "Weaver"
          : hasDownloader
            ? t("tvSetup.readyAdded")
            : t("tvSetup.readyDownloaderNone"),
      missing: !hasDownloader,
    });
    lines.push({
      label: t("tvSetup.progressIndexer"),
      value: status?.hasIndexers
        ? t("tvSetup.readyAdded")
        : t("tvSetup.readyIndexerNone"),
      missing: !status?.hasIndexers,
    });
    return lines;
  };

  let screen: React.ReactNode;
  switch (step) {
    case "welcome":
      screen = (
        <WelcomeScreen
          onStart={() => go("collect")}
          onPhone={() => go("phone")}
        />
      );
      break;
    case "phone":
      screen = (
        <PhoneScreen reach={reach} onHere={() => go("collect")} onBack={back} />
      );
      break;
    case "collect":
      screen = (
        <CollectScreen
          disabledFacets={disabledFacets}
          error={error}
          onToggle={(facet) => void toggleFacet(facet)}
          onContinue={() => go("storage")}
        />
      );
      break;
    case "storage":
      screen = (
        <StorageScreen
          locations={locations}
          fields={fields}
          busy={busy}
          error={error}
          onUse={(location) => void libraryOn(location)}
          onChooseFolders={() => go("folders")}
          onAddShare={() => go("share")}
          leadPath={addedSharePath}
        />
      );
      break;
    case "share":
      screen = (
        <Frame
          progress={1}
          hints={[
            { keys: "ok", does: t("tvSetup.hintChoose") },
            { keys: "updown", does: t("tvSetup.hintMove") },
            { keys: "back", does: t("tvSetup.hintBack") },
          ]}
        >
          <TvShareSetup
            onAdded={(share) => {
              setAddedSharePath(share.root);
              void loadLocations().then(setLocations);
              back();
            }}
          />
        </Frame>
      );
      break;
    case "folders":
      screen =
        libraries == null || locations == null ? null : (
          <FoldersScreen
            facets={facets}
            locations={locations}
            initial={chosenPaths}
            busy={busy}
            error={error}
            listFolders={listFolders}
            makeFolder={makeFolder}
            onContinue={(picked) => void saveFolders(picked)}
          />
        );
      break;
    case "quality":
      screen = (
        <QualityScreen
          storage={libraryStorage}
          busy={busy}
          error={error}
          onPick={(quality) => void pickQuality(quality)}
        />
      );
      break;
    case "downloader":
      screen = (
        <DownloaderScreen
          state={downloader}
          busy={busy}
          error={linkError}
          onConnect={() => void connectWeaver()}
          onDisconnect={() => void disconnectWeaver()}
          onLookAgain={lookAgain}
          onPhone={() => go("phone")}
          onContinue={() => go("indexer")}
        />
      );
      break;
    case "indexer":
      screen = (
        <IndexerScreen
          reach={reach}
          hasIndexer={status?.hasIndexers === true}
          pairedCount={pairing.devices?.length ?? null}
          onContinue={() => go("ready")}
          onBack={back}
        />
      );
      break;
    case "ready":
      screen = (
        <ReadyScreen
          lines={readyLines()}
          needsIndexer={status != null && !status.hasIndexers}
          busy={busy}
          onOpen={() => void openScryer()}
          onIndexer={() => go("indexer")}
        />
      );
      break;
  }

  return (
    <div className="tvs-root">
      <div ref={stage} className="tvs-stage" style={{ transform: fit }}>
        <TvStageProvider value={stage}>{screen}</TvStageProvider>
      </div>
    </div>
  );
}
