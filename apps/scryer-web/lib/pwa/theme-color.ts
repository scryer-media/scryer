/**
 * Keeps the browser's `theme-color` equal to the page background, so the
 * status bar and title bar follow the theme and palette chosen in Scryer. A
 * media query cannot do this: the chosen theme need not match the system's.
 */
export function trackThemeColor() {
  const meta = document.querySelector<HTMLMetaElement>(
    'meta[name="theme-color"]',
  );
  if (!meta) return;
  const root = document.documentElement;
  const update = () => {
    const color = getComputedStyle(root).backgroundColor;
    if (color && meta.content !== color) meta.content = color;
  };
  new MutationObserver(update).observe(root, {
    attributes: true,
    attributeFilter: ["class", "data-palette", "data-style"],
  });
  update();
}
