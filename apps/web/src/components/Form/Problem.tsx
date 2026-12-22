import type { FC } from "react";

/** What went wrong, read out by screen readers when it appears. */
export const Problem: FC<{ text: string | null | undefined }> = ({ text }) => (
  <p role="alert" className="mt-3 text-sm text-danger empty:hidden">
    {text}
  </p>
);
