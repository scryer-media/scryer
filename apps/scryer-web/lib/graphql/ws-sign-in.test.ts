import assert from "node:assert/strict";
import test from "node:test";

import { createWsSignIn, WS_SIGN_IN_REFUSED_CLOSE_CODE } from "./ws-sign-in.ts";

function harness(token: string | null) {
  const state = { token, signIns: 0, droppedProofs: 0 };
  const signIn = createWsSignIn({
    currentToken: () => state.token,
    signInAgain: () => {
      state.signIns += 1;
      state.token = null;
    },
    dropProof: () => {
      state.droppedProofs += 1;
    },
  });
  return { state, signIn };
}

test("a refused session signs in again and stops every subscription", () => {
  const { state, signIn } = harness("session");
  signIn.sending("session");
  const event = { code: WS_SIGN_IN_REFUSED_CLOSE_CODE, reason: "refused" };
  signIn.closed(event);
  assert.equal(state.signIns, 1);
  assert.equal(signIn.shouldRetry(event), false);
  assert.equal(signIn.shouldRetry(event), false);
});

test("any other close is retried", () => {
  const { state, signIn } = harness("session");
  signIn.sending("session");
  for (const event of [{ code: 1006 }, { code: 4408 }, new Error("network")]) {
    signIn.closed(event);
    assert.equal(signIn.shouldRetry(event), true);
  }
  assert.equal(state.signIns, 0);
});

test("a refused proof is dropped and the socket retries", () => {
  const { state, signIn } = harness(null);
  signIn.sending(null);
  const event = { code: WS_SIGN_IN_REFUSED_CLOSE_CODE };
  signIn.closed(event);
  assert.equal(state.droppedProofs, 1);
  assert.equal(state.signIns, 0);
  assert.equal(signIn.shouldRetry(event), true);
});

test("a token another tab replaced does not end the new session", () => {
  const { state, signIn } = harness("old");
  signIn.sending("old");
  state.token = "new";
  const event = { code: WS_SIGN_IN_REFUSED_CLOSE_CODE };
  signIn.closed(event);
  assert.equal(state.signIns, 0);
  assert.equal(signIn.shouldRetry(event), true);
});

test("a held socket connects once the new session is stored", async () => {
  const { state, signIn } = harness("old");
  const releaseFirst = signIn.hold();
  const releaseSecond = signIn.hold();
  let connected: string | null = null;
  const connecting = signIn.ready().then(() => {
    connected = state.token;
  });

  releaseFirst();
  releaseFirst();
  await Promise.resolve();
  assert.equal(connected, null);

  state.token = "new";
  releaseSecond();
  await connecting;
  assert.equal(connected, "new");
  await signIn.ready();
});

test("a refusal while the session is replaced does not sign out", () => {
  const { state, signIn } = harness("old");
  signIn.sending("old");
  const release = signIn.hold();
  const event = { code: WS_SIGN_IN_REFUSED_CLOSE_CODE };
  signIn.closed(event);
  assert.equal(state.signIns, 0);
  assert.equal(signIn.shouldRetry(event), true);

  release();
  signIn.closed({ code: WS_SIGN_IN_REFUSED_CLOSE_CODE });
  assert.equal(state.signIns, 1);
});
