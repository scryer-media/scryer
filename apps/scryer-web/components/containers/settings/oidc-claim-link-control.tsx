import * as React from "react";
import { Link2 } from "lucide-react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { createOidcClaimLinkMutation } from "@/lib/graphql/mutations";
import { copyText } from "@/lib/utils/clipboard";
import { selectorId } from "@/lib/utils/dom-ids";

/** Makes a one-time link that ties the user's next single sign-on to this
 *  existing account, and shows it to copy. */
export function OidcClaimLinkControl({
  userId,
  username,
}: {
  userId: string;
  username: string;
}) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [busy, setBusy] = React.useState(false);
  const [url, setUrl] = React.useState<string | null>(null);

  const create = async () => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<{ createOidcClaimLink?: { url: string; expiresAt: string } }>(
          createOidcClaimLinkMutation,
          { userId },
        )
        .toPromise();
      if (error || !data?.createOidcClaimLink) {
        throw error ?? new Error("claim link was not created");
      }
      setUrl(data.createOidcClaimLink.url);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("sso.claimLinkFailed"), t),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="mt-3 space-y-2">
      <Button
        id={selectorId("settings-user-oidc-claim-link-create", username)}
        type="button"
        size="sm"
        variant="outline"
        disabled={busy}
        onClick={() => void create()}
      >
        <Link2 className="h-3.5 w-3.5" />
        {t("sso.claimLinkCreate")}
      </Button>
      {url ? (
        <div className="flex items-center gap-2">
          <Input
            id={selectorId("settings-user-oidc-claim-link", username)}
            value={url}
            readOnly
            aria-label={t("sso.claimLinkCreate")}
            onFocus={(event) => event.currentTarget.select()}
          />
          <Button
            type="button"
            size="sm"
            variant="ghost"
            onClick={() => {
              void copyText(url).then(() =>
                setGlobalStatus(t("sso.claimLinkCopied")),
              );
            }}
          >
            {t("label.copy")}
          </Button>
        </div>
      ) : null}
      <p className="text-xs text-[var(--scry-muted3)]">
        {t("sso.claimLinkHint")}
      </p>
    </div>
  );
}
