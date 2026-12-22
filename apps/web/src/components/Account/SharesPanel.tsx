import { useQuery } from "@tanstack/react-query";
import { deleteShare, fetchShares } from "@web/api/sharing";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Loaded } from "@web/components/Suspense/Loaded";
import { shareLink } from "@web/components/Tracks/ShareDialog";
import { day } from "@web/format";
import { useServer } from "@web/hooks/useDevice";
import { useMutate } from "@web/hooks/useMutate";
import type { FC } from "react";

export const SharesPanel: FC = () => {
  const server = useServer();
  const shares = useQuery({ queryKey: ["shares"], queryFn: fetchShares });
  const end = useMutate(deleteShare, ["shares"]);
  return (
    <Panel title="Shared Links" about="Anyone with a link can play and download what it opens.">
      <Loaded of={shares} empty={shares.data?.length === 0 && "You share nothing right now."}>
        <ul className="flex flex-col gap-5">
          {shares.data?.map((share) => (
            <li key={share.id} className="flex flex-wrap items-end gap-3">
              <div className="min-w-56 flex-1">
                <CopyLink
                  label={`${share.name}, until ${day(share.expiresAt)}`}
                  link={shareLink(server, share)}
                />
              </div>
              <Button variant="danger" onClick={() => end.mutate(share.id)}>
                End
              </Button>
            </li>
          ))}
        </ul>
      </Loaded>
    </Panel>
  );
};
