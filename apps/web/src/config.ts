/** Where the API answers. Empty means the server that sent this page. */
export const API_URL = (import.meta.env.PUBLIC_API_URL ?? "").replace(/\/+$/, "");
