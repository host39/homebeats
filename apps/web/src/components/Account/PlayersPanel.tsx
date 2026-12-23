import { useQuery } from "@tanstack/react-query";
import { createPlayerPassword, deletePlayerPassword, fetchPlayerPassword } from "@web/api/sharing";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Setting } from "@web/components/Form/Choice";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Loaded } from "@web/components/Suspense/Loaded";
import { ago } from "@web/format";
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
    <Panel title="Subsonic" about="For DSub, Ultrasonic and Similar Apps">
      <Setting label="Server Address">
        <span className="wrap-anywhere">{server.replace(/^https?:\/\//, "")}</span>
      </Setting>
      <Loaded of={password}>
        <Setting
          label="App Password for Subsonic"
          hint={
            existing
              ? `Created ${ago(existing.createdAt)}. A New One Signs Those Apps Out.`
              : "Separate From Your Sign-In Password"
          }
        >
          <div className="flex gap-2">
            {existing && (
              <Button onClick={() => remove.mutate(undefined, { onSuccess: create.reset })}>
                Remove
              </Button>
            )}
            <Button disabled={create.isPending} onClick={() => create.mutate(undefined)}>
              {existing ? "New Password" : "Create Password"}
            </Button>
          </div>
        </Setting>
        {create.data && (
          <div className="mt-4 flex flex-col gap-3">
            <CopyLink label="Server" link={server} />
            <CopyLink label="Username" link={create.data.username} />
            <CopyLink label="Password" link={create.data.password} />
            <p className="text-xs text-muted">The Password Is Shown Only Now</p>
          </div>
        )}
      </Loaded>
    </Panel>
  );
};
