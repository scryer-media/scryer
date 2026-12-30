import * as React from "react";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { useTranslate } from "@/lib/context/translate-context";
import type { ListSubscription } from "@/lib/types/lists";

/** The confirmation every Unfollow opens, wherever it was asked for. */
export function ListUnfollowDialog({
  subscription,
  busy,
  onUnsubscribe,
  onClose,
}: {
  /** The list asked about; null = closed. */
  subscription: ListSubscription | null;
  busy: boolean;
  onUnsubscribe: (subscription: ListSubscription) => Promise<boolean>;
  onClose: () => void;
}) {
  const t = useTranslate();
  if (!subscription) return null;
  return (
    <ConfirmDialog
      open
      title={t("lists.unfollow.title", { name: subscription.name })}
      description={t("lists.unfollow.description")}
      confirmLabel={t("lists.action.unfollow")}
      cancelLabel={t("label.cancel")}
      contentId="list-unfollow-dialog"
      confirmButtonId="list-unfollow-confirm"
      confirmButtonVariant="destructive"
      isBusy={busy}
      onCancel={onClose}
      onConfirm={async () => {
        if (await onUnsubscribe(subscription)) onClose();
      }}
    />
  );
}
