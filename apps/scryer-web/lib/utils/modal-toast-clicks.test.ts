import test from "node:test";
import assert from "node:assert/strict";
import { ignoringToasts, TOASTER_SELECTOR } from "./modal-toast-clicks.ts";

function outsideEvent(insideToaster: boolean | null) {
  const target =
    insideToaster === null
      ? null
      : {
          closest: (selector: string) =>
            selector === TOASTER_SELECTOR && insideToaster ? {} : null,
        };
  let prevented = false;
  const event = {
    detail: { originalEvent: { target } },
    preventDefault: () => {
      prevented = true;
    },
  } as unknown as CustomEvent<{ originalEvent: Event }>;
  return { event, prevented: () => prevented };
}

test("a click in a toast keeps the modal open and skips the caller's handler", () => {
  const calls: unknown[] = [];
  const { event, prevented } = outsideEvent(true);
  ignoringToasts((e) => calls.push(e))(event);
  assert.equal(prevented(), true);
  assert.deepEqual(calls, []);
});

test("any other outside click goes to the caller's handler, and closes the modal without one", () => {
  const calls: unknown[] = [];
  const outside = outsideEvent(false);
  ignoringToasts((e) => calls.push(e))(outside.event);
  assert.equal(outside.prevented(), false);
  assert.equal(calls.length, 1);

  const noTarget = outsideEvent(null);
  ignoringToasts()(noTarget.event);
  assert.equal(noTarget.prevented(), false);
});
