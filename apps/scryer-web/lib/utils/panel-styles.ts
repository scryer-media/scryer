/**
 * The space between a page's content and the edge of the screen. Phones keep
 * it narrow, because panels bring padding of their own.
 */
export const PAGE_GUTTER_CLASS =
  "px-4 py-5 max-sm:px-2 max-sm:pt-3 sm:px-6 md:px-[30px] md:py-[26px]";
/** A page section: a bordered surface with a header strip and a body. */
export const PANEL_CLASS =
  "overflow-hidden rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] shadow-[0_10px_24px_rgba(0,0,0,0.16)]";
export const PANEL_HEADER_CLASS =
  "border-b border-[var(--scry-border3)] bg-[linear-gradient(180deg,rgba(255,255,255,0.035),rgba(255,255,255,0))] px-4 py-3 max-sm:px-3 max-sm:py-2.5";
export const PANEL_TITLE_CLASS =
  "text-[15px] font-semibold text-[var(--scry-ink2)]";
/** `--panel-gutter` tells a boxed group how far the panel's edge is. */
export const PANEL_BODY_CLASS =
  "panel-body p-[var(--panel-gutter)] [--panel-gutter:0.75rem] sm:[--panel-gutter:1.25rem]";
/**
 * On phones a boxed group in a panel body runs edge to edge as a band, so the
 * box and the panel do not each take their own margin off the content.
 */
export const PANEL_BAND_CLASS =
  "max-sm:[.panel-body>&:first-child]:-mt-[var(--panel-gutter)] max-sm:[.panel-body>&:last-child]:-mb-[var(--panel-gutter)] max-sm:[.panel-body>&:first-child]:border-t-0 max-sm:[.panel-body>&:last-child]:border-b-0 max-sm:mx-[calc(var(--panel-gutter,0px)*-1)] max-sm:w-auto max-sm:*:[--panel-gutter:0px] max-sm:in-[.panel-body]:rounded-none max-sm:in-[.panel-body]:border-x-0";
/**
 * A flush body's table lines its outer columns up with the header's 16px
 * inset (12px on phones). Card-style rows on narrow screens (cells with a data-label) keep
 * their own padding.
 */
export const PANEL_FLUSH_BODY_CLASS = [
  "[&_[data-slot=table-head]:first-child]:ps-4",
  "[&_[data-slot=table-head]:last-child]:pe-4",
  "min-[1280px]:[&_[data-slot=table-cell]:first-child]:ps-4",
  "min-[1280px]:[&_[data-slot=table-cell]:last-child]:pe-4",
  "max-[1279px]:[&_[data-slot=table-cell]:not([data-label]):first-child]:ps-4",
  "max-[1279px]:[&_[data-slot=table-cell]:not([data-label]):last-child]:pe-4",
  "sm:[&_[data-stacked]_[data-slot=table-cell]:first-child]:ps-4",
  "sm:[&_[data-stacked]_[data-slot=table-cell]:last-child]:pe-4",
  "max-sm:[&_[data-slot=table-head]:first-child]:ps-3",
  "max-sm:[&_[data-slot=table-cell]:not([data-label]):first-child]:ps-3",
].join(" ");
/** A boxed group inside a panel body. */
export const PANEL_INSET_CLASS = `rounded-[12px] border border-[var(--scry-line2)] bg-[var(--scry-card2)] ${PANEL_BAND_CLASS}`;
/**
 * The tinted square behind a page's or a panel's icon: the accent fading into
 * the palette's second accent. Callers add the size and corner radius.
 */
export const PANEL_ICON_TILE_CLASS =
  "shrink-0 items-center justify-center border border-[var(--scry-baccent)] bg-[linear-gradient(135deg,rgba(var(--scry-accent-rgb),0.35),color-mix(in_srgb,var(--scry-accent2)_22%,transparent)),linear-gradient(var(--palette-page),var(--palette-page))] text-[var(--scry-accent-text)]";
/** The frame around a data table, wherever the table stands. */
export const TABLE_FRAME_CLASS = `rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] ${PANEL_BAND_CLASS}`;
/**
 * Below `sm` a table drops its header row and each row becomes a block of
 * lines, every cell showing its column's name (its data-label) beside the
 * value.
 */
export const STACKED_TABLE_CLASS = "max-sm:block max-sm:min-w-0";
export const STACKED_HEADER_CLASS = "max-sm:hidden";
/**
 * A stacked table's header row that keeps its sort and select-all controls on
 * phones, as one strip above the rows. Columns without a control are left out.
 */
export const STACKED_CONTROLS_HEADER_CLASS =
  "max-sm:block max-sm:bg-muted max-sm:[&_tr]:flex max-sm:[&_tr]:flex-wrap max-sm:[&_tr]:items-center max-sm:[&_tr]:gap-x-4 max-sm:[&_tr]:px-3 max-sm:[&_tr]:py-1 max-sm:[&_th]:h-auto max-sm:[&_th]:w-auto max-sm:[&_th]:border-0 max-sm:[&_th]:bg-transparent max-sm:[&_th]:bg-none! max-sm:[&_th]:shadow-none! max-sm:[&_th]:p-0 max-sm:[&_th]:py-1 max-sm:[&_th:not(:has(button))]:hidden";
export const STACKED_BODY_CLASS = "max-sm:block";
export const STACKED_ROW_CLASS = "max-sm:block max-sm:py-2";
export const STACKED_CELL_CLASS =
  "max-sm:[overflow-wrap:anywhere] max-sm:grid max-sm:w-full max-sm:max-w-none max-sm:whitespace-normal max-sm:grid-cols-[7rem_minmax(0,1fr)] max-sm:justify-items-start max-sm:gap-x-3 max-sm:py-1 max-sm:text-left max-sm:before:font-medium max-sm:before:text-muted-foreground max-sm:before:content-[attr(data-label)] max-sm:[&>*]:col-start-2 max-sm:[&>*]:max-w-full";
/** A stacked cell whose controls need the whole line: the name sits above. */
export const STACKED_WIDE_CELL_CLASS =
  "max-sm:[overflow-wrap:anywhere] max-sm:grid max-sm:w-full max-sm:max-w-none max-sm:whitespace-normal max-sm:grid-cols-1 max-sm:gap-1.5 max-sm:py-1 max-sm:text-left max-sm:before:font-medium max-sm:before:text-muted-foreground max-sm:before:content-[attr(data-label)]";
/** A cell that spans every column: a message, or a row's expanded detail. */
export const STACKED_SPAN_CELL_CLASS =
  "max-sm:flow-root max-sm:w-auto max-sm:max-w-none max-sm:whitespace-normal max-sm:py-1 max-sm:text-left max-sm:[&>div]:justify-start";
/**
 * A name / value / control row in a fixed-layout settings table. Below `sm`
 * the three parts stand on their own lines, each the row's full width.
 */
export const SETTINGS_GRID_TABLE_CLASS =
  "w-full min-w-[560px] table-fixed border-collapse align-middle max-sm:block max-sm:min-w-0";
export const SETTINGS_GRID_ROW_CLASS =
  "border-b border-border/70 last:border-b-0 max-sm:grid max-sm:grid-cols-1 max-sm:gap-2 max-sm:px-3 max-sm:py-3";
export const SETTINGS_GRID_NAME_CELL_CLASS =
  "w-[24%] px-4 py-3 text-left align-middle max-sm:w-auto max-sm:p-0 sm:px-5";
export const SETTINGS_GRID_VALUE_CELL_CLASS =
  "w-[38%] px-4 py-3 align-middle text-sm text-foreground max-sm:w-auto max-sm:p-0 sm:px-5";
export const SETTINGS_GRID_CONTROL_CELL_CLASS =
  "w-[38%] px-4 py-3 align-middle max-sm:w-auto max-sm:p-0 max-sm:[&_.max-w-72]:max-w-none sm:px-5";
/** A small control ahead of the record's name, on the name's line. */
export const STACKED_LEAD_CELL_CLASS =
  "max-sm:float-left max-sm:block max-sm:me-2 max-sm:w-auto max-sm:py-1 max-sm:pe-0";
/**
 * The most height a centered dialog takes: the visible viewport less a 1rem
 * margin at each end, clear of the notch and the home indicator. Both insets
 * count twice because the dialog is centered.
 */
export const DIALOG_MAX_HEIGHT_CLASS =
  "max-h-[calc(100dvh-2rem-2*max(env(safe-area-inset-top),env(safe-area-inset-bottom)))]";
