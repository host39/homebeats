import { enroll } from "@web/auth/account";
import { AuthCard } from "@web/components/Auth/AuthCard";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useAsync } from "@web/hooks/useAsync";
import { useSecretLink } from "@web/hooks/useSecretLink";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { Link } from "react-router-dom";

/** Where an invitation, or a new password from an administrator, leads. */
const EnrollPage: FC = () => {
  const secret = useSecretLink();
  const { busy, problem, run } = useAsync();
  const [username, setUsername] = useState<string>();

  if (username !== undefined) {
    return (
      <AuthCard title="Password Saved">
        <PageTitle page="Password Saved" />
        <p className="text-sm text-muted">
          Your username is <strong className="text-fg">{username}</strong>.
        </p>
        <Link className="text-link mt-4 inline-block" to={path.signIn}>
          Sign In
        </Link>
      </AuthCard>
    );
  }
  return (
    <AuthCard title="Choose a Password">
      <PageTitle page="Choose a Password" />
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          const password = String(new FormData(event.currentTarget).get("password") ?? "");
          void run(async () => setUsername(await enroll(secret, password)));
        }}
      >
        <Field
          label="Password"
          name="password"
          type="password"
          autoComplete="new-password"
          minLength={12}
          hint="At least 12 characters."
          required
        />
        <Button type="submit" variant="primary" disabled={busy}>
          Save Password
        </Button>
        <Problem text={problem} />
      </form>
    </AuthCard>
  );
};

export default EnrollPage;
