import * as React from "react";

/** An element's width in whole pixels, kept current; null until measured. */
export function useMeasuredElementWidth<TElement extends HTMLElement>() {
  const [element, setElement] = React.useState<TElement | null>(null);
  const [width, setWidth] = React.useState<number | null>(null);
  const ref = React.useCallback((node: TElement | null) => {
    setElement(node);
  }, []);

  React.useLayoutEffect(() => {
    if (typeof window === "undefined") {
      return;
    }

    if (!element) {
      setWidth(null);
      return;
    }

    const updateWidth = () => {
      const nextWidth = Math.round(element.getBoundingClientRect().width);
      setWidth((current) => (current === nextWidth ? current : nextWidth));
    };

    updateWidth();
    if (typeof ResizeObserver === "undefined") {
      window.addEventListener("resize", updateWidth);
      return () => window.removeEventListener("resize", updateWidth);
    }

    const observer = new ResizeObserver(updateWidth);
    observer.observe(element);
    return () => observer.disconnect();
  }, [element]);

  return [ref, width] as const;
}
