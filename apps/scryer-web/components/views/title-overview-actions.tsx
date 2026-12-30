import * as React from "react";
import {
  ClipboardList,
  Disc3,
  Edit,
  Eye,
  EyeOff,
  HardDrive,
  RefreshCw,
  Search,
  Trash2,
  Zap,
} from "lucide-react";

import { QualityProfileSearchMenu } from "@/components/common/quality-profile-search-menu";
import { Button } from "@/components/ui/button";
import {
  TitleWorkspaceActionButton,
  TitleWorkspaceActionGrid,
} from "@/components/views/media-content/title-workspace-primitives";
import { useTranslate } from "@/lib/context/translate-context";
import type { TitleQualityProfile } from "@/lib/types/title-quality-profiles";

export const TITLE_OVERVIEW_CONTROL_PANEL_ID = "title-overview-control-panel";
export const TITLE_OVERVIEW_SEARCH_MONITORED_ID =
  "title-overview-search-monitored";
export const TITLE_OVERVIEW_SETTINGS_PANEL_ID = "title-overview-settings-panel";

export type TitleOverviewInteractiveSearchAction = {
  open: boolean;
  loading: boolean;
  disabled?: boolean;
  /** The region the parent renders while the search is open. */
  panelId: string;
  onToggle: () => void;
};

/**
 * The action bar at the top of a title overview, shared by the movie and the
 * series/anime overviews so both offer the same actions in the same order with
 * the same ids. Render it with `key={title.id}` so the settings panel closes
 * when the overview moves to another title.
 */
export function TitleOverviewActions({
  monitored,
  monitoredUpdating,
  onToggleMonitoring,
  searchButtonId = TITLE_OVERVIEW_SEARCH_MONITORED_ID,
  searchLoading,
  onSearch,
  qualityProfiles,
  searchNotice,
  interactiveSearch,
  refreshLoading,
  onRefresh,
  onHistory,
  onManageFiles,
  settingsPanel,
  openSettingsRequest = null,
  deleteLoading,
  onDelete,
  discImport,
  busy = false,
}: {
  monitored: boolean;
  monitoredUpdating: boolean;
  onToggleMonitoring?: () => void;
  searchButtonId?: string;
  searchLoading: boolean;
  /** `undefined` searches for the main quality profile. */
  onSearch: (qualityProfileKey: string | undefined) => void;
  /** The title's quality profiles; more than one lets Search pick which. */
  qualityProfiles?: readonly TitleQualityProfile[] | null;
  /** Shown below the actions, e.g. when searching needs a download client. */
  searchNotice?: React.ReactNode;
  interactiveSearch?: TitleOverviewInteractiveSearchAction;
  refreshLoading: boolean;
  onRefresh: () => void;
  onHistory: () => void;
  /** Opens the Files page narrowed to this title. */
  onManageFiles?: () => void;
  settingsPanel?: React.ReactNode;
  /**
   * Opens the settings panel each time it changes to a new number, for
   * controls elsewhere on the overview that lead into it.
   */
  openSettingsRequest?: number | null;
  deleteLoading: boolean;
  onDelete?: () => void;
  /** Import from an optical disc; offered only while it can be used. */
  discImport?: { onClick: () => void } | null;
  /** Another action on this title is running; hold the rest until it ends. */
  busy?: boolean;
}) {
  const t = useTranslate();
  const [settingsOpen, setSettingsOpen] = React.useState(false);
  React.useEffect(() => {
    if (openSettingsRequest !== null) {
      setSettingsOpen(true);
    }
  }, [openSettingsRequest]);
  const interactiveOpen = interactiveSearch?.open === true;

  return (
    <>
      <TitleWorkspaceActionGrid
        id={TITLE_OVERVIEW_CONTROL_PANEL_ID}
        columns={
          (6 +
            (interactiveSearch ? 1 : 0) +
            (onManageFiles ? 1 : 0) +
            (discImport ? 1 : 0)) as 6 | 7 | 8 | 9
        }
      >
        <TitleWorkspaceActionButton
          id="title-overview-toggle-monitoring"
          icon={monitored ? EyeOff : Eye}
          label={
            monitored ? t("title.unmonitorAction") : t("title.monitorAction")
          }
          pressed={monitored}
          loading={monitoredUpdating}
          disabled={busy || !onToggleMonitoring}
          onClick={() => onToggleMonitoring?.()}
        />
        <QualityProfileSearchMenu
          id={searchButtonId}
          qualityProfiles={qualityProfiles}
          onSearch={onSearch}
        >
          {(trigger) => (
            <TitleWorkspaceActionButton
              id={searchButtonId}
              icon={Zap}
              label={t("label.search")}
              loading={searchLoading}
              disabled={busy}
              expanded={trigger.expanded}
              controlsId={trigger.controlsId}
              onClick={trigger.onClick}
            />
          )}
        </QualityProfileSearchMenu>
        {interactiveSearch ? (
          <TitleWorkspaceActionButton
            id="title-overview-interactive-search"
            icon={Search}
            label={t("label.interactive")}
            active={interactiveOpen}
            loading={interactiveOpen && interactiveSearch.loading}
            disabled={interactiveSearch.disabled}
            expanded={interactiveOpen}
            controlsId={interactiveSearch.panelId}
            onClick={interactiveSearch.onToggle}
          />
        ) : null}
        <TitleWorkspaceActionButton
          id="title-overview-refresh-and-scan"
          icon={RefreshCw}
          label={t("label.refresh")}
          loading={refreshLoading}
          disabled={busy}
          onClick={onRefresh}
        />
        <TitleWorkspaceActionButton
          id="title-overview-history"
          icon={ClipboardList}
          label={t("activity.history")}
          disabled={busy}
          onClick={onHistory}
        />
        {onManageFiles ? (
          <TitleWorkspaceActionButton
            id="title-overview-manage-files"
            icon={HardDrive}
            label={t("libraryFiles.manage")}
            onClick={onManageFiles}
          />
        ) : null}
        {discImport ? (
          <TitleWorkspaceActionButton
            id="title-overview-disc-import"
            icon={Disc3}
            label={t("optical.discImport.action")}
            disabled={busy}
            onClick={discImport.onClick}
          />
        ) : null}
        <TitleWorkspaceActionButton
          id="title-overview-edit-settings"
          icon={Edit}
          label={t("label.edit")}
          active={settingsOpen}
          disabled={busy || !settingsPanel}
          expanded={settingsOpen}
          controlsId={TITLE_OVERVIEW_SETTINGS_PANEL_ID}
          onClick={() => setSettingsOpen((current) => !current)}
        />
        <TitleWorkspaceActionButton
          id="title-overview-delete"
          icon={Trash2}
          label={t("label.delete")}
          destructive
          loading={deleteLoading}
          disabled={busy || !onDelete}
          onClick={() => onDelete?.()}
        />
      </TitleWorkspaceActionGrid>

      {searchNotice && !interactiveOpen ? (
        <div id="title-overview-search-notice" className="mb-3">
          {searchNotice}
        </div>
      ) : null}

      {settingsOpen && settingsPanel ? (
        <div
          id={TITLE_OVERVIEW_SETTINGS_PANEL_ID}
          role="region"
          aria-label={t("label.edit")}
          className="mb-3 overflow-hidden rounded-[12px] border border-[var(--scry-border)] bg-[var(--scry-card2)]"
        >
          {settingsPanel}
        </div>
      ) : null}
    </>
  );
}

/**
 * "Import from disc" on its own, for a viewer who may resolve imports in the
 * title's library but not manage the title, so sees no action bar.
 */
export function TitleDiscImportAction({ onClick }: { onClick: () => void }) {
  const t = useTranslate();
  return (
    <div className="mb-3 flex justify-end">
      <Button
        id="title-overview-disc-import"
        type="button"
        variant="outline"
        size="sm"
        onClick={onClick}
      >
        <Disc3 aria-hidden="true" />
        {t("optical.discImport.action")}
      </Button>
    </div>
  );
}
