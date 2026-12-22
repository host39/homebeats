import { useMutation, useQueryClient } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { type FC, useState } from "react";

type NameDialogProps = {
  title: string;
  action: string;
  name?: string;
  onSave: (name: string) => Promise<void>;
  onClose: () => void;
};

/** Asks for the name of a playlist. */
export const NameDialog: FC<NameDialogProps> = ({ title, action, name = "", onSave, onClose }) => {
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
    <Dialog title={title} onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          save.mutate();
        }}
      >
        <Field
          label="Name"
          required
          maxLength={200}
          value={text}
          onChange={(event) => setText(event.currentTarget.value)}
        />
        <Problem text={save.error && describe(save.error)} />
        <div className="mt-5 flex justify-end gap-3">
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" disabled={save.isPending}>
            {action}
          </Button>
        </div>
      </form>
    </Dialog>
  );
};
