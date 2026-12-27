import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalTitleNotOffered } from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalRefusalMessage } from "@/lib/utils/optical-error-message";
import { discTitleName } from "@/lib/utils/optical-pieces";
import { formatDiscDuration } from "@/lib/utils/disc-review";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import { dvdNavigationWarningKey } from "@/lib/utils/probe-warning";

/**
 * The titles as long as an episode that Scryer leaves out of the disc's
 * list, each with why.
 */
export function OpticalTitlesWithheld({
  id,
  titles,
}: {
  id: string;
  titles: readonly OpticalTitleNotOffered[];
}) {
  const t = useTranslate();
  if (titles.length === 0) return null;
  const headingId = selectorId(id, "heading");
  return (
    <section
      id={id}
      aria-labelledby={headingId}
      className={cn(PANEL_INSET_CLASS, "space-y-1 p-3 text-xs")}
    >
      <h3 id={headingId} className="font-medium text-[var(--scry-ink2)]">
        {t("optical.withheld.title")}
      </h3>
      <ul
        aria-labelledby={headingId}
        tabIndex={0}
        className="max-h-60 space-y-1 overflow-y-auto"
      >
        {titles.map((title, index) => {
          const duration = formatDiscDuration(title.durationSeconds);
          const causes = title.navigation.flatMap((warning) => {
            const key = dvdNavigationWarningKey(warning);
            return key ? [t(key)] : [];
          });
          return (
            <li key={title.discTitleId} id={selectorId(id, "title", index)}>
              <span className="text-[var(--scry-ink2)]">
                {discTitleName(title.discTitleId, t)}
                {duration ? ` · ${duration}` : null}
              </span>
              <span className="block text-muted-foreground">
                {causes.length > 0
                  ? causes.join(" ")
                  : opticalRefusalMessage(title.reason, t)}
              </span>
            </li>
          );
        })}
      </ul>
      <p className="text-muted-foreground">{t("optical.withheld.help")}</p>
    </section>
  );
}
