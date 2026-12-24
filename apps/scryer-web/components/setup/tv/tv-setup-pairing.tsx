import * as React from "react";
import { ChevronLeft, Search, Smartphone } from "lucide-react";

import { TotpQrCode } from "@/components/common/totp-qr-code";
import { useTranslate } from "@/lib/context/translate-context";
import type { PairingOffer } from "@/lib/hooks/use-device-pairing-offer";
import type { NetworkRestartPhase } from "@/lib/hooks/use-network-restart";
import {
  countdownText,
  pairingLink,
} from "@/lib/utils/device-pairing-refusal-keys";

import { Frame, TvButton, useLanding } from "./tv-kit";

/** What the pairing card needs to know about reaching this TV from elsewhere. */
export type PairingReach = {
  offer: PairingOffer | null;
  remaining: number;
  error: string | null;
  /** Whether Scryer's network choice can be changed here. */
  canAllow: boolean;
  allowing: boolean;
  restart: NetworkRestartPhase;
  onAllow: () => void;
};

/** The code a phone or laptop joins with: scan it, or type it. */
export function PairCard({
  reach,
  lead,
}: {
  reach: PairingReach;
  /** Whether the remote starts on this card's button when it has one. */
  lead?: boolean;
}) {
  const t = useTranslate();
  const { offer } = reach;
  const address = offer?.addresses[0] ?? null;
  const code = offer?.state === "CODE" ? offer.code : null;
  const symbols = code
    ? Array.from(code.replace(/[^0-9a-z]/gi, "").toUpperCase())
    : [];

  let body: React.ReactNode;
  if (reach.restart === "requesting" || reach.restart === "restarting") {
    body = <p className="tvs-p">{t("settings.networkRestarting")}</p>;
  } else if (reach.restart === "unreachable") {
    body = (
      <p className="tvs-alert" role="alert">
        {t("settings.networkRestartUnreachable")}
      </p>
    );
  } else if (offer == null) {
    body = reach.error ? (
      <p className="tvs-alert" role="alert">
        {reach.error}
      </p>
    ) : null;
  } else if (address == null) {
    body = (
      <>
        <p className="tvs-p" style={{ color: "var(--tvs-txt)" }}>
          {t("tvSetup.pairNetworkOff")}
        </p>
        {reach.canAllow ? (
          <TvButton
            kind="primary"
            first={lead}
            unavailable={reach.allowing}
            onClick={reach.onAllow}
          >
            {t("tvSetup.pairAllow")}
          </TvButton>
        ) : null}
        <p className="tvs-note">{t("tvSetup.pairAllowNote")}</p>
        {reach.error ? (
          <p className="tvs-alert" role="alert">
            {reach.error}
          </p>
        ) : null}
      </>
    );
  } else if (code == null) {
    body = (
      <p className="tvs-p">
        {t("pairing.paused", { time: countdownText(reach.remaining) })}
      </p>
    );
  } else {
    body = (
      <>
        <div className="tvs-qr">
          <TotpQrCode
            value={pairingLink(address, code)}
            ariaLabel={t("pairing.qrLabel")}
          />
        </div>
        <div>
          <div className="tvs-note">{t("tvSetup.pairOrOpen")}</div>
          <div className="tvs-address" style={{ marginTop: 8 }}>
            {address.replace(/^https?:\/\//, "").replace(/\/+$/, "")}
          </div>
        </div>
        <div
          className="tvs-code"
          role="img"
          aria-label={`${t("pairing.codeLabel")}: ${symbols.join(" ")}`}
        >
          {symbols.map((symbol, index) => (
            <span
              key={index}
              className={
                index === Math.floor(symbols.length / 2)
                  ? "is-split"
                  : undefined
              }
            >
              {symbol}
            </span>
          ))}
        </div>
        <div className="tvs-note">
          {t("pairing.newCodeIn", { time: countdownText(reach.remaining) })}
        </div>
      </>
    );
  }
  return <aside className="tvs-card tvs-pair">{body}</aside>;
}

// ── Set up from a phone ─────────────────────────────────────────────────

export function PhoneScreen({
  reach,
  onHere,
  onBack,
}: {
  reach: PairingReach;
  onHere: () => void;
  onBack: () => void;
}) {
  const t = useTranslate();
  useLanding("phone");
  const steps: [string, string][] = [
    ["tvSetup.phoneStep1", "tvSetup.phoneStep1Note"],
    ["tvSetup.phoneStep2", "tvSetup.phoneStep2Note"],
    ["tvSetup.phoneStep3", "tvSetup.phoneStep3Note"],
  ];
  return (
    <Frame
      progress={null}
      top={
        <span className="tvs-row-flex tvs-note" style={{ gap: 12 }}>
          <Smartphone size={26} aria-hidden="true" />
          {t("tvSetup.phoneWaiting")}
        </span>
      }
      hints={[
        { keys: "ok", does: t("tvSetup.hintChoose") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <div className="tvs-two">
        <div className="tvs-two-main">
          <h1 className="tvs-h">{t("tvSetup.phoneTitle")}</h1>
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
            <TvButton first onClick={onHere}>
              {t("tvSetup.phoneHere")}
            </TvButton>
            <TvButton icon={ChevronLeft} onClick={onBack}>
              {t("label.back")}
            </TvButton>
          </div>
        </div>
        <PairCard reach={reach} />
      </div>
    </Frame>
  );
}

// ── 5. Where it searches ────────────────────────────────────────────────

export function IndexerScreen({
  reach,
  hasIndexer,
  pairedCount,
  onContinue,
  onBack,
}: {
  reach: PairingReach;
  hasIndexer: boolean;
  /** How many phones or laptops are paired; null while that is unknown. */
  pairedCount: number | null;
  onContinue: () => void;
  onBack: () => void;
}) {
  const t = useTranslate();
  useLanding("indexer");
  return (
    <Frame
      progress={4}
      hints={[
        { keys: "ok", does: t("tvSetup.hintChoose") },
        { keys: "sides", does: t("tvSetup.hintMove") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <div className="tvs-two">
        <div className="tvs-two-main">
          <h1 className="tvs-h">{t("tvSetup.indexerTitle")}</h1>
          <p className="tvs-p" style={{ marginTop: 16, maxWidth: 900 }}>
            {t("tvSetup.indexerBody")}
          </p>
          <div
            style={{
              display: "flex",
              flexDirection: "column",
              gap: 14,
              marginTop: 40,
            }}
          >
            <div
              className={`tvs-status ${hasIndexer ? "is-ok" : "tvs-card"}`}
              role="status"
            >
              <span className="tvs-status-icon">
                <Search size={28} aria-hidden="true" />
              </span>
              <div>
                <strong>
                  {t(
                    hasIndexer
                      ? "tvSetup.indexerSaved"
                      : "tvSetup.indexerWaiting",
                  )}
                </strong>
                <p>
                  {t(
                    hasIndexer
                      ? "tvSetup.indexerSavedNote"
                      : "tvSetup.indexerWaitingNote",
                  )}
                </p>
              </div>
            </div>
            {pairedCount != null && pairedCount > 0 ? (
              <div className="tvs-status is-ok">
                <span className="tvs-status-icon">
                  <Smartphone size={28} aria-hidden="true" />
                </span>
                <div>
                  <strong>{t("tvSetup.indexerPaired")}</strong>
                  <p>{t("tvSetup.indexerPairedNote")}</p>
                </div>
              </div>
            ) : null}
          </div>
          <div className="tvs-grow" />
          <div className="tvs-row-flex">
            <TvButton first onClick={onContinue}>
              {t(hasIndexer ? "setup.continue" : "tvSetup.skip")}
            </TvButton>
            <TvButton icon={ChevronLeft} onClick={onBack}>
              {t("label.back")}
            </TvButton>
          </div>
        </div>
        <PairCard reach={reach} />
      </div>
    </Frame>
  );
}
