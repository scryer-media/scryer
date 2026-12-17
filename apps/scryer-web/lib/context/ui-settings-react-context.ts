import * as React from "react";
import type { OperationResult } from "urql";
import type { SetMyUiSettingsInput, UiSettings } from "@/lib/types/settings";

export type AppearanceChange = Partial<
  Pick<UiSettings, "palette" | "style" | "theme" | "highlightColor">
>;

export type UiSettingsContextValue = {
  appearanceSettings: UiSettings;
  appearanceSaving: boolean;
  changeAppearance: (
    change: AppearanceChange,
  ) => Promise<"saved" | "failed" | "cancelled">;
  uiSettings: UiSettings;
  uiSettingsLoading: boolean;
  uiSettingsLoaded: boolean;
  uiSettingsLoadError: string | null;
  setUiSettings: (settings: UiSettings) => void;
  refreshUiSettings: () => Promise<void>;
  saveUiSettings: (
    build: (latest: UiSettings) => SetMyUiSettingsInput,
  ) => Promise<UiSettingsSaveResult>;
};

export type UiSettingsSaveResult = OperationResult<
  { setMyUiSettings?: UiSettings },
  { input: SetMyUiSettingsInput }
>;

// Kept apart from UiSettingsProvider, which depends on the translations. A live
// reload of those in development re-creates the provider's module, and a
// context created there would split the page between two of them.
export const UiSettingsContext =
  React.createContext<UiSettingsContextValue | null>(null);
