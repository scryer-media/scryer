import { isIosHomeScreenApp } from "@/lib/pwa/standalone-display";

/**
 * A Home Screen app on iOS draws under the status bar, whose text is always
 * white there. The light theme gets a dark strip behind it to stay readable.
 */
export function IosStatusBarBacking() {
  if (!isIosHomeScreenApp()) return null;
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-x-0 top-0 z-[200] h-[env(safe-area-inset-top)] bg-[#070b18] dark:hidden"
    />
  );
}
