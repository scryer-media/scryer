type StandaloneWindow = Pick<Window, "matchMedia"> & {
  /** `standalone` is iOS Safari's own flag for a Home Screen app. */
  navigator: { standalone?: boolean };
};

/** Whether Scryer runs from the Home Screen of an iPhone or iPad. */
export function isIosHomeScreenApp(
  target: Pick<StandaloneWindow, "navigator"> = window as StandaloneWindow,
): boolean {
  return target.navigator.standalone === true;
}

/** Whether Scryer runs as an installed app, with no browser controls. */
export function isStandaloneDisplay(
  target: StandaloneWindow = window as StandaloneWindow,
): boolean {
  return (
    target.matchMedia("(display-mode: standalone)").matches ||
    isIosHomeScreenApp(target)
  );
}
