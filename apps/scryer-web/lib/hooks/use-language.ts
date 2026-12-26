import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  AVAILABLE_LANGUAGES,
  DEFAULT_LANGUAGE,
  getLanguageLabel,
  isLocaleLoaded,
  loadLocaleDictionary,
  normalizeLocale,
  t as translate,
} from "@/lib/i18n";
import type { LocaleCode } from "@/lib/i18n";
import {
  recognizedLanguageCode,
  resolveUiLanguage,
} from "@/lib/i18n/ui-language";
import { URL_PARAM_LANGUAGE } from "@/lib/constants/settings";
import {
  isSignedOutLoginSurface,
  uiSettingsInputFromSettings,
  useUiSettings,
} from "@/lib/context/ui-settings-context";
import { parseLanguageFromParam } from "@/lib/utils/routing";
import { toast } from "@/components/ui/sonner";

export const UI_LANGUAGE_STORAGE_KEY = "scryer.ui.language";
/** A `?lang=` choice that keeps applying for the rest of the tab. */
const UI_LANGUAGE_URL_OVERRIDE_KEY = "scryer.ui.language.url";
/**
 * The last profile language this browser saw, so a new tab paints in it
 * before the profile has loaded. The profile stays authoritative.
 */
const UI_LANGUAGE_PROFILE_HINT_KEY = "scryer.ui.language.profile";
/**
 * The language last picked from the menu in this browser. It is kept even
 * when the pick could not reach a profile (signed out, or the profile not
 * loaded), and a signed-in profile without a language takes it over.
 */
const UI_LANGUAGE_CHOICE_KEY = "scryer.ui.language.choice";

/**
 * Whether the current profile load may still take over the picked language.
 * Every mounted useLanguage shares it, so one load saves the pick once.
 */
let profileChoiceCarryArmed = true;

/**
 * Counts profile language saves across every mounted useLanguage, so the
 * answer to an earlier save cannot put its language back over a later one.
 */
let profileLanguageSaveSequence = 0;

type StorageArea = "session" | "local";

function readStorageItem(area: StorageArea, key: string): string | null {
  try {
    const storage =
      area === "session" ? window.sessionStorage : window.localStorage;
    return storage.getItem(key);
  } catch {
    return null;
  }
}

function writeStorageItem(
  area: StorageArea,
  key: string,
  value: string | null,
) {
  try {
    const storage =
      area === "session" ? window.sessionStorage : window.localStorage;
    if (value === null) {
      storage.removeItem(key);
    } else {
      storage.setItem(key, value);
    }
  } catch {
    // Storage only speeds up the first paint; the profile remains authoritative.
  }
}

export function isLocaleSupported(code: string): code is LocaleCode {
  const normalized = normalizeLocale(code);
  return AVAILABLE_LANGUAGES.some((language) => language.code === normalized);
}

/**
 * The language to show without a `?lang=` on the URL. `profileLanguage` is the
 * loaded profile value (null when the profile has none or failed to load);
 * leave it undefined while the profile is loading to use the last value this
 * browser saw. The signed-out login page has no profile and keeps the choice
 * made in this browser, then the tab and browser languages.
 */
export function readStoredLanguageCode(
  profileLanguage?: string | null,
): LocaleCode {
  if (typeof window === "undefined") {
    return DEFAULT_LANGUAGE;
  }

  let profile: string | null;
  if (profileLanguage !== undefined) {
    profile = profileLanguage;
  } else if (isSignedOutLoginSurface()) {
    profile = null;
  } else {
    profile = readStorageItem("local", UI_LANGUAGE_PROFILE_HINT_KEY);
  }
  return resolveUiLanguage({
    query: null,
    urlOverride: readStorageItem("session", UI_LANGUAGE_URL_OVERRIDE_KEY),
    profile,
    choice: readStorageItem("local", UI_LANGUAGE_CHOICE_KEY),
    cached: readStorageItem("session", UI_LANGUAGE_STORAGE_KEY),
    browser: navigator.language,
  });
}

export function writeStoredLanguageCode(code: string) {
  if (typeof window === "undefined") {
    return;
  }

  writeStorageItem("session", UI_LANGUAGE_STORAGE_KEY, normalizeLocale(code));
}

type UseLanguageOptions = {
  onLanguageSet?: (code: LocaleCode, label: string) => void;
  /**
   * Shows a failure where the app's toasts are not mounted. Keep it stable
   * between renders. Without it the failure is a toast.
   */
  onError?: (message: string) => void;
};

function showErrorToast(message: string) {
  toast.error(message);
}

export function useLanguage(
  searchParams: URLSearchParams,
  options: UseLanguageOptions = {},
) {
  const onLanguageSet = options.onLanguageSet;
  const onError = options.onError ?? showErrorToast;
  const {
    uiSettings,
    uiSettingsLoaded,
    uiSettingsLoadError,
    setUiSettings,
    saveUiSettings,
  } = useUiSettings();
  // Undefined while the signed-in profile is loading. A failed load has no
  // profile language to wait for, so the last one this browser saw stops
  // standing in for it.
  const profileLanguage = uiSettingsLoaded
    ? uiSettings.language
    : uiSettingsLoadError !== null
      ? null
      : undefined;
  const [queryLanguage] = useState(() => searchParams.get(URL_PARAM_LANGUAGE));
  const initialLanguage = (() => {
    const fromQuery = parseLanguageFromParam(queryLanguage);
    if (fromQuery && isLocaleLoaded(fromQuery)) {
      return fromQuery;
    }

    const stored = readStoredLanguageCode(profileLanguage);
    return isLocaleSupported(stored) && isLocaleLoaded(stored)
      ? stored
      : DEFAULT_LANGUAGE;
  })();

  const languageMenuRef = useRef<HTMLDivElement>(null);
  const languageRequestRef = useRef(0);
  const [uiLanguage, setUiLanguage] = useState<LocaleCode>(initialLanguage);
  const [isLanguageMenuOpen, setIsLanguageMenuOpen] = useState(false);
  const t = useCallback(
    (
      key: string,
      values?: Record<string, string | number | boolean | null | undefined>,
    ) => translate(key, uiLanguage, values),
    [uiLanguage],
  );

  const selectedLanguage = useMemo(
    () =>
      AVAILABLE_LANGUAGES.find((language) => language.code === uiLanguage) ??
      AVAILABLE_LANGUAGES[0],
    [uiLanguage],
  );

  const saveProfileLanguage = useCallback(
    (code: LocaleCode, reportFailure: boolean) => {
      const saveSequence = ++profileLanguageSaveSequence;
      writeStorageItem("local", UI_LANGUAGE_PROFILE_HINT_KEY, code);
      setUiSettings({ ...uiSettings, language: code });
      // The other fields come from the settings as they stand when the save
      // runs, so a theme or density save still in flight is not undone.
      void saveUiSettings((latest) =>
        uiSettingsInputFromSettings(latest, code),
      ).then((result) => {
        if (saveSequence !== profileLanguageSaveSequence) {
          return;
        }
        if (result.error || !result.data?.setMyUiSettings) {
          if (reportFailure) {
            onError(translate("status.languageSaveFailed", code));
          }
          return;
        }
        setUiSettings(result.data.setMyUiSettings);
      });
    },
    [onError, saveUiSettings, setUiSettings, uiSettings],
  );

  // An explicit choice ends any `?lang=` override for the tab, is kept for
  // every tab in this browser and, once signed in, is saved on the profile so
  // every browser picks it up.
  const saveLanguageChoice = useCallback(
    (code: LocaleCode) => {
      writeStorageItem("session", UI_LANGUAGE_URL_OVERRIDE_KEY, null);
      writeStorageItem("local", UI_LANGUAGE_CHOICE_KEY, code);
      if (uiSettingsLoaded) {
        saveProfileLanguage(code, true);
      }
    },
    [saveProfileLanguage, uiSettingsLoaded],
  );
  // A pick is saved once its dictionary has loaded; by then the profile may
  // have loaded too, so the save must see the current profile, not the one
  // from the moment of the pick.
  const saveLanguageChoiceRef = useRef(saveLanguageChoice);
  useEffect(() => {
    saveLanguageChoiceRef.current = saveLanguageChoice;
  }, [saveLanguageChoice]);

  const requestLanguage = useCallback(
    (code: string, notify: boolean) => {
      const normalized = normalizeLocale(code);
      const requestId = ++languageRequestRef.current;
      setIsLanguageMenuOpen(false);

      void loadLocaleDictionary(normalized)
        .then(() => {
          if (requestId !== languageRequestRef.current) {
            return;
          }
          setUiLanguage(normalized);
          writeStoredLanguageCode(normalized);
          if (notify) {
            saveLanguageChoiceRef.current(normalized);
            onLanguageSet?.(normalized, getLanguageLabel(normalized));
          }
        })
        .catch(() => {
          if (requestId !== languageRequestRef.current) {
            return;
          }
          onError(
            `Failed to load ${getLanguageLabel(normalized)} translations.`,
          );
        });
    },
    [onError, onLanguageSet],
  );

  const setLanguagePreference = useCallback(
    (code: string) => requestLanguage(code, true),
    [requestLanguage],
  );

  const setLanguageFallback = useCallback(() => {
    if (typeof window === "undefined") {
      return;
    }

    const stored = readStoredLanguageCode(profileLanguage);
    if (stored === uiLanguage) {
      return;
    }
    requestLanguage(stored, false);
  }, [profileLanguage, requestLanguage, uiLanguage]);

  useEffect(() => {
    const onDocumentPointerDown = (event: PointerEvent) => {
      if (!languageMenuRef.current?.contains(event.target as Node)) {
        setIsLanguageMenuOpen(false);
      }
    };
    const onDocumentKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setIsLanguageMenuOpen(false);
      }
    };

    document.addEventListener("pointerdown", onDocumentPointerDown);
    document.addEventListener("keydown", onDocumentKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onDocumentPointerDown);
      document.removeEventListener("keydown", onDocumentKeyDown);
    };
  }, []);

  // A language on the loaded profile was picked on some device, so it also
  // replaces the pick kept in this browser; an older pick here must not come
  // back on the login page or after a failed load.
  useEffect(() => {
    if (uiSettingsLoaded) {
      const profileCode = recognizedLanguageCode(uiSettings.language);
      writeStorageItem("local", UI_LANGUAGE_PROFILE_HINT_KEY, profileCode);
      if (profileCode) {
        writeStorageItem("local", UI_LANGUAGE_CHOICE_KEY, profileCode);
      }
    }
  }, [uiSettings.language, uiSettingsLoaded]);

  // A loaded profile without a language takes over the language picked in
  // this browser, once per load. A language already on the profile, from any
  // device, is never replaced, and a failed save waits for the next load.
  useEffect(() => {
    if (!uiSettingsLoaded) {
      profileChoiceCarryArmed = true;
      return;
    }
    if (!profileChoiceCarryArmed) {
      return;
    }
    profileChoiceCarryArmed = false;
    if (uiSettings.language?.trim()) {
      return;
    }
    const choice = recognizedLanguageCode(
      readStorageItem("local", UI_LANGUAGE_CHOICE_KEY),
    );
    if (choice) {
      saveProfileLanguage(choice, false);
    }
  }, [saveProfileLanguage, uiSettings.language, uiSettingsLoaded]);

  useEffect(() => {
    const queryLang = parseLanguageFromParam(
      searchParams.get(URL_PARAM_LANGUAGE),
    );
    if (!queryLang) {
      setLanguageFallback();
    }
  }, [searchParams, setLanguageFallback]);

  useEffect(() => {
    const queryLang = parseLanguageFromParam(
      searchParams.get(URL_PARAM_LANGUAGE),
    );
    if (queryLang) {
      writeStorageItem("session", UI_LANGUAGE_URL_OVERRIDE_KEY, queryLang);
      if (queryLang !== uiLanguage) {
        requestLanguage(queryLang, false);
      } else {
        writeStoredLanguageCode(queryLang);
      }
      return;
    }

    if (uiLanguage === DEFAULT_LANGUAGE) {
      writeStoredLanguageCode(DEFAULT_LANGUAGE);
    }
  }, [requestLanguage, searchParams, uiLanguage]);

  useEffect(() => {
    writeStoredLanguageCode(uiLanguage);
    document.documentElement.lang = uiLanguage;
  }, [uiLanguage]);

  return {
    uiLanguage,
    isLanguageMenuOpen,
    setIsLanguageMenuOpen,
    languageMenuRef,
    setLanguagePreference,
    selectedLanguage,
    t,
    getLanguageLabel,
  };
}
