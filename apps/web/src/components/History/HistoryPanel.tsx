import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Confirm } from "@web/components/Dialog/Confirm";
import { Setting } from "@web/components/Form/Choice";
import { Problem } from "@web/components/Form/Problem";
import { Switch } from "@web/components/Form/Switch";
import { AddWay, type NewWay } from "@web/components/History/AddWay";
import { NewKey } from "@web/components/History/NewKey";
import { Unlock, Unproven } from "@web/components/History/Unlock";
import { getHistory, useHistoryState } from "@web/history/useHistory";
import { securityKeysWork } from "@web/history/vault";
import { useAsync } from "@web/hooks/useAsync";
import { setPreferences, usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { useNavigate } from "react-router-dom";

type Open = NewWay | "turn-on" | "new-key" | "turn-off";

/** Whether this device keeps a history, its encryption, and the ways to unlock it. */
export const HistoryPanel: FC = () => {
  const { keepHistory } = usePreferences();
  const { status, problem } = useHistoryState();
  const navigate = useNavigate();
  const [open, setOpen] = useState<Open>();
  const close = () => setOpen(undefined);
  return (
    <Panel
      title="History"
      about="What you play, and how often. The server never gets it in a form that it can read."
    >
      <Setting label="What You Played">
        <Button onClick={() => navigate(path.history)}>Open History</Button>
      </Setting>
      <Switch
        label="Remember What I Play on This Device"
        checked={keepHistory}
        onChange={(keep) => setPreferences({ keepHistory: keep })}
      />
      {(status === "off" || status === "unlocked") && (
        <Setting
          label="End-to-End Encryption"
          hint={
            status === "off"
              ? "Off. The history stays on this device and is not sent anywhere."
              : "On. Your devices share the history, and only they can read it."
          }
        >
          {status === "off" ? (
            <Button variant="primary" onClick={() => setOpen("turn-on")}>
              Turn On
            </Button>
          ) : (
            <Button variant="danger" onClick={() => setOpen("turn-off")}>
              Turn Off
            </Button>
          )}
        </Setting>
      )}
      {status === "unlocked" && <Ways open={setOpen} />}
      {status === "locked" && <Unlock />}
      {status === "unproven" && <Unproven />}
      <Problem text={problem} />
      {(open === "turn-on" || open === "new-key") && (
        <NewKey replace={open === "new-key"} onClose={close} />
      )}
      {open === "turn-off" && (
        <Confirm
          title="Turn Off Encryption"
          action="Turn Off"
          onConfirm={() => getHistory().turnOff()}
          onClose={close}
        >
          The whole history moves to this device and is deleted from the server. Your other devices
          ask whether you turned it off and lose their copy, and each device then keeps only its own
          plays.
        </Confirm>
      )}
      {open && open !== "turn-on" && open !== "new-key" && open !== "turn-off" && (
        <AddWay way={open} onClose={close} />
      )}
    </Panel>
  );
};

/** The recovery key can be replaced but never removed. */
const Ways: FC<{ open: (dialog: Open) => void }> = ({ open }) => {
  const { slots } = useHistoryState();
  const { busy, problem, run } = useAsync();
  const { vault, secure } = getHistory();
  const password = slots.find(({ kind }) => kind === "password");
  const passphrase = slots.find(({ kind }) => kind === "passphrase");
  const remove = (id: string, label: string) => (
    <Button
      variant="danger"
      disabled={busy}
      aria-label={`Remove ${label}`}
      onClick={() => void run(() => secure(() => vault.remove(id)))}
    >
      Remove
    </Button>
  );
  const button = (dialog: Open, action: string, label: string) => (
    <Button aria-label={`${action} ${label}`} onClick={() => open(dialog)}>
      {action}
    </Button>
  );
  return (
    <>
      <Setting label="Recovery Key" hint="Opens the history when nothing else does">
        {button("recovery_key", "Replace", "Recovery Key")}
      </Setting>
      <Setting label="Sign-In Password" hint={password && "Signing in unlocks the history"}>
        {password
          ? remove(password.id, "Sign-In Password")
          : button("password", "Use", "Sign-In Password")}
      </Setting>
      <Setting label="Passphrase">
        {passphrase
          ? remove(passphrase.id, "Passphrase")
          : button("passphrase", "Add", "Passphrase")}
      </Setting>
      {slots
        .filter(({ kind }) => kind === "security_key")
        .map(({ id, label, rpId }) => (
          <Setting key={id} label={label} hint={`Security key for ${rpId}`}>
            {remove(id, label)}
          </Setting>
        ))}
      {securityKeysWork() && (
        <Setting label="Security Keys">{button("security_key", "Add", "Security Key")}</Setting>
      )}
      <Setting label="Encryption Key" hint="Encrypts the whole history again with a new key">
        {button("new-key", "Replace", "Encryption Key")}
      </Setting>
      <Problem text={problem} />
    </>
  );
};
