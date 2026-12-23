import { errorResponseSchema, REQUEST_ID_HEADER } from "@homebeats/contracts";
import { endPageSession, getToken } from "@web/auth/token";
import { API_URL } from "@web/config";
import { log } from "@web/logging";

type ResponseSchema<T> = {
  parse: (body: unknown) => T;
};

export type RequestOptions = {
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
  /** Sent as JSON. */
  json?: unknown;
  /** Sent as it is, in place of `json`. */
  body?: Blob | string;
  signal?: AbortSignal;
  /** Hears how much of `body` is sent, from 0 to 1. */
  onProgress?: (part: number) => void;
  /** Another session than the one of this page. */
  token?: string;
};

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
    readonly code?: string,
    readonly field?: string,
    readonly requestId?: string
  ) {
    super(message);
    this.name = "ApiError";
  }
}

/** What to tell the person about a failure. */
export function describe(error: unknown): string {
  if (error instanceof ApiError) return error.message;
  // `fetch` throws a `TypeError` when no answer comes.
  if (error instanceof TypeError) return "The server cannot be reached.";
  return error instanceof Error ? error.message : "Something went wrong.";
}

/** What a proxy means when the server behind it is down or still starting. */
const NO_ANSWER = [502, 503, 504];

const withoutAnswer = (status: number) =>
  NO_ANSWER.includes(status)
    ? "The server is not answering. Try again in a moment."
    : `Request failed with status ${status}`;

async function readError(response: Response): Promise<ApiError> {
  const requestId = response.headers.get(REQUEST_ID_HEADER) ?? undefined;
  const parsed = errorResponseSchema.safeParse(await response.json().catch(() => undefined));
  const message = parsed.success ? parsed.data.error : withoutAnswer(response.status);
  return new ApiError(message, response.status, parsed.data?.code, parsed.data?.field, requestId);
}

/** `fetch` cannot tell how much of a file is sent. */
function sendFile(
  url: string,
  { method, headers, body }: { method: string; headers: Headers; body: Blob },
  onProgress: (part: number) => void
): Promise<Response> {
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest();
    request.open(method, url);
    headers.forEach((value, name) => {
      request.setRequestHeader(name, value);
    });
    request.upload.onprogress = ({ loaded, total }) => onProgress(total ? loaded / total : 0);
    request.onload = () => {
      const { status, responseText } = request;
      const id = request.getResponseHeader(REQUEST_ID_HEADER);
      resolve(
        new Response(responseText, { status, headers: id ? { [REQUEST_ID_HEADER]: id } : {} })
      );
    };
    request.onerror = () => reject(new TypeError("No answer"));
    request.send(body);
  });
}

/** Sends a request and answers the raw response of a success. */
export async function send(path: string, options: RequestOptions = {}): Promise<Response> {
  const headers = new Headers();
  const token = options.token ?? getToken();
  if (token) headers.set("Authorization", `Bearer ${token}`);
  if (options.json !== undefined) headers.set("Content-Type", "application/json");
  const url = `${API_URL}${path}`;
  const { method = "GET", body, onProgress } = options;
  const response =
    onProgress && body instanceof Blob
      ? await sendFile(url, { method, headers, body }, onProgress)
      : await fetch(url, {
          method,
          headers,
          body: options.json === undefined ? body : JSON.stringify(options.json),
          signal: options.signal,
        });
  if (response.ok) return response;

  const error = await readError(response);
  // The session ended. A wrong password has a code of its own.
  if (error.status === 401 && error.code === "UNAUTHORIZED" && token === getToken()) {
    endPageSession();
  }
  log("warn", "web.api.request.failed", {
    // The query stays out: it can carry what people search for, and tokens.
    path: path.split("?")[0],
    status: error.status,
    code: error.code,
    requestId: error.requestId,
  });
  throw error;
}

export async function apiFetch<T>(
  path: string,
  schema: ResponseSchema<T>,
  options?: RequestOptions
): Promise<T> {
  const response = await send(path, options);
  return schema.parse(await response.json());
}

/** `path` with the values that are set as its query. */
export function withQuery(
  path: string,
  values: Record<string, string | number | null | undefined>
): string {
  const query = new URLSearchParams();
  for (const [name, value] of Object.entries(values)) {
    if (value !== undefined && value !== null && value !== "") query.set(name, String(value));
  }
  const text = query.toString();
  return text ? `${path}?${text}` : path;
}
