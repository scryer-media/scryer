import * as React from "react";
import {
  Check,
  Disc3,
  FileSearch,
  Lock,
  Sparkles,
  Upload,
  type LucideIcon,
} from "lucide-react";

import {
  PRIVACY_OPTIONS,
  SCRYER_PRIVACY_POLICY_URL,
  useSetupPrivacy,
  type PrivacySettingKey,
} from "@/components/setup/use-setup-privacy";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import { normalizePalette, normalizeStyle } from "@/lib/palettes";
import { isTvLook, TV_LOOKS, tvLookSwatch } from "@/lib/utils/tv-looks";

import { Choice, Frame, Title, TvButton, useLanding } from "./tv-kit";

// ── The look ────────────────────────────────────────────────────────────

/**
 * Picks how Scryer looks. OK on a look puts it on at once, so it is seen
 * before going on; it is the account's own setting, as in Settings → Profile.
 */
export function LookScreen({
  onContinue,
  onFailed,
}: {
  onContinue: () => void;
  onFailed: () => void;
}) {
  const t = useTranslate();
  const { appearanceSettings, uiSettingsLoaded, changeAppearance } =
    useUiSettings();
  useLanding(uiSettingsLoaded ? "look" : "look-loading");
  const saved = {
    palette: normalizePalette(appearanceSettings.palette),
    style: normalizeStyle(appearanceSettings.style),
  };
  return (
    <Frame
      progress={null}
      hints={[
        { keys: "ok", does: t("tvSetup.hintChoose") },
        { keys: "sides", does: t("tvSetup.hintMove") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <Title sub={t("tvSetup.lookBody")}>{t("tvSetup.lookTitle")}</Title>
      <div className="tvs-looks" role="radiogroup">
        {TV_LOOKS.map((look) => {
          const swatch = tvLookSwatch(look);
          if (!swatch) return null;
          const on = isTvLook(look, saved);
          return (
            <Choice
              key={look.palette}
              first={on}
              className="tvs-look"
              role="radio"
              aria-checked={on}
              unavailable={!uiSettingsLoaded}
              onClick={() =>
                void changeAppearance({
                  palette: look.palette,
                  style: look.style,
                  theme: "DARK",
                }).then((result) => {
                  if (result === "failed") onFailed();
                })
              }
            >
              <span
                className="tvs-look-art"
                style={{ background: swatch.ground }}
                aria-hidden="true"
              >
                {swatch.marks.map((mark) => (
                  <span key={mark} style={{ background: mark }} />
                ))}
              </span>
              <span className="tvs-look-foot">
                <span className="tvs-grow">
                  <span className="tvs-look-name">{t(swatch.labelKey)}</span>
                  <span className="tvs-look-sub">
                    {look.style === "GLASS"
                      ? t("palette.styleGlass")
                      : "\u00a0"}
                  </span>
                </span>
                {on ? (
                  <span className="tvs-look-check">
                    <Check size={26} strokeWidth={3} aria-hidden="true" />
                  </span>
                ) : null}
              </span>
            </Choice>
          );
        })}
      </div>
      <div className="tvs-row-flex" style={{ marginTop: 34 }}>
        <TvButton kind="primary" onClick={onContinue}>
          {t("setup.continue")}
        </TvButton>
      </div>
    </Frame>
  );
}

// ── Privacy ─────────────────────────────────────────────────────────────

const PRIVACY_ICONS: Record<PrivacySettingKey, LucideIcon> = {
  personalizedDiscoveryEnabled: Sparkles,
  srrdbFilenameRecoveryEnabled: FileSearch,
  thediscdbLookupEnabled: Disc3,
};

/** Names short enough for a row; the panel beside it gives the full one. */
const PRIVACY_SHORT_KEYS: Record<PrivacySettingKey, string> = {
  personalizedDiscoveryEnabled: "settings.personalizedDiscoveryLabel",
  srrdbFilenameRecoveryEnabled: "tvSetup.privacySrrdbShort",
  thediscdbLookupEnabled: "tvSetup.privacyDiscdbShort",
};

/**
 * What Scryer may send to outside services. The choices are a short list of
 * checkboxes; what the one in hand sends, and what it keeps, is spelled out
 * beside it in type that reads from a sofa. Each one saves as it is ticked.
 */
export function PrivacyScreen({ onContinue }: { onContinue: () => void }) {
  const t = useTranslate();
  const { settings, loaded, savingKey, error, saveSetting } =
    useSetupPrivacy(t);
  useLanding(loaded ? "privacy" : "privacy-loading");
  const [shown, setShown] = React.useState<PrivacySettingKey>(
    PRIVACY_OPTIONS[0].key,
  );
  const detail =
    PRIVACY_OPTIONS.find((option) => option.key === shown) ??
    PRIVACY_OPTIONS[0];
  return (
    <Frame
      progress={null}
      hints={[
        { keys: "ok", does: t("tvSetup.hintToggle") },
        { keys: "updown", does: t("tvSetup.hintMove") },
        { keys: "back", does: t("tvSetup.hintBack") },
      ]}
    >
      <Title sub={t("setup.privacyDescription")}>
        {t("setup.privacyTitle")}
      </Title>
      <div className="tvs-split">
        <div className="tvs-privacy">
          {PRIVACY_OPTIONS.map((option, index) => {
            const on = settings[option.key];
            const Icon = PRIVACY_ICONS[option.key];
            return (
              <Choice
                key={option.key}
                first={index === 0}
                className={`tvs-row${option.key === shown ? " is-chosen" : ""}`}
                role="checkbox"
                aria-checked={on}
                unavailable={!loaded}
                onFocus={() => setShown(option.key)}
                // A press while another one saves is dropped, not queued.
                onClick={() => {
                  if (savingKey === null) void saveSetting(option.key, !on);
                }}
              >
                <span className="tvs-row-icon">
                  <Icon size={40} strokeWidth={1.7} aria-hidden="true" />
                </span>
                <span className="tvs-row-text">
                  <span className="tvs-row-name">
                    {t(PRIVACY_SHORT_KEYS[option.key])}
                  </span>
                </span>
                <span className="tvs-check">
                  <Check size={34} strokeWidth={3} aria-hidden="true" />
                </span>
              </Choice>
            );
          })}
          <div className="tvs-row-flex" style={{ marginTop: 20, gap: 24 }}>
            <TvButton kind="primary" onClick={onContinue}>
              {t("setup.continue")}
            </TvButton>
            {error ? (
              <span className="tvs-alert" role="alert">
                {error}
              </span>
            ) : null}
          </div>
        </div>
        <aside className="tvs-card tvs-privacy-detail" aria-live="polite">
          <h2>{t(detail.labelKey)}</h2>
          <p className="tvs-privacy-line">
            <Upload size={34} aria-hidden="true" />
            {t(detail.isKey)}
          </p>
          <p className="tvs-privacy-line is-kept">
            <Lock size={34} aria-hidden="true" />
            {t(detail.isNotKey)}
          </p>
          <div className="tvs-grow" />
          <p className="tvs-note">
            {t("setup.privacyPolicyLink")}:{" "}
            {SCRYER_PRIVACY_POLICY_URL.replace(/^https:\/\/|\/$/g, "")}
          </p>
        </aside>
      </div>
    </Frame>
  );
}
