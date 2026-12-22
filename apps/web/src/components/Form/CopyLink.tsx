import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { notify } from "@web/components/Shell/Notices";
import type { FC } from "react";
import { LuCopy } from "react-icons/lu";

/** Something to copy. It can also be selected by hand where the browser refuses to copy. */
export const CopyLink: FC<{ label: string; link: string }> = ({ label, link }) => {
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(link);
      notify("Copied");
    } catch {
      notify("Select the text and copy it.");
    }
  };
  return (
    <div className="flex items-end gap-2">
      <div className="min-w-0 flex-1">
        <Field
          label={label}
          value={link}
          readOnly
          onFocus={(event) => event.currentTarget.select()}
        />
      </div>
      <Button onClick={copy}>
        <LuCopy aria-hidden />
        Copy
      </Button>
    </div>
  );
};
