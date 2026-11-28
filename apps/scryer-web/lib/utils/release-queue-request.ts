/**
 * Where a release row's queue button stands: not asked, asked and waiting on
 * the grab, or queued because the grab succeeded.
 */
export type ReleaseQueueState = "idle" | "pending" | "queued";

/**
 * Run a row's queue action and move the row through its states. The row is
 * queued only once the action succeeds; an action that throws or rejects puts
 * the row back to idle, so the operator can queue the release again. The
 * returned promise settles once the final state is set.
 */
export function runReleaseQueueAction(
  action: () => Promise<unknown> | unknown,
  setState: (state: ReleaseQueueState) => void,
): Promise<void> {
  setState("pending");
  let outcome: unknown;
  try {
    outcome = action();
  } catch {
    setState("idle");
    return Promise.resolve();
  }
  return Promise.resolve(outcome).then(
    () => setState("queued"),
    () => setState("idle"),
  );
}

/**
 * Run a row's queue action only while no bulk action is running. A row asked
 * to queue while one runs is refused with a throw, so
 * [`runReleaseQueueAction`] puts it back to idle instead of marking it queued.
 */
export function queueUnlessBusy<T>(busy: boolean, action: () => T): T {
  if (busy) {
    throw new Error("a bulk action is running");
  }
  return action();
}
