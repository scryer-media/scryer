import { Fragment, type ComponentType, type ReactNode } from "react";
import { ChevronRight } from "lucide-react";
import { cn } from "@/lib/utils";

type PageHeaderProps = {
  /** Breadcrumb trail, root first. The page's own name is added after it. */
  trail: ReactNode[];
  /** The last breadcrumb, when it differs from the title. */
  crumb?: ReactNode;
  icon: ComponentType<{ className?: string }>;
  title: ReactNode;
  /** Badges set beside the title. */
  badges?: ReactNode;
  description?: ReactNode;
  /** Controls at the right of the title row. */
  actions?: ReactNode;
  className?: string;
};

/** The breadcrumb, icon and title that open every page. */
export function PageHeader({
  trail,
  crumb,
  icon: Icon,
  title,
  badges,
  description,
  actions,
  className,
}: PageHeaderProps) {
  return (
    <div className={cn("mb-6", className)}>
      <div className="mb-4 flex flex-wrap items-center gap-1.5 text-[12.5px] text-[var(--scry-faint)]">
        {trail.map((item, index) => (
          <Fragment key={index}>
            <span>{item}</span>
            <ChevronRight className="h-3.5 w-3.5" />
          </Fragment>
        ))}
        <span className="font-semibold text-[var(--scry-accent-text)]">
          {crumb ?? title}
        </span>
      </div>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex min-w-0 items-center gap-4">
          <div className="flex h-[46px] w-[46px] shrink-0 items-center justify-center rounded-[13px] border border-[var(--scry-baccent)] bg-[linear-gradient(135deg,rgba(var(--scry-accent-rgb),0.35),rgba(123,91,255,0.22))] text-[var(--scry-accent-text)]">
            <Icon className="h-[23px] w-[23px]" />
          </div>
          <div className="min-w-0">
            <h1 className="flex flex-wrap items-center gap-2.5 text-[25px] font-bold tracking-normal text-[var(--scry-ink2)]">
              {title}
              {badges}
            </h1>
            {description != null ? (
              <p className="mt-1 max-w-[640px] text-[13.5px] text-[var(--scry-muted)]">
                {description}
              </p>
            ) : null}
          </div>
        </div>
        {actions != null ? (
          <div className="ml-auto flex shrink-0 flex-wrap items-center gap-2.5">
            {actions}
          </div>
        ) : null}
      </div>
    </div>
  );
}
