import { cn } from "@/lib/utils";
import { usageTone } from "@/lib/utils/dashboard";
import { usageToneStyle } from "./usage-tone-style";

/**
 * A small ring showing how full one storage root's disk is, and how much of
 * that fullness is the root folder's own.
 *
 * This is the dashboard's only genuinely new visual primitive. The app renders
 * proportions as linear bars (`Progress`, `ActivityProgressBar`), and a row of
 * bars cannot carry a dozen roots in the space this panel has: bars need a full
 * row each, whereas a 32px ring reads at a glance next to two lines of text and
 * lets the roots wrap as tiles. It is deliberately a leaf with no logic of its
 * own: the threshold comes from the shared `usageTone` ramp and every colour is
 * an existing `--scry-*` token or the one the caller passes, so it re-tints
 * with the theme like everything else.
 *
 * The filled arc is the disk's fullness, in the tone of that fullness. Its
 * leading part, in `folderColor`, is the folder's own share of it, and the
 * rest of the arc is drawn lighter beside it, so roots on one disk fill the
 * same arc and differ in how much of it is theirs.
 *
 * Rendered as a conic gradient with the centre punched out by a `background`
 * disc, so it costs one element rather than an SVG.
 */
export function StorageUsageRing({
  percent,
  folderPercent = null,
  folderColor,
  className,
}: {
  /** Disk fill percentage, or null when the filesystem could not be inspected. */
  percent: number | null;
  /** The part of `percent` that is this folder's own, when it is known. */
  folderPercent?: number | null;
  /** Colour of the folder's part; without it the arc is one colour. */
  folderColor?: string;
  className?: string;
}) {
  const known = percent !== null && Number.isFinite(percent);
  const clamped = known ? Math.max(0, Math.min(100, percent)) : 0;
  const tone = usageToneStyle(usageTone(clamped).tone);
  // An unknown root shows an empty track: an unreadable mount must never look
  // like a healthy, near-empty one.
  const fill = known ? tone.solid : "var(--scry-border2)";
  const track = known ? `rgba(${tone.rgb}, 0.16)` : "var(--scry-line)";
  const folder =
    known &&
    folderColor &&
    folderPercent !== null &&
    Number.isFinite(folderPercent)
      ? Math.max(0, Math.min(clamped, folderPercent))
      : 0;
  // Beside the folder's part the rest of the fullness is drawn lighter, so the
  // two stay apart when the facet's colour is near the tone's.
  const rest = `rgba(${tone.rgb}, 0.5)`;
  const background =
    folder > 0
      ? `conic-gradient(${folderColor} 0 ${folder}%, ${rest} ${folder}% ${clamped}%, ${track} ${clamped}% 100%)`
      : `conic-gradient(${fill} 0 ${clamped}%, ${track} ${clamped}% 100%)`;

  return (
    <span
      aria-hidden="true"
      data-shape="round"
      className={cn(
        "relative inline-block h-8 w-8 shrink-0 rounded-full",
        className,
      )}
      style={{ background }}
    >
      <span
        data-shape="round"
        className="absolute inset-[5px] rounded-full bg-[var(--scry-surf)]"
      />
    </span>
  );
}
