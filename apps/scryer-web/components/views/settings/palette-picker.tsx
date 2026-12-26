import { Check } from "lucide-react";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import {
  getPalette,
  isGlassOnlyPalette,
  normalizePalette,
  paletteHoneycomb,
  paletteWave,
  normalizeStyle,
  PALETTES,
  STYLES,
} from "@/lib/palettes";
import type { UiStyle } from "@/lib/types/settings";
import { cn } from "@/lib/utils";

/**
 * `idPrefix` keeps element ids unique when the sidebar popover and the
 * profile settings page both mount a picker at once.
 */
export function PalettePicker({ idPrefix }: { idPrefix: string }) {
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const {
    appearanceSettings: uiSettings,
    uiSettingsLoaded,
    uiSettingsLoading,
    appearanceSaving,
    changeAppearance,
  } = useUiSettings();
  const disabled = !uiSettingsLoaded || uiSettingsLoading || appearanceSaving;
  const selectedPalette = normalizePalette(uiSettings.palette);
  const selectedStyle = normalizeStyle(uiSettings.style);
  const colors = getPalette(selectedPalette);
  const glass = selectedStyle === "GLASS";
  // Wave palettes are made for Glass; a saved one stays listed elsewhere so
  // it can be changed.
  const palettes = PALETTES.filter(
    (palette) =>
      glass || !isGlassOnlyPalette(palette) || palette.id === selectedPalette,
  );
  const select = async (change: Parameters<typeof changeAppearance>[0]) => {
    if ((await changeAppearance(change)) === "failed") {
      setGlobalStatus(t("palette.saveFailed"), { level: "ERROR" });
    }
  };
  return (
    <div
      id={idPrefix}
      className="@container space-y-4"
      aria-busy={appearanceSaving}
    >
      <section className="space-y-2">
        <h3 className="text-sm font-semibold">{t("palette.style")}</h3>
        <div
          role="group"
          aria-label={t("palette.style")}
          className="grid grid-cols-3 gap-2"
        >
          {STYLES.map((style) => (
            <button
              key={style.id}
              id={`${idPrefix}-style-${style.id.toLowerCase()}`}
              type="button"
              aria-pressed={selectedStyle === style.id}
              disabled={disabled}
              onClick={() => void select({ style: style.id })}
              className={cn(
                "rounded-lg border p-2 text-left text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-wait",
                selectedStyle === style.id
                  ? "border-primary bg-accent"
                  : "border-border hover:bg-muted",
              )}
            >
              <StylePreview style={style.id} colors={colors} />
              <span className="flex items-center justify-between gap-1 text-xs font-medium">
                {t(style.labelKey)}
                {selectedStyle === style.id && (
                  <Check className="size-3.5 shrink-0" aria-hidden="true" />
                )}
              </span>
            </button>
          ))}
        </div>
      </section>
      <section className="space-y-2">
        <h3 className="text-sm font-semibold">{t("palette.title")}</h3>
        <div
          role="group"
          aria-label={t("palette.title")}
          className="grid grid-cols-3 gap-2 @min-[32rem]:grid-cols-4"
        >
          {palettes.map((palette) => (
            <button
              key={palette.id}
              id={`${idPrefix}-option-${palette.id.toLowerCase()}`}
              type="button"
              aria-pressed={selectedPalette === palette.id}
              disabled={disabled}
              onClick={() => void select({ palette: palette.id })}
              className={cn(
                "rounded-lg border p-2 text-left text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-wait",
                selectedPalette === palette.id
                  ? "border-primary bg-accent"
                  : "border-border hover:bg-muted",
              )}
            >
              {glass && paletteHoneycomb(palette) ? (
                <HoneycombPreview colours={paletteHoneycomb(palette)!} />
              ) : glass && paletteWave(palette) ? (
                <WavePreview
                  bands={paletteWave(palette)!}
                  accent={palette.accent}
                />
              ) : (
                <span
                  aria-hidden="true"
                  className="mb-1.5 flex h-12 overflow-hidden rounded border border-black/10"
                  style={{ background: palette.background, color: palette.ink }}
                >
                  <span
                    className="flex w-1/4 flex-col gap-1 p-1"
                    style={{ background: palette.surface }}
                  >
                    <span
                      className="mt-1 h-1 rounded"
                      style={{ background: palette.accent }}
                    />
                    <span className="h-1 rounded bg-current opacity-30" />
                    <span className="h-1 rounded bg-current opacity-30" />
                  </span>
                  <span className="flex flex-1 flex-col gap-1 p-1.5">
                    <span className="h-1 w-2/3 rounded bg-current" />
                    <span
                      className="flex-1 rounded"
                      style={{ background: palette.surface }}
                    />
                    <span
                      className="h-2 w-1/2 rounded"
                      style={{ background: palette.accent }}
                    />
                  </span>
                </span>
              )}
              <span className="flex items-center justify-between gap-1 text-xs font-medium">
                {t(palette.labelKey)}
                {selectedPalette === palette.id && (
                  <Check className="size-3.5 shrink-0" aria-hidden="true" />
                )}
              </span>
            </button>
          ))}
        </div>
      </section>
      {colors.mode === null && (
        <div
          role="group"
          aria-label={t("profile.appearance")}
          className="flex flex-wrap gap-2"
        >
          {(
            [
              ["LIGHT", "theme.light"],
              ["DARK", "theme.dark"],
              ["SYSTEM", "theme.system"],
            ] as const
          ).map(([theme, label]) => (
            <button
              key={theme}
              id={`${idPrefix}-theme-${theme.toLowerCase()}`}
              type="button"
              disabled={disabled}
              aria-pressed={uiSettings.theme === theme}
              onClick={() => void select({ theme })}
              className={cn(
                "touch-target rounded-md border px-3 py-1.5 text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring",
                uiSettings.theme === theme
                  ? "border-primary bg-accent text-accent-foreground"
                  : "border-border text-foreground",
              )}
            >
              {t(label)}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

type PreviewColors = ReturnType<typeof getPalette>;

/** A small sketch of one panel and button in a style, in the chosen colours. */
function StylePreview({
  style,
  colors,
}: {
  style: UiStyle;
  colors: PreviewColors;
}) {
  const square = style === "SQUARE";
  const glass = style === "GLASS";
  return (
    <span
      aria-hidden="true"
      className={cn(
        "mb-1.5 flex h-12 items-center justify-center overflow-hidden border border-black/10 p-1.5",
        square ? "rounded-none" : "rounded",
      )}
      style={{
        background: glass
          ? `linear-gradient(135deg, ${colors.background}, ${colors.accent}55)`
          : colors.background,
        color: colors.ink,
      }}
    >
      <span
        className={cn(
          "flex h-full w-full flex-col justify-between p-1",
          square && "rounded-none border border-current/40",
          style === "STANDARD" && "rounded-md shadow-sm",
          glass && "rounded-lg border border-white/40 backdrop-blur-sm",
        )}
        style={{
          background: glass
            ? "color-mix(in srgb, " + colors.surface + " 55%, transparent)"
            : colors.surface,
        }}
      >
        <span
          className={cn(
            "h-1 w-2/3 bg-current opacity-60",
            square ? "rounded-none" : "rounded",
          )}
        />
        <span
          className={cn(
            "h-2 w-1/2",
            square ? "rounded-none" : glass ? "rounded-full" : "rounded",
          )}
          style={{ background: colors.accent }}
        />
      </span>
    </span>
  );
}

const WAVE_PATHS = [
  "M0 18 C 16 14 34 22 52 19 S 84 13 100 16 L100 48 L0 48 Z",
  "M0 26 C 18 22 36 30 56 27 S 86 23 100 25 L100 48 L0 48 Z",
  "M0 34 C 15 31 38 38 60 35 S 88 31 100 33 L100 48 L0 48 Z",
  "M0 42 C 20 39 44 44 64 42 S 90 39 100 41 L100 48 L0 48 Z",
];

const HONEYCOMB_PREVIEW_CELLS = [
  [58, 12],
  [72, 12],
  [65, 24],
  [79, 24],
  [86, 12],
  [72, 36],
  [93, 24],
  [20, 40],
  [34, 40],
  [27, 52],
];

function previewHexagon(x: number, y: number) {
  const r = 7;
  return [0, 1, 2, 3, 4, 5]
    .map((k) => {
      const angle = ((-90 + 60 * k) * Math.PI) / 180;
      return `${(x + r * Math.cos(angle)).toFixed(1)},${(y + r * Math.sin(angle)).toFixed(1)}`;
    })
    .join(" ");
}

/** A few neon cells on the palette's dark ground, under a small glass panel. */
function HoneycombPreview({ colours }: { colours: readonly string[] }) {
  const [ground, ...neon] = colours;
  return (
    <span
      aria-hidden="true"
      className="relative mb-1.5 flex h-12 overflow-hidden rounded border border-black/10"
      style={{ background: ground }}
    >
      <svg
        viewBox="0 0 100 48"
        preserveAspectRatio="xMidYMid slice"
        className="absolute inset-0 h-full w-full"
      >
        {HONEYCOMB_PREVIEW_CELLS.map(([x, y], index) => (
          <polygon
            key={`${x}-${y}`}
            points={previewHexagon(x, y)}
            fill={index === 2 ? neon[index % neon.length] : "none"}
            stroke={neon[index % neon.length]}
            strokeWidth="1.2"
          />
        ))}
      </svg>
      <span className="relative m-1.5 flex w-1/2 flex-col justify-between rounded-md border border-white/15 bg-white/10 p-1 backdrop-blur-sm">
        <span className="h-1 w-2/3 rounded bg-white/50" />
        <span
          className="h-1.5 w-1/2 rounded-full"
          style={{ background: neon[0] }}
        />
      </span>
    </span>
  );
}

/** The palette's wave bands under a small glass panel. */
function WavePreview({
  bands,
  accent,
}: {
  bands: readonly string[];
  accent: string;
}) {
  return (
    <span
      aria-hidden="true"
      className="relative mb-1.5 flex h-12 overflow-hidden rounded border border-black/10"
    >
      <svg
        viewBox="0 0 100 48"
        preserveAspectRatio="none"
        className="absolute inset-0 h-full w-full"
      >
        <rect width="100" height="48" fill={bands[0]} />
        {WAVE_PATHS.map((path, index) => (
          <path key={path} d={path} fill={bands[index + 1]} />
        ))}
      </svg>
      <span className="relative m-1.5 flex w-1/2 flex-col justify-between rounded-md border border-white/50 bg-white/45 p-1 backdrop-blur-sm">
        <span className="h-1 w-2/3 rounded bg-black/40" />
        <span
          className="h-1.5 w-1/2 rounded-full"
          style={{ background: accent }}
        />
      </span>
    </span>
  );
}
