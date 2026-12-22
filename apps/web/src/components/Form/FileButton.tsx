import Button from "@web/components/Button/Button";
import { type FC, type ReactNode, useRef } from "react";

type FileButtonProps = {
  accept: string;
  multiple?: boolean;
  disabled?: boolean;
  variant?: "primary" | "plain";
  onFiles: (files: File[]) => void;
  children: ReactNode;
};

/** A button that opens the file chooser. */
export const FileButton: FC<FileButtonProps> = ({ accept, multiple, onFiles, ...button }) => {
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <Button {...button} onClick={() => input.current?.click()} />
      <input
        ref={input}
        type="file"
        hidden
        accept={accept}
        multiple={multiple}
        onChange={(event) => {
          onFiles([...(event.currentTarget.files ?? [])]);
          // Choosing the same file again counts as a change.
          event.currentTarget.value = "";
        }}
      />
    </>
  );
};
