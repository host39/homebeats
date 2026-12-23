import type { FC, ReactNode } from "react";

type PanesProps = {
  /** The list on the left. */
  list: ReactNode;
  /** What was picked from it, or nothing. A small window shows one of the two. */
  children: ReactNode;
  /** Shown beside the list until something is picked. */
  hint?: string;
};

/** A list and what is picked from it, side by side where there is room. Each scrolls alone. */
export const Panes: FC<PanesProps> = ({ list, children, hint }) => (
  <div className="xl:-mx-6 xl:-my-4 xl:flex xl:h-[calc(100%+2rem)]">
    <div
      className={`xl:block xl:w-72 xl:shrink-0 xl:overflow-y-auto xl:border-r xl:border-line xl:py-4 xl:pr-3 xl:pl-6 ${children ? "hidden" : ""}`}
    >
      {list}
    </div>
    <div className="@container min-w-0 xl:flex-1 xl:overflow-y-auto xl:px-6 xl:py-4">
      {children || <p className="hidden py-16 text-center text-muted xl:block">{hint}</p>}
    </div>
  </div>
);
