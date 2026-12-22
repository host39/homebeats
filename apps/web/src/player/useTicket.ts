import { useQuery } from "@tanstack/react-query";
import { useToken } from "@web/auth/session";
import { getTicket } from "@web/player/ticket";

/** The ticket for images and downloads, once it is there. */
export function useTicket(): string | undefined {
  const token = useToken();
  const ticket = useQuery({
    queryKey: ["ticket", token],
    queryFn: getTicket,
    enabled: token !== null,
    staleTime: 60 * 60 * 1000,
  });
  return ticket.data;
}
