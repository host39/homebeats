import { useQuery } from "@tanstack/react-query";
import { createPlayerPassword, deletePlayerPassword, fetchPlayerPassword } from "@web/api/sharing";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Loaded } from "@web/components/Suspense/Loaded";
import { day } from "@web/format";
import { useServer } from "@web/hooks/useDevice";
import { useMutate } from "@web/hooks/useMutate";
import type { FC } from "react";

export const PlayersPanel: FC = () => {
  const server = useServer();
  const password = useQuery({ queryKey: ["players"], queryFn: fetchPlayerPassword });
  const create = useMutate(createPlayerPassword, ["players"]);
  const remove = useMutate(deletePlayerPassword, ["players"]);
  const existing = password.data;
  return (
    <Panel
      title="Other Players"
      about="Players that speak the Subsonic protocol sign in with a password of their own."
    >
      <Loaded of={password}>
        {create.data ? (
          <div className="mb-4 flex flex-col gap-3">
            <CopyLink label="Server" link={server} />
            <CopyLink label="Username" link={create.data.username} />
            <CopyLink label="Password" link={create.data.password} />
            <p className="text-sm text-muted">The password is shown only now.</p>
          </div>
        ) : (
          existing && (
            <p className="mb-4 text-sm">
              Made on {day(existing.createdAt)}. A new password signs those players out.
            </p>
          )
        )}
        <div className="flex flex-wrap gap-3">
          <Button disabled={create.isPending} onClick={() => create.mutate(undefined)}>
            {existing ? "New Password" : "Create Password"}
          </Button>
          {existing && (
            <Button
              variant="danger"
              onClick={() => remove.mutate(undefined, { onSuccess: create.reset })}
            >
              Remove
            </Button>
          )}
        </div>
      </Loaded>
    </Panel>
  );
};
