import type { LocaleDictionary } from "./types.ts";
import { DEFAULT_LANGUAGE, interpolate } from "./types.ts";

import en from "./locales/en.ts";
export { DEFAULT_LANGUAGE } from "./types.ts";

export type LocaleCode =
  | "eng"
  | "spa"
  | "fra"
  | "deu"
  | "ita"
  | "por"
  | "kor"
  | "zho"
  | "zh-HK"
  | "zh-TW"
  | "jpn"
  | "rus"
  | "nld"
  | "ces"
  | "dan"
  | "ell"
  | "fin"
  | "hun"
  | "nor"
  | "pol"
  | "ron"
  | "srp"
  | "swe"
  | "tur"
  | "ukr";

export type LanguageOption = {
  code: LocaleCode;
  label: string;
};

type DeferredLocaleCode = Exclude<LocaleCode, "eng">;
type LocaleModule = { default: LocaleDictionary };
type LocaleLoader = () => Promise<LocaleModule>;

const LOCALE_ALIASES: Record<string, LocaleCode> = {
  en: "eng",
  es: "spa",
  fr: "fra",
  de: "deu",
  it: "ita",
  pt: "por",
  "pt-br": "por",
  ko: "kor",
  zh: "zho",
  "zh-cn": "zho",
  "zh-hans": "zho",
  "zh-hant": "zh-TW",
  "zh-hk": "zh-HK",
  "zh-tw": "zh-TW",
  "zh-hant-hk": "zh-HK",
  "zh-hant-tw": "zh-TW",
  ja: "jpn",

  ru: "rus",
  "ru-ru": "rus",
  nl: "nld",
  "nl-nl": "nld",
  "nl-be": "nld",
  cs: "ces",
  "cs-cz": "ces",
  da: "dan",
  "da-dk": "dan",
  el: "ell",
  "el-gr": "ell",
  fi: "fin",
  "fi-fi": "fin",
  hu: "hun",
  "hu-hu": "hun",
  nb: "nor",
  "nb-no": "nor",
  no: "nor",
  "no-no": "nor",
  pl: "pol",
  "pl-pl": "pol",
  ro: "ron",
  "ro-ro": "ron",
  "ro-md": "ron",
  sr: "srp",
  "sr-rs": "srp",
  "sr-cyrl": "srp",
  "sr-cyrl-rs": "srp",
  sv: "swe",
  "sv-se": "swe",
  "sv-fi": "swe",
  tr: "tur",
  "tr-tr": "tur",
  uk: "ukr",
  "uk-ua": "ukr",
};

const localeLoaders = new Map<DeferredLocaleCode, LocaleLoader>([
  ["spa", () => import("./locales/es.ts")],
  ["fra", () => import("./locales/fr.ts")],
  ["deu", () => import("./locales/de.ts")],
  ["ita", () => import("./locales/it.ts")],
  ["por", () => import("./locales/pt_BR.ts")],
  ["kor", () => import("./locales/ko.ts")],
  ["zho", () => import("./locales/zh_CN.ts")],
  ["zh-HK", () => import("./locales/zh_HK.ts")],
  ["zh-TW", () => import("./locales/zh_TW.ts")],
  ["jpn", () => import("./locales/ja.ts")],
  ["rus", () => import("./locales/ru.ts")],
  ["nld", () => import("./locales/nl.ts")],
  ["ces", () => import("./locales/cs.ts")],
  ["dan", () => import("./locales/da.ts")],
  ["ell", () => import("./locales/el.ts")],
  ["fin", () => import("./locales/fi.ts")],
  ["hun", () => import("./locales/hu.ts")],
  ["nor", () => import("./locales/nb.ts")],
  ["pol", () => import("./locales/pl.ts")],
  ["ron", () => import("./locales/ro.ts")],
  ["srp", () => import("./locales/sr.ts")],
  ["swe", () => import("./locales/sv.ts")],
  ["tur", () => import("./locales/tr.ts")],
  ["ukr", () => import("./locales/uk.ts")],
]);

const locales = new Map<LocaleCode, LocaleDictionary>([["eng", en]]);
const localeLoads = new Map<LocaleCode, Promise<LocaleDictionary>>();

export const AVAILABLE_LANGUAGES: LanguageOption[] = [
  { code: "eng", label: "English" },
  { code: "fra", label: "Fran\u00e7ais" },
  { code: "deu", label: "Deutsch" },
  { code: "spa", label: "Español" },
  { code: "ita", label: "Italiano" },
  { code: "por", label: "Português (Brasil)" },
  { code: "kor", label: "한국어" },
  { code: "zho", label: "简体中文" },
  { code: "zh-HK", label: "繁體中文（香港）" },
  { code: "zh-TW", label: "繁體中文（台灣）" },
  { code: "jpn", label: "日本語" },
  { code: "rus", label: "Русский" },
  { code: "nld", label: "Nederlands" },
  { code: "ces", label: "Čeština" },
  { code: "dan", label: "Dansk" },
  { code: "ell", label: "Ελληνικά" },
  { code: "fin", label: "Suomi" },
  { code: "hun", label: "Magyar" },
  { code: "nor", label: "Norsk bokmål" },
  { code: "pol", label: "Polski" },
  { code: "ron", label: "Română" },
  { code: "srp", label: "Српски" },
  { code: "swe", label: "Svenska" },
  { code: "tur", label: "Türkçe" },
  { code: "ukr", label: "Українська" },
];

/**
 * The codes a metadata provider can be asked to hydrate in, mirroring
 * `normalize_metadata_language_code` on the backend. Scryer's interface is
 * translated into more languages than the metadata gateway serves, and the
 * backend rejects anything outside this set outright -- so a metadata-language
 * picker offered the interface list put an option in front of the operator
 * that could only ever fail to save.
 */
const METADATA_LANGUAGE_CODES = new Set([
  "eng",
  "spa",
  "fra",
  "deu",
  "ita",
  "por",
  "kor",
  "zho",
  "jpn",
  "nld",
  "ces",
  "rus",
  "dan",
  "ell",
  "fin",
  "hun",
  "nor",
  "pol",
  "ron",
  "srp",
  "swe",
  "tur",
  "ukr",
]);

/** {@link AVAILABLE_LANGUAGES}, less the ones metadata cannot be fetched in. */
export const METADATA_LANGUAGES: LanguageOption[] = AVAILABLE_LANGUAGES.filter(
  (language) => METADATA_LANGUAGE_CODES.has(language.code),
).map((language) =>
  language.code === "zho" ? { ...language, label: "中文" } : language,
);

export function metadataLanguageForUi(code: string): string {
  const locale = normalizeLocale(code);
  return locale === "zh-HK" || locale === "zh-TW" ? "zho" : locale;
}

export function getLanguageLabel(code: string): string {
  const normalized = normalizeLocale(code);
  return (
    AVAILABLE_LANGUAGES.find((language) => language.code === normalized)
      ?.label ?? normalized
  );
}

const FALLBACK: LocaleDictionary = en;
const pluralRulesByLocale = new Map<LocaleCode, Intl.PluralRules>();

function pluralRules(locale: LocaleCode): Intl.PluralRules {
  let rules = pluralRulesByLocale.get(locale);
  if (!rules) {
    try {
      rules = new Intl.PluralRules(locale);
    } catch {
      rules = new Intl.PluralRules("en");
    }
    pluralRulesByLocale.set(locale, rules);
  }
  return rules;
}

/**
 * The `key.<plural category>` form for a numeric `count`, when the
 * dictionary has one. Categories follow the locale's own plural rules.
 */
function pluralTemplate(
  dictionary: LocaleDictionary,
  locale: LocaleCode,
  key: string,
  count: unknown,
): string | undefined {
  if (typeof count !== "number" || !Number.isFinite(count)) {
    return undefined;
  }
  return dictionary[`${key}.${pluralRules(locale).select(count)}`];
}

export function getLocaleDictionary(
  code: string | null | undefined,
): LocaleDictionary {
  if (!code) {
    return FALLBACK;
  }
  const key = normalizeLocale(code);
  return locales.get(key) ?? FALLBACK;
}

export function isLocaleLoaded(code: string | null | undefined): boolean {
  if (!code) {
    return true;
  }
  return locales.has(normalizeLocale(code));
}

export function loadLocaleDictionary(
  code: string | null | undefined,
): Promise<LocaleDictionary> {
  const key = normalizeLocale(code);
  const loaded = locales.get(key);
  if (loaded) {
    return Promise.resolve(loaded);
  }

  const pending = localeLoads.get(key);
  if (pending) {
    return pending;
  }

  if (key === "eng") {
    return Promise.resolve(FALLBACK);
  }
  const loader = localeLoaders.get(key);
  if (!loader) {
    return Promise.reject(new Error(`No locale loader configured for ${key}.`));
  }
  const load = loader()
    .then(({ default: dictionary }) => {
      locales.set(key, dictionary);
      localeLoads.delete(key);
      return dictionary;
    })
    .catch((error: unknown) => {
      localeLoads.delete(key);
      throw error;
    });
  localeLoads.set(key, load);
  return load;
}

export function normalizeLocale(code?: string | null): LocaleCode {
  const normalized = code?.toLowerCase().trim().replaceAll("_", "-");
  if (!normalized) {
    return DEFAULT_LANGUAGE;
  }
  const exact = AVAILABLE_LANGUAGES.find(
    ({ code }) => code.toLowerCase() === normalized,
  );
  if (exact) return exact.code;
  const exactAlias = LOCALE_ALIASES[normalized];
  if (exactAlias) return exactAlias;
  const root = normalized.split("-")[0]!;
  if (AVAILABLE_LANGUAGES.some(({ code: localeCode }) => localeCode === root)) {
    return root as LocaleCode;
  }
  const alias = LOCALE_ALIASES[root];
  if (alias) {
    return alias;
  }
  return DEFAULT_LANGUAGE;
}

export function t(
  key: string,
  code: string,
  values?: Record<string, string | number | boolean | null | undefined>,
): string {
  const localeCode = normalizeLocale(code);
  const locale = getLocaleDictionary(localeCode);
  const count = values?.count;
  const template =
    pluralTemplate(locale, localeCode, key, count) ??
    locale[key] ??
    pluralTemplate(FALLBACK, DEFAULT_LANGUAGE, key, count) ??
    FALLBACK[key] ??
    key;
  return interpolate(template, values);
}
