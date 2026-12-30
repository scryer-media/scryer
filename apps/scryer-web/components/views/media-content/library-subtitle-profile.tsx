import { Link } from "react-router";
import { useQuery } from "urql";

import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";
import { librarySubtitleProfileQuery } from "@/lib/graphql/queries";
import { useSessionUser } from "@/lib/hooks/use-auth";
import type { LibrarySubtitleLanguageProfile } from "@/lib/types/settings";
import { APP_PERMISSIONS, hasAppPermission } from "@/lib/utils/permissions";

type LibrarySubtitleProfileResult = {
  subtitleSettings: { enabled: boolean };
  subtitleLanguageProfiles: {
    items: Array<{ name: string }>;
    libraryProfiles: Array<
      Pick<LibrarySubtitleLanguageProfile, "libraryId" | "profileName">
    >;
  };
};

/**
 * The subtitle profile a library uses, with a link to the page that assigns
 * it. Nothing is shown while subtitles are off, or to someone who cannot open
 * that page.
 */
export function LibrarySubtitleProfile({ libraryId }: { libraryId: string }) {
  const t = useTranslate();
  const user = useSessionUser();
  const canManageCatalogSettings =
    user !== null &&
    hasAppPermission(user, APP_PERMISSIONS.manageCatalogSettings);
  const [{ data }] = useQuery<LibrarySubtitleProfileResult>({
    query: librarySubtitleProfileQuery,
    pause: !canManageCatalogSettings,
    requestPolicy: "cache-and-network",
  });
  if (!canManageCatalogSettings || !data?.subtitleSettings.enabled) {
    return null;
  }
  const { items, libraryProfiles } = data.subtitleLanguageProfiles;
  const name =
    libraryProfiles.find((entry) => entry.libraryId === libraryId)
      ?.profileName ?? items[0]?.name;
  if (!name) {
    return null;
  }
  return (
    <div id="library-subtitle-profile" className="space-y-2">
      <Label asChild>
        <p>{t("subtitle.titleProfileHeading")}</p>
      </Label>
      <p className="flex min-h-9 flex-wrap items-center gap-x-3 gap-y-1 text-sm text-[var(--scry-ink2)]">
        <span className="min-w-0 break-words">{name}</span>
        <Link
          id="library-subtitle-profile-link"
          to="/automation/subtitles"
          className="text-[var(--scry-accent-text)] underline-offset-4 hover:underline"
        >
          {t("settings.subtitles")}
        </Link>
      </p>
    </div>
  );
}
