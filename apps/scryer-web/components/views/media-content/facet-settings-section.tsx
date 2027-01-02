import type { ReactNode } from "react";
import { PageHeader } from "@/components/common/page-header";
import { Link, useNavigate } from "react-router";
import {
  FileType,
  Library,
  Route,
  Settings2,
  SlidersHorizontal,
  type LucideIcon,
} from "lucide-react";
import type { ViewId } from "@/components/root/types";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { buildViewPath } from "@/lib/utils/routing";
import { PAGE_GUTTER_CLASS } from "@/lib/utils/panel-styles";

export type FacetSettingsSectionId =
  "library" | "general" | "quality" | "renaming" | "routing";

const SECTION_ORDER: FacetSettingsSectionId[] = [
  "library",
  "general",
  "quality",
  "renaming",
  "routing",
];

const SECTION_META: Record<
  FacetSettingsSectionId,
  { labelKey: string; icon: LucideIcon }
> = {
  library: { labelKey: "nav.library", icon: Library },
  general: { labelKey: "facetSettings.general", icon: Settings2 },
  quality: { labelKey: "facetSettings.quality", icon: SlidersHorizontal },
  renaming: { labelKey: "facetSettings.renaming", icon: FileType },
  routing: { labelKey: "facetSettings.routing", icon: Route },
};

/** DOM id of the library list slot. The per-library list is portaled into this
 * slot, which sits under the Library entry of the section sub-nav. */
export const LIBRARY_SECONDARY_NAV_SLOT_ID = "facet-library-secondary-nav";
/** DOM id of the header-actions slot. The per-library scan button is portaled here
 * so it sits on the same row as the page header. */
export const LIBRARY_HEADER_ACTIONS_SLOT_ID = "facet-library-header-actions";
/** DOM id of the pane footer slot. The per-library save bar is portaled here so it
 * pins to the bottom of the content pane instead of floating after short content. */
export const LIBRARY_FOOTER_SLOT_ID = "facet-library-footer";
/** DOM id of the right reference rail for settings pages with contextual help. */
export const FACET_REFERENCE_SLOT_ID = "facet-settings-reference";

type FacetSettingsSectionProps = {
  /** The active facet view (movies/series/anime), used to build sub-page links. */
  view: ViewId;
  /** The active facet settings sub-page. */
  section: FacetSettingsSectionId;
  /** The facet label shown in the breadcrumb and subnav header, e.g. "Movies". */
  facetLabel: string;
  /** Whether the user can manage full catalog config (all sub-pages). */
  canManageConfig: boolean;
  /** Whether the user can manage library settings (library sub-page only). */
  canManageLibrarySettings: boolean;
  /** The existing settings form/panel for this section. */
  children: ReactNode;
  /** Optional status node rendered at the right of the page header (e.g. a live scan pill). */
  headerStatus?: ReactNode;
  /** When true, render an empty library list slot (portal target) under the Library entry of the sub-nav. */
  showSecondaryNav?: boolean;
  /** Content column width. "full" suits the widest tables; "reference" keeps a form column plus side reference. */
  contentWidth?: "default" | "wide" | "full" | "reference";
  /** Optional trailing breadcrumb segment (e.g. the active library name). */
  trailingCrumb?: string;
};

/**
 * Wraps the existing facet settings forms in the same page framing as the
 * global Settings area (Settings > Quality Profiles): an optional left subnav
 * for switching sub-pages, a breadcrumb, an icon-tile page header, and a
 * centered, scrollable content column. The forms themselves are passed through
 * unchanged as `children`.
 */
export function FacetSettingsSection({
  view,
  section,
  facetLabel,
  canManageConfig,
  canManageLibrarySettings,
  children,
  headerStatus,
  showSecondaryNav = false,
  contentWidth = "default",
  trailingCrumb,
}: FacetSettingsSectionProps) {
  const t = useTranslate();
  const navigate = useNavigate();
  const meta = SECTION_META[section];
  const sectionLabel = t(meta.labelKey);
  const Icon = meta.icon;

  // Mirror the root sidebar's visibleMediaSettingsSubPages permission rule.
  const availableSections = canManageConfig
    ? SECTION_ORDER
    : canManageLibrarySettings
      ? SECTION_ORDER.filter((id) => id === "library")
      : [];
  const showSubnav = availableSections.length > 1;
  const librarySlot = showSecondaryNav ? (
    <div
      key="library-list"
      id={LIBRARY_SECONDARY_NAV_SLOT_ID}
      data-slot="facet-library-list"
      className="mt-3 @3xl/facet-shell:mt-0 @3xl/facet-shell:ml-[18px] @3xl/facet-shell:border-l @3xl/facet-shell:border-[var(--scry-border3)] @3xl/facet-shell:pl-2"
    />
  ) : null;
  const pageContent = (
    <div className="@container/facet-page min-w-0">
      <PageHeader
        trail={[
          facetLabel,
          t("nav.settings"),
          ...(trailingCrumb ? [sectionLabel] : []),
        ]}
        crumb={trailingCrumb || undefined}
        icon={Icon}
        title={sectionLabel}
        actions={
          headerStatus || showSecondaryNav ? (
            <>
              {headerStatus}
              {showSecondaryNav ? (
                <div
                  id={LIBRARY_HEADER_ACTIONS_SLOT_ID}
                  className="flex items-center gap-2.5"
                />
              ) : null}
            </>
          ) : undefined
        }
      />
      {children}
    </div>
  );

  // Both rails take room from the form, so they follow the width this page
  // actually has rather than the viewport: the root sidebar also takes a share.
  return (
    <div className="@container/facet-shell flex min-h-0 w-full flex-1 flex-col overflow-hidden bg-transparent">
      <div className="flex min-h-0 w-full flex-1 flex-col @3xl/facet-shell:flex-row">
        {showSubnav || showSecondaryNav ? (
          <aside
            data-slot="facet-settings-subnav"
            className="w-full shrink-0 border-b border-[var(--scry-border3)] bg-[var(--scry-surfF)] p-3 @3xl/facet-shell:h-full @3xl/facet-shell:w-[236px] @3xl/facet-shell:overflow-y-auto @3xl/facet-shell:border-b-0 @3xl/facet-shell:border-r @3xl/facet-shell:p-[22px_14px]"
          >
            <div className="flex items-center justify-between gap-3 px-2 text-[var(--scry-ink2)] @3xl/facet-shell:mb-4">
              <div className="flex min-w-0 items-center gap-2">
                <Settings2 className="h-[18px] w-[18px] shrink-0 text-[var(--scry-accent-text)]" />
                <span className="truncate text-[16px] font-bold">
                  {facetLabel}
                </span>
              </div>
              {showSubnav ? (
                <Select
                  value={section}
                  onValueChange={(id) =>
                    void navigate(
                      buildViewPath(
                        view,
                        undefined,
                        id as FacetSettingsSectionId,
                      ),
                    )
                  }
                >
                  <SelectTrigger
                    id={selectorId("facet-settings-section-select", view)}
                    size="compact"
                    chrome="toolbar"
                    aria-label={t("nav.settings")}
                    className="shrink-0 @3xl/facet-shell:hidden"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent position="popper" align="end">
                    {availableSections.map((id) => {
                      const ItemIcon = SECTION_META[id].icon;
                      return (
                        <SelectItem key={id} value={id}>
                          <ItemIcon />
                          {t(SECTION_META[id].labelKey)}
                        </SelectItem>
                      );
                    })}
                  </SelectContent>
                </Select>
              ) : null}
            </div>
            <nav className="flex flex-col gap-2">
              {(showSubnav ? availableSections : []).flatMap((id) => {
                const ItemIcon = SECTION_META[id].icon;
                const active = section === id;
                const link = (
                  <Link
                    key={id}
                    id={selectorId("root-sidebar-media", view, id)}
                    to={buildViewPath(view, undefined, id)}
                    className={cn(
                      "hidden h-9 w-full shrink-0 items-center @3xl/facet-shell:flex gap-2 rounded-[9px] px-3 text-[13px] font-medium text-[var(--scry-muted)] transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]",
                      active &&
                        "bg-[linear-gradient(90deg,rgba(var(--scry-accent-rgb),0.26),rgba(var(--scry-accent-rgb),0.08))] text-[var(--scry-ink2)] shadow-[inset_2px_0_0_var(--scry-accent-ring)]",
                    )}
                  >
                    <ItemIcon
                      className={cn(
                        "h-[17px] w-[17px] text-[var(--scry-muted2)]",
                        active && "text-[var(--scry-accent-text)]",
                      )}
                    />
                    <span className="whitespace-nowrap">
                      {t(SECTION_META[id].labelKey)}
                    </span>
                  </Link>
                );
                return id === "library" && librarySlot
                  ? [link, librarySlot]
                  : [link];
              })}
              {showSubnav ? null : librarySlot}
            </nav>
          </aside>
        ) : null}
        <div className="flex min-h-0 min-w-0 flex-1 flex-col">
          <div className="flex min-h-0 min-w-0 flex-1 flex-col bg-transparent">
            <div
              data-slot="facet-settings-scroll"
              className="min-h-0 flex-1 overflow-y-auto"
            >
              <div
                className={cn(
                  "mx-auto w-full",
                  PAGE_GUTTER_CLASS,
                  "md:pb-[60px]",
                  contentWidth === "reference"
                    ? "max-w-[1780px]"
                    : contentWidth === "full"
                      ? "max-w-[1780px]"
                      : contentWidth === "wide"
                        ? "max-w-[1280px]"
                        : "max-w-[920px]",
                )}
              >
                {contentWidth === "reference" ? (
                  <div className="grid grid-cols-1 gap-5 xl:grid-cols-[minmax(0,920px)_minmax(28rem,1fr)] 2xl:grid-cols-[minmax(0,920px)_minmax(42rem,1fr)] xl:items-start">
                    <div className="min-w-0">{pageContent}</div>
                    <aside
                      id={FACET_REFERENCE_SLOT_ID}
                      data-slot="facet-reference"
                      className="min-w-0 xl:sticky xl:top-[26px]"
                    />
                  </div>
                ) : (
                  pageContent
                )}
              </div>
            </div>
            {showSecondaryNav ? (
              <div id={LIBRARY_FOOTER_SLOT_ID} data-slot="facet-footer" />
            ) : null}
          </div>
        </div>
      </div>
    </div>
  );
}
