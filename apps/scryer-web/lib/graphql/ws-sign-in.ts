/** The close code of a socket whose sign-in the server refused. */
export const WS_SIGN_IN_REFUSED_CLOSE_CODE = 4403;

function closeCode(event: unknown): number | null {
  const code =
    event != null && typeof event === "object" && "code" in event
      ? event.code
      : null;
  return typeof code === "number" ? code : null;
}

/**
 * Decides what a refused sign-in means for the socket.
 *
 * A refused session token ends the session: the user signs in again and the
 * socket stops. A socket without one was let in by a proof that this page
 * runs in the browser, and there is nothing to sign in to: the proof is
 * dropped and the retry fetches another. The same goes for a token that is no
 * longer the browser's, after a sign-in in another tab.
 *
 * While the page replaces its own session, as it does after a password
 * change, the token it holds is no longer good and the next one is on its
 * way: `hold` keeps the socket from connecting until then, and a refusal in
 * between ends nothing.
 */
export function createWsSignIn({
  currentToken,
  signInAgain,
  dropProof,
}: {
  currentToken: () => string | null;
  signInAgain: () => void;
  dropProof: () => void;
}) {
  let sentToken: string | null = null;
  // Each subscription asks about the same close event after `closed` ran, when
  // the session is already gone.
  const refused = new WeakSet<object>();
  let holds = 0;
  let waiting: (() => void)[] = [];

  return {
    /** Keeps the socket from connecting until the returned function is called. */
    hold(): () => void {
      holds += 1;
      let held = true;
      return () => {
        if (!held) return;
        held = false;
        holds -= 1;
        if (holds > 0) return;
        const released = waiting;
        waiting = [];
        for (const resume of released) resume();
      };
    },
    /** Resolves once nothing holds the socket back. */
    async ready(): Promise<void> {
      while (holds > 0) {
        await new Promise<void>((resume) => waiting.push(resume));
      }
    },
    sending(token: string | null) {
      sentToken = token;
    },
    closed(event: unknown) {
      if (closeCode(event) !== WS_SIGN_IN_REFUSED_CLOSE_CODE) return;
      if (holds > 0) return;
      if (sentToken === null) {
        dropProof();
      } else if (sentToken === currentToken()) {
        refused.add(event as object);
        signInAgain();
      }
    },
    shouldRetry(event: unknown): boolean {
      return !(
        event != null &&
        typeof event === "object" &&
        refused.has(event)
      );
    },
  };
}
