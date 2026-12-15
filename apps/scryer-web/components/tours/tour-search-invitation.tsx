import { Sparkles } from "lucide-react";
import { useTranslate } from "@/lib/context/translate-context";
import { useTours } from "@/lib/context/tours-context";

/** The end of a tour that leaves the viewer at the search: their turn to use it. */
export function TourSearchInvitation() {
  const t = useTranslate();
  const { isSearchInvited } = useTours();
  if (!isSearchInvited) return null;
  return (
    <p
      role="status"
      data-testid="guided-tour-search-invitation"
      className="flex items-center gap-2.5 border-b border-[var(--scry-border)] bg-primary/10 px-[18px] py-3 text-base font-semibold text-[var(--scry-ink2)]"
    >
      <Sparkles className="size-5 shrink-0 text-primary" aria-hidden="true" />
      {t("tours.searchInvitation")}
    </p>
  );
}
