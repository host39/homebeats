import type { FC } from "react";
import { LuLoaderCircle } from "react-icons/lu";

export const DefaultLoading: FC = () => (
  <p role="status" className="flex items-center justify-center gap-2 py-16 text-sm text-muted">
    <LuLoaderCircle className="animate-spin" aria-hidden />
    Loading
  </p>
);
