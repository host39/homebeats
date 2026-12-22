import { useQuery } from "@tanstack/react-query";
import { endSession, fetchSessions } from "@web/auth/account";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Loaded } from "@web/components/Suspense/Loaded";
import { day } from "@web/format";
import { useMutate } from "@web/hooks/useMutate";
import type { FC } from "react";

const SYSTEMS = ["Android", "iPhone", "iPad", "Windows", "Mac OS", "Linux"];
const BROWSERS = ["Firefox", "Edg", "Chrome", "Safari"];

/** `Firefox on Linux`, as far as the browser tells. */
function deviceName(userAgent: string): string {
  const system = SYSTEMS.find((name) => userAgent.includes(name));
  const browser = BROWSERS.find((name) => userAgent.includes(name))?.replace("Edg", "Edge");
  if (!browser) return userAgent || "Unknown Device";
  return system ? `${browser} on ${system.replace("Mac OS", "macOS")}` : browser;
}

export const SessionsPanel: FC = () => {
  const sessions = useQuery({ queryKey: ["sessions"], queryFn: fetchSessions });
  const end = useMutate(endSession, ["sessions"]);
  return (
    <Panel title="Signed-In Devices">
      <Loaded of={sessions}>
        <ul>
          {sessions.data?.map((session) => (
            <li key={session.id} className="setting-row">
              <div>
                <p className="font-semibold">{deviceName(session.userAgent)}</p>
                <p className="text-xs text-muted">Last used {day(session.lastUsedAt)}</p>
              </div>
              {session.current ? (
                <span className="text-muted">This Device</span>
              ) : (
                <Button variant="danger" onClick={() => end.mutate(session.id)}>
                  Sign Out
                </Button>
              )}
            </li>
          ))}
        </ul>
      </Loaded>
    </Panel>
  );
};
