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

  return {
    sending(token: string | null) {
      sentToken = token;
    },
    closed(event: unknown) {
      if (closeCode(event) !== WS_SIGN_IN_REFUSED_CLOSE_CODE) return;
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
