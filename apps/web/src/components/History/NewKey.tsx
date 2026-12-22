import { CodeNeeded, confirmPassword, withNewSignIn } from "@web/auth/account";
import { useUser } from "@web/auth/session";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { RecoveryKey } from "@web/components/History/RecoveryKey";
import { getHistory } from "@web/history/useHistory";
import { useAsync } from "@web/hooks/useAsync";
import { type FC, useState } from "react";

type NewKeyProps = {
  /** Replaces the key of a history that is encrypted already. */
  replace: boolean;
  onClose: () => void;
};

/** Turns encryption on, or replaces the key: first the recovery key, then the password. */
export const NewKey: FC<NewKeyProps> = ({ replace, onClose }) => {
  const [recovery, setRecovery] = useState<string>();
  return (
    <Dialog title={replace ? "Replace Key" : "Encrypt History"} onClose={onClose}>
      {recovery === undefined ? (
        <>
          {replace ? (
            <p className="mb-4 text-muted">
              A new key encrypts the whole history again. Your old recovery key stops working, and
              you add your passphrase and security keys again. Do this when somebody may have
              learned one of them.
            </p>
          ) : (
            <About />
          )}
          <RecoveryKey action="Continue" onSaved={async (key) => setRecovery(key)} />
        </>
      ) : (
        <Password replace={replace} recovery={recovery} onClose={onClose} />
      )}
    </Dialog>
  );
};

const About: FC = () => (
  <div className="mb-4 flex flex-col gap-2 text-muted">
    <p>
      Your devices encrypt what you play and share it through the server, which cannot read it. The
      server still has to know your playlists, and it sees a song when it sends one.
    </p>
    <p>
      Every device needs a way to unlock.{" "}
      <b className="text-fg">
        If you lose all of them, the history is lost, and nobody can restore it.
      </b>
    </p>
  </div>
);

const Password: FC<NewKeyProps & { recovery: string }> = ({ replace, recovery, onClose }) => {
  const { username } = useUser();
  const { busy, problem, run } = useAsync();
  const [needsCode, setNeedsCode] = useState(false);

  const turnOn = async (password: string, code: string, unlocks: boolean) => {
    const { vault, secure } = getHistory();
    if (replace) {
      await confirmPassword(username, password);
      await secure(() => vault.rotate(recovery, unlocks));
      return;
    }
    await withNewSignIn({ username, password, code }, (token) =>
      secure(() => vault.create(recovery, unlocks, token))
    );
  };
  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        void run(async () => {
          try {
            const code = String(data.get("code") ?? "").trim();
            await turnOn(String(data.get("password")), code, data.has("unlocks"));
          } catch (error) {
            setNeedsCode((shown) => shown || error instanceof CodeNeeded);
            throw error;
          }
          onClose();
        });
      }}
    >
      <Field
        label="Sign-In Password"
        name="password"
        type="password"
        autoComplete="current-password"
        required
      />
      {needsCode && (
        <Field label="Code" name="code" autoComplete="one-time-code" autoFocus required />
      )}
      <label className="flex items-start gap-2.5">
        <input type="checkbox" name="unlocks" defaultChecked className="mt-1" />
        <span>
          Unlock With My Sign-In Password
          <span className="block text-xs text-muted">
            Signing in then also unlocks the history. Whoever controls the server could try to guess
            a weak password. Without this, you unlock with the recovery key, or with a passphrase or
            security key that you add later.
          </span>
        </span>
      </label>
      <Problem text={problem} />
      <Button type="submit" variant="primary" disabled={busy}>
        {busy ? "Encrypting" : replace ? "Replace Key" : "Encrypt History"}
      </Button>
    </form>
  );
};
