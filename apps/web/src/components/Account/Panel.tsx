import { type FC, type ReactNode, useId } from "react";

type PanelProps = { title: string; about?: ReactNode; children: ReactNode };

/** One group of settings. */
export const Panel: FC<PanelProps> = ({ title, about, children }) => {
  const heading = useId();
  return (
    <section className="mb-9" aria-labelledby={heading}>
      <h2 id={heading} className="section-heading">
        {title}
      </h2>
      {about && <p className="mt-0.5 text-muted">{about}</p>}
      <div className="mt-3">{children}</div>
    </section>
  );
};
