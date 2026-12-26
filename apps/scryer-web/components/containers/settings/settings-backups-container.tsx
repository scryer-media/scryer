import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import { Panel } from "@/components/common/panel";
import * as React from "react";
import {
  Eye,
  EyeOff,
  FolderOpen,
  Plus,
  Trash2,
  FileDown,
  Undo2,
} from "lucide-react";
import {
  type BlockerFunction,
  useBeforeUnload,
  useBlocker,
} from "react-router";
import { isFolderBrowserHistoryStep } from "@/lib/utils/folder-browser-history";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { InfoHelp } from "@/components/common/info-help";
import { FolderBrowserDialog } from "@/components/setup/folder-browser-dialog";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Table,
  TableBody,
  TableCell,
  TableCheckboxCell,
  TableCheckboxHead,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { TimePicker } from "@/components/ui/time-picker";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import {
  joinMenuGroups,
  selectMenuEntry,
} from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  createBackupMutation,
  deleteBackupMutation,
  prepareBackupDownloadMutation,
  updateAutoBackupSettingsMutation,
  updateBackupSettingsMutation,
} from "@/lib/graphql/mutations";
import {
  autoBackupSettingsQuery,
  backupSettingsQuery,
  backupsQuery,
} from "@/lib/graphql/queries";
import { scryerFetch } from "@/lib/graphql/urql-client";
import { useSettingsSubscription } from "@/lib/hooks/use-settings-subscription";
import { buildAppUrl } from "@/lib/runtime-config";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  readResponseErrorMessage,
  saveDownloadResponse,
} from "@/lib/utils/save-download-response";
import type {
  AutoBackupSettings,
  BackupSettings,
  UiDateTimeFormat,
} from "@/lib/types/settings";
import { LoadingMark } from "@/components/common/loading-mark";
import { PANEL_BODY_CLASS, PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

type BackupRowCount = {
  table: string;
  rowCount: string;
};

type BackupTrigger = "manual" | "auto";

type BackupInfoRecord = {
  filename: string;
  sizeBytes: number;
  createdAt: string;
  formatVersion: string;
  sourceEngine: string;
  sourceMigrationKey: string | null;
  trigger: BackupTrigger;
  encrypted: boolean;
  rowCounts: BackupRowCount[];
  status: "creating" | "ready" | "invalid" | "failed";
  errorMessage: string | null;
};

type BackupsQueryResult = {
  backups?: BackupInfoRecord[];
};

type CreateBackupMutationResult = {
  createBackup?: BackupInfoRecord;
};

type DeleteBackupMutationResult = {
  deleteBackup?: {
    filename: string;
    deleted: boolean;
  };
};

type PrepareBackupDownloadMutationResult = {
  prepareBackupDownload?: {
    downloadUrl: string;
    downloadAuthorizationToken: string;
    expiresAt: string;
  };
};

type AutoBackupSettingsQueryResult = {
  autoBackupSettings?: AutoBackupSettings;
};

type BackupSettingsQueryResult = {
  backupSettings?: BackupSettings;
};

type UpdateAutoBackupSettingsMutationResult = {
  updateAutoBackupSettings?: AutoBackupSettings;
};

type UpdateBackupSettingsMutationResult = {
  updateBackupSettings?: BackupSettings;
};

const DEFAULT_AUTO_BACKUP_SETTINGS: AutoBackupSettings = {
  enabled: false,
  dailyTimeLocal: "03:00",
  autoBackupKeyPresent: false,
  autoBackupDisabledMissingKeyNotice: false,
  nextRunAt: null,
};
const DEFAULT_BACKUP_SETTINGS: BackupSettings = {
  customBackupPath: null,
  defaultBackupPath: "",
  effectiveBackupPath: "",
};
const AUTO_BACKUP_KEY_MIN_LENGTH = 8;
type AutoBackupDraft = {
  enabled: boolean;
  dailyTimeLocal: string;
  key: string;
  clearKey: boolean;
};
const BACKUPS_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";

function mutationErrorMessage(
  error: unknown,
  fallback: string,
  translate?: Parameters<typeof userFacingGraphQlErrorMessage>[2],
): string {
  return userFacingGraphQlErrorMessage(error, fallback, translate);
}

function nonWhitespaceCharacterCount(value: string): number {
  return Array.from(value.trim()).filter((char) => !/\s/u.test(char)).length;
}

function sortBackups(backups: BackupInfoRecord[]): BackupInfoRecord[] {
  return [...backups].sort((left, right) => {
    const leftTime = Date.parse(left.createdAt);
    const rightTime = Date.parse(right.createdAt);
    if (
      Number.isFinite(leftTime) &&
      Number.isFinite(rightTime) &&
      leftTime !== rightTime
    ) {
      return rightTime - leftTime;
    }
    return right.filename.localeCompare(left.filename);
  });
}

function upsertBackup(
  backups: BackupInfoRecord[],
  nextBackup: BackupInfoRecord,
): BackupInfoRecord[] {
  return sortBackups([
    nextBackup,
    ...backups.filter((backup) => backup.filename !== nextBackup.filename),
  ]);
}

function normalizeBackupPathDraft(value: string): string | null {
  const trimmed = value.trim();
  return trimmed.length > 0 ? trimmed : null;
}

function autoBackupSettingsEqual(
  left: AutoBackupSettings,
  right: AutoBackupSettings,
): boolean {
  return (
    left.enabled === right.enabled &&
    left.dailyTimeLocal === right.dailyTimeLocal &&
    left.autoBackupKeyPresent === right.autoBackupKeyPresent &&
    left.autoBackupDisabledMissingKeyNotice ===
      right.autoBackupDisabledMissingKeyNotice &&
    (left.nextRunAt ?? null) === (right.nextRunAt ?? null)
  );
}

function formatBytes(sizeBytes: number): string {
  const value = sizeBytes;
  if (!Number.isFinite(value) || value < 0) {
    return String(sizeBytes);
  }

  return formatByteCount(value, {
    fractionDigits: (scaled) => (scaled >= 100 ? 0 : scaled >= 10 ? 1 : 2),
    maxUnit: "TiB",
  });
}

function formatDateTime(
  value: string,
  dateTimeFormat: UiDateTimeFormat,
): string {
  const timestamp = Date.parse(value);
  if (!Number.isFinite(timestamp)) {
    return value;
  }
  return formatUiDateTime(value, dateTimeFormat, { fallback: value });
}

function statusTone(status: BackupInfoRecord["status"]): string {
  switch (status) {
    case "creating":
      return "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]";
    case "invalid":
    case "failed":
      return "border-destructive/40 bg-destructive/10 text-destructive";
    case "ready":
    default:
      return "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]";
  }
}

function BackupStatusBadge({
  id,
  status,
  label,
}: {
  id?: string;
  status: BackupInfoRecord["status"];
  label: string;
}) {
  return (
    <span
      id={id}
      className={`inline-flex items-center gap-2 rounded-full border px-2.5 py-1 text-xs font-medium ${statusTone(status)}`}
    >
      {status === "creating" ? <LoadingMark className="h-3.5 w-3.5" /> : null}
      {label}
    </span>
  );
}

const backupFilename = (backup: BackupInfoRecord) => backup.filename;

export function SettingsBackupsContainer() {
  const client = useClient();
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const setGlobalStatus = useGlobalStatus();

  const [backups, setBackups] = React.useState<BackupInfoRecord[]>([]);
  const [loading, setLoading] = React.useState(true);
  const [savedAutoBackupSettings, setSavedAutoBackupSettings] =
    React.useState<AutoBackupSettings>(DEFAULT_AUTO_BACKUP_SETTINGS);
  const [autoBackupSettings, setAutoBackupSettings] =
    React.useState<AutoBackupSettings>(DEFAULT_AUTO_BACKUP_SETTINGS);
  const [autoBackupLoading, setAutoBackupLoading] = React.useState(true);
  const [autoBackupSaving, setAutoBackupSaving] = React.useState(false);
  const [savedBackupSettings, setSavedBackupSettings] =
    React.useState<BackupSettings>(DEFAULT_BACKUP_SETTINGS);
  const [backupPathDraft, setBackupPathDraft] = React.useState("");
  const [backupSettingsLoading, setBackupSettingsLoading] =
    React.useState(true);
  const [backupSettingsSaving, setBackupSettingsSaving] = React.useState(false);
  const [folderBrowserOpen, setFolderBrowserOpen] = React.useState(false);
  const [autoBackupKey, setAutoBackupKey] = React.useState("");
  const [showAutoBackupKey, setShowAutoBackupKey] = React.useState(false);
  // The key's problem shows only once the field is left with a key that
  // fails it, and hides again while the key is being edited.
  const [autoBackupKeyErrorShown, setAutoBackupKeyErrorShown] =
    React.useState(false);
  const [clearAutoBackupKeyConfirmOpen, setClearAutoBackupKeyConfirmOpen] =
    React.useState(false);
  const [resetBackupPathConfirmOpen, setResetBackupPathConfirmOpen] =
    React.useState(false);
  const [createDialogOpen, setCreateDialogOpen] = React.useState(false);
  const [password, setPassword] = React.useState("");
  const [confirmPassword, setConfirmPassword] = React.useState("");
  const [creatingRequest, setCreatingRequest] = React.useState(false);
  const [selectedBackupFilenames, setSelectedBackupFilenames] = React.useState<
    Set<string>
  >(() => new Set());
  const [pendingDeleteFilenames, setPendingDeleteFilenames] = React.useState<
    string[]
  >([]);
  const [deletingFilenames, setDeletingFilenames] = React.useState<Set<string>>(
    () => new Set(),
  );
  const [downloadingFilename, setDownloadingFilename] = React.useState<
    string | null
  >(null);
  const hasCreatingManualBackup = backups.some(
    (backup) => backup.status === "creating" && backup.trigger === "manual",
  );
  const passwordRequired = password.trim().length === 0;
  const confirmPasswordRequired = confirmPassword.length === 0;
  const passwordMismatch =
    confirmPassword.length > 0 && password !== confirmPassword;
  // Each automatic backup control saves its own change: the switch and the
  // clear-key box at once, the time when its picker closes and the key when
  // its field loses focus. A draft that cannot be saved yet, such as backups
  // switched on without a key, stays unsaved with its reason shown.
  const autoBackupDraftError = (draft: AutoBackupDraft): string | null => {
    const replacementKeyPresent = draft.key.trim().length > 0;
    const willHaveKey =
      !draft.clearKey &&
      (replacementKeyPresent || savedAutoBackupSettings.autoBackupKeyPresent);
    if (draft.enabled && !willHaveKey) {
      return t("settings.autoBackupsKeyRequired", {
        count: AUTO_BACKUP_KEY_MIN_LENGTH,
      });
    }
    if (
      replacementKeyPresent &&
      nonWhitespaceCharacterCount(draft.key) < AUTO_BACKUP_KEY_MIN_LENGTH
    ) {
      return t("settings.autoBackupsKeyTooShort", {
        count: AUTO_BACKUP_KEY_MIN_LENGTH,
      });
    }
    return null;
  };
  const currentAutoBackupDraft: AutoBackupDraft = {
    enabled: autoBackupSettings.enabled,
    dailyTimeLocal: autoBackupSettings.dailyTimeLocal,
    key: autoBackupKey,
    clearKey: false,
  };
  const autoBackupKeyValidationMessage = autoBackupDraftError(
    currentAutoBackupDraft,
  );
  const normalizedBackupPathDraft = normalizeBackupPathDraft(backupPathDraft);
  const savedCustomBackupPath = savedBackupSettings.customBackupPath ?? null;
  const backupPathDirty = normalizedBackupPathDraft !== savedCustomBackupPath;
  const canSaveBackupSettings = backupPathDirty && !backupSettingsSaving;
  const canCreateBackup =
    !creatingRequest &&
    !hasCreatingManualBackup &&
    !passwordRequired &&
    !confirmPasswordRequired &&
    !passwordMismatch;
  const pageLoading = loading || autoBackupLoading || backupSettingsLoading;
  const selectableBackups = backups.filter(
    (backup) =>
      backup.status !== "creating" && !deletingFilenames.has(backup.filename),
  );
  const selectedBackups = selectableBackups.filter((backup) =>
    selectedBackupFilenames.has(backup.filename),
  );
  const selectAllState =
    selectedBackups.length === 0
      ? false
      : selectedBackups.length === selectableBackups.length
        ? true
        : "indeterminate";
  // Backups switched on but held back because no key is saved yet.
  const autoBackupWaitingForKey =
    autoBackupSettings.enabled &&
    !savedAutoBackupSettings.enabled &&
    !savedAutoBackupSettings.autoBackupKeyPresent;
  const autoBackupNextRunLabel =
    autoBackupSettings.enabled && autoBackupSettings.nextRunAt
      ? formatDateTime(autoBackupSettings.nextRunAt, dateTimeFormat)
      : autoBackupWaitingForKey
        ? t("settings.autoBackupsNextRunNeedsKey")
        : t("label.disabled");
  const autoBackupKeyPlaceholder = autoBackupSettings.autoBackupKeyPresent
    ? t("settings.autoBackupsKeyAlreadySetHint")
    : t("settings.autoBackupsSetKey");
  // The button beside the key saves a typed key, or clears the saved one
  // when nothing is typed. The server keeps a key while backups are on.
  const autoBackupKeyTyped = autoBackupKey.trim().length > 0;
  const autoBackupKeyAction: "save" | "clear" =
    !autoBackupKeyTyped && autoBackupSettings.autoBackupKeyPresent
      ? "clear"
      : "save";
  const autoBackupTriggerLabel = (trigger: BackupTrigger) =>
    trigger === "auto"
      ? t("settings.backupsAutomatic")
      : t("settings.backupsManual");
  const autoBackupDirty =
    !autoBackupSettingsEqual(autoBackupSettings, savedAutoBackupSettings) ||
    autoBackupKey.length > 0;
  const shouldBlockNavigation =
    (autoBackupDirty || backupPathDirty) &&
    !autoBackupSaving &&
    !backupSettingsSaving;
  // Moving between an open folder browser's history entries stays on this
  // page and keeps the edits, so it is never held.
  const autoBackupNavigationBlocker = useBlocker(
    React.useCallback<BlockerFunction>(
      ({ currentLocation, nextLocation }) =>
        shouldBlockNavigation &&
        !isFolderBrowserHistoryStep(currentLocation, nextLocation),
      [shouldBlockNavigation],
    ),
  );

  useBeforeUnload(
    React.useCallback(
      (event: BeforeUnloadEvent) => {
        if (!shouldBlockNavigation) {
          return;
        }
        event.preventDefault();
        event.returnValue = "";
      },
      [shouldBlockNavigation],
    ),
  );

  const fetchBackups = React.useCallback(async () => {
    try {
      const { data, error } = await client
        .query<BackupsQueryResult>(
          backupsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      setBackups(sortBackups(data?.backups ?? []));
    } catch (error) {
      setGlobalStatus(
        mutationErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  const fetchAutoBackupSettings = React.useCallback(async () => {
    try {
      const { data, error } = await client
        .query<AutoBackupSettingsQueryResult>(
          autoBackupSettingsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      const nextSettings =
        data?.autoBackupSettings ?? DEFAULT_AUTO_BACKUP_SETTINGS;
      setSavedAutoBackupSettings(nextSettings);
      setAutoBackupSettings(nextSettings);
    } catch (error) {
      setGlobalStatus(
        mutationErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    } finally {
      setAutoBackupLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  const fetchBackupSettings = React.useCallback(async () => {
    try {
      const { data, error } = await client
        .query<BackupSettingsQueryResult>(
          backupSettingsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      const nextSettings = data?.backupSettings ?? DEFAULT_BACKUP_SETTINGS;
      setSavedBackupSettings(nextSettings);
      setBackupPathDraft(nextSettings.customBackupPath ?? "");
    } catch (error) {
      setGlobalStatus(
        mutationErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    } finally {
      setBackupSettingsLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  React.useEffect(() => {
    void fetchBackups();
  }, [fetchBackups]);

  React.useEffect(() => {
    void fetchAutoBackupSettings();
  }, [fetchAutoBackupSettings]);

  React.useEffect(() => {
    void fetchBackupSettings();
  }, [fetchBackupSettings]);

  useSettingsSubscription(
    React.useCallback(
      (keys: string[]) => {
        if (keys.includes("backup")) {
          void fetchBackups();
        }
        if (keys.includes("backup.path")) {
          void fetchBackupSettings();
          void fetchBackups();
        }
      },
      [fetchBackupSettings, fetchBackups],
    ),
  );

  React.useEffect(() => {
    if (!backups.some((backup) => backup.status === "creating")) {
      return;
    }

    const intervalId = window.setInterval(() => {
      void fetchBackups();
    }, 2000);

    return () => window.clearInterval(intervalId);
  }, [backups, fetchBackups]);

  const handleConfirmLeaveUnsavedBackup = React.useCallback(() => {
    if (autoBackupNavigationBlocker.state !== "blocked") {
      return;
    }
    autoBackupNavigationBlocker.proceed();
  }, [autoBackupNavigationBlocker]);

  const handleCancelLeaveUnsavedBackup = React.useCallback(() => {
    if (autoBackupNavigationBlocker.state !== "blocked") {
      return;
    }
    autoBackupNavigationBlocker.reset();
  }, [autoBackupNavigationBlocker]);

  const handleCreateBackup = React.useCallback(async () => {
    if (!canCreateBackup) {
      return;
    }

    setCreatingRequest(true);
    try {
      const nextPassword = password;
      const { data, error } = await client
        .mutation<CreateBackupMutationResult>(createBackupMutation, {
          input: { password: nextPassword },
        })
        .toPromise();
      if (error || !data?.createBackup) {
        throw error ?? new Error(t("status.failedToUpdate"));
      }

      setBackups((current) => upsertBackup(current, data.createBackup!));
      setPassword("");
      setConfirmPassword("");
      setCreateDialogOpen(false);
      setGlobalStatus(t("settings.backupsQueued"));
    } catch (error) {
      setGlobalStatus(
        mutationErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setCreatingRequest(false);
    }
  }, [canCreateBackup, client, password, setGlobalStatus, t]);

  const toggleBackupSelection = React.useCallback(
    (filenames: string[], shouldSelect: boolean) => {
      setSelectedBackupFilenames((current) => {
        const next = new Set(current);
        for (const filename of filenames) {
          if (shouldSelect) {
            next.add(filename);
          } else {
            next.delete(filename);
          }
        }
        return next;
      });
    },
    [],
  );

  const handleDeleteBackups = React.useCallback(async () => {
    if (pendingDeleteFilenames.length === 0) {
      return;
    }

    const filenames = pendingDeleteFilenames;
    const deletedFilenames = new Set<string>();
    const failedFilenames = new Set<string>();
    let firstFailureMessage: string | null = null;
    setDeletingFilenames(new Set(filenames));
    try {
      for (const filename of filenames) {
        try {
          const { data, error } = await client
            .mutation<DeleteBackupMutationResult>(deleteBackupMutation, {
              input: { filename },
            })
            .toPromise();
          if (error || data?.deleteBackup?.deleted !== true) {
            throw error ?? new Error(t("status.failedToDelete"));
          }
          deletedFilenames.add(filename);
        } catch (error) {
          failedFilenames.add(filename);
          firstFailureMessage ??= mutationErrorMessage(
            error,
            t("status.failedToDelete"),
            t,
          );
        }
      }

      if (deletedFilenames.size > 0) {
        setBackups((current) =>
          current.filter((backup) => !deletedFilenames.has(backup.filename)),
        );
        setSelectedBackupFilenames((current) => {
          const next = new Set(current);
          for (const filename of deletedFilenames) {
            next.delete(filename);
          }
          return next;
        });
      }

      if (failedFilenames.size > 0) {
        setGlobalStatus(
          firstFailureMessage ??
            t("settings.backupsDeleteFailedCount", {
              count: failedFilenames.size,
            }),
          { level: "ERROR" },
        );
      } else {
        setGlobalStatus(
          t("settings.backupsDeletedCount", { count: deletedFilenames.size }),
          { level: "SUCCESS" },
        );
      }
    } finally {
      setDeletingFilenames(new Set());
      setPendingDeleteFilenames([]);
    }
  }, [client, pendingDeleteFilenames, setGlobalStatus, t]);

  const handleDownloadBackup = React.useCallback(
    async (backup: BackupInfoRecord) => {
      setDownloadingFilename(backup.filename);
      try {
        const { data, error } = await client
          .mutation<PrepareBackupDownloadMutationResult>(
            prepareBackupDownloadMutation,
            {
              input: { filename: backup.filename },
            },
          )
          .toPromise();
        const downloadUrl = data?.prepareBackupDownload?.downloadUrl;
        const downloadAuthorizationToken =
          data?.prepareBackupDownload?.downloadAuthorizationToken;
        if (error || !downloadUrl || !downloadAuthorizationToken) {
          throw error ?? new Error(t("status.failedToLoad"));
        }

        const response = await scryerFetch(buildAppUrl(downloadUrl), {
          headers: {
            Authorization: `Bearer ${downloadAuthorizationToken}`,
          },
        });
        if (!response.ok) {
          throw new Error(
            await readResponseErrorMessage(response, t("status.failedToLoad")),
          );
        }

        await saveDownloadResponse(response, backup.filename);
      } catch (error) {
        setGlobalStatus(
          mutationErrorMessage(error, t("status.failedToLoad"), t),
          { level: "ERROR" },
        );
      } finally {
        setDownloadingFilename(null);
      }
    },
    [client, setGlobalStatus, t],
  );

  const saveAutoBackupDraft = async (
    draft: AutoBackupDraft,
    successMessage?: string,
  ) => {
    const replacementKeyPresent = draft.key.trim().length > 0;
    const unchanged =
      draft.enabled === savedAutoBackupSettings.enabled &&
      draft.dailyTimeLocal === savedAutoBackupSettings.dailyTimeLocal &&
      !replacementKeyPresent &&
      !draft.clearKey;
    if (autoBackupSaving || unchanged || autoBackupDraftError(draft)) {
      return;
    }

    setAutoBackupSaving(true);
    try {
      const { data, error } = await client
        .mutation<UpdateAutoBackupSettingsMutationResult>(
          updateAutoBackupSettingsMutation,
          {
            input: {
              enabled: draft.enabled,
              dailyTimeLocal: draft.dailyTimeLocal,
              setAutoBackupKey:
                !draft.clearKey && replacementKeyPresent ? draft.key : null,
              clearAutoBackupKey: draft.clearKey,
            },
          },
        )
        .toPromise();
      if (error || !data?.updateAutoBackupSettings) {
        throw error ?? new Error(t("status.failedToUpdate"));
      }

      setSavedAutoBackupSettings(data.updateAutoBackupSettings);
      setAutoBackupSettings(data.updateAutoBackupSettings);
      setAutoBackupKey("");
      setShowAutoBackupKey(false);
      setGlobalStatus(successMessage ?? t("settings.autoBackupsSaved"), {
        level: "SUCCESS",
      });
    } catch (error) {
      setGlobalStatus(
        mutationErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setAutoBackupSaving(false);
    }
  };

  // Backups cannot run without a key, so clearing it also switches them off.
  const clearAutoBackupKeyConfirmed = async () => {
    await saveAutoBackupDraft(
      { ...currentAutoBackupDraft, enabled: false, key: "", clearKey: true },
      autoBackupSettings.enabled
        ? t("settings.autoBackupsKeyClearedBackupsOff")
        : t("settings.autoBackupsKeyCleared"),
    );
    setClearAutoBackupKeyConfirmOpen(false);
  };

  const saveAutoBackupKey = () => {
    setAutoBackupKeyErrorShown(autoBackupKeyValidationMessage !== null);
    void saveAutoBackupDraft(currentAutoBackupDraft);
  };

  const saveBackupPath = React.useCallback(
    async (pathDraft: string) => {
      setBackupSettingsSaving(true);
      try {
        const customBackupPath = normalizeBackupPathDraft(pathDraft);
        const { data, error } = await client
          .mutation<UpdateBackupSettingsMutationResult>(
            updateBackupSettingsMutation,
            {
              input: { customBackupPath },
            },
          )
          .toPromise();
        if (error || !data?.updateBackupSettings) {
          throw error ?? new Error(t("status.failedToUpdate"));
        }

        setSavedBackupSettings(data.updateBackupSettings);
        setBackupPathDraft(data.updateBackupSettings.customBackupPath ?? "");
        await fetchBackups();
        setGlobalStatus(t("settings.backupLocationSaved"), {
          level: "SUCCESS",
        });
      } catch (error) {
        setGlobalStatus(
          mutationErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setBackupSettingsSaving(false);
      }
    },
    [client, fetchBackups, setGlobalStatus, t],
  );

  const handleSaveBackupSettings = () => saveBackupPath(backupPathDraft);

  // Nothing saved to undo: the draft just empties. Otherwise confirm, then
  // save the default straight away.
  const handleResetBackupPath = () => {
    if (!savedCustomBackupPath) {
      setBackupPathDraft("");
      return;
    }
    setResetBackupPathConfirmOpen(true);
  };

  const resetBackupPathConfirmed = async () => {
    await saveBackupPath("");
    setResetBackupPathConfirmOpen(false);
  };

  const askDeleteSelected = () =>
    setPendingDeleteFilenames(selectedBackups.map((backup) => backup.filename));

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: backups,
    recordId: backupFilename,
    contents: (backup) => {
      const name = backup.filename;
      const isDeleting = deletingFilenames.has(name);
      const disabled = backup.status === "creating" || isDeleting;
      const selected = selectedBackups.includes(backup);
      const select = selectMenuEntry(t, selected, disabled, () =>
        toggleBackupSelection([name], !selected),
      );
      if (selected) {
        return {
          name,
          heading: t("settings.recycleBinSelectedCount", {
            count: selectedBackups.length,
          }),
          entries: [
            select,
            { kind: "separator" },
            {
              kind: "action",
              id: "delete-selected",
              label: t("settings.backupsDeleteSelected"),
              icon: Trash2,
              tone: "danger",
              onSelect: () => askDeleteSelected(),
            },
          ],
        };
      }
      if (selectedBackups.length > 0) return { name, entries: [select] };
      const download: ItemMenuEntry[] =
        backup.status === "ready"
          ? [
              {
                kind: "action",
                id: "download",
                label: t("settings.backupsDownload"),
                icon: FileDown,
                disabled: downloadingFilename === name || isDeleting,
                onSelect: () => void handleDownloadBackup(backup),
              },
            ]
          : [];
      return {
        name,
        entries: joinMenuGroups([
          download,
          [select],
          [
            {
              kind: "action",
              id: "delete",
              label: t("settings.backupsDelete"),
              icon: Trash2,
              tone: "danger",
              disabled: disabled,
              onSelect: () => setPendingDeleteFilenames([name]),
            },
          ],
        ]),
      };
    },
  });

  if (pageLoading) {
    return (
      <div
        className={`flex items-center gap-2 text-sm ${BACKUPS_MUTED_TEXT_CLASS}`}
      >
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  return (
    <>
      <div className="space-y-4 text-sm">
        <Panel
          id="auto-backups-panel"
          title={t("settings.autoBackupsTitle")}
          actions={
            <SettingsToggleSwitch
              id="auto-backups-enabled"
              checked={autoBackupSettings.enabled}
              disabled={autoBackupSaving}
              size="lg"
              ariaLabel={
                autoBackupSettings.enabled
                  ? t("label.enabled")
                  : t("label.disabled")
              }
              onChange={(nextValue) => {
                setAutoBackupSettings((current) => ({
                  ...current,
                  enabled: nextValue,
                }));
                void saveAutoBackupDraft({
                  ...currentAutoBackupDraft,
                  enabled: nextValue,
                });
              }}
            />
          }
          bodyClassName="space-y-4"
        >
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 md:items-stretch xl:grid-cols-3">
            <div className={`flex h-full flex-col p-4 ${PANEL_INSET_CLASS}`}>
              <Label
                htmlFor="auto-backups-time"
                className="text-sm font-medium text-[var(--scry-ink2)]"
              >
                {t("settings.autoBackupsTime")}
              </Label>
              <div className="mt-3">
                <TimePicker
                  id="auto-backups-time"
                  value={autoBackupSettings.dailyTimeLocal}
                  disabled={autoBackupSaving}
                  hourLabel={t("settings.autoBackupsHour")}
                  minuteLabel={t("settings.autoBackupsMinute")}
                  onChange={(nextValue) =>
                    setAutoBackupSettings((current) => ({
                      ...current,
                      dailyTimeLocal: nextValue,
                    }))
                  }
                  onClose={() =>
                    void saveAutoBackupDraft(currentAutoBackupDraft)
                  }
                />
              </div>
            </div>

            <div
              className={`flex h-full flex-col gap-3 p-4 ${PANEL_INSET_CLASS}`}
            >
              <div className="flex items-center gap-2">
                <span className="text-sm font-medium text-[var(--scry-ink2)]">
                  {t("settings.autoBackupsKeyLabel")}
                </span>
                <InfoHelp
                  text={t("settings.autoBackupsKeyHelp", {
                    count: AUTO_BACKUP_KEY_MIN_LENGTH,
                  })}
                  ariaLabel={t("settings.autoBackupsKeyHelpLabel")}
                />
              </div>
              <div className="space-y-2">
                <div className="flex items-center gap-2">
                  <div className="relative min-w-0 flex-1">
                    <Input
                      type={showAutoBackupKey ? "text" : "password"}
                      ignorePasswordManagers
                      value={autoBackupKey}
                      placeholder={autoBackupKeyPlaceholder}
                      className="pr-11"
                      disabled={autoBackupSaving}
                      onChange={(event) => {
                        setAutoBackupKey(event.target.value);
                        setAutoBackupKeyErrorShown(false);
                      }}
                      onBlur={() => {
                        setAutoBackupKeyErrorShown(
                          autoBackupKeyTyped &&
                            autoBackupKeyValidationMessage !== null,
                        );
                      }}
                      onKeyDown={(event) => {
                        if (event.key === "Enter" && autoBackupKeyTyped) {
                          event.preventDefault();
                          saveAutoBackupKey();
                        }
                      }}
                    />
                    <button
                      type="button"
                      className="absolute inset-y-0 right-0 flex w-10 items-center justify-center text-muted-foreground transition hover:text-foreground disabled:cursor-not-allowed disabled:opacity-50"
                      aria-label={
                        showAutoBackupKey
                          ? t("settings.autoBackupsHideKey")
                          : t("settings.autoBackupsShowKey")
                      }
                      disabled={autoBackupSaving}
                      onClick={() =>
                        setShowAutoBackupKey((current) => !current)
                      }
                    >
                      {showAutoBackupKey ? (
                        <EyeOff className="h-4 w-4" />
                      ) : (
                        <Eye className="h-4 w-4" />
                      )}
                    </button>
                  </div>
                  {autoBackupKeyAction === "clear" ? (
                    <Button
                      id="auto-backups-clear-key"
                      type="button"
                      variant="destructive"
                      disabled={autoBackupSaving}
                      onClick={() => setClearAutoBackupKeyConfirmOpen(true)}
                    >
                      {t("label.clear")}
                    </Button>
                  ) : (
                    <Button
                      id="auto-backups-save-key"
                      type="button"
                      variant="primary"
                      disabled={autoBackupSaving || !autoBackupKeyTyped}
                      onClick={saveAutoBackupKey}
                    >
                      {autoBackupSaving ? (
                        <LoadingMark className="h-4 w-4" />
                      ) : null}
                      {t("label.save")}
                    </Button>
                  )}
                </div>
                {autoBackupKeyErrorShown && autoBackupKeyValidationMessage ? (
                  <p className="text-xs text-destructive">
                    {autoBackupKeyValidationMessage}
                  </p>
                ) : null}
              </div>
            </div>

            <div className={`flex h-full flex-col p-4 ${PANEL_INSET_CLASS}`}>
              <p className="text-sm font-medium text-[var(--scry-ink2)]">
                {t("settings.autoBackupsNextRun")}
              </p>
              <p className="mt-3 text-base font-medium text-[var(--scry-ink2)]">
                {autoBackupNextRunLabel}
              </p>
            </div>
          </div>
        </Panel>

        <Panel
          title={t("settings.backupLocationTitle")}
          bodyClassName="space-y-2"
        >
          <Label
            htmlFor="backup-location-path"
            className="text-[var(--scry-ink2)]"
          >
            {t("settings.backupLocationCustomPath")}
          </Label>
          <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
            <Input
              id="backup-location-path"
              value={backupPathDraft}
              placeholder={savedBackupSettings.defaultBackupPath}
              disabled={backupSettingsSaving}
              onChange={(event) => setBackupPathDraft(event.target.value)}
              className="min-w-0 flex-1 font-[family-name:var(--font-code)]"
            />
            <div className="flex shrink-0 flex-wrap gap-2">
              <Button
                id="backup-location-browse"
                type="button"
                variant="outline"
                disabled={backupSettingsSaving}
                onClick={() => setFolderBrowserOpen(true)}
              >
                <FolderOpen className="h-4 w-4" />
                {t("settings.backupLocationBrowse")}
              </Button>
              {backupPathDraft.trim().length > 0 || savedCustomBackupPath ? (
                <Button
                  type="button"
                  variant="outline"
                  onClick={handleResetBackupPath}
                  disabled={backupSettingsSaving}
                >
                  <Undo2 className="h-4 w-4" />
                  {t("settings.backupLocationReset")}
                </Button>
              ) : null}
              <Button
                id="backup-location-save"
                type="button"
                variant="primary"
                onClick={() => void handleSaveBackupSettings()}
                disabled={!canSaveBackupSettings}
              >
                {backupSettingsSaving ? (
                  <LoadingMark className="h-4 w-4" />
                ) : null}
                {t("label.save")}
              </Button>
            </div>
          </div>
          <p className={`break-all text-xs ${BACKUPS_MUTED_TEXT_CLASS}`}>
            {t("settings.backupLocationEffectivePath")}{" "}
            <span
              id="backup-location-effective-path"
              className="font-[family-name:var(--font-code)] text-[var(--scry-ink2)]"
            >
              {savedBackupSettings.effectiveBackupPath ||
                savedBackupSettings.defaultBackupPath}
            </span>
          </p>
        </Panel>

        <Panel
          title={t("settings.backupsSavedTitle")}
          actions={
            <>
              {selectedBackups.length > 0 ? (
                <Button
                  id={selectorId("settings-backups-delete-selected")}
                  type="button"
                  variant="outline"
                  className="text-[var(--scry-danger-text-soft)] hover:text-[var(--scry-danger-text)]"
                  onClick={askDeleteSelected}
                >
                  <Trash2 className="h-4 w-4" />
                  {t("settings.backupsDeleteSelected")}
                </Button>
              ) : null}
              <Button
                id={selectorId("settings-backups-create-open")}
                type="button"
                variant="primary"
                onClick={() => setCreateDialogOpen(true)}
                disabled={hasCreatingManualBackup}
              >
                <Plus className="h-4 w-4" />
                {t("settings.backupsCreate")}
              </Button>
            </>
          }
          flush
        >
          {backups.length === 0 ? (
            <div className={PANEL_BODY_CLASS}>
              <div
                className={`rounded-[12px] border border-dashed border-[var(--scry-border3)] px-4 py-8 text-center text-sm ${BACKUPS_MUTED_TEXT_CLASS}`}
              >
                {t("settings.backupsEmpty")}
              </div>
            </div>
          ) : (
            <div className="overflow-x-auto">
              <Table stacked {...menuGesture}>
                <TableHeader>
                  <TableRow className="border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]">
                    <TableCheckboxHead>
                      <Checkbox
                        id="settings-backups-select-all"
                        size="table"
                        checked={selectAllState}
                        disabled={selectableBackups.length === 0}
                        aria-label={t("settings.backupsSelectAll")}
                        onCheckedChange={(checked) =>
                          toggleBackupSelection(
                            selectableBackups.map((backup) => backup.filename),
                            checked === true,
                          )
                        }
                      />
                    </TableCheckboxHead>
                    <TableHead
                      className={`font-semibold ${BACKUPS_MUTED_TEXT_CLASS}`}
                    >
                      {t("uiText.bundle")}
                    </TableHead>
                    <TableHead
                      className={`font-semibold ${BACKUPS_MUTED_TEXT_CLASS}`}
                    >
                      {t("settings.externalAccountInviteCreatedAt")}
                    </TableHead>
                    <TableHead
                      className={`font-semibold ${BACKUPS_MUTED_TEXT_CLASS}`}
                    >
                      {t("label.status")}
                    </TableHead>
                    <TableHead
                      className={`font-semibold ${BACKUPS_MUTED_TEXT_CLASS}`}
                    >
                      {t("title.table.size")}
                    </TableHead>
                    <TableHead
                      className={`text-right font-semibold ${BACKUPS_MUTED_TEXT_CLASS}`}
                    >
                      {t("label.actions")}
                    </TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {backups.map((backup) => {
                    const isDeleting = deletingFilenames.has(backup.filename);
                    const isDownloading =
                      downloadingFilename === backup.filename;
                    const disableActions =
                      backup.status === "creating" || isDeleting;
                    const statusLabel =
                      backup.status === "creating"
                        ? t("settings.backupsCreating")
                        : backup.status === "invalid"
                          ? t("settings.backupsInvalid")
                          : backup.status === "failed"
                            ? t("settings.backupsFailed")
                            : t("settings.backupsReady");

                    return (
                      <TableRow
                        data-ui="settings-table-row"
                        key={backup.filename}
                        id={selectorId(
                          "settings-backup-row",
                          "created-at",
                          backup.createdAt,
                        )}
                        {...recordMenuItem(backup.filename)}
                        className={`${RECORD_MENU_CLASS} border-[var(--scry-border3)] hover:bg-[var(--scry-rowHover)]`}
                      >
                        <TableCheckboxCell>
                          <Checkbox
                            id={selectorId(
                              "settings-backup-select",
                              "created-at",
                              backup.createdAt,
                            )}
                            size="table"
                            checked={selectedBackupFilenames.has(
                              backup.filename,
                            )}
                            disabled={disableActions}
                            aria-label={t("settings.backupsSelect", {
                              name: backup.filename,
                            })}
                            onCheckedChange={(checked) =>
                              toggleBackupSelection(
                                [backup.filename],
                                checked === true,
                              )
                            }
                          />
                        </TableCheckboxCell>
                        <TableCell
                          data-label={t("uiText.bundle")}
                          className="align-top"
                        >
                          <div className="space-y-1">
                            <div
                              id={selectorId(
                                "settings-backup-filename",
                                "created-at",
                                backup.createdAt,
                              )}
                              className="font-medium text-[var(--scry-ink2)]"
                            >
                              {backup.filename}
                            </div>
                            <div
                              className={`flex flex-wrap items-center gap-2 text-xs ${BACKUPS_MUTED_TEXT_CLASS}`}
                            >
                              <span className="rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2 py-0.5">
                                {backup.encrypted
                                  ? t("settings.backupsEncrypted")
                                  : t("settings.backupsPlaintext")}
                              </span>
                              <span className="rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2 py-0.5">
                                {autoBackupTriggerLabel(backup.trigger)}
                              </span>
                              <span>{backup.formatVersion}</span>
                              <span>{backup.sourceEngine}</span>
                              {backup.sourceMigrationKey ? (
                                <span>{backup.sourceMigrationKey}</span>
                              ) : null}
                            </div>
                            {backup.errorMessage ? (
                              <p className="text-xs text-destructive">
                                {backup.errorMessage}
                              </p>
                            ) : null}
                          </div>
                        </TableCell>
                        <TableCell
                          data-label={t(
                            "settings.externalAccountInviteCreatedAt",
                          )}
                          className={`whitespace-nowrap ${BACKUPS_MUTED_TEXT_CLASS}`}
                        >
                          {formatDateTime(backup.createdAt, dateTimeFormat)}
                        </TableCell>
                        <TableCell data-label={t("label.status")}>
                          <BackupStatusBadge
                            id={selectorId(
                              "settings-backup-status",
                              backup.status,
                              "created-at",
                              backup.createdAt,
                            )}
                            status={backup.status}
                            label={statusLabel}
                          />
                        </TableCell>
                        <TableCell
                          data-label={t("title.table.size")}
                          className={`align-middle font-[family-name:var(--font-code)] text-xs ${BACKUPS_MUTED_TEXT_CLASS}`}
                        >
                          {formatBytes(backup.sizeBytes)}
                        </TableCell>
                        <TableCell>
                          <div className="flex items-center justify-end gap-1">
                            {backup.status === "ready" ? (
                              <IconButton
                                id={selectorId(
                                  "settings-backup-download",
                                  "created-at",
                                  backup.createdAt,
                                )}
                                label={t("settings.backupsDownload")}
                                tone="install"
                                disabled={isDownloading || isDeleting}
                                onClick={() =>
                                  void handleDownloadBackup(backup)
                                }
                              >
                                {isDownloading ? (
                                  <LoadingMark className="h-4 w-4" />
                                ) : (
                                  <FileDown className="h-4 w-4" />
                                )}
                              </IconButton>
                            ) : null}
                            <IconButton
                              id={selectorId(
                                "settings-backup-delete",
                                "created-at",
                                backup.createdAt,
                              )}
                              label={t("settings.backupsDelete")}
                              tone="delete"
                              disabled={disableActions}
                              onClick={() =>
                                setPendingDeleteFilenames([backup.filename])
                              }
                            >
                              {isDeleting ? (
                                <LoadingMark className="h-4 w-4" />
                              ) : (
                                <Trash2 className="h-4 w-4" />
                              )}
                            </IconButton>
                          </div>
                        </TableCell>
                      </TableRow>
                    );
                  })}
                </TableBody>
              </Table>
            </div>
          )}
        </Panel>
      </div>

      {itemMenu.element}

      <FolderBrowserDialog
        open={folderBrowserOpen}
        onOpenChange={setFolderBrowserOpen}
        selectionTypes={["folder"]}
        initialPath={
          backupPathDraft.trim() ||
          savedBackupSettings.effectiveBackupPath ||
          savedBackupSettings.defaultBackupPath ||
          "/"
        }
        title={t("settings.backupLocationPickerTitle")}
        onSelect={(path) => {
          setBackupPathDraft(path);
          setFolderBrowserOpen(false);
        }}
      />

      <Dialog
        open={createDialogOpen}
        onOpenChange={(open) => {
          setCreateDialogOpen(open);
          if (!open) {
            setPassword("");
            setConfirmPassword("");
          }
        }}
      >
        <DialogContent
          id={selectorId("settings-backups-create-dialog")}
          className="sm:max-w-md"
        >
          <DialogHeader>
            <DialogTitle>{t("settings.backupsCreateTitle")}</DialogTitle>
            <DialogDescription>
              {t("settings.backupsCreateDescription")}
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-3">
            <label className="block space-y-2 text-sm">
              <span className="font-medium">{t("settings.password")}</span>
              <Input
                id={selectorId("settings-backups-create-password")}
                type="password"
                ignorePasswordManagers
                value={password}
                onChange={(event) => {
                  const nextPassword = event.target.value;
                  setPassword(nextPassword);
                  if (nextPassword.length === 0) {
                    setConfirmPassword("");
                  }
                }}
                placeholder={t("settings.password")}
                disabled={creatingRequest}
                required
              />
            </label>
            <label className="block space-y-2 text-sm">
              <span className="font-medium">
                {t("settings.backupsConfirmPassword")}
              </span>
              <Input
                id={selectorId("settings-backups-create-confirm-password")}
                type="password"
                ignorePasswordManagers
                value={confirmPassword}
                onChange={(event) => setConfirmPassword(event.target.value)}
                placeholder={t("settings.backupsConfirmPassword")}
                disabled={creatingRequest}
                required
              />
              {passwordMismatch ? (
                <p className="text-xs text-destructive">
                  {t("settings.backupsPasswordMismatch")}
                </p>
              ) : null}
            </label>
          </div>
          <DialogFooter>
            <Button
              type="button"
              variant="secondary"
              onClick={() => setCreateDialogOpen(false)}
              disabled={creatingRequest}
            >
              {t("label.cancel")}
            </Button>
            <Button
              id={selectorId("settings-backups-create-submit")}
              type="button"
              onClick={() => void handleCreateBackup()}
              disabled={!canCreateBackup}
            >
              {creatingRequest ? <LoadingMark className="h-4 w-4" /> : null}
              {t("settings.backupsCreate")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        open={pendingDeleteFilenames.length > 0}
        title={t("settings.backupsDelete")}
        description={
          pendingDeleteFilenames.length === 1
            ? t("settings.backupsDeleteConfirm")
            : t("settings.backupsDeleteSelectedConfirm", {
                count: pendingDeleteFilenames.length,
              })
        }
        confirmLabel={t("settings.backupsDelete")}
        cancelLabel={t("label.cancel")}
        isBusy={deletingFilenames.size > 0}
        onConfirm={handleDeleteBackups}
        onCancel={() => {
          if (deletingFilenames.size > 0) {
            return;
          }
          setPendingDeleteFilenames([]);
        }}
      />
      <ConfirmDialog
        open={clearAutoBackupKeyConfirmOpen}
        title={t("settings.autoBackupsClearKeyTitle")}
        description={
          autoBackupSettings.enabled
            ? t("settings.autoBackupsClearKeyConfirmBackupsOff")
            : t("settings.autoBackupsClearKeyConfirm")
        }
        confirmLabel={t("label.clear")}
        cancelLabel={t("label.cancel")}
        isBusy={autoBackupSaving}
        onConfirm={() => void clearAutoBackupKeyConfirmed()}
        onCancel={() => {
          if (!autoBackupSaving) {
            setClearAutoBackupKeyConfirmOpen(false);
          }
        }}
      />
      <ConfirmDialog
        open={resetBackupPathConfirmOpen}
        title={t("settings.backupLocationResetTitle")}
        description={t("settings.backupLocationResetConfirm", {
          path: savedBackupSettings.defaultBackupPath,
        })}
        confirmLabel={t("settings.backupLocationReset")}
        cancelLabel={t("label.cancel")}
        confirmButtonVariant="primary"
        isBusy={backupSettingsSaving}
        onConfirm={() => void resetBackupPathConfirmed()}
        onCancel={() => {
          if (!backupSettingsSaving) {
            setResetBackupPathConfirmOpen(false);
          }
        }}
      />
      <ConfirmDialog
        open={autoBackupNavigationBlocker.state === "blocked"}
        title={t("settings.unsavedBackupChangesTitle")}
        description={t("settings.unsavedBackupChangesConfirm")}
        confirmLabel={t("label.discard")}
        cancelLabel={t("label.cancel")}
        onConfirm={handleConfirmLeaveUnsavedBackup}
        onCancel={handleCancelLeaveUnsavedBackup}
      />
    </>
  );
}
