import * as React from "react";
import { Panel } from "@/components/common/panel";
import { Link } from "react-router";
import { useClient } from "urql";

import { ColorField } from "@/components/common/color-picker-popover";
import type { PlexCollectionList } from "@/components/views/lists/plex-collection-setting";
import { ProviderTile } from "@/components/views/lists/provider-tile";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useItemMenu } from "@/components/ui/item-menu";
import { openMenuEntries } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { TableDisclosureButton } from "@/components/ui/table-disclosure-button";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  setPlexCollectionPosterMutation,
  uploadPlexCollectionLogoMutation,
} from "@/lib/graphql/mutations";
import {
  collectionPostersQuery,
  previewPlexCollectionPosterQuery,
} from "@/lib/graphql/queries";
import type { OverlayLimits } from "@/lib/types/poster-overlays";
import {
  overlayErrorMessage,
  overlayPayloadError,
} from "@/lib/utils/overlay-error-message";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { buildListsPath } from "@/lib/utils/routing";

const PREVIEW_DELAY_MS = 400;
const LOGO_TYPES = "image/png,image/jpeg,image/webp";

type LogoSource = "provider" | "custom" | "none";

/** The parts of a mirrored list this page shows and edits. */
type PosterList = Pick<
  PlexCollectionList,
  | "subscriptionId"
  | "name"
  | "enabled"
  | "provider"
  | "posterEnabled"
  | "posterBackground"
  | "posterText"
  | "posterLogoAvailable"
  | "posterLogoSource"
  | "posterCustomLogo"
>;

const NO_LISTS: readonly PosterList[] = [];
const posterListId = (list: PosterList) => list.subscriptionId;

type PosterDraft = {
  enabled: boolean;
  background: string;
  text: string;
  logoSource: LogoSource;
};

function draftOf(list: PosterList): PosterDraft {
  return {
    enabled: list.posterEnabled,
    background: list.posterBackground,
    text: list.posterText ?? "",
    logoSource: list.posterLogoSource,
  };
}

function posterInput(subscriptionId: string, draft: PosterDraft) {
  return {
    subscriptionId,
    enabled: draft.enabled,
    background: draft.background,
    text: draft.text.trim() || null,
    logoSource: draft.logoSource,
  };
}

async function fileBase64(file: File): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  let binary = "";
  const chunk = 0x8000;
  for (let index = 0; index < bytes.length; index += chunk) {
    binary += String.fromCharCode(...bytes.subarray(index, index + chunk));
  }
  return btoa(binary);
}

type PosterRowProps = {
  list: PosterList;
  limits: OverlayLimits;
  onSaved: () => Promise<void>;
};

function CollectionPosterRow({ list, limits, onSaved }: PosterRowProps) {
  const client = useClient();
  const t = useTranslate();
  const showStatus = useGlobalStatus();
  const [draft, setDraft] = React.useState<PosterDraft>(() => draftOf(list));
  const [preview, setPreview] = React.useState<string | null>(null);
  const [previewError, setPreviewError] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  // Bumped after an upload so the preview draws the new image.
  const [logoVersion, setLogoVersion] = React.useState(0);
  const fileInput = React.useRef<HTMLInputElement>(null);
  const idBase = `collection-poster-${list.subscriptionId}`;

  React.useEffect(() => {
    let cancelled = false;
    const timer = window.setTimeout(async () => {
      const result = await client
        .query(
          previewPlexCollectionPosterQuery,
          { input: posterInput(list.subscriptionId, draft) },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (cancelled) {
        return;
      }
      const payload = result.data?.previewPlexCollectionPoster as
        | {
            image: string | null;
            error: string | null;
            errorReason: string | null;
          }
        | undefined;
      setPreview(payload?.image ?? null);
      setPreviewError(
        payload
          ? overlayPayloadError(payload.errorReason, payload.error, t)
          : result.error
            ? overlayErrorMessage(
                result.error,
                t,
                t("settings.collectionPosters.saveFailed"),
              )
            : null,
      );
    }, PREVIEW_DELAY_MS);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [client, list.subscriptionId, draft, logoVersion, t]);

  const update = (change: Partial<PosterDraft>) =>
    setDraft((current) => ({ ...current, ...change }));

  const save = async () => {
    setBusy(true);
    const result = await client
      .mutation(setPlexCollectionPosterMutation, {
        input: posterInput(list.subscriptionId, draft),
      })
      .toPromise();
    showStatus(
      result.error
        ? overlayErrorMessage(
            result.error,
            t,
            t("settings.collectionPosters.saveFailed"),
          )
        : t("settings.collectionPosters.saved"),
      { level: result.error ? "ERROR" : "SUCCESS" },
    );
    await onSaved();
    setBusy(false);
  };

  const upload = async (file: File | undefined) => {
    if (!file) {
      return;
    }
    if (file.size > limits.collectionLogoMaxBytes) {
      showStatus(t("settings.collectionPosters.logoTooLarge"), {
        level: "ERROR",
      });
      return;
    }
    setBusy(true);
    const result = await client
      .mutation(uploadPlexCollectionLogoMutation, {
        subscriptionId: list.subscriptionId,
        imageBase64: await fileBase64(file),
      })
      .toPromise();
    if (result.error) {
      showStatus(
        overlayErrorMessage(
          result.error,
          t,
          t("settings.collectionPosters.logoUploadFailed"),
        ),
        { level: "ERROR" },
      );
    } else {
      showStatus(t("settings.collectionPosters.logoUploaded"), {
        level: "SUCCESS",
      });
      update({ logoSource: "custom" });
      setLogoVersion((version) => version + 1);
      await onSaved();
    }
    setBusy(false);
  };

  return (
    <div id={idBase} className="flex flex-col gap-4 py-2 sm:flex-row">
      <div className="aspect-[2/3] w-32 shrink-0 overflow-hidden rounded-md bg-[var(--scry-inset)]">
        {preview ? (
          <img
            src={preview}
            alt={t("settings.collectionPosters.previewAlt", {
              name: list.name,
            })}
            className="h-full w-full object-cover"
          />
        ) : null}
      </div>
      <div className="min-w-0 flex-1 space-y-3">
        <div className="flex items-center justify-between gap-3">
          <span className="truncate text-[14px] font-medium text-[var(--scry-ink)]">
            {list.name}
          </span>
          <Checkbox
            id={`${idBase}-enabled`}
            size="large"
            aria-label={t("settings.collectionPosters.enabled")}
            checked={draft.enabled}
            disabled={busy}
            onCheckedChange={(checked) => update({ enabled: checked === true })}
          />
        </div>
        <div className="flex flex-wrap items-end gap-3">
          <div className="space-y-1">
            <Label htmlFor={`${idBase}-background`}>
              {t("settings.collectionPosters.background")}
            </Label>
            <ColorField
              id={`${idBase}-background`}
              label={t("settings.collectionPosters.background")}
              value={draft.background}
              disabled={busy}
              onChange={(background) =>
                update({ background: background.toUpperCase() })
              }
            />
          </div>
          <div className="min-w-[12rem] flex-1 space-y-1">
            <Label htmlFor={`${idBase}-label`}>
              {t("settings.collectionPosters.label")}
            </Label>
            <Input
              id={`${idBase}-label`}
              value={draft.text}
              maxLength={limits.collectionPosterTextMaxChars}
              placeholder={list.name}
              disabled={busy}
              onChange={(event) => update({ text: event.target.value })}
            />
          </div>
        </div>
        <p className="text-[12px] text-[var(--scry-muted)]">
          {t("settings.collectionPosters.labelHelp")}
        </p>
        <div className="space-y-1">
          <Label>{t("settings.collectionPosters.logoSource")}</Label>
          <RadioGroup
            id={`${idBase}-logo`}
            className="flex flex-wrap gap-4"
            value={draft.logoSource}
            disabled={busy}
            onValueChange={(value) =>
              update({ logoSource: value as LogoSource })
            }
          >
            {(["provider", "custom", "none"] as const).map((source) => (
              <label
                key={source}
                htmlFor={`${idBase}-logo-${source}`}
                className="flex items-center gap-2 text-[13px] text-[var(--scry-ink2)]"
              >
                <RadioGroupItem
                  id={`${idBase}-logo-${source}`}
                  value={source}
                  disabled={source === "provider" && !list.posterLogoAvailable}
                />
                {t(`settings.collectionPosters.logoSource.${source}`)}
              </label>
            ))}
          </RadioGroup>
          {!list.posterLogoAvailable ? (
            <p className="text-[12px] text-[var(--scry-muted)]">
              {t("settings.collectionPosters.noLogo")}
            </p>
          ) : null}
        </div>
        {draft.logoSource === "custom" ? (
          <div className="flex flex-wrap items-center gap-3">
            <input
              ref={fileInput}
              id={`${idBase}-logo-file`}
              type="file"
              accept={LOGO_TYPES}
              className="hidden"
              onChange={(event) => {
                const file = event.target.files?.[0];
                event.target.value = "";
                void upload(file);
              }}
            />
            <Button
              id={`${idBase}-logo-upload`}
              type="button"
              size="xs"
              variant="secondary"
              disabled={busy}
              onClick={() => fileInput.current?.click()}
            >
              {list.posterCustomLogo
                ? t("settings.collectionPosters.logoReplace")
                : t("settings.collectionPosters.logoUpload")}
            </Button>
            <span className="text-[12px] text-[var(--scry-muted)]">
              {list.posterCustomLogo
                ? t("settings.collectionPosters.logoHelp")
                : t("settings.collectionPosters.logoMissing")}
            </span>
          </div>
        ) : null}
        {previewError ? (
          <p className="text-[12.5px] text-destructive">{previewError}</p>
        ) : null}
        <Button
          id={`${idBase}-save`}
          type="button"
          size="xs"
          onClick={() => void save()}
          disabled={busy}
        >
          {t("settings.collectionPosters.save")}
        </Button>
      </div>
    </div>
  );
}

/** Collection posters for mirrored lists. Loads its own data. */
export function SettingsCollectionPosters() {
  const client = useClient();
  const t = useTranslate();
  const [lists, setLists] = React.useState<PosterList[] | null>(null);
  const [limits, setLimits] = React.useState<OverlayLimits | null>(null);
  // One list's poster editor is open at a time; its preview renders only then.
  const [openId, setOpenId] = React.useState<string | null>(null);

  const reload = React.useCallback(async () => {
    const result = await client
      .query(collectionPostersQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    if (result.error || !result.data?.overlayLimits) {
      setLists(null);
      return;
    }
    setLimits(result.data.overlayLimits as OverlayLimits);
    setLists(
      ((result.data?.plexCollectionLists ?? []) as PosterList[]).filter(
        (list) => list.enabled,
      ),
    );
  }, [client]);

  React.useEffect(() => {
    void reload();
  }, [reload]);

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: lists ?? NO_LISTS,
    recordId: posterListId,
    contents: (list) => ({
      name: list.name,
      entries: openMenuEntries(t, openId === list.subscriptionId, () =>
        setOpenId(list.subscriptionId),
      ),
    }),
  });

  if (lists === null || limits === null) {
    return null;
  }

  return (
    <Panel
      id="settings-collection-posters"
      title={t("settings.collectionPosters.title")}
      description={t("settings.collectionPosters.help")}
      actions={
        <Button asChild variant="secondary" size="sm">
          <Link
            id="settings-collection-posters-lists"
            to={buildListsPath("public")}
          >
            {t("nav.lists")}
          </Link>
        </Button>
      }
      flush
    >
      {lists.length === 0 ? (
        <p className="p-4 text-sm text-[var(--scry-muted3)]">
          {t("settings.collectionPosters.empty")}
        </p>
      ) : (
        <Table stacked id="settings-collection-posters-table" {...menuGesture}>
          <TableHeader>
            <TableRow>
              <TableHead>{t("settings.collectionPosters.list")}</TableHead>
              <TableHead className="w-[1%]">
                {t("settings.collectionPosters.poster")}
              </TableHead>
              <TableHead className="hidden w-[1%] sm:table-cell">
                {t("settings.collectionPosters.background")}
              </TableHead>
              <TableHead className="hidden md:table-cell">
                {t("settings.collectionPosters.label")}
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {lists.map((list) => {
              const open = openId === list.subscriptionId;
              return (
                <React.Fragment key={list.subscriptionId}>
                  <TableRow
                    data-ui="settings-table-row"
                    id={selectorId(
                      "settings-collection-posters-row",
                      list.subscriptionId,
                    )}
                    // An open list has nothing further to offer.
                    {...(open
                      ? undefined
                      : recordMenuItem(list.subscriptionId))}
                    className={cn("cursor-pointer", !open && RECORD_MENU_CLASS)}
                    onClick={() => setOpenId(open ? null : list.subscriptionId)}
                  >
                    <TableCell>
                      <div className="flex min-w-0 items-center gap-3">
                        <TableDisclosureButton
                          id={selectorId(
                            "settings-collection-posters-toggle",
                            list.subscriptionId,
                          )}
                          expanded={open}
                          aria-label={list.name}
                          onClick={(event) => {
                            event.stopPropagation();
                            setOpenId(open ? null : list.subscriptionId);
                          }}
                        />
                        <ProviderTile
                          provider={{
                            providerType: list.provider,
                            name: list.provider,
                            tile: null,
                          }}
                          size="sm"
                        />
                        <span className="truncate max-sm:whitespace-normal max-sm:[overflow-wrap:anywhere] text-[14px] font-semibold text-[var(--scry-ink)]">
                          {list.name}
                        </span>
                      </div>
                    </TableCell>
                    <TableCell
                      data-label={t("settings.collectionPosters.poster")}
                    >
                      <Badge tone={list.posterEnabled ? "positive" : "neutral"}>
                        {list.posterEnabled
                          ? t("settings.collectionPosters.on")
                          : t("settings.collectionPosters.off")}
                      </Badge>
                    </TableCell>
                    <TableCell
                      data-label={t("settings.collectionPosters.background")}
                      className="hidden sm:table-cell"
                    >
                      <span className="flex items-center gap-2">
                        <span
                          aria-hidden="true"
                          className="h-4 w-6 rounded border border-[var(--scry-border2)]"
                          style={{ backgroundColor: list.posterBackground }}
                        />
                        <span className="font-mono text-[12px] text-[var(--scry-muted)]">
                          {list.posterBackground}
                        </span>
                      </span>
                    </TableCell>
                    <TableCell
                      data-label={t("settings.collectionPosters.label")}
                      className="hidden truncate text-[13px] text-[var(--scry-ink2)] md:table-cell"
                    >
                      {list.posterText ?? list.name}
                    </TableCell>
                  </TableRow>
                  {open ? (
                    <TableRow className="hover:bg-transparent">
                      <TableCell colSpan={4}>
                        <CollectionPosterRow
                          list={list}
                          limits={limits}
                          onSaved={reload}
                        />
                      </TableCell>
                    </TableRow>
                  ) : null}
                </React.Fragment>
              );
            })}
          </TableBody>
        </Table>
      )}
      {itemMenu.element}
    </Panel>
  );
}
