import { Popover } from "@web/components/Menu/Popover";
import type { FC, KeyboardEvent, ReactNode } from "react";
import { LuEllipsis } from "react-icons/lu";
import { Link } from "react-router-dom";

export type MenuItem = {
  label: string;
  icon: ReactNode;
  /** What it does, or where it goes. */
  action: (() => void) | string;
  className?: string;
  /** Below a line, away from the others. */
  apart?: boolean;
};

const WIDTH = 232;
const ITEM_HEIGHT = 44;
const HEADER_HEIGHT = 64;
const ITEM_CLASSES =
  "flex min-h-11 w-full items-center gap-3.5 rounded-md px-3 text-left text-sm font-normal text-fg hover:bg-hover focus:bg-hover focus:outline-none max-sm:min-h-13 max-sm:gap-4 max-sm:text-[15px] [&>svg]:shrink-0 [&>svg]:text-lg max-sm:[&>svg]:text-2xl";

type MenuProps = {
  label: string;
  items: MenuItem[];
  /** Shown above the items. */
  header?: ReactNode;
};

/** The arrow keys go from item to item. */
function step(event: KeyboardEvent<HTMLElement>): void {
  const by = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  if (!by) return;
  event.preventDefault();
  const choices = [...event.currentTarget.querySelectorAll<HTMLElement>("[role=menuitem]")];
  const at = choices.indexOf(document.activeElement as HTMLElement);
  choices[(at + by + choices.length) % choices.length]?.focus();
}

/** A button with a list of actions. */
export const Menu: FC<MenuProps> = ({ label, items, header }) => (
  <Popover
    label={label}
    icon={<LuEllipsis />}
    width={WIDTH}
    height={items.length * ITEM_HEIGHT + (header ? HEADER_HEIGHT : 0) + 16}
    panel={{
      role: "menu",
      tabIndex: -1,
      className: "popover-panel fixed inset-auto m-0 p-1.5",
      onKeyDown: step,
      onToggle: (event) => {
        if (event.newState !== "open") return;
        event.currentTarget.querySelector<HTMLElement>("[role=menuitem]")?.focus();
      },
    }}
  >
    {header}
    {items.map(({ label: text, icon, action, className = "", apart }) => {
      const classes = `${ITEM_CLASSES} ${className} ${apart ? "relative mt-3 before:absolute before:inset-x-0 before:-top-1.5 before:border-t before:border-line" : ""}`;
      return typeof action === "string" ? (
        <Link
          key={text}
          role="menuitem"
          to={action}
          className={classes}
          onClick={(event) => event.currentTarget.closest<HTMLElement>("[popover]")?.hidePopover()}
        >
          {icon}
          {text}
        </Link>
      ) : (
        <button
          key={text}
          type="button"
          role="menuitem"
          className={classes}
          onClick={(event) => {
            event.currentTarget.closest<HTMLElement>("[popover]")?.hidePopover();
            action();
          }}
        >
          {icon}
          {text}
        </button>
      );
    })}
  </Popover>
);
