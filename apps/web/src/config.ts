/** Set by the native apps: the API on this device, which stands in for the server. */
export const DEVICE_URL = globalThis.window?.homebeatsDevice;

/** Where the API answers. Empty means the server that sent this page. */
export const API_URL = DEVICE_URL ?? (import.meta.env.PUBLIC_API_URL ?? "").replace(/\/+$/, "");

/** The address of the server for a page in a browser. */
export const pageServer = () => API_URL || globalThis.location.origin;
