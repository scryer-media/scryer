import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { useTranslate } from "@/lib/context/translate-context";

/** Asks before an optical import is cancelled, which cannot be undone. */
export function OpticalCancelConfirm({
  open,
  busy,
  onConfirm,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  onConfirm: () => Promise<void> | void;
  onClose: () => void;
}) {
  const t = useTranslate();
  return (
    <ConfirmDialog
      open={open}
      contentId="optical-cancel-confirm"
      confirmButtonId="optical-cancel-confirm-yes"
      cancelButtonId="optical-cancel-confirm-keep"
      title={t("uiAttr.Cancel_import")}
      description={t("optical.import.cancelDescription")}
      confirmLabel={t("uiAttr.Cancel_import")}
      cancelLabel={t("optical.import.keepImport")}
      isBusy={busy}
      onConfirm={onConfirm}
      onCancel={onClose}
    />
  );
}
