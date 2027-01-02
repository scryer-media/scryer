import { useRequester } from "@/lib/context/requester-context";
import { useTranslate } from "@/lib/context/translate-context";

/**
 * The search panel's wording for the viewer. Someone who browses the catalog
 * is told about their library, actions and settings; someone who cannot is
 * not; a request-only user is told only how to find something and ask for it.
 */
export function useGlobalSearchCopy(canViewCatalog: boolean) {
  const t = useTranslate();
  const { requestOnly } = useRequester();
  if (requestOnly) {
    const prompt = t("search.requesterPrompt");
    const noMatches = t("search.requesterNoMatches");
    return {
      triggerPlaceholder: prompt,
      overlayPlaceholder: prompt,
      subtitle: t("search.requesterHint"),
      minimumQueryHint: t("search.requesterHint"),
      emptyHint: t("search.requesterHint"),
      noMatchesHint: noMatches,
      noSectionMatches: noMatches,
      footerTip: noMatches,
      /** Tips about library tabs and indexers mean nothing to a requester. */
      tips: null,
    };
  }
  const emptyHint = canViewCatalog
    ? t("search.emptyHint")
    : t("search.emptyHintNoLibrary");
  return {
    triggerPlaceholder: canViewCatalog
      ? t("search.globalPlaceholder")
      : t("search.globalPlaceholderNoLibrary"),
    overlayPlaceholder: canViewCatalog
      ? t("search.overlayPlaceholder")
      : t("search.overlayPlaceholderNoLibrary"),
    subtitle: canViewCatalog
      ? t("search.subtitle")
      : t("search.subtitleNoLibrary"),
    minimumQueryHint: canViewCatalog
      ? t("search.minimumQueryHint")
      : t("search.minimumQueryHintNoLibrary"),
    emptyHint,
    noMatchesHint: emptyHint,
    noSectionMatches: t("search.noMetadataMatches"),
    footerTip: t("search.footerTip"),
    tips: {
      titles: canViewCatalog
        ? t("search.tipTitles")
        : t("search.tipTitlesNoLibrary"),
      tabs: canViewCatalog ? t("search.tipTabs") : t("search.tipTabsNoLibrary"),
    },
  };
}
