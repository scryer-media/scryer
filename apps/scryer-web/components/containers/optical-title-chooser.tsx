import { useEffect, useRef, useState } from "react";
import { useClient } from "urql";
import {
  OpticalTitlePicker,
  useOpticalTitleFilter,
} from "@/components/views/optical/optical-title-picker";
import { TitlePosterSlot } from "@/components/title-poster-slot";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import { sectionLabelForFacet } from "@/lib/facets/helpers";
import { titlesQuery } from "@/lib/graphql/queries";
import type { TitleRecord } from "@/lib/types";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  discLabelSearches,
  rankDiscLabelMatches,
} from "@/lib/utils/optical-title-match";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";

/** The titles read for one search of a disc's label. */
const LABEL_RESULTS = 25;
/** The titles offered for a disc's label. */
const MOST_CANDIDATES = 5;

type TitlesPage = { titles?: { items?: TitleRecord[] } };
type Candidates = { titles: TitleRecord[]; best: TitleRecord | null };
const NO_CANDIDATES: Candidates = { titles: [], best: null };

/**
 * The library title a disc belongs to: the titles its label may name, the
 * best match marked, over a search of the library. Picking one is all there
 * is to do here.
 */
export function OpticalTitleChooser({
  id,
  discLabel,
  currentTitleId = null,
  onLoadingChange,
  onChoose,
}: {
  id: string;
  discLabel: string | null;
  /** The title chosen before, marked in place of the label's match. */
  currentTitleId?: string | null;
  onLoadingChange: (loading: boolean) => void;
  onChoose: (titleId: string) => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const keeps = useOpticalTitleFilter();
  const keepsRef = useRef(keeps);
  useEffect(() => {
    keepsRef.current = keeps;
  });
  const [found, setFound] = useState<Candidates | null>(null);

  // Only the library is searched. A label that finds nothing leaves the
  // search box.
  useEffect(() => {
    let current = true;
    const search = async (): Promise<Candidates> => {
      for (const query of discLabelSearches(discLabel)) {
        const { data, error } = await client
          .query<TitlesPage>(titlesQuery, {
            facet: null,
            query,
            limit: LABEL_RESULTS,
            offset: 0,
          })
          .toPromise();
        if (!current || error) break;
        const titles = (data?.titles?.items ?? []).filter(keepsRef.current);
        if (titles.length > 0) return rankDiscLabelMatches(discLabel, titles);
      }
      return NO_CANDIDATES;
    };
    setFound(null);
    void search().then((candidates) => {
      if (current) setFound(candidates);
    });
    return () => {
      current = false;
    };
  }, [client, discLabel]);
  const loading = found === null;
  useEffect(() => {
    onLoadingChange(loading);
    return () => onLoadingChange(false);
  }, [loading, onLoadingChange]);

  const offered = found?.titles.slice(0, MOST_CANDIDATES) ?? [];
  const marked =
    offered.find((title) => title.id === currentTitleId)?.id ??
    found?.best?.id ??
    null;
  const searchId = selectorId(id, "search");
  // Enter takes the marked title, unless the operator is searching already.
  const markedButton = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (marked === null) return;
    const search = document.getElementById(searchId);
    if (search instanceof HTMLInputElement && search.value !== "") return;
    markedButton.current?.focus();
  }, [marked, searchId]);

  return (
    <section
      id={id}
      aria-labelledby={selectorId(id, "heading")}
      className="space-y-3"
    >
      <h3
        id={selectorId(id, "heading")}
        className="font-semibold text-[var(--scry-ink2)]"
      >
        {t("optical.discImport.chooseTitle")}
      </h3>
      {offered.length > 0 ? (
        <ul className="space-y-1.5">
          {offered.map((title) => (
            <li key={title.id}>
              <Button
                ref={title.id === marked ? markedButton : undefined}
                id={selectorId(id, "candidate", title.id)}
                type="button"
                variant="outline"
                aria-current={title.id === marked ? "true" : undefined}
                className={cn(
                  "h-auto w-full justify-start gap-3 py-2 text-left",
                  title.id === marked &&
                    "border-[var(--scry-accent)] bg-[rgba(var(--scry-accent-rgb),0.1)]",
                )}
                onClick={() => onChoose(title.id)}
              >
                <TitlePosterSlot
                  src={selectPosterVariantUrl(title.posterUrl, "w250")}
                  metadataFetchedAt={title.metadataFetchedAt}
                  createdAt={title.createdAt}
                  alt=""
                  className="h-12 w-8 shrink-0 rounded-sm object-cover"
                  placeholderClassName="h-12 w-8 shrink-0 rounded-sm"
                  emptyLabel={title.name}
                  fallbackTitle={title.name}
                  fallbackTone={title.facet}
                  fallbackShowText={false}
                />
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">
                    {title.name}
                  </span>
                  <span className="block truncate text-xs text-muted-foreground">
                    {sectionLabelForFacet(t, title.facet)}
                    {title.year ? ` • ${title.year}` : null}
                  </span>
                </span>
              </Button>
            </li>
          ))}
        </ul>
      ) : null}
      <OpticalTitlePicker
        id={searchId}
        value={null}
        onChange={(title) => {
          if (title) onChoose(title.id);
        }}
        disabled={false}
      />
    </section>
  );
}
