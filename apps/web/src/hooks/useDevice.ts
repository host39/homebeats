import type { DeviceResponse } from "@homebeats/contracts";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { fetchDevice } from "@web/api/device";
import { API_URL, DEVICE_URL } from "@web/config";

const KEY = ["device"];
const POLL_MS = 5000;
const SYNC_POLL_MS = 1000;

/** What a native app knows about its device. Never loads in a browser. */
export function useDevice() {
  return useQuery({
    queryKey: KEY,
    queryFn: fetchDevice,
    enabled: DEVICE_URL !== undefined,
    refetchInterval: ({ state }) => (state.data?.sync.running ? SYNC_POLL_MS : POLL_MS),
  });
}

/** A change on the device, which answers with its new state. */
export function useChangeDevice<Input>(
  change: (input: Input) => Promise<DeviceResponse>,
  meta?: { quiet: boolean }
) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: change,
    meta,
    onSuccess: (device) => client.setQueryData(KEY, device),
  });
}

/** The server's address, for links that others open. */
export function useServer(): string {
  const device = useDevice();
  if (DEVICE_URL !== undefined) return device.data?.server ?? "";
  return API_URL || window.location.origin;
}
