// The server's side of the history and the vault, for tests: versions, keys, and what it refuses.

import type { SaveChapterRequest } from "@homebeats/contracts";
import type { Change, Disable, Header, NewVault, RetiredKey, Rotation, Slot } from "@rsauth/vault";

type Chapter = { version: string; kid: string; sealed: string };
type Failure = { request: number; when: "request" | "response" };

const TIME = "2026-01-01T00:00:00Z";
const answer = (data: unknown) => Response.json({ data });
const list = (items: unknown[]) => Response.json({ items, total: items.length });
const refuse = (status: number, code: string) => Response.json({ error: code, code }, { status });
const nothing = () => new Response(null, { status: 204 });

function stamp({ scheme, kid, verifier, seal, slots }: Omit<Header, "epoch">, epoch: number) {
  const stamped = slots.map((slot) => ({
    createdAt: TIME,
    updatedAt: TIME,
    stale: false,
    ...slot,
  }));
  return { scheme, kid, verifier, seal, epoch, createdAt: TIME, updatedAt: TIME, slots: stamped };
}

type Retired = RetiredKey & { retiredAt: string };
type Saved = {
  header: ReturnType<typeof stamp> | null;
  epoch: number;
  retired: Retired[];
  chapters: [string, Chapter][];
};

export function fakeServer() {
  const chapters = new Map<string, Chapter>();
  const retired: Retired[] = [];
  let header: ReturnType<typeof stamp> | null = null;
  let epoch = 0;
  let requests = 0;
  let failure: Failure | null = null;
  let after: { path: RegExp; work: () => void } | null = null;
  let hook: ((method: string, path: string) => Promise<void>) | null = null;
  const refused: unknown[] = [];
  let refusal: { method: string; path: RegExp } | null = null;

  function setHeader(next: Omit<Header, "epoch"> | null, at: number) {
    epoch = at;
    header = next && stamp(next, at);
    return header ? answer(header) : nothing();
  }

  function retire(body: Rotation | Disable, next?: Rotation) {
    if (!header) return;
    const link = next && { nextKid: next.kid, wrap: next.retiredWrap };
    const { kid, epoch } = header;
    retired.push({ kid, epoch, seal: body.retiredSeal, retiredAt: TIME, ...link });
  }

  function changeSlots(current: NonNullable<typeof header>, change: Change) {
    const {
      add = [],
      replace = [],
      remove = [],
      seal,
    } = change as Change & {
      add?: Slot[];
      replace?: Slot[];
    };
    const gone = [...remove, ...replace.map(({ id }) => id)];
    const kept = current.slots.filter(({ id }) => !gone.includes(id));
    return setHeader({ ...current, seal, slots: [...kept, ...replace, ...add] }, epoch + 1);
  }

  function changeVault(method: string, path: string, body: unknown) {
    if (path === "/api/auth/vault" && method === "POST") {
      if (header) return refuse(409, "VAULT_EXISTS");
      const made = body as NewVault;
      return setHeader(made, made.epoch);
    }
    if (!header || (body as Disable).epoch !== header.epoch) return refuse(409, "VAULT_CONFLICT");
    if (method === "PATCH") return changeSlots(header, body as Change);
    const next = path.endsWith("/rotate") ? (body as Rotation) : undefined;
    retire(body as Disable, next);
    return setHeader(next ?? null, header.epoch + 1);
  }

  function readVault(path: string) {
    if (path.endsWith("/next")) return answer({ epoch: epoch + 1 });
    if (path.endsWith("/retired")) return list(retired);
    if (path.endsWith("/disable")) return header ? nothing() : refuse(404, "VAULT_MISSING");
    return header ? answer(header) : refuse(404, "VAULT_MISSING");
  }

  function save(id: string, { replaces, kid, sealed }: SaveChapterRequest) {
    if (!header) return refuse(422, "ENCRYPTION_OFF");
    if (kid !== header.kid) return refuse(422, "ENCRYPTION_KEY_REPLACED");
    if ((chapters.get(id)?.version ?? null) !== replaces) return refuse(422, "HISTORY_CONFLICT");
    const version = crypto.randomUUID();
    chapters.set(id, { version, kid, sealed });
    return answer({ id, version, kid });
  }

  function history(method: string, path: string, query: URLSearchParams, body: unknown) {
    const id = path.split("/")[4];
    if (!id) return list([...chapters].map(([id, { version, kid }]) => ({ id, version, kid })));
    if (method === "PUT") return save(id, body as SaveChapterRequest);
    const chapter = chapters.get(id);
    if (method === "GET") return chapter ? answer({ id, ...chapter }) : refuse(404, "NOT_FOUND");
    if (chapter?.version !== query.get("version")) return refuse(422, "HISTORY_CONFLICT");
    chapters.delete(id);
    return nothing();
  }

  /** Undoes what the answer says was done. */
  function pretend(path: string) {
    if (!after?.path.test(path)) return;
    after.work();
    after = null;
  }

  function respond(method: string, path: string, query: URLSearchParams, body: unknown) {
    if (refusal?.method === method && refusal.path.test(path)) {
      refused.push(body);
      return refuse(409, "VAULT_IN_USE");
    }
    if (path.startsWith("/api/v1/history")) return history(method, path, query, body);
    return method === "GET" ? readVault(path) : changeVault(method, path, body);
  }

  async function handle(url: string, { method = "GET", body }: RequestInit = {}) {
    const { pathname, searchParams } = new URL(url, "http://localhost");
    requests += 1;
    // Once the connection is gone, it stays gone.
    const lost = failure !== null && requests >= failure.request;
    if (lost && (failure?.when === "request" || requests > (failure?.request ?? 0))) {
      throw new TypeError("Failed to fetch");
    }
    const json = body ? JSON.parse(String(body)) : undefined;
    await hook?.(method, pathname);
    const response = respond(method, pathname, searchParams, json);
    if (lost) throw new TypeError("Failed to fetch");
    if (method !== "GET") pretend(pathname);
    return response;
  }

  return {
    chapters,
    /** The bodies of what `refuse` refused. */
    refused,
    get kid() {
      return header?.kid;
    },
    get requests() {
      return requests;
    },
    fetch: ((url, options) => handle(String(url), options)) as typeof fetch,
    failAt(request: number, when: Failure["when"]) {
      requests = 0;
      failure = { request, when };
    },
    recover() {
      failure = null;
    },
    /** Does `work` once, just before the server answers a request like this one. */
    before(method: string, path: RegExp, work: () => Promise<unknown>) {
      hook = async (asked, at) => {
        if (asked !== method || !path.test(at)) return;
        hook = null;
        await work();
      };
    },
    /** Does `work` once, after a change like this one. */
    afterwards(path: RegExp, work: () => void) {
      after = { path, work };
    },
    /** Refuses every request like this one. */
    refuse(method: string, path: RegExp) {
      refusal = { method, path };
    },
    /** What the server has now, for `restore`. */
    save: () => ({ header, epoch, retired: [...retired], chapters: [...chapters] }),
    restore(saved: Saved) {
      ({ header, epoch } = saved);
      retired.splice(0, retired.length, ...saved.retired);
      chapters.clear();
      for (const [id, chapter] of saved.chapters) chapters.set(id, chapter);
    },
    /** Hides the vault, and shows `end` as the proof that its owner ended it. */
    showEnd(end: Disable) {
      retire(end);
      header = null;
    },
    /** Pretends that nobody ever had a vault. */
    denyVault() {
      header = null;
      retired.length = 0;
    },
  };
}
