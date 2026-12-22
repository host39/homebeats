import { signOut } from "@web/auth/account";
import { useSession } from "@web/auth/session";
import Button from "@web/components/Button/Button";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import path from "@web/routes/path";
import type { FC } from "react";
import { Navigate, Outlet, useLocation } from "react-router-dom";

/** The screens behind it are for signed-in people. */
export const RequireSession: FC = () => {
  const session = useSession();
  const { pathname, search } = useLocation();
  if (session.status === "loading") return <DefaultLoading />;
  if (session.status === "signed-out") {
    return <Navigate to={path.signIn} state={{ from: pathname + search }} replace />;
  }
  if (session.status === "unreachable") {
    return (
      <CenteredPage>
        <h1 className="page-heading">The server cannot be reached</h1>
        <p className="mt-3 text-sm text-muted">Check the connection, then try again.</p>
        <Button className="mt-6" variant="primary" onClick={session.retry}>
          Try Again
        </Button>
      </CenteredPage>
    );
  }
  if (session.user.pending) {
    return (
      <CenteredPage>
        <h1 className="page-heading">Waiting for approval</h1>
        <p className="mt-3 text-sm text-muted">
          An administrator has to approve this account before it can be used.
        </p>
        <Button className="mt-6" onClick={() => void signOut()}>
          Sign Out
        </Button>
      </CenteredPage>
    );
  }
  return <Outlet />;
};
