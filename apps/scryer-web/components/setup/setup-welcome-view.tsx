import { Rocket, ArrowRightLeft, Upload, type LucideIcon } from "lucide-react";
import { cn } from "@/lib/utils";
import { PANEL_ICON_TILE_CLASS } from "@/lib/utils/panel-styles";

interface SetupWelcomeViewProps {
  t: (key: string) => string;
  onFreshSetup: () => void;
  onImportSetup: () => void;
  onRestoreSetup: () => void;
  onSkip: () => void;
  skipping: boolean;
  canRestoreSetup: boolean;
}

type WelcomeChoice = {
  id: string;
  icon: LucideIcon;
  title: string;
  description: string;
  onClick: () => void;
};

const HEADING_FONT =
  "'Space Grotesk Variable', 'Inter Variable', ui-sans-serif, system-ui, sans-serif";

export function SetupWelcomeView({
  t,
  onFreshSetup,
  onImportSetup,
  onRestoreSetup,
  onSkip,
  skipping,
  canRestoreSetup,
}: SetupWelcomeViewProps) {
  const choices: WelcomeChoice[] = [
    {
      id: "setup-welcome-fresh",
      icon: Rocket,
      title: t("setup.freshSetup"),
      description: t("setup.freshSetupDescription"),
      onClick: onFreshSetup,
    },
    {
      id: "setup-welcome-import",
      icon: ArrowRightLeft,
      title: t("setup.importSetup"),
      description: t("setup.importSetupDescription"),
      onClick: onImportSetup,
    },
    ...(canRestoreSetup
      ? [
          {
            id: "setup-welcome-restore",
            icon: Upload,
            title: t("setup.restoreSetup"),
            description: t("setup.restoreSetupDescription"),
            onClick: onRestoreSetup,
          } satisfies WelcomeChoice,
        ]
      : []),
  ];

  return (
    <div id="setup-welcome-view" className="flex flex-col items-center gap-8">
      <div className="text-center">
        <h1
          className="mb-3 text-3xl font-bold tracking-tight text-[var(--scry-ink2)]"
          style={{ fontFamily: HEADING_FONT }}
        >
          {t("setup.welcomeTitle")}
        </h1>
        <p className="text-[var(--scry-muted)]">
          {t("setup.welcomeDescription")}
        </p>
      </div>
      <div
        className={`grid w-full gap-4 ${
          canRestoreSetup
            ? "max-w-5xl xl:grid-cols-3"
            : "max-w-3xl md:grid-cols-2"
        }`}
      >
        {choices.map((choice) => {
          const Icon = choice.icon;
          return (
            <button
              key={choice.id}
              id={choice.id}
              type="button"
              onClick={choice.onClick}
              className="group flex flex-col items-center gap-3 rounded-[16px] border border-[var(--scry-border2)] bg-[var(--scry-surf)] p-6 text-center transition duration-200 [backdrop-filter:blur(12px)] hover:-translate-y-0.5 hover:border-[var(--scry-baccent)] hover:shadow-[0_18px_40px_rgba(2,6,23,0.18)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)]"
            >
              <span
                className={cn(
                  PANEL_ICON_TILE_CLASS,
                  "flex h-12 w-12 rounded-[14px] transition duration-200 group-hover:scale-105",
                )}
              >
                <Icon className="h-6 w-6" />
              </span>
              <span>
                <span className="block text-[15px] font-semibold text-[var(--scry-ink2)]">
                  {choice.title}
                </span>
                <span className="mt-1 block text-[13px] leading-relaxed text-[var(--scry-muted)]">
                  {choice.description}
                </span>
              </span>
            </button>
          );
        })}
      </div>
      <button
        id="setup-welcome-skip"
        type="button"
        onClick={onSkip}
        disabled={skipping}
        className="touch-target text-sm text-[var(--scry-muted)] underline-offset-4 transition hover:text-[var(--scry-ink2)] hover:underline disabled:opacity-60"
      >
        {skipping ? t("setup.skipping") : t("setup.skipSetup")}
      </button>
    </div>
  );
}
