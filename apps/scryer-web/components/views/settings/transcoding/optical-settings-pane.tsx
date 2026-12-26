import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { OpticalMakemkvKeySection } from "@/components/views/settings/transcoding/optical-makemkv-key-section";
import { OpticalKeyFilesSection } from "@/components/views/settings/transcoding/optical-settings-sections";
import { OpticalCopyModeChoice } from "@/components/views/optical/optical-copy-mode";
import { OpticalWorkersSection } from "@/components/views/settings/transcoding/optical-workers-section";
import {
  SECTION_FOOTER_CLASS,
  SwitchRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalKeyFilesQuery,
  opticalSettingsQuery,
  removeOpticalKeyFileMutation,
  updateOpticalSettingsMutation,
  type OpticalKeyFileRecord,
  type OpticalSettings,
  type OpticalSettingsRecord,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import {
  opticalSettingsDirty,
  opticalSettingsInput,
} from "@/lib/utils/optical-settings";
import {
  opticalErrorMessage,
  opticalReasonMessage,
} from "@/lib/utils/optical-error-message";
import { uploadOpticalKeyFile } from "@/lib/utils/optical-key-file-upload";
import { OpticalKeyFileUploadError } from "@/lib/utils/optical-key-files";

type SettingsResult = { opticalSettings?: OpticalSettingsRecord | null };
type UpdateResult = { updateOpticalSettings?: OpticalSettings | null };
type KeyFilesResult = { opticalKeyFiles?: OpticalKeyFileRecord[] | null };

/**
 * Whether Scryer imports from optical discs and how workers read them, which
 * save together, and the operator's own key files and MakeMKV registration
 * key, which the workers that read discs are sent.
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
  const [keyFiles, setKeyFiles] = useState<OpticalKeyFileRecord[]>([]);
  const [keyFilesBusy, setKeyFilesBusy] = useState(false);
  // How much of the key file being added has been sent, from 0 to 1.
  const [uploadProgress, setUploadProgress] = useState<number | null>(null);
  const [makemkvKeySet, setMakemkvKeySet] = useState(false);
  // Requests to enter the MakeMKV key, from its section or a worker's row.
  const [keyEntryRequest, setKeyEntryRequest] = useState(0);
  const requestKeyEntry = () => setKeyEntryRequest((count) => count + 1);
  const [loading, setLoading] = useState(canManageSystem);
  const [saving, setSaving] = useState(false);

  const show = useCallback((next: OpticalSettings) => {
    setSaved(next);
    setDraft(next);
  }, []);

  const loadKeyFiles = useCallback(async () => {
    const { data, error } = await client
      .query<KeyFilesResult>(
        opticalKeyFilesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    setKeyFiles(data?.opticalKeyFiles ?? []);
  }, [client]);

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
        if (live && data?.opticalSettings) {
          show(data.opticalSettings);
          setMakemkvKeySet(data.opticalSettings.makemkvKeySet);
        }
        if (live) await loadKeyFiles();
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
  }, [canManageSystem, client, loadKeyFiles, setGlobalStatus, show, t]);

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

  const current = draft;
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

  const keyFileChange = async (change: () => Promise<void>, done: string) => {
    setKeyFilesBusy(true);
    try {
      await change();
      setGlobalStatus(done, { level: "SUCCESS" });
    } catch (error) {
      const fallback = t("status.failedToUpdate");
      setGlobalStatus(
        error instanceof OpticalKeyFileUploadError
          ? ((error.reason && opticalReasonMessage(error.reason, t)) ??
              fallback)
          : opticalErrorMessage(error, t, fallback),
        { level: "ERROR" },
      );
    } finally {
      // The list shows what Scryer keeps, whichever way the change went.
      await loadKeyFiles().catch(() => undefined);
      setUploadProgress(null);
      setKeyFilesBusy(false);
    }
  };
  const addKeyFile = (file: File) =>
    keyFileChange(async () => {
      setUploadProgress(0);
      await uploadOpticalKeyFile({
        file,
        fallback: t("status.failedToUpdate"),
        onProgress: setUploadProgress,
      });
    }, t("optical.keyFiles.addedStatus"));
  const removeKeyFile = (id: string) =>
    keyFileChange(async () => {
      const { error } = await client
        .mutation(removeOpticalKeyFileMutation, { id })
        .toPromise();
      if (error) throw error;
    }, t("optical.keyFiles.removedStatus"));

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
          help={`${t("optical.settings.autoFallbackHelp")} ${t("optical.reader.makemkvNetwork")}`}
          checked={draft.autoFallback}
          disabled={saving}
          onChange={(autoFallback) => patch({ autoFallback })}
          className="px-4 py-2.5"
        />
        <div className="border-t border-[var(--scry-border3)] px-4 py-2.5">
          <OpticalCopyModeChoice
            id="settings-optical-copy-mode"
            value={draft.copyMode}
            disabled={saving}
            help={t("optical.copy.settingHelp")}
            onChange={(copyMode) => patch({ copyMode })}
          />
        </div>
        <SwitchRow
          id="settings-optical-eject-after-read"
          label={t("optical.settings.ejectAfterRead")}
          help={t("optical.settings.ejectAfterReadHelp")}
          checked={draft.ejectAfterRead}
          disabled={saving}
          onChange={(ejectAfterRead) => patch({ ejectAfterRead })}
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
      <OpticalKeyFilesSection
        files={keyFiles}
        busy={keyFilesBusy}
        uploadProgress={uploadProgress}
        canManage={canManageSystem}
        onAdd={(file) => void addKeyFile(file)}
        onRemove={(file) => void removeKeyFile(file.id)}
      />
      <OpticalMakemkvKeySection
        keySet={makemkvKeySet}
        entryRequest={keyEntryRequest}
        onRequestEntry={requestKeyEntry}
        onChanged={setMakemkvKeySet}
      />
      <OpticalWorkersSection
        canManage={canManageSystem}
        onEnterMakemkvKey={requestKeyEntry}
      />
    </div>
  );
}
