import * as React from "react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { pairDeviceMutation } from "@/lib/graphql/mutations";
import type { AuthUser } from "@/lib/hooks/use-auth";
import {
  groupPairingCode,
  pairingCodeFromFragment,
} from "@/lib/utils/device-pairing-refusal-keys";

type PairDeviceResult = {
  pairDevice: {
    token: string;
    user: AuthUser | null;
    persistSession: boolean;
  } | null;
};

type DevicePairingSignInProps = {
  onPaired: (
    token: string,
    user: AuthUser | null,
    persistSession: boolean,
  ) => void;
};

/**
 * How another device gets into an instance that an app runs on a phone or
 * TV: it enters the code that device shows. A code brought by a pairing link
 * is filled in, and the person still presses Pair.
 */
export function DevicePairingSignIn({ onPaired }: DevicePairingSignInProps) {
  const client = useClient();
  const t = useTranslate();
  const inputId = React.useId();
  const errorId = React.useId();
  const [code, setCode] = React.useState(() =>
    groupPairingCode(pairingCodeFromFragment(window.location.hash) ?? ""),
  );
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  const symbols = code.replace(/[^0-9a-z]/gi, "");
  const pair = async (symbols: string) => {
    if (symbols.length !== 6 || busy) return;
    setBusy(true);
    setError(null);
    try {
      const { data, error: failure } = await client
        .mutation<PairDeviceResult>(pairDeviceMutation, {
          input: { code: symbols },
        })
        .toPromise();
      if (failure || !data?.pairDevice) {
        throw failure ?? new Error(t("pairing.failed"));
      }
      onPaired(
        data.pairDevice.token,
        data.pairDevice.user,
        data.pairDevice.persistSession,
      );
    } catch (failure) {
      setError(userFacingGraphQlErrorMessage(failure, t("pairing.failed"), t));
      setBusy(false);
    }
  };
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    void pair(symbols);
  };

  // A scanned link carries the code, so there is nothing left to type or
  // press: it is used at once. A refusal leaves the form to try by hand.
  const scanned = React.useRef(false);
  React.useEffect(() => {
    const fromLink = pairingCodeFromFragment(window.location.hash);
    if (!fromLink || scanned.current) return;
    scanned.current = true;
    // The code is not kept in the address bar or the history.
    window.history.replaceState(
      null,
      "",
      window.location.pathname + window.location.search,
    );
    void pair(fromLink);
    // Once, for the link the page was opened from.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <form id="device-pairing-sign-in" className="space-y-4" onSubmit={submit}>
      <p className="text-sm text-[var(--scry-ink3)]">
        {t("pairing.enterDescription")}
      </p>
      <div className="space-y-2">
        <Label htmlFor={inputId}>{t("pairing.codeLabel")}</Label>
        <Input
          id={inputId}
          name="pairing-code"
          value={code}
          onChange={(event) => setCode(groupPairingCode(event.target.value))}
          autoFocus
          autoCapitalize="characters"
          autoComplete="off"
          autoCorrect="off"
          spellCheck={false}
          inputMode="text"
          maxLength={7}
          placeholder="ABC-234"
          aria-invalid={error != null}
          aria-describedby={error ? errorId : undefined}
          className="text-center font-mono text-2xl tracking-[0.3em]"
        />
      </div>
      {error ? (
        <p
          id={errorId}
          role="alert"
          className="text-sm text-[var(--scry-danger-text)]"
        >
          {error}
        </p>
      ) : null}
      <Button
        type="submit"
        variant="primary"
        className="w-full"
        disabled={busy || symbols.length !== 6}
      >
        {busy ? t("pairing.pairing") : t("pairing.pair")}
      </Button>
    </form>
  );
}
