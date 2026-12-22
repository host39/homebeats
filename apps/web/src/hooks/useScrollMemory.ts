import { useCallback, useRef } from "react";
import { useLocation } from "react-router-dom";

/** Remembers how far each visited screen was scrolled, for going back. Put it on the scroller. */
export function useScrollMemory() {
  const { key } = useLocation();
  const places = useRef(new Map<string, number>());
  return useCallback(
    (element: HTMLElement | null) => {
      if (!element) return;
      element.scrollTop = places.current.get(key) ?? 0;
      const remember = () => places.current.set(key, element.scrollTop);
      element.addEventListener("scroll", remember, { passive: true });
      return () => element.removeEventListener("scroll", remember);
    },
    [key]
  );
}
