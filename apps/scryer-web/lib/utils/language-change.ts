import { metadataLanguageForUi } from "../i18n/index.ts";

/**
 * What picking an interface language in Settings → General does.
 *
 * - `none`: nothing changes.
 * - `ui-only`: only the interface switches; the instance already fetches
 *   metadata in that language.
 * - `rehydrate`: confirm, then switch the interface and re-fetch metadata in
 *   the new language.
 *
 * The interface language can come from the browser without the instance's
 * metadata language ever following it, so the comparison is against the
 * instance's metadata language, not the current interface language. While
 * that language is unknown, a change of interface language still asks to
 * rehydrate.
 */
export type LanguageSelectAction = "none" | "ui-only" | "rehydrate";

export function languageSelectAction(
  code: string,
  uiLanguage: string,
  instanceMetadataLanguage: string | null,
): LanguageSelectAction {
  const target = metadataLanguageForUi(code);
  if (instanceMetadataLanguage === null) {
    return code === uiLanguage ? "none" : "rehydrate";
  }
  if (target !== instanceMetadataLanguage) {
    return "rehydrate";
  }
  return code === uiLanguage ? "none" : "ui-only";
}
