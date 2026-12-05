import { Info } from "lucide-react";
import { useTranslate } from "@/lib/context/translate-context";

/**
 * Says that transcoding's settings are saved but nothing converts files yet.
 * Every transcoding surface shows it from here, so it is removed in one place
 * once encodes run.
 */
export function TranscodingPreviewNotice({ id }: { id: string }) {
  const t = useTranslate();
  return (
    <div
      id={id}
      role="note"
      className="flex items-start gap-2 rounded-md border border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground"
    >
      <Info className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden="true" />
      <span>{t("transcoding.previewNotice")}</span>
    </div>
  );
}
