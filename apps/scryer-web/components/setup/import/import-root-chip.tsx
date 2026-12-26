import { useRef, type CSSProperties, type DragEvent } from "react";
import {
  ArrowLeftRight,
  ArrowRight,
  FolderInput,
  FolderOpen,
  GripVertical,
  X,
} from "lucide-react";

import { IconButton } from "@/components/ui/icon-button";
import {
  effectiveRootPath,
  isRootRemapped,
  type ImportRoot,
} from "@/lib/hooks/use-external-import-setup";
import { cn } from "@/lib/utils";

import { ImportInstancePill } from "./import-instance-pill";

interface ImportRootChipProps {
  root: ImportRoot;
  variant: "tray" | "library";
  invalid?: boolean;
  onRemap?: () => void;
  onAssign?: () => void;
  onRemoveManual?: () => void;
  onBrowseManual?: () => void;
  draggable?: boolean;
  onDragStart?: (e: DragEvent) => void;
  onDragEnd?: (e: DragEvent) => void;
  t: (key: string, values?: Record<string, unknown>) => string;
}

const MONO: CSSProperties = {
  fontFamily: "var(--font-code)",
};

/** The path's place in the chip: on a phone, a line of its own at the end. */
const PATH_REGION_CLASS =
  "inline-flex min-w-0 items-center max-sm:order-last max-sm:basis-full";

/** One line, cut to fit; on a phone the whole path, wrapped anywhere. */
const PATH_TEXT_CLASS =
  "truncate max-sm:whitespace-normal max-sm:[overflow-wrap:anywhere]";

/**
 * Draggable source-root chip. Two variants:
 *  - "tray": the Source Roots tray chip (taller, full provenance display).
 *  - "library": the compact chip shown inside a library card's drop body.
 * Detected roots show their effective Scryer path (struck-through provenance
 * when remapped) and a Remap control; manual roots show an editable path input
 * and a delete button (no Remap).
 */
export function ImportRootChip({
  root,
  variant,
  invalid,
  onRemap,
  onAssign,
  onRemoveManual,
  onBrowseManual,
  draggable,
  onDragStart,
  onDragEnd,
  t,
}: ImportRootChipProps) {
  const library = variant === "library";
  const remapped = isRootRemapped(root);
  const effective = effectiveRootPath(root);
  const pathTitle = remapped
    ? `${t("setup.provenanceSource")}: ${root.arrRootPath}  →  ${t("setup.provenanceScryer")}: ${effective}`
    : effective;
  const blockDragRef = useRef(false);

  return (
    <span
      data-rootchip
      data-slot="import-root-chip"
      data-root-kind={root.kind}
      data-root-path={effective}
      data-root-variant={variant}
      aria-label={`${root.instanceLabel} ${effective}`}
      draggable={draggable}
      onPointerDownCapture={(e) => {
        blockDragRef.current = Boolean(
          (e.target as HTMLElement).closest(
            "button, input, textarea, select, a, [role='button']",
          ),
        );
      }}
      onPointerUpCapture={() => {
        blockDragRef.current = false;
      }}
      onPointerCancelCapture={() => {
        blockDragRef.current = false;
      }}
      onDragStart={(e) => {
        if (blockDragRef.current) {
          e.preventDefault();
          return;
        }
        onDragStart?.(e);
      }}
      onDragEnd={(e) => {
        blockDragRef.current = false;
        onDragEnd?.(e);
      }}
      className={cn(
        "inline-flex items-center py-0 pl-0.5 pr-2 max-sm:h-auto max-sm:flex-wrap max-sm:gap-y-2 max-sm:py-1.5",
        library ? "h-9 gap-x-[7px]" : "h-10 gap-x-2",
      )}
      style={{
        borderRadius: library ? 10 : 11,
        background: "var(--scry-bg)",
        border: "1px solid var(--scry-border2)",
        maxWidth: "100%",
        cursor: draggable ? "grab" : undefined,
        userSelect: "none",
      }}
    >
      {/* The grip is a visual cue; the full non-interactive chip surface drags. */}
      {draggable ? (
        <span
          data-root-drag-handle
          data-root-kind={root.kind}
          data-root-path={effective}
          data-root-variant={variant}
          aria-hidden
          style={{
            display: "inline-flex",
            alignItems: "center",
            justifyContent: "center",
            width: library ? 20 : 22,
            alignSelf: "stretch",
            cursor: draggable ? "grab" : "default",
            color: "var(--scry-faint3)",
            flex: "none",
          }}
        >
          <GripVertical size={library ? 13 : 14} />
        </span>
      ) : null}

      {/* Click-to-assign remains available even when native dragging is enabled. */}
      <IconButton
        type="button"
        label={
          library ? t("setup.moveToAnotherLibrary") : t("setup.assignToLibrary")
        }
        onClick={onAssign}
        tone="accent"
        className={
          library
            ? "h-[30px] w-[30px] flex-none rounded-[8px]"
            : "h-8 w-8 flex-none rounded-[8px]"
        }
      >
        <FolderInput className={library ? "h-[15px] w-[15px]" : "h-4 w-4"} />
      </IconButton>

      {/* Instance pill */}
      <ImportInstancePill
        kind={root.kind}
        label={root.instanceLabel}
        title={root.instanceLabel}
        size={library ? "sm" : "md"}
        showDot={root.kind === "manual"}
      />

      {/* Path region */}
      {root.manual ? (
        <ManualPathRegion
          value={root.arrRootPath}
          invalid={invalid}
          onBrowse={onBrowseManual}
          onRemove={onRemoveManual}
          t={t}
        />
      ) : library ? (
        <span
          title={pathTitle}
          className={cn(PATH_REGION_CLASS, "flex-1 gap-1 max-sm:px-1.5")}
        >
          {remapped ? (
            <ArrowLeftRight
              size={11}
              style={{ color: "var(--scry-accent-text)", flex: "none" }}
            />
          ) : null}
          <span
            className={PATH_TEXT_CLASS}
            style={{
              ...MONO,
              fontSize: 12,
              color: remapped ? "var(--scry-accent-text)" : "var(--scry-ink2)",
            }}
          >
            {effective}
          </span>
        </span>
      ) : (
        <span
          title={pathTitle}
          className={cn(
            PATH_REGION_CLASS,
            "gap-[5px] max-sm:flex-wrap max-sm:px-1.5",
          )}
        >
          {remapped ? (
            <>
              <span
                className={PATH_TEXT_CLASS}
                style={{
                  ...MONO,
                  fontSize: 11.5,
                  color: "var(--scry-faint3)",
                  textDecoration: "line-through",
                  textDecorationColor: "var(--scry-faint4)",
                }}
              >
                {root.arrRootPath}
              </span>
              <ArrowRight
                size={12}
                style={{ color: "var(--scry-accent-text)", flex: "none" }}
              />
              <span
                className={PATH_TEXT_CLASS}
                style={{
                  ...MONO,
                  fontSize: 13,
                  color: "var(--scry-accent-text)",
                }}
              >
                {effective}
              </span>
            </>
          ) : (
            <span
              className={PATH_TEXT_CLASS}
              style={{
                ...MONO,
                fontSize: 13,
                color: "var(--scry-ink2)",
              }}
            >
              {effective}
            </span>
          )}
        </span>
      )}

      {/* Remap button — detected roots only */}
      {!root.manual ? (
        <button
          type="button"
          title={t("setup.remap")}
          className="touch-target max-sm:ml-auto"
          onClick={onRemap}
          style={{
            display: "inline-flex",
            alignItems: "center",
            justifyContent: "center",
            height: library ? 28 : 26,
            padding: library ? "0 11px" : "0 10px",
            borderRadius: library ? 8 : 7,
            fontSize: 12,
            fontWeight: 600,
            cursor: "pointer",
            flex: "none",
            background: invalid
              ? "var(--scry-danger-bg-strong)"
              : remapped
                ? "rgba(var(--scry-accent-rgb), 0.1)"
                : "transparent",
            border: `1px solid ${
              invalid
                ? "var(--scry-danger-border-strong)"
                : remapped
                  ? "var(--scry-baccent)"
                  : "var(--scry-border2)"
            }`,
            color: invalid
              ? "var(--scry-danger-text-soft)"
              : remapped
                ? "var(--scry-accent-text)"
                : "var(--scry-faint)",
          }}
        >
          {t("setup.remap")}
        </button>
      ) : null}
    </span>
  );
}

function ManualPathRegion({
  value,
  invalid,
  onBrowse,
  onRemove,
  t,
}: {
  value: string;
  invalid?: boolean;
  onBrowse?: () => void;
  onRemove?: () => void;
  t: (key: string, values?: Record<string, unknown>) => string;
}) {
  return (
    <>
      {/* Folder-browser trigger — manual roots are chosen, never typed. */}
      <button
        type="button"
        onClick={onBrowse}
        className={cn(
          "touch-target h-7 max-w-[220px] text-left max-sm:mx-1.5 max-sm:h-auto max-sm:min-h-10 max-sm:max-w-none max-sm:py-1.5",
          PATH_REGION_CLASS,
        )}
        aria-label={t("setup.manualRootPathAria")}
        aria-invalid={invalid || undefined}
        title={value || t("setup.chooseFolder")}
        style={{
          ...MONO,
          gap: 6,
          paddingInline: 9,
          borderRadius: 7,
          border: `1px solid ${invalid ? "var(--scry-baccent)" : "var(--scry-border2)"}`,
          background: "var(--scry-page2)",
          color: value ? "var(--scry-ink2)" : "var(--scry-faint)",
          fontSize: 12.5,
          cursor: "pointer",
        }}
      >
        <FolderOpen
          size={13}
          style={{ flex: "none", color: "var(--scry-faint)" }}
        />
        <span className={PATH_TEXT_CLASS}>
          {value || t("setup.chooseFolder")}
        </span>
      </button>
      <span className="inline-flex max-sm:ml-auto">
        <IconButton
          type="button"
          label={t("setup.removeSourceRoot")}
          onClick={onRemove}
          appearance="ghost"
          tone="delete"
          className="h-6 w-6 flex-none rounded-[7px] text-[var(--scry-faint)] hover:text-[var(--scry-danger-text-soft)]"
        >
          <X className="h-3.5 w-3.5" />
        </IconButton>
      </span>
    </>
  );
}
