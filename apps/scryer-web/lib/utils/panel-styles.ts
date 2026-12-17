/** A page section: a bordered surface with a header strip and a body. */
export const PANEL_CLASS =
  "overflow-hidden rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] shadow-[0_10px_24px_rgba(0,0,0,0.16)]";
export const PANEL_HEADER_CLASS =
  "border-b border-[var(--scry-border3)] bg-[linear-gradient(180deg,rgba(255,255,255,0.035),rgba(255,255,255,0))] px-4 py-3";
export const PANEL_TITLE_CLASS =
  "text-[15px] font-semibold text-[var(--scry-ink2)]";
export const PANEL_BODY_CLASS = "p-4 sm:p-5";
/** A boxed group inside a panel body. */
export const PANEL_INSET_CLASS =
  "rounded-[12px] border border-[var(--scry-line2)] bg-[var(--scry-card2)]";
/**
 * The tinted square behind a page's or a panel's icon: the accent fading into
 * the palette's second accent. Callers add the size and corner radius.
 */
export const PANEL_ICON_TILE_CLASS =
  "shrink-0 items-center justify-center border border-[var(--scry-baccent)] bg-[linear-gradient(135deg,rgba(var(--scry-accent-rgb),0.35),color-mix(in_srgb,var(--scry-accent2)_22%,transparent))] text-[var(--scry-accent-text)]";
/** The frame around a data table, wherever the table stands. */
export const TABLE_FRAME_CLASS =
  "rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)]";
