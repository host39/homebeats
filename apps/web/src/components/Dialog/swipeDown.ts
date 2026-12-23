import type { TouchEvent } from "react";

/** A pull this long closes a sheet. */
const PULL_PX = 60;
/** Only a pull that starts up here counts. Below, it scrolls. */
const GRIP_PX = 48;

/** Closes a sheet when it is pulled down at its top. Spread the result on the sheet. */
export function swipeDown(close: () => void) {
  let from: number | undefined;
  return {
    onTouchStart: ({ currentTarget, touches }: TouchEvent<HTMLElement>) => {
      const y = touches[0]?.clientY ?? 0;
      const top = currentTarget.getBoundingClientRect().top;
      from = y - top < GRIP_PX ? y : undefined;
    },
    onTouchEnd: ({ changedTouches }: TouchEvent<HTMLElement>) => {
      const y = changedTouches[0]?.clientY ?? 0;
      if (from !== undefined && y - from > PULL_PX) close();
      from = undefined;
    },
  };
}
