import { confirmPassword } from "@web/auth/account";
import { useUser } from "@web/auth/session";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { RecoveryKey } from "@web/components/History/RecoveryKey";
import { getHistory } from "@web/history/useHistory";
import { useAsync } from "@web/hooks/useAsync";
import type { FC } from "react";

export type NewWay = "password" | "passphrase" | "security_key" | "recovery_key";

const TITLES: Record<NewWay, string> = {
  password: "Unlock With Password",
  passphrase: "Add Passphrase",
  security_key: "Add Security Key",
  recovery_key: "Replace Recovery Key",
};

/** Adds a way to unlock the history. */
export const AddWay: FC<{ way: NewWay; onClose: () => void }> = ({ way, onClose }) => {
  const { username } = useUser();
  const { busy, problem, run } = useAsync();
  const { vault, secure } = getHistory();

  const add = async (data: FormData) => {
    const text = (name: string) => String(data.get(name) ?? "");
    if (way === "password") {
      await confirmPassword(username, text("password"));
      await secure(() => vault.addPassword());
    } else if (way === "passphrase") {
      if (text("passphrase") !== text("again")) throw new Error("The two passphrases differ.");
      await secure(() => vault.addPassphrase(text("passphrase")));
    } else await secure(() => vault.addSecurityKey(text("name")));
    onClose();
  };
  if (way === "recovery_key") {
    return (
      <Dialog title={TITLES[way]} onClose={onClose}>
        <p className="mb-3 text-muted">Your old recovery key stops working.</p>
        <RecoveryKey
          action={TITLES[way]}
          onSaved={async (recovery) => {
            await secure(() => vault.replaceRecovery(recovery));
            onClose();
          }}
        />
      </Dialog>
    );
  }
  return (
    <Dialog title={TITLES[way]} onClose={onClose}>
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          const data = new FormData(event.currentTarget);
          void run(() => add(data));
        }}
      >
        {way === "password" && (
          <Field
            label="Sign-In Password"
            name="password"
            type="password"
            autoComplete="current-password"
            required
          />
        )}
        {way === "passphrase" && (
          <>
            <Field
              label="Passphrase"
              name="passphrase"
              type="password"
              autoComplete="new-password"
              minLength={12}
              hint="At least 12 characters, and not your sign-in password."
              required
            />
            <Field
              label="Passphrase Again"
              name="again"
              type="password"
              autoComplete="new-password"
              required
            />
          </>
        )}
        {way === "security_key" && (
          <Field
            label="Name"
            name="name"
            autoComplete="off"
            maxLength={64}
            placeholder="Security Key"
            hint="The browser asks for the key more than once, to check that it unlocks. It works on this address only."
          />
        )}
        <Problem text={problem} />
        <Button type="submit" variant="primary" disabled={busy}>
          {TITLES[way]}
        </Button>
      </form>
    </Dialog>
  );
};
