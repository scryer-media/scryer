import { Check } from "lucide-react";

interface SetupProgressBarProps {
  currentStep: number;
  stepLabels: string[];
  onStepClick?: (stepIndex: number) => void;
}

export function SetupProgressBar({
  currentStep,
  stepLabels,
  onStepClick,
}: SetupProgressBarProps) {
  return (
    <div>
      <div className="flex flex-wrap items-center justify-center gap-2">
        {stepLabels.map((label, index) => {
          const isComplete = index < currentStep;
          const isCurrent = index === currentStep;
          const isClickable = isComplete && onStepClick != null;

          const node = (
            <div className="flex items-center gap-1.5">
              <div
                className={`flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-xs font-semibold ${
                  isComplete
                    ? "text-primary-foreground"
                    : isCurrent
                      ? "border border-[var(--scry-baccent)] bg-[rgba(var(--scry-accent-rgb),0.14)] text-[var(--scry-accent-text)]"
                      : "bg-[var(--scry-chip)] text-[var(--scry-muted2)]"
                }`}
                style={
                  isComplete
                    ? { backgroundImage: "var(--scry-accent-grad)" }
                    : undefined
                }
              >
                {isComplete ? <Check className="h-3.5 w-3.5" /> : index + 1}
              </div>
              {/* Below a desktop width only the current step is named, so the bar
                fits; on a phone that name goes under the row. */}
              <span
                className={`whitespace-nowrap text-xs ${
                  isCurrent ? "max-sm:sr-only" : "max-xl:sr-only"
                } ${
                  isCurrent
                    ? "font-semibold text-[var(--scry-ink2)]"
                    : isComplete
                      ? "text-[var(--scry-text2)]"
                      : "text-[var(--scry-muted)]"
                }`}
              >
                {label}
              </span>
            </div>
          );

          return (
            <div key={label} className="flex items-center gap-1 sm:gap-2">
              {index > 0 && (
                <div
                  className="h-px w-3 rounded-full max-sm:hidden"
                  style={{
                    background: isComplete
                      ? "var(--scry-accent)"
                      : "var(--scry-border2)",
                  }}
                />
              )}
              {isClickable ? (
                <button
                  type="button"
                  onClick={() => onStepClick(index)}
                  className="touch-target cursor-pointer rounded-full transition-opacity hover:opacity-80 focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-baccent)]"
                >
                  {node}
                </button>
              ) : (
                <div aria-current={isCurrent ? "step" : undefined}>{node}</div>
              )}
            </div>
          );
        })}
      </div>
      <p
        aria-hidden
        className="mt-2 text-center text-xs font-semibold text-[var(--scry-ink2)] sm:hidden"
      >
        {stepLabels[currentStep]}
      </p>
    </div>
  );
}
