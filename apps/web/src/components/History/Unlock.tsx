import { confirmPassword } from "@web/auth/account";
import { useUser } from "@web/auth/session";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { plural } from "@web/format";
import { getHistory, useHistoryState } from "@web/history/useHistory";
import { securityKeysWork, type Unlock as Way } from "@web/history/vault";
import { useAsync } from "@web/hooks/useAsync";
import { type FC, useState } from "react";
import { LuKeyRound, LuLock } from "react-icons/lu";

type Secret = "password" | "passphrase" | "recovery_key";

const LABELS: Record<Secret, string> = {
  password: "Sign-In Password",
  passphrase: "Passphrase",
  recovery_key: "Recovery Key",
};
const USE: Record<Secret, string> = {
  password: "Use My Password",
  passphrase: "Use My Passphrase",
  recovery_key: "Use My Recovery Key",
};

/**
 * Opens an encrypted history on this device: in a browser until the page closes, in a native app
 * until the person signs out.
 */
export const Unlock: FC = () => {
  const user = useUser();
  const { slots, waiting } = useHistoryState();
  const { busy, problem, run } = useAsync();
  const [chosen, setChosen] = useState<Secret>();
  const ways = (Object.keys(LABELS) as Secret[]).filter((name) =>
    slots.some(({ kind }) => kind === name)
  );
  const way = chosen ?? ways[0] ?? "recovery_key";
  const hasSecurityKey =
    securityKeysWork() &&
    slots.some(({ kind, rpId }) => kind === "security_key" && rpId === location.hostname);

  const unlock = (secret: Way) => {
    const { vault, secure } = getHistory();
    return secure(() => vault.unlock(secret));
  };
  const unlockWithPassword = async (password: string) => {
    await confirmPassword(user.username, password);
    const history = getHistory();
    await history.sync();
    if (history.state.status === "locked") {
      throw new Error("Your password was reset, so it cannot unlock the history. Use another way.");
    }
  };
  return (
    <section className="mx-auto max-w-md py-6">
      <h2 className="section-heading flex items-center gap-2">
        <LuLock aria-hidden />
        Unlock Your History
      </h2>
      <p className="mt-1 mb-4 text-muted">
        It is encrypted, and this device needs your key to read it. Music plays without it.
        {waiting > 0 &&
          ` ${plural(waiting, "play")} on this device will be encrypted when you unlock.`}
      </p>
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          const secret = String(new FormData(event.currentTarget).get("secret"));
          void run(() => {
            if (way === "password") return unlockWithPassword(secret);
            return unlock(way === "passphrase" ? { passphrase: secret } : { recovery: secret });
          });
        }}
      >
        <Field
          key={way}
          label={LABELS[way]}
          name="secret"
          type={way === "recovery_key" ? "text" : "password"}
          autoComplete={way === "password" ? "current-password" : "off"}
          autoCapitalize="none"
          spellCheck={false}
          required
        />
        <Problem text={problem} />
        <Button type="submit" variant="primary" disabled={busy}>
          {busy ? "Unlocking" : "Unlock"}
        </Button>
      </form>
      <div className="mt-3 flex flex-wrap gap-2">
        {ways
          .filter((name) => name !== way)
          .map((name) => (
            <Button key={name} disabled={busy} onClick={() => setChosen(name)}>
              {USE[name]}
            </Button>
          ))}
        {hasSecurityKey && (
          <Button disabled={busy} onClick={() => void run(() => unlock({ securityKey: true }))}>
            <LuKeyRound aria-hidden />
            Use a Security Key
          </Button>
        )}
      </div>
    </section>
  );
};

/** The server says that encryption is off without a proof, or has older settings. */
export const Unproven: FC = () => {
  const { busy, problem, run } = useAsync();
  const { vault, secure } = getHistory();
  return (
    <section className="mx-auto max-w-md py-6">
      <h2 className="section-heading">The Server Does Not Match This Device</h2>
      <p className="mt-1 mb-4 text-muted">
        The server says that your history is no longer encrypted, or that it has an older key than
        this device knows, and this device cannot check that. Nothing is sent. Continue only if you
        turned encryption off yourself, or if the server was restored from a backup.
      </p>
      <Button
        variant="primary"
        disabled={busy}
        onClick={() => void run(() => secure(vault.believe))}
      >
        Continue
      </Button>
      <Problem text={problem} />
    </section>
  );
};
