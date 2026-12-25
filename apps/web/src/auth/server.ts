// What a sign-in needs to know about the server it is for.

import { fetchDevice } from "@web/api/device";
import { toUsername } from "@web/auth/token";
import { DEVICE_URL, pageServer } from "@web/config";
import { readItem, writeItem } from "@web/storage";

/**
 * The address that requests go to, which a sign-in is made for. It never comes from an answer of
 * the server, which could name another one to sign in there as this person.
 */
export async function serverAddress(): Promise<string> {
  if (DEVICE_URL === undefined) return pageServer();
  const { server } = await fetchDevice();
  if (!server) throw new Error("Choose a server first.");
  return server;
}

const deviceKey = (server: string, username: string) =>
  `homebeats.device.${server} ${toUsername(username)}`;

/**
 * The token that tells the server that `username` has signed in here before, so that nobody else
 * can lock the person out here. It opens nothing, and stays after signing out.
 */
export const deviceToken = (server: string, username: string) =>
  readItem(deviceKey(server, username)) ?? undefined;

export function keepDeviceToken(server: string, username: string, token?: string | null): void {
  if (token) writeItem(deviceKey(server, username), token);
}
