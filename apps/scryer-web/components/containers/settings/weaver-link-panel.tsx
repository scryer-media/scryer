import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";

import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  startWeaverLinkMutation,
  unlinkWeaverMutation,
} from "@/lib/graphql/mutations";
import {
  weaverLinkAvailabilityQuery,
  weaverLinkQuery,
} from "@/lib/graphql/queries";
import type { WeaverLink, WeaverLinkAvailability } from "@/lib/types";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  WEAVER_LINK_REFUSAL_KEYS,
  WEAVER_LINK_SCOPE_KEYS,
} from "@/lib/utils/weaver-link";

type LinkState = {
  link: WeaverLink | null;
  /** Null while a working link makes the question moot. */
  availability: WeaverLinkAvailability | null;
};

/** The link of a saved Weaver download client, on a row of its own. */
export function WeaverLinkPanel({
  clientId,
  hasUnsavedChanges,
  onLinkedChange,
}: {
  clientId: string;
  hasUnsavedChanges: boolean;
  /** Told whether this Weaver has a working link, once that is known. */
  onLinkedChange: (linked: boolean) => void;
}) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [state, setState] = useState<LinkState | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const load = useCallback(async (): Promise<LinkState> => {
    const { data, error } = await client
      .query<{ weaverLink: WeaverLink | null }>(
        weaverLinkQuery,
        { clientId },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    const link = data?.weaverLink ?? null;
    if (link && !link.problem) {
      return { link, availability: null };
    }
    const answer = await client
      .query<{ weaverLinkAvailability: WeaverLinkAvailability }>(
        weaverLinkAvailabilityQuery,
        { clientId },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (answer.error) throw answer.error;
    return { link, availability: answer.data?.weaverLinkAvailability ?? null };
  }, [client, clientId]);

  const refresh = useCallback(
    (isCurrent: () => boolean = () => true) => {
      setState(null);
      setFailure(null);
      return load().then(
        (next) => {
          if (isCurrent()) {
            setState(next);
            onLinkedChange(next.link !== null && !next.link.problem);
          }
        },
        (error: unknown) => {
          if (isCurrent()) {
            setFailure(
              userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
            );
          }
        },
      );
    },
    [load, onLinkedChange, t],
  );

  useEffect(() => {
    let current = true;
    void refresh(() => current);
    return () => {
      current = false;
    };
  }, [refresh]);

  const connect = async () => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<{ startWeaverLink: { authorizationUrl: string } }>(
          startWeaverLinkMutation,
          { clientId },
        )
        .toPromise();
      if (error) throw error;
      if (!data) throw new Error("no authorization address");
      window.location.assign(data.startWeaverLink.authorizationUrl);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("error.reason.WEAVER_LINK_FAILED"),
          t,
        ),
        { level: "ERROR" },
      );
      setBusy(false);
    }
  };

  const disconnect = async () => {
    setBusy(true);
    try {
      const { error } = await client
        .mutation(unlinkWeaverMutation, { clientId })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("settings.weaverLinkDisconnected"), {
        level: "SUCCESS",
      });
      await refresh();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
    }
  };

  const link = state?.link ?? null;
  const problem = link?.problem ?? null;
  const availability = state?.availability ?? null;
  // An older Weaver has nothing to offer here: the API key is the way.
  if (state && !link && availability === "NOT_AVAILABLE") {
    return null;
  }

  return (
    <div id="settings-weaver-link" className="md:col-span-3">
      <Label className="mb-2 block">{t("settings.weaverLinkTitle")}</Label>
      {!state && !failure ? <LoadingMark /> : null}
      {link ? (
        <p id="settings-weaver-link-state" className="mb-2 text-sm">
          {t("settings.weaverLinkLinkedAt", {
            date: formatUiDateTime(link.linkedAt, dateTimeFormat, {
              fallback: link.linkedAt,
            }),
          })}
          {" · "}
          {t(WEAVER_LINK_SCOPE_KEYS[link.scope])}
        </p>
      ) : null}
      {problem ? (
        <p
          id="settings-weaver-link-problem"
          className="mb-2 text-sm text-[var(--scry-danger-text-soft)]"
        >
          {Object.hasOwn(WEAVER_LINK_REFUSAL_KEYS, problem.reason)
            ? t(WEAVER_LINK_REFUSAL_KEYS[problem.reason])
            : problem.message}
        </p>
      ) : null}
      {failure || availability === "UNREACHABLE" ? (
        <p
          id="settings-weaver-link-unreachable"
          className="mb-2 text-sm text-[var(--scry-warning-text)]"
        >
          {failure ?? t("error.reason.WEAVER_LINK_UNREACHABLE")}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-2">
        {availability === "AVAILABLE" ? (
          <Button
            id="settings-weaver-link-connect"
            type="button"
            variant="secondary"
            disabled={busy || hasUnsavedChanges}
            onClick={() => void connect()}
          >
            {link
              ? t("settings.weaverLinkConnectAgain")
              : t("settings.weaverLinkConnect")}
          </Button>
        ) : null}
        {failure || availability === "UNREACHABLE" ? (
          <Button
            id="settings-weaver-link-retry"
            type="button"
            variant="secondary"
            disabled={busy}
            onClick={() => void refresh()}
          >
            {t("label.retry")}
          </Button>
        ) : null}
        {link ? (
          <Button
            id="settings-weaver-link-disconnect"
            type="button"
            variant="outline"
            disabled={busy}
            onClick={() => void disconnect()}
          >
            {t("settings.weaverLinkDisconnect")}
          </Button>
        ) : null}
      </div>
      {availability === "AVAILABLE" && hasUnsavedChanges ? (
        <p className="mt-2 text-xs text-muted-foreground">
          {t("settings.weaverLinkSaveFirst")}
        </p>
      ) : null}
    </div>
  );
}
