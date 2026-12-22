import { createTicket } from "@web/api/library";
import { getToken, subscribeToken } from "@web/auth/token";
import { API_URL } from "@web/config";

/** Media elements send no headers, so their addresses carry a ticket. Renewed well before it ends. */
const MARGIN_MS = 60 * 60 * 1000;

let ticket: { text: string; endsAt: number } | undefined;
let pending: Promise<string> | undefined;

subscribeToken(forgetTicket);

export function forgetTicket(): void {
  ticket = undefined;
  pending = undefined;
}

export function getTicket(): Promise<string> {
  if (ticket && ticket.endsAt - MARGIN_MS > Date.now()) return Promise.resolve(ticket.text);
  if (pending) return pending;
  const token = getToken();
  const request = createTicket().then(
    (created) => {
      // Someone else may have signed in meanwhile.
      if (token === getToken()) {
        ticket = { text: created.ticket, endsAt: Date.parse(created.expiresAt) };
      }
      if (pending === request) pending = undefined;
      return created.ticket;
    },
    (error: unknown) => {
      if (pending === request) pending = undefined;
      throw error;
    }
  );
  pending = request;
  return request;
}

export function streamUrl(trackId: string, ticketText: string): string {
  return `${API_URL}/api/v1/tracks/${trackId}/stream?ticket=${encodeURIComponent(ticketText)}`;
}

/** The file itself, for saving. */
export function downloadUrl(trackId: string, ticketText: string): string {
  return `${API_URL}/api/v1/tracks/${trackId}/download?ticket=${encodeURIComponent(ticketText)}`;
}

/** The cover of a track in the size of a lock screen. */
export function artworkUrl(trackId: string, ticketText: string): string {
  const query = `size=512&ticket=${encodeURIComponent(ticketText)}`;
  return `${API_URL}/api/v1/tracks/${trackId}/artwork?${query}`;
}
