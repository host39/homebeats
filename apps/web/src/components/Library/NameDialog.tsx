import { useMutation, useQueryClient } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { type FC, type ReactNode, useState } from "react";

type NameDialogProps = {
  title: string;
  action: string;
  name?: string;
  /** Another way to do it, before the buttons. */
  other?: ReactNode;
  onSave: (name: string) => Promise<void>;
  onClose: () => void;
};

/** Asks for the name of a playlist. */
export const NameDialog: FC<NameDialogProps> = ({
  title,
  action,
  name = "",
  other,
  onSave,
  onClose,
}) => {
  const [text, setText] = useState(name);
  const client = useQueryClient();
  const save = useMutation({
    mutationFn: () => onSave(text),
    meta: { quiet: true },
    onSuccess: async () => {
      onClose();
      await client.invalidateQueries({ queryKey: ["playlists"] });
    },
  });
  return (
    <Dialog
      title={title}
      onClose={onClose}
      onSubmit={() => save.mutate()}
      footer={other}
      action={
        <Button type="submit" variant="primary" disabled={save.isPending}>
          {action}
        </Button>
      }
    >
      <Field
        label="Name"
        required
        maxLength={200}
        value={text}
        onChange={(event) => setText(event.currentTarget.value)}
      />
      <Problem text={save.error && describe(save.error)} />
    </Dialog>
  );
};
