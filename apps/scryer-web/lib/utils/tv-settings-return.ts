/**
 * Where the TV's settings take the remote when another screen returns to
 * them: the entry that opened it, or the share it added. Coming back is a
 * step back in the history, which can carry nothing itself.
 */
export type TvSettingsReturn = { to: "add" } | { to: "share"; id: string };

let pending: TvSettingsReturn | null = null;

export function setTvSettingsReturn(next: TvSettingsReturn | null) {
  pending = next;
}

export function tvSettingsReturn(): TvSettingsReturn | null {
  return pending;
}
