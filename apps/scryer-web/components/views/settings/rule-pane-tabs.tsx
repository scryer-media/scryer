import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { createPortal } from "react-dom";
import { usePageHeaderActionsTarget } from "@/components/common/page-header-actions-slot";
import { PageTabStrip } from "@/components/common/page-tab-strip";
import { UnderlineTabLink } from "@/components/common/underline-filter-button";
import { useTranslate } from "@/lib/context/translate-context";
import { selectorId } from "@/lib/utils/dom-ids";

export type RulePaneTab<Section extends string> = {
  section: Section;
  labelKey: string;
  icon: LucideIcon;
  to: string;
};

/// The tab strip across the top of a page whose panes are routes: the rules
/// pages, Overlays and Transcoding. Page actions, such as the starter rules and
/// input reference buttons, go in the page header, or at the strip's right end
/// on a page whose header has no room kept for them.
export function RulePaneTabs<Section extends string>({
  id,
  tabIdPrefix,
  ariaLabel,
  tabs,
  activeSection,
  actions,
}: {
  id: string;
  tabIdPrefix: string;
  ariaLabel: string;
  tabs: readonly RulePaneTab<Section>[];
  activeSection: Section;
  actions?: ReactNode;
}) {
  const t = useTranslate();
  const headerActionsTarget = usePageHeaderActionsTarget();
  return (
    <>
      {actions && headerActionsTarget
        ? createPortal(actions, headerActionsTarget)
        : null}
      <PageTabStrip
        id={id}
        ariaLabel={ariaLabel}
        actions={headerActionsTarget === null ? actions : undefined}
      >
        {tabs.map((item) => (
          <UnderlineTabLink
            key={item.section}
            id={selectorId(tabIdPrefix, item.section)}
            to={item.to}
            selected={activeSection === item.section}
            icon={<item.icon className="h-4 w-4" />}
            label={t(item.labelKey)}
          />
        ))}
      </PageTabStrip>
    </>
  );
}
