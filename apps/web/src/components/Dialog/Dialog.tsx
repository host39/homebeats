import { swipeDown } from "@web/components/Dialog/swipeDown";
import { type FC, type ReactNode, useEffect, useId, useRef } from "react";
import { LuX } from "react-icons/lu";

const WIDTHS = { small: "sm:max-w-lg", medium: "sm:max-w-[620px]", large: "sm:max-w-[720px]" };

type DialogProps = {
  title: string;
  onClose: () => void;
  children: ReactNode;
  width?: keyof typeof WIDTHS;
  /** What a phone shows: a sheet at the bottom, one without its title, or the whole screen. */
  phone?: "sheet" | "bare" | "full";
  /** The main button. It closes a form, and a full screen has it in its head. */
  action?: ReactNode;
  /** What stands before the buttons at the bottom. */
  footer?: ReactNode;
  /** The word on the button that leaves the dialog, beside `action`. */
  leave?: string;
  /** Makes the dialog a form, which `action` sends. */
  onSubmit?: (data: FormData) => void;
};

const SHEET =
  "max-sm:mt-auto max-sm:mb-0 max-sm:max-h-[92dvh] max-sm:rounded-t-2xl max-sm:rounded-b-none";
const FULL = "max-sm:m-0 max-sm:h-dvh max-sm:max-h-none max-sm:rounded-none";

/** A dialog that is open while it is rendered. */
export const Dialog: FC<DialogProps> = ({
  title,
  onClose,
  children,
  width = "small",
  phone = "sheet",
  action,
  footer,
  leave = "Cancel",
  onSubmit,
}) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const heading = useId();
  const isFull = phone === "full";

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  const Frame = onSubmit ? "form" : "div";
  return (
    // Escape does the same for keyboards.
    // biome-ignore lint/a11y/useKeyWithClickEvents: only closes, as the button does
    <dialog
      ref={dialog}
      aria-labelledby={heading}
      onCancel={(event) => {
        // A file chooser inside the dialog sends the same event.
        if (event.target !== event.currentTarget) return;
        event.preventDefault();
        onClose();
      }}
      // On a phone the grip takes the place of the button. What was typed stays.
      onClick={(event) => {
        if (!onSubmit && event.target === event.currentTarget) onClose();
      }}
      {...(isFull ? {} : swipeDown(onClose))}
      className={`popover-panel max-h-[92dvh] w-full max-w-none overflow-hidden p-0 max-sm:border-0 sm:m-auto sm:w-[calc(100%-2rem)] ${WIDTHS[width]} ${isFull ? FULL : SHEET}`}
    >
      <Frame
        className="flex h-full max-h-[inherit] flex-col max-sm:pt-[env(safe-area-inset-top)]"
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit?.(new FormData(event.currentTarget as HTMLFormElement));
        }}
      >
        {!isFull && <span aria-hidden className="sheet-grip mt-3" />}
        <header
          className={`flex shrink-0 items-center gap-3 px-5 sm:border-b sm:border-line sm:py-3 ${isFull ? "py-3 max-sm:pl-3" : ""} ${phone === "bare" ? "max-sm:sr-only" : ""}`}
        >
          {isFull && <CloseButton onClose={onClose} className="sm:hidden" />}
          <h2 id={heading} className="mr-auto text-lg font-bold sm:text-base">
            {title}
          </h2>
          {isFull && <div className="sm:hidden">{action}</div>}
          <CloseButton onClose={onClose} className={isFull ? "-mr-2 max-sm:hidden" : "-mr-2"} />
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto px-5 pt-4 pb-5">{children}</div>
        {(action || footer) && (
          <footer
            className={`flex shrink-0 items-center gap-3 px-5 pb-[calc(1.25rem+env(safe-area-inset-bottom))] sm:justify-end sm:border-t sm:border-line sm:py-3.5 ${isFull ? "max-sm:hidden" : ""}`}
          >
            {footer && <div className="mr-auto text-xs text-muted">{footer}</div>}
            <button type="button" className="quiet-button max-sm:hidden" onClick={onClose}>
              {leave}
            </button>
            <div className="max-sm:flex-1 max-sm:*:min-h-12 max-sm:*:w-full">{action}</div>
          </footer>
        )}
      </Frame>
    </dialog>
  );
};

const CloseButton: FC<{ onClose: () => void; className: string }> = ({ onClose, className }) => (
  <button type="button" className={`icon-button ${className}`} aria-label="Close" onClick={onClose}>
    <LuX />
  </button>
);
