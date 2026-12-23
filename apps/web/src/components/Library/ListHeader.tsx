import type { FC, ReactNode } from "react";
import { LuChevronLeft } from "react-icons/lu";
import { useLocation, useNavigate } from "react-router-dom";

type ListHeaderProps = {
  title: string;
  /** For example how many there are. */
  detail?: ReactNode;
  /** Where the arrow beside the title goes when there is no screen before this one. */
  back?: string;
  children?: ReactNode;
  /** The screen of a tab. Smaller windows show the tab alone, without a title and buttons. */
  top?: boolean;
};

export const ListHeader: FC<ListHeaderProps> = ({ title, detail, back, children, top }) => (
  <header
    className={`mb-3 flex min-h-9 flex-wrap items-center gap-x-3 gap-y-2 ${top ? "max-xl:sr-only" : ""}`}
  >
    {back && <BackButton to={back} />}
    <div className="mr-auto flex min-w-0 flex-wrap items-baseline gap-x-2.5">
      <h1 className="page-heading">{title}</h1>
      {detail && <p className="text-muted">{detail}</p>}
    </div>
    {top ? <div className="contents max-xl:hidden">{children}</div> : children}
  </header>
);

export const BackButton: FC<{ to: string; className?: string }> = ({ to, className }) => {
  const navigate = useNavigate();
  const { key } = useLocation();
  // The first screen of a visit has this key.
  const isFirst = key === "default";
  return (
    <button
      type="button"
      className={`icon-button -ml-2 ${className ?? ""}`}
      aria-label="Back"
      onClick={() => (isFirst ? navigate(to) : navigate(-1))}
    >
      <LuChevronLeft />
    </button>
  );
};
