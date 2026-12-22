import { useInfiniteQuery } from "@tanstack/react-query";
import type { Page } from "@web/api/library";
import { useCallback, useRef } from "react";

const PAGE = 100;

/** A long list that loads page by page. Put `more` on an element below the list. */
export function usePages<T>(
  queryKey: unknown[],
  fetchPage: (page: Page) => Promise<{ items: T[]; total: number }>
) {
  const { data, error, isPending, hasNextPage, fetchNextPage, refetch } = useInfiniteQuery({
    queryKey,
    queryFn: ({ pageParam }) => fetchPage({ limit: PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: (last, pages) => {
      const loaded = pages.reduce((sum, page) => sum + page.items.length, 0);
      return last.items.length > 0 && loaded < last.total ? loaded : undefined;
    },
  });
  const observer = useRef<IntersectionObserver>(undefined);
  const more = useCallback(
    (element: HTMLElement | null) => {
      observer.current?.disconnect();
      if (!element || !hasNextPage) return;
      observer.current = new IntersectionObserver(
        (entries) => {
          if (entries.some((entry) => entry.isIntersecting)) void fetchNextPage();
        },
        { rootMargin: "800px" }
      );
      observer.current.observe(element);
    },
    [hasNextPage, fetchNextPage]
  );
  return {
    data,
    items: data?.pages.flatMap((page) => page.items) ?? [],
    total: data?.pages[0]?.total ?? 0,
    error,
    isPending,
    refetch,
    more,
  };
}
