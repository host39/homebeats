import { type FC, type ReactNode, useEffect, useId, useRef } from "react";
import { LuX } from "react-icons/lu";

type DialogProps = {
  title: string;
  onClose: () => void;
  children: ReactNode;
  wide?: boolean;
};

/** A dialog that is open while it is rendered. On a phone it is a sheet at the bottom. */
export const Dialog: FC<DialogProps> = ({ title, onClose, children, wide }) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const heading = useId();

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby={heading}
      onCancel={(event) => {
        // A file chooser inside the dialog sends the same event.
        if (event.target !== event.currentTarget) return;
        event.preventDefault();
        onClose();
      }}
      className={`popover-panel mx-auto mt-auto mb-0 max-h-[92dvh] w-full overflow-y-auto rounded-b-none p-5 backdrop:bg-black/50 sm:my-auto sm:w-[calc(100%-2rem)] sm:rounded-b-lg ${wide ? "max-w-2xl" : "max-w-lg"}`}
    >
      <header className="mb-4 flex items-center justify-between gap-4">
        <h2 id={heading} className="section-heading">
          {title}
        </h2>
        <button type="button" className="icon-button -mr-2" aria-label="Close" onClick={onClose}>
          <LuX />
        </button>
      </header>
      {children}
    </dialog>
  );
};
