import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { InfoHelp } from "@/components/common/info-help";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import {
  SECTION_FOOTER_CLASS,
  SwitchRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalSettingsQuery,
  updateOpticalSettingsMutation,
  type OpticalSettings,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import {
  opticalSettingsDirty,
  opticalSettingsInput,
} from "@/lib/utils/optical-settings";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

type SettingsResult = { opticalSettings?: OpticalSettings | null };
type UpdateResult = { updateOpticalSettings?: OpticalSettings | null };

/** A labelled text field on its own line, its explanation behind an icon. */
function FieldRow({
  id,
  label,
  help,
  children,
}: {
  id: string;
  label: string;
  help: string;
  children: React.ReactNode;
}) {
  return (
    <div className="space-y-1.5 border-t border-[var(--scry-border3)] px-4 py-3">
      <span className="flex items-center gap-2 text-sm font-medium leading-none">
        <label htmlFor={id}>{label}</label>
        <InfoHelp text={help} ariaLabel={label} />
      </span>
      {children}
    </div>
  );
}

/**
 * Whether Scryer imports from optical discs, how workers read them, and the
 * reader paths of Scryer's own worker. Everything saves together; the paths
 * reach only Scryer's own worker.
 */
export function OpticalSettingsPane({
  canManageSystem,
}: {
  canManageSystem: boolean;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [saved, setSaved] = useState<OpticalSettings | null>(null);
  const [draft, setDraft] = useState<OpticalSettings | null>(null);
  /** The drives field as typed, one device path per line. */
  const [drivesText, setDrivesText] = useState("");
  const [loading, setLoading] = useState(canManageSystem);
  const [saving, setSaving] = useState(false);

  const show = useCallback((next: OpticalSettings) => {
    setSaved(next);
    setDraft(next);
    setDrivesText(next.localWorkerDrives.join("\n"));
  }, []);

  useEffect(() => {
    if (!canManageSystem) return;
    let live = true;
    void (async () => {
      try {
        const { data, error } = await client
          .query<SettingsResult>(
            opticalSettingsQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        if (live && data?.opticalSettings) show(data.opticalSettings);
      } catch (error) {
        if (live)
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
      } finally {
        if (live) setLoading(false);
      }
    })();
    return () => {
      live = false;
    };
  }, [canManageSystem, client, setGlobalStatus, show, t]);

  if (!canManageSystem) {
    return (
      <p
        id="settings-optical-needs-permission"
        className="text-sm text-muted-foreground"
      >
        {t("optical.settings.needsPermission")}
      </p>
    );
  }
  if (loading || !draft || !saved) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  const current = { ...draft, localWorkerDrives: drivesText.split("\n") };
  const dirty = opticalSettingsDirty(saved, current);
  const patch = (next: Partial<OpticalSettings>) =>
    setDraft((value) => (value ? { ...value, ...next } : value));

  const save = async () => {
    setSaving(true);
    try {
      const { data, error } = await client
        .mutation<UpdateResult>(updateOpticalSettingsMutation, {
          input: opticalSettingsInput(current),
        })
        .toPromise();
      if (error) throw error;
      if (data?.updateOpticalSettings) show(data.updateOpticalSettings);
      setGlobalStatus(t("optical.settings.saved"), { level: "SUCCESS" });
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-4 text-sm">
      <TranscodeSectionCard
        id="settings-optical"
        title={t("optical.settings.title")}
        help={t("optical.settings.help")}
      >
        <SwitchRow
          id="settings-optical-enabled"
          label={t("optical.settings.enabled")}
          help={t("optical.settings.enabledHelp")}
          checked={draft.enabled}
          disabled={saving}
          onChange={(enabled) => patch({ enabled })}
          first
          className="px-4 py-2.5"
        />
        <SwitchRow
          id="settings-optical-auto-fallback"
          label={t("optical.settings.autoFallback")}
          help={t("optical.settings.autoFallbackHelp")}
          checked={draft.autoFallback}
          disabled={saving}
          onChange={(autoFallback) => patch({ autoFallback })}
          className="px-4 py-2.5"
        />
        <SwitchRow
          id="settings-optical-eject-after-read"
          label={t("optical.settings.ejectAfterRead")}
          help={t("optical.settings.ejectAfterReadHelp")}
          checked={draft.ejectAfterRead}
          disabled={saving}
          onChange={(ejectAfterRead) => patch({ ejectAfterRead })}
          className="px-4 py-2.5"
        />
      </TranscodeSectionCard>

      <TranscodeSectionCard
        id="settings-optical-local-worker"
        title={t("optical.settings.localWorker")}
        help={t("optical.settings.localWorkerHelp")}
      >
        <SwitchRow
          id="settings-optical-local-worker-enabled"
          label={t("optical.settings.localWorkerEnabled")}
          help={t("optical.settings.localWorkerEnabledHelp")}
          checked={draft.localWorkerEnabled}
          disabled={saving}
          onChange={(localWorkerEnabled) => patch({ localWorkerEnabled })}
          first
          className="px-4 py-2.5"
        />
        <FieldRow
          id="settings-optical-local-worker-drives"
          label={t("optical.settings.localWorkerDrives")}
          help={t("optical.settings.localWorkerDrivesHelp")}
        >
          <Textarea
            id="settings-optical-local-worker-drives"
            rows={2}
            spellCheck={false}
            className="font-mono text-xs"
            value={drivesText}
            disabled={saving}
            onChange={(event) => setDrivesText(event.target.value)}
          />
        </FieldRow>
        <FieldRow
          id="settings-optical-keydb-path"
          label={t("optical.settings.keydbPath")}
          help={t("optical.settings.keydbPathHelp")}
        >
          <Input
            id="settings-optical-keydb-path"
            spellCheck={false}
            className="h-8 font-mono text-xs"
            value={draft.freemkvKeydbPath ?? ""}
            disabled={saving}
            onChange={(event) =>
              patch({ freemkvKeydbPath: event.target.value })
            }
          />
        </FieldRow>
        <FieldRow
          id="settings-optical-makemkv-path"
          label={t("optical.settings.makemkvPath")}
          help={t("optical.settings.makemkvPathHelp")}
        >
          <Input
            id="settings-optical-makemkv-path"
            spellCheck={false}
            className="h-8 font-mono text-xs"
            value={draft.makemkvPath ?? ""}
            disabled={saving}
            onChange={(event) => patch({ makemkvPath: event.target.value })}
          />
        </FieldRow>
        <SwitchRow
          id="settings-optical-makemkv-registered"
          label={t("optical.settings.makemkvRegistered")}
          help={t("optical.settings.makemkvRegisteredHelp")}
          checked={draft.makemkvRegistered}
          disabled={saving}
          onChange={(makemkvRegistered) => patch({ makemkvRegistered })}
          className="px-4 py-2.5"
        />
        <div
          className={cn(
            SECTION_FOOTER_CLASS,
            "flex items-center justify-end gap-2 py-2.5",
          )}
        >
          {dirty ? (
            <Button
              id="settings-optical-reset"
              type="button"
              variant="ghost"
              size="sm"
              disabled={saving}
              onClick={() => show(saved)}
            >
              {t("label.cancel")}
            </Button>
          ) : null}
          <Button
            id="settings-optical-save"
            type="button"
            size="sm"
            disabled={saving || !dirty}
            onClick={() => void save()}
          >
            {saving ? t("label.saving") : t("label.save")}
          </Button>
        </div>
      </TranscodeSectionCard>
    </div>
  );
}
