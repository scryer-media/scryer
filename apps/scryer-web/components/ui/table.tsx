import * as React from "react";
import { cn } from "@/lib/utils";
import {
  STACKED_BODY_CLASS,
  STACKED_CELL_CLASS,
  STACKED_HEADER_CLASS,
  STACKED_LEAD_CELL_CLASS,
  STACKED_ROW_CLASS,
  STACKED_SPAN_CELL_CLASS,
  STACKED_TABLE_CLASS,
  STACKED_WIDE_CELL_CLASS,
} from "@/lib/utils/panel-styles";

/** Whether the nearest table stacks its rows on phones. */
const StackedTableContext = React.createContext(false);

type TableOverflow = "auto" | "clip" | "visible";
type TableLayout = "auto" | "fixed";
type TableDensity = "default" | "dense";

type TableProps = React.TableHTMLAttributes<HTMLTableElement> & {
  wrapperClassName?: string;
  overflow?: TableOverflow;
  layout?: TableLayout;
  density?: TableDensity;
  /**
   * On phones, show each row as a block with one line per cell. A cell's
   * `data-label` names it there; a cell without one takes the whole line, which
   * suits the record's name and its actions.
   */
  stacked?: boolean;
};

function Table({
  className,
  wrapperClassName,
  overflow = "auto",
  layout = "auto",
  density = "default",
  stacked = false,
  ...props
}: TableProps) {
  const overflowClass =
    overflow === "clip"
      ? "overflow-x-hidden"
      : overflow === "visible"
        ? "overflow-visible"
        : "overflow-x-auto";

  return (
    <StackedTableContext.Provider value={stacked}>
      <div
        data-slot="table-wrapper"
        className={cn("relative w-full", overflowClass, wrapperClassName)}
      >
        <table
          data-slot="table"
          data-density={density}
          data-layout={layout}
          data-stacked={stacked ? "" : undefined}
          className={cn(
            "w-full caption-bottom",
            density === "dense" ? "text-[13px]" : "text-sm",
            layout === "fixed" && "table-fixed",
            stacked && STACKED_TABLE_CLASS,
            className,
          )}
          {...props}
        />
      </div>
    </StackedTableContext.Provider>
  );
}

function TableHeader({
  className,
  ...props
}: React.HTMLAttributes<HTMLTableSectionElement>) {
  const stacked = React.useContext(StackedTableContext);
  return (
    <thead
      data-slot="table-header"
      className={cn(
        "[&_tr]:border-b",
        stacked && STACKED_HEADER_CLASS,
        className,
      )}
      {...props}
    />
  );
}

function TableBody({
  className,
  ...props
}: React.HTMLAttributes<HTMLTableSectionElement>) {
  const stacked = React.useContext(StackedTableContext);
  return (
    <tbody
      data-slot="table-body"
      className={cn(
        "[&_tr:last-child]:border-0",
        stacked && STACKED_BODY_CLASS,
        className,
      )}
      {...props}
    />
  );
}

function TableRow({ className, ...props }: React.ComponentProps<"tr">) {
  const stacked = React.useContext(StackedTableContext);
  return (
    <tr
      data-slot="table-row"
      className={cn(
        "border-b border-border transition-colors",
        stacked && STACKED_ROW_CLASS,
        className,
      )}
      {...props}
    />
  );
}

function TableHead({
  className,
  ...props
}: React.ThHTMLAttributes<HTMLTableHeaderCellElement>) {
  return (
    <th
      data-slot="table-head"
      className={cn(
        "h-11 px-3 text-left align-middle font-medium text-foreground bg-muted border-b border-border",
        className,
      )}
      {...props}
    />
  );
}

type TableCellProps = React.TdHTMLAttributes<HTMLTableCellElement> & {
  /**
   * How the cell lies in a stacked row: its name beside the value ("line"),
   * its name above a value that needs the width ("wide"), or a small control
   * in front of the record's name ("lead").
   */
  stack?: "line" | "wide" | "lead";
};

function stackedCellClass(
  stack: NonNullable<TableCellProps["stack"]>,
  labelled: boolean,
) {
  if (stack === "lead") return STACKED_LEAD_CELL_CLASS;
  if (!labelled) return STACKED_SPAN_CELL_CLASS;
  return stack === "wide" ? STACKED_WIDE_CELL_CLASS : STACKED_CELL_CLASS;
}

function TableCell({ className, stack = "line", ...props }: TableCellProps) {
  const stacked = React.useContext(StackedTableContext);
  const labelled =
    (props as { "data-label"?: string })["data-label"] !== undefined;
  return (
    <td
      data-slot="table-cell"
      className={cn(
        "px-3 py-2 align-middle",
        stacked && stackedCellClass(stack, labelled),
        className,
      )}
      {...props}
    />
  );
}

function TableCheckboxHead({
  className,
  ...props
}: React.ThHTMLAttributes<HTMLTableHeaderCellElement>) {
  return (
    <TableHead
      data-slot="table-checkbox-head"
      className={cn("w-12 px-2 text-center", className)}
      {...props}
    />
  );
}

function TableCheckboxCell({
  className,
  ...props
}: React.TdHTMLAttributes<HTMLTableCellElement>) {
  return (
    <TableCell
      data-slot="table-checkbox-cell"
      stack="lead"
      className={cn("w-12 px-2 text-center", className)}
      {...props}
    />
  );
}

function TableActionsHead({
  className,
  ...props
}: React.ThHTMLAttributes<HTMLTableHeaderCellElement>) {
  return (
    <TableHead
      data-slot="table-actions-head"
      className={cn("w-32 px-3 text-center", className)}
      {...props}
    />
  );
}

function TableActionsCell({
  className,
  ...props
}: React.TdHTMLAttributes<HTMLTableCellElement>) {
  return (
    <TableCell
      data-slot="table-actions-cell"
      className={cn("w-32 px-3 text-center", className)}
      {...props}
    />
  );
}

function TableCodeCell({
  className,
  ...props
}: React.TdHTMLAttributes<HTMLTableCellElement>) {
  return (
    <TableCell
      data-slot="table-code-cell"
      className={cn(
        "whitespace-nowrap font-[family-name:var(--font-code)] tabular-nums",
        className,
      )}
      {...props}
    />
  );
}

export {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableCheckboxCell,
  TableCheckboxHead,
  TableCodeCell,
  TableHead,
  TableHeader,
  TableRow,
};
