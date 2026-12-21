import * as React from "react";
import { Image as ImageIcon } from "lucide-react";
import { useClient } from "urql";

import { SettingsRow } from "@/components/common/title-options-settings-grid";
import { TitlePosterSlot } from "@/components/title-poster-slot";
import { Button } from "@/components/ui/button";
import { TitleArtworkPicker } from "@/components/views/title-artwork-picker";
import { useTranslate } from "@/lib/context/translate-context";
import { titleArtworkChoicesQuery } from "@/lib/graphql/queries";
import type { TitleArtworkKind } from "@/lib/types/title-artwork";
import { cn } from "@/lib/utils";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";

/** How long the row stays ringed after a shortcut sent the user to it. */
const ATTENTION_MS = 1500;

type ArtworkChoices = Record<TitleArtworkKind, boolean>;

/**
 * The title's artwork in its settings panel: the poster it shows, whether the
 * poster and background are automatic or picked, and the way into the picker.
 * A pick applies at once rather than waiting for anything else in the panel.
 */
export function TitleArtworkSettingsRow({
  titleId,
  titleName,
  posterUrl,
  attentionNonce = null,
  onAttentionHandled,
  onTitleChanged,
}: {
  titleId: string;
  titleName: string;
  posterUrl?: string | null;
  /** A new number scrolls the row into view and rings it briefly. */
  attentionNonce?: number | null;
  onAttentionHandled?: (nonce: number) => void;
  onTitleChanged?: () => Promise<void> | void;
}) {
  const t = useTranslate();
  const client = useClient();
  const rowRef = React.useRef<HTMLTableRowElement>(null);
  const [pickerOpen, setPickerOpen] = React.useState(false);
  const [choices, setChoices] = React.useState<ArtworkChoices | null>(null);
  const [highlightNonce, setHighlightNonce] = React.useState<number | null>(
    null,
  );

  React.useEffect(() => {
    let current = true;
    setChoices(null);
    void client
      .query<{
        poster?: { hasChoice: boolean } | null;
        background?: { hasChoice: boolean } | null;
      }>(
        titleArtworkChoicesQuery,
        { titleId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!current || !data?.poster || !data.background) return;
        setChoices({
          POSTER: data.poster.hasChoice,
          BACKGROUND: data.background.hasChoice,
        });
      });
    return () => {
      current = false;
    };
  }, [client, titleId]);

  React.useEffect(() => {
    if (attentionNonce === null) return;
    const reduceMotion = window.matchMedia(
      "(prefers-reduced-motion: reduce)",
    ).matches;
    rowRef.current?.scrollIntoView({
      behavior: reduceMotion ? "auto" : "smooth",
      block: "center",
    });
    setHighlightNonce(attentionNonce);
    onAttentionHandled?.(attentionNonce);
  }, [attentionNonce, onAttentionHandled]);

  React.useEffect(() => {
    if (highlightNonce === null) return;
    const timeout = window.setTimeout(
      () => setHighlightNonce(null),
      ATTENTION_MS,
    );
    return () => window.clearTimeout(timeout);
  }, [highlightNonce]);

  const statusLabel = (kind: TitleArtworkKind) =>
    choices === null
      ? "—"
      : choices[kind]
        ? t("titleArtwork.chosenByYou")
        : t("titleArtwork.automatic");

  return (
    <SettingsRow
      id="title-settings-artwork-row"
      rowRef={rowRef}
      className={cn(highlightNonce !== null && "table-row-attention")}
      icon={ImageIcon}
      label={t("titleArtwork.rowLabel")}
      effective={
        <div className="flex items-center gap-3">
          <TitlePosterSlot
            src={selectPosterVariantUrl(posterUrl, "w70")}
            alt=""
            emptyLabel=""
            fallbackShowText={false}
            className="h-[54px] w-9 shrink-0 rounded-[5px] object-cover"
            placeholderClassName="flex h-[54px] w-9 shrink-0 items-center justify-center rounded-[5px] bg-[var(--scry-inset)]"
          />
          <dl className="grid min-w-0 grid-cols-[auto_1fr] gap-x-2 gap-y-0.5 text-xs">
            <dt className="text-muted-foreground">
              {t("titleArtwork.poster")}
            </dt>
            <dd id="title-settings-artwork-poster-status">
              {statusLabel("POSTER")}
            </dd>
            <dt className="text-muted-foreground">
              {t("titleArtwork.background")}
            </dt>
            <dd id="title-settings-artwork-background-status">
              {statusLabel("BACKGROUND")}
            </dd>
          </dl>
        </div>
      }
    >
      <div className="flex justify-end">
        <Button
          id="title-settings-artwork-change"
          type="button"
          variant="outline"
          size="sm"
          onClick={() => setPickerOpen(true)}
        >
          <ImageIcon aria-hidden="true" className="size-4" />
          {t("titleArtwork.change")}
        </Button>
      </div>
      <TitleArtworkPicker
        open={pickerOpen}
        onOpenChange={setPickerOpen}
        titleId={titleId}
        titleName={titleName}
        onChanged={(kind, hasChoice) => {
          setChoices((current) =>
            current ? { ...current, [kind]: hasChoice } : current,
          );
          void onTitleChanged?.();
        }}
      />
    </SettingsRow>
  );
}
