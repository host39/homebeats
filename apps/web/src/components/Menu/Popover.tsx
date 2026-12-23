import { swipeDown } from "@web/components/Dialog/swipeDown";
import { type FC, type HTMLAttributes, type ReactNode, useId, useRef } from "react";

type PopoverProps = {
  label: string;
  icon: ReactNode;
  /** The size it takes, to find a place for it before it shows. */
  width: number;
  height: number;
  panel?: HTMLAttributes<HTMLDivElement>;
  children: ReactNode;
};

const GAP = 4;
const EDGE = 8;

/** An icon that opens a small panel next to it. On a phone the panel is a sheet at the bottom. */
export const Popover: FC<PopoverProps> = ({ label, icon, width, height, panel, children }) => {
  const id = useId();
  const button = useRef<HTMLButtonElement>(null);
  const popover = useRef<HTMLDivElement>(null);

  const place = () => {
    const anchor = button.current?.getBoundingClientRect();
    if (!anchor || !popover.current) return;
    const { style } = popover.current;
    const below = anchor.bottom + GAP + height < window.innerHeight;
    style.top = `${below ? anchor.bottom + GAP : Math.max(EDGE, anchor.top - height - GAP)}px`;
    style.left = `${Math.max(EDGE, anchor.right - width)}px`;
  };

  return (
    <>
      <button
        ref={button}
        type="button"
        className="icon-button"
        aria-label={label}
        title={label}
        aria-haspopup={panel?.role === "menu" ? "menu" : "dialog"}
        popoverTarget={id}
        onClick={place}
      >
        {icon}
      </button>
      <div
        ref={popover}
        id={id}
        popover="auto"
        role="dialog"
        aria-label={label}
        style={{ width }}
        className="popover-panel fixed inset-auto m-0 p-4"
        {...swipeDown(() => popover.current?.hidePopover())}
        {...panel}
      >
        <span aria-hidden className="sheet-grip" />
        {children}
      </div>
    </>
  );
};
