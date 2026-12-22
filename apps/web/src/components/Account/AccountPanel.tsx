import type { UserResponse } from "@rsauth/contracts";
import { changePassword } from "@web/auth/account";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { notify } from "@web/components/Shell/Notices";
import { leave } from "@web/history/useHistory";
import { useAsync } from "@web/hooks/useAsync";
import { type FC, useState } from "react";

export const AccountPanel: FC<{ user: UserResponse }> = ({ user }) => {
  const [changing, setChanging] = useState(false);
  return (
    <Panel title="Account" about={`Signed in as ${user.username}.`}>
      <div className="flex flex-wrap gap-3">
        <Button onClick={() => setChanging(true)}>Change Password</Button>
        <Button onClick={() => void leave().catch(() => undefined)}>Sign Out</Button>
      </div>
      {changing && <PasswordDialog onClose={() => setChanging(false)} />}
    </Panel>
  );
};

const PasswordDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { busy, problem, run } = useAsync();
  return (
    <Dialog title="Change Password" onClose={onClose}>
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          const data = new FormData(event.currentTarget);
          void run(async () => {
            await changePassword(String(data.get("current")), String(data.get("next")));
            notify("Password changed. Other devices have to sign in again.");
            onClose();
          });
        }}
      >
        <Field
          label="Current Password"
          name="current"
          type="password"
          autoComplete="current-password"
          required
        />
        <Field
          label="New Password"
          name="next"
          type="password"
          autoComplete="new-password"
          minLength={12}
          hint="At least 12 characters."
          required
        />
        <Problem text={problem} />
        <Button type="submit" variant="primary" disabled={busy}>
          Change Password
        </Button>
      </form>
    </Dialog>
  );
};
