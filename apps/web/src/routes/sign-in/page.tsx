import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { type Challenge, fetchSetup, register, signIn, verifyCode } from "@web/auth/account";
import { useToken } from "@web/auth/session";
import { AuthCard } from "@web/components/Auth/AuthCard";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AppLoading } from "@web/components/Suspense/AppLoading";
import { useAsync } from "@web/hooks/useAsync";
import path from "@web/routes/path";
import { type FC, type FormEvent, useState } from "react";
import { Navigate, useLocation } from "react-router-dom";

type Form = { onSubmit: (event: FormEvent<HTMLFormElement>) => void };

/** Reads the named fields of the form that was sent. */
function fields(event: FormEvent<HTMLFormElement>): (name: string) => string {
  event.preventDefault();
  const data = new FormData(event.currentTarget);
  return (name) => String(data.get(name) ?? "");
}

const Submit: FC<{ busy: boolean; children: string }> = ({ busy, children }) => (
  <Button type="submit" variant="primary" className="w-full" disabled={busy}>
    {children}
  </Button>
);

const SignInForm: FC<{ onChallenge: (challenge: Challenge) => void }> = ({ onChallenge }) => {
  const { busy, problem, run } = useAsync();
  const onSubmit: Form["onSubmit"] = (event) => {
    const field = fields(event);
    void run(async () => {
      const step = await signIn(field("username"), field("password"));
      if (step) onChallenge(step);
    });
  };
  return (
    <form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <Field
        label="Username"
        name="username"
        autoComplete="username"
        autoCapitalize="none"
        required
      />
      <Field
        label="Password"
        name="password"
        type="password"
        autoComplete="current-password"
        required
      />
      <Submit busy={busy}>Sign In</Submit>
      <Problem text={problem} />
    </form>
  );
};

const CodeForm: FC<{ challenge: Challenge }> = ({ challenge }) => {
  const { busy, problem, run } = useAsync();
  const onSubmit: Form["onSubmit"] = (event) => {
    const field = fields(event);
    void run(() => verifyCode(challenge, field("code")));
  };
  return (
    <form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <Field
        label="Code"
        name="code"
        autoComplete="one-time-code"
        hint="From your authenticator app, or a recovery code."
        required
      />
      <Submit busy={busy}>Continue</Submit>
      <Problem text={problem} />
    </form>
  );
};

/** `first` creates the administrator, who needs the token from the server's log. */
const RegisterForm: FC<{ first: boolean }> = ({ first }) => {
  const { busy, problem, run } = useAsync();
  const onSubmit: Form["onSubmit"] = (event) => {
    const field = fields(event);
    void run(() =>
      register({
        username: field("username"),
        password: field("password"),
        setupToken: first ? field("setupToken") : undefined,
      })
    );
  };
  return (
    <form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <Field
        label="Username"
        name="username"
        autoComplete="username"
        autoCapitalize="none"
        required
      />
      <Field
        label="Password"
        name="password"
        type="password"
        autoComplete="new-password"
        minLength={12}
        hint="At least 12 characters."
        required
      />
      {first && (
        <Field
          label="Setup Token"
          name="setupToken"
          autoComplete="off"
          hint="The server writes it into its log when it starts, or it is your AUTH_SETUP_TOKEN."
          required
        />
      )}
      <Submit busy={busy}>Create Account</Submit>
      <Problem text={problem} />
    </form>
  );
};

const SignInPage: FC = () => {
  const token = useToken();
  const { state } = useLocation();
  const setup = useQuery({ queryKey: ["setup"], queryFn: fetchSetup });
  const [challenge, setChallenge] = useState<Challenge>();
  const [joining, setJoining] = useState(false);

  if (token) return <Navigate to={state?.from ?? path.home} replace />;
  if (setup.isPending) return <AppLoading />;
  if (setup.isError) {
    return (
      <AuthCard title="Sign In">
        <Problem text={describe(setup.error)} />
        <Button className="mt-4" onClick={() => void setup.refetch()}>
          Try Again
        </Button>
      </AuthCard>
    );
  }
  const { needsSetup, registration } = setup.data;
  if (needsSetup) {
    return (
      <AuthCard title="Welcome to Homebeats">
        <PageTitle page="Set Up" />
        <p className="mb-4 text-sm text-muted">Create the first account. It manages the server.</p>
        <RegisterForm first />
      </AuthCard>
    );
  }
  if (challenge) {
    return (
      <AuthCard title="Second Step">
        <PageTitle page="Sign In" />
        <CodeForm challenge={challenge} />
      </AuthCard>
    );
  }
  return (
    <AuthCard title={joining ? "Create Account" : "Sign In"}>
      <PageTitle page={joining ? "Create Account" : "Sign In"} />
      {joining ? <RegisterForm first={false} /> : <SignInForm onChallenge={setChallenge} />}
      {registration !== "off" && (
        <button
          type="button"
          className="text-link mt-5 min-h-10 text-sm"
          onClick={() => setJoining(!joining)}
        >
          {joining ? "I have an account" : "Create an account"}
        </button>
      )}
    </AuthCard>
  );
};

export default SignInPage;
