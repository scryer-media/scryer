import {
  Check,
  SkipForward,
  Globe,
  Link2,
  RefreshCw,
  Smartphone,
  TriangleAlert,
} from "lucide-react";

import { useTranslate } from "@/lib/context/translate-context";
import { publicAssetUrl } from "@/lib/runtime-config";
import type { WeaverLinkScope } from "@/lib/types/download-clients";
import {
  WEAVER_ADDRESS_PROBLEM_KEYS,
  type WeaverAddressProblem,
} from "@/lib/utils/tv-setup";
import { WEAVER_LINK_SCOPE_KEYS } from "@/lib/utils/weaver-link";

import {
  Bullet,
  Frame,
  Hints,
  Title,
  TvBrand,
  TvButton,
  TvRow,
  useLanding,
  type RemoteHint,
} from "./tv-kit";

export type DownloaderState =
  | { kind: "loading" }
  /** Weaver answered: it runs on this TV and can be asked for access. */
  | { kind: "found" }
  | { kind: "connected"; scope: WeaverLinkScope }
  | { kind: "problem"; problem: WeaverAddressProblem };

function AppIcon({
  src,
  name,
  note,
}: {
  src: string;
  name: string;
  note: string;
}) {
  return (
    <div className="tvs-app">
      <span className="tvs-app-icon">
        <img src={src} alt="" />
      </span>
      <strong>{name}</strong>
      <small>{note}</small>
    </div>
  );
}

function Pairing({ done }: { done: boolean }) {
  const t = useTranslate();
  return (
    <div className="tvs-pairing">
      <AppIcon
        src={publicAssetUrl("/scryer-icon-192.png")}
        name="Scryer"
        note={t("tvSetup.scryerDoes")}
      />
      <div className={`tvs-link${done ? " is-done" : ""}`} aria-hidden="true">
        <i />
        <span>
          {done ? <Check size={34} strokeWidth={3} /> : <Link2 size={28} />}
        </span>
        <i />
      </div>
      <AppIcon
        src={publicAssetUrl("/download-clients/weaver.svg")}
        name="Weaver"
        note={t("tvSetup.weaverDoes")}
      />
    </div>
  );
}

export function DownloaderScreen({
  state,
  busy,
  error,
  onConnect,
  onDisconnect,
  onLookAgain,
  onPhone,
  onContinue,
}: {
  state: DownloaderState;
  busy: boolean;
  error: string | null;
  onConnect: () => void;
  onDisconnect: () => void;
  onLookAgain: () => void;
  onPhone: () => void;
  onContinue: () => void;
}) {
  const t = useTranslate();
  useLanding(state.kind);
  const hints: RemoteHint[] = [
    { keys: "ok", does: t("tvSetup.hintChoose") },
    {
      keys: state.kind === "problem" ? "updown" : "sides",
      does: t("tvSetup.hintMove"),
    },
    { keys: "back", does: t("tvSetup.hintBack") },
  ];

  if (state.kind === "loading") {
    return (
      <Frame progress={3} hints={hints}>
        <div className="tvs-centre">
          <Pairing done={false} />
          <p className="tvs-p" role="status">
            {t("tvSetup.weaverLooking")}
          </p>
        </div>
      </Frame>
    );
  }

  if (state.kind === "problem") {
    return (
      <Frame progress={3} hints={hints}>
        <Title sub={t(WEAVER_ADDRESS_PROBLEM_KEYS[state.problem])}>
          {t("tvSetup.downloaderTitle")}
        </Title>
        <div className="tvs-split">
          <div className="tvs-list">
            <TvRow
              first
              icon={RefreshCw}
              name={t("tvSetup.lookAgain")}
              note={t("tvSetup.lookAgainNote")}
              onClick={onLookAgain}
            />
            <TvRow
              icon={Globe}
              name={t("tvSetup.otherDownloader")}
              note={t("tvSetup.otherDownloaderNote")}
              end={t("tvSetup.fromPhoneShort")}
              onClick={onPhone}
            />
            <TvRow
              icon={SkipForward}
              name={t("tvSetup.skip")}
              note={t("tvSetup.skipDownloaderNote")}
              onClick={onContinue}
            />
          </div>
          <aside className="tvs-card tvs-aside" style={{ height: 560 }}>
            <div className="tvs-weaver-head">
              <span>
                <img
                  src={publicAssetUrl("/download-clients/weaver.svg")}
                  alt=""
                />
              </span>
              <span>
                <strong>Weaver</strong>
                <span className="tvs-note">{t("tvSetup.weaverWhat")}</span>
              </span>
            </div>
            <Bullet>{t("tvSetup.weaverPoint1")}</Bullet>
            <Bullet>{t("tvSetup.weaverPoint2")}</Bullet>
            <Bullet>{t("tvSetup.weaverPoint3")}</Bullet>
          </aside>
        </div>
      </Frame>
    );
  }

  const connected = state.kind === "connected";
  return (
    <Frame progress={3} hints={hints}>
      <div className="tvs-centre">
        <Pairing done={connected} />
        <h1 className="tvs-h">
          {t(connected ? "tvSetup.weaverConnected" : "tvSetup.weaverHere")}
        </h1>
        {connected ? (
          <div className="tvs-card tvs-facts">
            <div>
              <small>{t("tvSetup.weaverMay")}</small>
              <b>{t(WEAVER_LINK_SCOPE_KEYS[state.scope])}</b>
            </div>
            <div>
              <small>{t("tvSetup.weaverRuns")}</small>
              <b>{t("tvSetup.weaverOnThisTv")}</b>
            </div>
          </div>
        ) : (
          <p
            className="tvs-p"
            style={{
              marginTop: 16,
              maxWidth: 1020,
              fontSize: 28,
              color: "var(--tvs-txt)",
            }}
          >
            {t("tvSetup.weaverHereBody")}
          </p>
        )}
        {error ? (
          <p
            className="tvs-alert tvs-row-flex"
            role="alert"
            style={{ marginTop: 22 }}
          >
            <TriangleAlert size={26} aria-hidden="true" />
            {error}
          </p>
        ) : null}
        <div className="tvs-row-flex" style={{ marginTop: 38 }}>
          {connected ? (
            <>
              <TvButton first onClick={onContinue}>
                {t("setup.continue")}
              </TvButton>
              <TvButton unavailable={busy} onClick={onDisconnect}>
                {t("settings.weaverLinkDisconnect")}
              </TvButton>
            </>
          ) : (
            <>
              <TvButton
                first
                icon={Link2}
                unavailable={busy}
                onClick={onConnect}
              >
                {t("tvSetup.weaverConnect")}
              </TvButton>
              <TvButton icon={Smartphone} onClick={onPhone}>
                {t("tvSetup.otherDownloader")}
              </TvButton>
              <TvButton onClick={onContinue}>{t("tvSetup.skip")}</TvButton>
            </>
          )}
        </div>
      </div>
    </Frame>
  );
}

// ── Ready ───────────────────────────────────────────────────────────────

export type ReadyLine = { label: string; value: string; missing?: boolean };

export function ReadyScreen({
  lines,
  needsIndexer,
  busy,
  onOpen,
  onIndexer,
}: {
  lines: ReadyLine[];
  needsIndexer: boolean;
  busy: boolean;
  onOpen: () => void;
  onIndexer: () => void;
}) {
  const t = useTranslate();
  useLanding("ready");
  return (
    <>
      <img
        className="tvs-backdrop"
        src={publicAssetUrl("/tv-setup/ready.webp")}
        alt=""
      />
      <div className="tvs-backdrop-fade" aria-hidden="true" />
      <main className="tvs-main">
        <div className="tvs-head">
          <TvBrand />
        </div>
        <div className="tvs-grow" />
        <h1 className="tvs-h tvs-h-big">{t("tvSetup.readyTitle")}</h1>
        <p
          className="tvs-p"
          style={{ marginTop: 20, fontSize: 30, color: "var(--tvs-txt)" }}
        >
          {t("tvSetup.readyBody")}
        </p>
        <dl className="tvs-summary">
          {lines.map((line) => (
            <div
              key={line.label}
              className={line.missing ? "is-missing" : undefined}
            >
              <span className="tvs-dot">
                {line.missing ? (
                  <TriangleAlert
                    size={26}
                    strokeWidth={2.2}
                    aria-hidden="true"
                  />
                ) : (
                  <Check size={26} strokeWidth={2.6} aria-hidden="true" />
                )}
              </span>
              <dt>{line.label}</dt>
              <dd>{line.value}</dd>
            </div>
          ))}
        </dl>
        <div className="tvs-row-flex" style={{ marginTop: 36 }}>
          <TvButton first unavailable={busy} onClick={onOpen}>
            {t("tvSetup.readyOpen")}
          </TvButton>
          {needsIndexer ? (
            <TvButton icon={Smartphone} onClick={onIndexer}>
              {t("tvSetup.readyAddIndexer")}
            </TvButton>
          ) : null}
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
