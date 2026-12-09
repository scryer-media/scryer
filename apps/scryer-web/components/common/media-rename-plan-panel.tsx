import { ArrowDown } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import { ERROR_REASON_KEYS } from "@/lib/graphql/error-message";

export type MediaRenamePlanItem = {
  collectionId?: string | null;
  seriesMovieLinkIds?: string[];
  currentPath?: string | null;
  proposedPath?: string | null;
  normalizedFilename?: string | null;
  collision?: boolean;
  reasonCode?: string | null;
  writeAction?: string | null;
  sourceSizeBytes?: number | null;
  sourceMtimeUnixMs?: number | null;
};

export type MediaRenamePlan = {
  facet?: string;
  titleId?: string | null;
  template?: string;
  collisionPolicy?: string;
  missingMetadataPolicy?: string;
  fingerprint: string;
  total: number;
  renamable: number;
  noop: number;
  conflicts: number;
  errors: number;
  folderRepairs?: number;
  organizingFolderChanges?: number;
  namingContext?: {
    titleId: string;
    language: string;
    currentRelativePath: string | null;
    proposedRelativePath: string;
    organizingFolderChanged: boolean;
  }[];
  items: MediaRenamePlanItem[];
};

/**
 * Whether applying a plan would change anything: a file to rename, or a
 * title whose folder record is repaired although none of its files move.
 */
export function renamePlanHasWork(plan: {
  renamable: number;
  folderRepairs?: number;
}): boolean {
  return plan.renamable > 0 || (plan.folderRepairs ?? 0) > 0;
}

/** Rename plan item reasons that are not GraphQL error reasons. */
const RENAME_PLAN_REASON_KEYS: Readonly<Record<string, string>> = {
  quality_profile_names_unavailable:
    "rename.blocked.qualityProfileNamesUnavailable",
};

/** The copy for a blocked item's reason, or undefined for a code without one. */
function renamePlanReasonKey(
  reasonCode: string | null | undefined,
): string | undefined {
  if (!reasonCode) return undefined;
  return RENAME_PLAN_REASON_KEYS[reasonCode] ?? ERROR_REASON_KEYS[reasonCode];
}

/** What a rename would change: the summary and each file's old and new path. */
export function MediaRenamePlanDetails({
  plan,
  changesOnly = false,
}: {
  plan: MediaRenamePlan;
  /** Leaves out files and folders the rename would not touch. */
  changesOnly?: boolean;
}) {
  const t = useTranslate();
  const items = changesOnly
    ? plan.items.filter((item) => item.writeAction !== "noop")
    : plan.items;
  const namingContext = changesOnly
    ? plan.namingContext?.filter((context) => context.organizingFolderChanged)
    : plan.namingContext;

  return (
    <div className="space-y-3">
      <div className="text-sm text-muted-foreground">
        {t("rename.planSummary", {
          total: plan.total,
          renamable: plan.renamable,
          noop: plan.noop,
          conflicts: plan.conflicts,
          errors: plan.errors,
        })}
      </div>
      {namingContext?.length ? (
        <div className="space-y-2 rounded-lg border border-border p-3 text-sm">
          <p>
            {t("rename.organizingFolderChanges", {
              count: plan.organizingFolderChanges ?? 0,
            })}
          </p>
          {namingContext.map((context) => (
            <div key={context.titleId} className="break-all">
              <p className="text-muted-foreground">
                {t("rename.namingLanguage", { language: context.language })}
              </p>
              <p className="font-[family-name:var(--font-code)] text-xs">
                {context.currentRelativePath ?? "—"}
              </p>
              <ArrowDown aria-hidden className="my-1 h-3 w-3" />
              <p className="font-[family-name:var(--font-code)] text-xs">
                {context.proposedRelativePath}
              </p>
            </div>
          ))}
        </div>
      ) : null}
      {items.length > 0 ? (
        <div className="max-h-96 overflow-auto rounded-lg border border-border">
          <ul className="text-sm">
            {items.map((item, index) => (
              <li
                key={`${item.collectionId ?? "none"}-${item.currentPath ?? ""}-${index}`}
                className="border-t border-border px-3 py-2 first:border-t-0"
              >
                {/* Shrink-wrapping the pair keeps the arrow centered on the
                  paths themselves, not the whole row. */}
                <div className="flex w-fit max-w-full flex-col items-start">
                  <span className="sr-only">{t("rename.currentPath")}</span>
                  <div
                    data-ui="media-rename-plan-current-path"
                    className="break-all font-[family-name:var(--font-code)] text-xs text-muted-foreground"
                  >
                    {item.currentPath || "—"}
                  </div>
                  <ArrowDown
                    aria-hidden
                    className="my-1 h-3.5 w-3.5 self-center text-[var(--scry-accent-text)]"
                  />
                  <span className="sr-only">{t("rename.proposedPath")}</span>
                  <div
                    data-ui="media-rename-plan-proposed-path"
                    className="break-all font-[family-name:var(--font-code)] text-xs text-card-foreground"
                  >
                    {item.proposedPath ?? "—"}
                  </div>
                </div>
                {/* A blocked item names why, from its reason code; unknown
                  codes stay silent rather than showing server text. */}
                {(() => {
                  const blockedReasonKey =
                    item.writeAction === "error"
                      ? renamePlanReasonKey(item.reasonCode)
                      : undefined;
                  return blockedReasonKey ? (
                    <p
                      data-ui="media-rename-plan-blocked-reason"
                      className="mt-1 text-xs text-[var(--scry-warning-text)]"
                    >
                      {t(blockedReasonKey)}
                    </p>
                  ) : null;
                })()}
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </div>
  );
}

export function MediaRenamePlanPanel({
  plan,
  applying,
  applyDisabled,
  onApply,
  onCancel,
  applyButtonId,
}: {
  plan: MediaRenamePlan;
  applying: boolean;
  applyDisabled: boolean;
  onApply: () => void;
  // Omit to render the plan without a way to dismiss it.
  onCancel?: () => void;
  applyButtonId?: string;
}) {
  const t = useTranslate();

  return (
    <div
      id={applyButtonId ? `${applyButtonId}-plan` : undefined}
      className="mt-3 space-y-3"
    >
      <MediaRenamePlanDetails plan={plan} />
      <div className="flex justify-end gap-2">
        {onCancel ? (
          <Button
            id={applyButtonId ? `${applyButtonId}-cancel` : undefined}
            data-ui="media-rename-plan-cancel"
            size="sm"
            type="button"
            variant="outline"
            onClick={onCancel}
            disabled={applying}
          >
            {t("label.cancel")}
          </Button>
        ) : null}
        <Button
          id={applyButtonId}
          size="sm"
          type="button"
          onClick={onApply}
          disabled={applyDisabled}
        >
          {applying ? t("rename.applying") : t("rename.applyButton")}
        </Button>
      </div>
    </div>
  );
}
