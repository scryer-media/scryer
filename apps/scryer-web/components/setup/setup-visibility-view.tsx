import { useCallback, useEffect, useState } from "react";
import { LayoutGrid } from "lucide-react";
import { useClient } from "urql";
import { FeatureToggleCard } from "@/components/common/feature-toggle-card";
import { Label } from "@/components/ui/label";
import {
  useInstanceFeatures,
  useRefreshInstanceFeatures,
} from "@/lib/context/instance-features-context";
// eslint-disable-next-line no-restricted-imports -- the instance switch lists every facet so a turned-off one can be turned back on
import { FACET_REGISTRY } from "@/lib/facets/registry";
import { facetStyle } from "@/lib/facets/style";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { updateSetupVisibilitySettingsMutation } from "@/lib/graphql/mutations";
import { setupVisibilitySettingsQuery } from "@/lib/graphql/queries";
import { SUBSYSTEM_ICONS } from "@/lib/subsystems/subsystem-icons";
import {
  SUBSYSTEM_REGISTRY,
  type Subsystem,
} from "@/lib/subsystems/subsystems";
import type { GeneralSettings } from "@/lib/types/settings";
import type { Facet } from "@/lib/types/titles";
import { cn } from "@/lib/utils";
import {
  SETUP_FOOTER_CLASS,
  SetupBackButton,
  SetupPanel,
  SetupPrimaryButton,
  SetupStepHeader,
} from "./setup-chrome";

type VisibilitySettings = Pick<
  GeneralSettings,
  "disabledFacets" | "hiddenSubsystems"
>;

/** Stands in until the saved values load; not the shipped defaults. */
const DEFAULT_VISIBILITY_SETTINGS: VisibilitySettings = {
  disabledFacets: [],
  hiddenSubsystems: [],
};

const SUBSYSTEM_DESCRIPTION_KEYS = {
  SUBTITLES: "setup.visibilitySubtitles",
  POSTER_OVERLAYS: "setup.visibilityOverlays",
  TRANSCODING: "setup.visibilityTranscoding",
  POST_PROCESSING: "setup.visibilityPostProcessing",
  LISTS: "setup.visibilityLists",
  PROXIES: "setup.visibilityProxies",
} satisfies Record<Subsystem, string>;

interface SetupVisibilityViewProps {
  t: (
    key: string,
    values?: Record<string, string | number | boolean | null | undefined>,
  ) => string;
  onNext: () => void;
  onBack: () => void;
}

/**
 * Which media types and features this instance uses, the same two choices as
 * Settings → General. Each switch saves as it is flipped, so leaving the step
 * by any route keeps what was chosen and an untouched step writes nothing.
 * The steps after it offer only the media types left on.
 */
export function SetupVisibilityView({
  t,
  onNext,
  onBack,
}: SetupVisibilityViewProps) {
  const client = useClient();
  const refreshInstanceFeatures = useRefreshInstanceFeatures();
  const { transcodingDisabledByEnvironment } = useInstanceFeatures();
  const [settings, setSettings] = useState<VisibilitySettings>(
    DEFAULT_VISIBILITY_SETTINGS,
  );
  const [loaded, setLoaded] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    client
      .query<{ generalSettings?: VisibilitySettings | null }>(
        setupVisibilitySettingsQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (cancelled) return;
        const saved = data?.generalSettings;
        if (saved) {
          setSettings({
            disabledFacets: saved.disabledFacets,
            hiddenSubsystems: saved.hiddenSubsystems,
          });
        }
      })
      .finally(() => {
        if (!cancelled) setLoaded(true);
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const save = useCallback(
    async (update: Partial<VisibilitySettings>) => {
      const previous = settings;
      setSettings((current) => ({ ...current, ...update }));
      setSaving(true);
      setError(null);
      try {
        const { error: mutationError } = await client
          .mutation(updateSetupVisibilitySettingsMutation, { input: update })
          .toPromise();
        if (mutationError) throw mutationError;
        await refreshInstanceFeatures();
      } catch (err) {
        setSettings(previous);
        setError(
          userFacingGraphQlErrorMessage(err, t("status.failedToUpdate"), t),
        );
      } finally {
        setSaving(false);
      }
    },
    [client, refreshInstanceFeatures, settings, t],
  );

  const { disabledFacets, hiddenSubsystems } = settings;
  const locked = !loaded || saving;

  return (
    <SetupPanel id="setup-visibility-view" className="flex flex-col gap-5">
      <SetupStepHeader
        icon={LayoutGrid}
        title={t("setup.visibilityTitle")}
        subtitle={t("setup.visibilityNote")}
      />

      <div className="space-y-2">
        <Label>{t("settings.disabledFacetsLabel")}</Label>
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
          {FACET_REGISTRY.map((facet) => {
            const enabled = !disabledFacets.includes(facet.id);
            const lastEnabled =
              enabled && FACET_REGISTRY.length - disabledFacets.length <= 1;
            const style = facetStyle(facet.id);
            return (
              <FeatureToggleCard
                key={facet.id}
                id={`setup-visibility-facet-${facet.viewId}`}
                layout="compact"
                icon={facet.icon}
                label={t(facet.navLabelKey)}
                checked={enabled}
                disabled={locked || lastEnabled}
                lockedReason={
                  lastEnabled
                    ? t("settings.disabledFacetsLastEnabled")
                    : undefined
                }
                tone={{
                  color: style.dot,
                  background: style.bg,
                  border: style.border,
                }}
                onChange={(nextValue) => {
                  const next: Facet[] = FACET_REGISTRY.map(
                    (item) => item.id,
                  ).filter((id) =>
                    id === facet.id ? !nextValue : disabledFacets.includes(id),
                  );
                  void save({ disabledFacets: next });
                }}
              />
            );
          })}
        </div>
      </div>

      <div className="space-y-2">
        <Label>{t("settings.hiddenSubsystemsLabel")}</Label>
        {/* A new install starts with some of these off. Until the saved
            values load the cards only hold their space, and the key mounts
            them afresh then, so no switch is seen sliding off. */}
        <div
          key={loaded ? "loaded" : "loading"}
          className={cn(
            "grid grid-cols-1 gap-3 sm:grid-cols-3",
            !loaded && "invisible",
          )}
        >
          {SUBSYSTEM_REGISTRY.map((subsystem) => {
            // The host's switch wins: while it is set, transcoding shows as
            // off here and cannot be turned on.
            const lockedOff =
              subsystem.id === "TRANSCODING" &&
              transcodingDisabledByEnvironment;
            return (
              <FeatureToggleCard
                key={subsystem.id}
                id={`setup-visibility-subsystem-${subsystem.id.toLowerCase()}`}
                layout="compact"
                icon={SUBSYSTEM_ICONS[subsystem.id]}
                label={t(subsystem.labelKey)}
                description={t(SUBSYSTEM_DESCRIPTION_KEYS[subsystem.id])}
                checked={!lockedOff && !hiddenSubsystems.includes(subsystem.id)}
                disabled={locked || lockedOff}
                lockedReason={
                  lockedOff
                    ? t("transcoding.disabledByEnvironment", {
                        variable: "SCRYER_DISABLE_TRANSCODING",
                      })
                    : undefined
                }
                onChange={(nextValue) => {
                  const next: Subsystem[] = SUBSYSTEM_REGISTRY.map(
                    (item) => item.id,
                  ).filter((id) =>
                    id === subsystem.id
                      ? !nextValue
                      : hiddenSubsystems.includes(id),
                  );
                  void save({ hiddenSubsystems: next });
                }}
              />
            );
          })}
        </div>
      </div>

      {error ? (
        <p
          id="setup-visibility-error"
          role="alert"
          className="text-sm text-[var(--scry-danger-text)]"
        >
          {error}
        </p>
      ) : null}

      <div className={`${SETUP_FOOTER_CLASS} pt-2`}>
        <SetupBackButton id="setup-visibility-back" onClick={onBack}>
          {t("setup.back")}
        </SetupBackButton>
        <SetupPrimaryButton
          id="setup-visibility-next"
          onClick={onNext}
          disabled={saving}
        >
          {t("setup.next")}
        </SetupPrimaryButton>
      </div>
    </SetupPanel>
  );
}
