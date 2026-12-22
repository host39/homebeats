import { useQueryClient } from "@tanstack/react-query";
import { useDevice } from "@web/hooks/useDevice";
import { type FC, useEffect, useRef } from "react";

/** Says when a native app shows only what is on this device, and loads again when that changes. */
export const Connection: FC = () => {
  const client = useQueryClient();
  const { data: device } = useDevice();
  const online = device?.online ?? true;
  const shown = useRef(online);
  useEffect(() => {
    if (shown.current === online) return;
    shown.current = online;
    void client.invalidateQueries({ predicate: ({ queryKey }) => queryKey[0] !== "device" });
  }, [client, online]);
  return (
    <p
      role="status"
      className="shrink-0 bg-hover px-4 py-1.5 text-center text-xs font-semibold empty:hidden"
    >
      {!online && "The server is out of reach. You see the music on this device."}
    </p>
  );
};
