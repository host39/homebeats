import { forgetServer } from "@web/api/device";
import { signOut } from "@web/auth/account";
import { getToken } from "@web/auth/token";
import { useChangeDevice, useDevice } from "@web/hooks/useDevice";
import type { FC } from "react";

async function leave() {
  // Without a connection the session ends by itself later.
  if (getToken() !== null) await signOut().catch(() => undefined);
  return forgetServer();
}

/** Which server a native app uses, and the way to another one. Empty in a browser. */
export const ServerButton: FC<{ className?: string }> = ({ className }) => {
  const { data: device } = useDevice();
  const change = useChangeDevice(leave);
  if (!device?.server) return null;
  return (
    <p className={`text-sm text-muted ${className ?? ""}`}>
      <span className="break-all">{device.server}</span>{" "}
      <button
        type="button"
        className="text-link min-h-10"
        disabled={change.isPending}
        onClick={() => change.mutate(undefined)}
      >
        Use Another Server
      </button>
    </p>
  );
};
