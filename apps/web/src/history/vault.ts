// The account's key vault, as RSAuth keeps it: the server has the key only wrapped, and this side
// opens it with a password, a passphrase, a recovery key, or a security key. All cryptography is
// in `@rsauth/vault`.

import {
  authRoutes,
  vaultBodySchema,
  vaultNextBodySchema,
  vaultRetiredListBodySchema,
} from "@rsauth/contracts";
import type { Edit, Envelope, Header, Keys, RetiredKey, Secret, Slot } from "@rsauth/vault";
import { ApiError, apiFetch, describe, type RequestOptions, send } from "@web/api/client";
import { exportKeys } from "@web/auth/exportKeys";
import type { Memory } from "@web/history/memory";

/**
 * What the account is on this device. Nothing is sent while it is `locked` or `unproven`, which
 * means that the server reports the end of encryption, which nobody asked for here, or an older
 * vault than this device knows.
 */
export type Status = "off" | "locked" | "unlocked" | "unproven";
type Crypto = typeof import("@rsauth/vault");
/** Where a native app keeps the key between two starts. */
export type KeyStore = {
  read: () => Promise<Keys | null>;
  write: (keys: Keys) => Promise<unknown>;
  remove: () => Promise<unknown>;
};
export type Unlock = { passphrase: string } | { recovery: string } | { securityKey: true };

/** Names the format of a chapter. Chapters sealed with another label never open. */
const LABEL = "homebeats/history/v2";
const KIND = "chapter";
const route = (path: string) => `/api${path}`;

const tampered = () =>
  new Error(
    "The encryption settings on the server do not match this device. Nothing was sent. Contact your administrator."
  );

let module: Promise<Crypto> | undefined;

/** The module is large, so it loads only for accounts that use encryption. */
export function loadCrypto(): Promise<Crypto> {
  module ??= import("@rsauth/vault")
    .then(async (crypto) => {
      await crypto.loadVault();
      return crypto;
    })
    .catch((error: unknown) => {
      module = undefined;
      throw error;
    });
  return module;
}

/** A passphrase holds the page for about a second, so it shows first that it is working. */
const painted = () => new Promise((resolve) => setTimeout(resolve, 50));

const securityKey = (options: PublicKeyCredentialRequestOptionsJSON) =>
  navigator.credentials.get({
    publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options),
  });

export type Vault = ReturnType<typeof createVault>;

/**
 * Without a `store` the key stays in memory, so a reload asks to unlock again. The page itself only
 * remembers what exposes a server that answers with an older vault.
 */
export function createVault(
  account: { id: string; username: string },
  memory: Memory,
  store?: KeyStore
) {
  let crypto: Crypto | undefined;
  let status: Status = "off";
  let header: Header | null = null;
  let keys: Keys | null = null;
  /** Sent to the server without an answer yet, so the vault may already use it. */
  let pending: Keys | null = null;
  /** The person is turning encryption off here. Never stored, so that a restart ends it too. */
  let isEnding = false;
  let retired: RetiredKey[] = [];
  /** What the server answered last, also when it is not believed. */
  let offered: Header | null = null;
  /** The keys that open chapters, by their ids: the current one, and those it just replaced. */
  const known = new Map<string, Keys>();
  /** What the `store` has. `undefined` until it was asked. */
  let stored: Keys | null | undefined;
  /** The export key that the password slot was last wrapped with. */
  let wrappedWith: Uint8Array | undefined;

  const seen = () => memory.get().epoch;
  const loaded = async () => {
    crypto ??= await loadCrypto();
    return crypto;
  };
  function unlocked() {
    if (!crypto || !keys || !header || status !== "unlocked") {
      throw new Error("Unlock your history first.");
    }
    return { crypto, keys, header };
  }
  const post = (path: string, json: unknown, options?: RequestOptions) =>
    send(route(path), { method: "POST", json, ...options });

  async function fetchHeader(): Promise<Header | null> {
    try {
      return (await apiFetch(route(authRoutes.vault), vaultBodySchema)).data;
    } catch (error) {
      // Also a server that turned the vault off for everybody.
      if (error instanceof ApiError && error.status === 404) return null;
      throw error;
    }
  }

  /** Walks back from the current key to the one that every chapter once had. */
  function collectKeys(from: Crypto, current: Keys) {
    const { settled } = memory.get();
    let key = current;
    for (;;) {
      const kid = from.keyId(key);
      if (known.has(kid) && key !== current) return;
      known.set(kid, key);
      if (kid === settled) return;
      const previous = retired.find((entry) => entry.nextKid === kid && entry.wrap);
      if (!previous) return;
      key = from.openRetired(key, previous);
    }
  }

  function accept(from: Crypto, vault: Header, opened: Keys) {
    keys = opened;
    header = vault;
    status = "unlocked";
    memory.saw(vault.epoch);
    collectKeys(from, opened);
  }

  /** Opens the password slot with what the sign-in left. */
  function unlockWithPassword(from: Crypto, vault: Header) {
    const slot = from.findPasswordSlot(vault);
    if (!slot) return;
    for (const exportKey of exportKeys()) {
      try {
        accept(from, vault, from.open(vault, slot.id, { kind: "password", exportKey }, seen()));
        wrappedWith = exportKey;
        return;
      } catch (error) {
        if (!from.isVaultError(error, "StalePassword")) throw error;
      }
    }
  }

  /** After the password changed, its slot opens with the old one only. */
  async function renewPassword() {
    const [exportKey] = exportKeys();
    if (status !== "unlocked" || !exportKey || exportKey === wrappedWith) return;
    const { crypto, keys, header } = unlocked();
    const slot = crypto.findPasswordSlot(header);
    if (!slot) return;
    await change({ replace: [crypto.passwordSlot(keys, slot.id, slot.label, exportKey)] });
    wrappedWith = exportKey;
  }

  /** Keys only end when the vault changes, so an unchanged one needs no request. */
  async function followRetired(from: Crypto, next: Header | null) {
    if (next?.kid === header?.kid && (!keys || from.keyId(keys) === next?.kid)) return;
    const path = route(authRoutes.vaultRetired);
    retired = (await apiFetch(path, vaultRetiredListBodySchema)).items;
  }

  function judge(from: Crypto, next: Header | null): Status {
    const { epoch, isOn } = memory.get();
    try {
      // An account that was only seen locked has no checked epoch yet.
      const seen = isOn ? Math.max(epoch, 1) : epoch;
      const standing = from.standing(keys, seen, next, retired, isEnding);
      // A server can show an end that it once refused, so the person confirms it.
      return standing === "ended" ? "unproven" : standing;
    } catch (error) {
      if (from.isVaultError(error, "Unproven") || from.isVaultError(error, "Rollback")) {
        return "unproven";
      }
      throw tampered();
    }
  }

  /** Takes the key that the last start of the app left. */
  async function recall() {
    if (!store || stored !== undefined) return;
    stored = await store.read();
    keys ??= stored;
  }

  /** Keeps the key for the next start. */
  async function keep() {
    if (!store || status !== "unlocked" || !keys || keys === stored) return;
    await store.write(keys);
    stored = keys;
  }

  async function read() {
    await recall();
    const next = await fetchHeader();
    offered = next;
    if (!next && !keys && !pending && !memory.get().isOn) {
      header = null;
      status = "off";
      return;
    }
    await compare(await loaded(), next);
  }

  /** Believes `next` as far as the keys and the memory of this device confirm it. */
  async function compare(from: Crypto, next: Header | null) {
    // It still opens what other devices sent before encryption ended.
    if (keys) known.set(from.keyId(keys), keys);
    if (pending && next && from.keyId(pending) === next.kid) keys = pending;
    await followRetired(from, next);
    status = judge(from, next);
    if (status === "unproven") return;
    header = next;
    if (next) memory.set({ isOn: true });
    if (next && keys && status === "unlocked") accept(from, next, keys);
    else if (next) {
      keys = null;
      unlockWithPassword(from, next);
    }
  }

  async function change(edit: Edit) {
    const { crypto, keys, header } = unlocked();
    const json = crypto.change(keys, header, edit, seen()).change;
    await send(route(authRoutes.vault), { method: "PATCH", json });
    memory.saw(header.epoch + 1);
    await read();
  }

  /** The slots of a new key. Only the ways to unlock given here open it. */
  function newSlots(from: Crypto, key: Keys, recovery: string, password: boolean): Slot[] {
    const slots = [from.recoverySlot(key, from.newSlotId(), "Recovery Key", recovery)];
    if (password) slots.push(passwordSlot(from, key));
    return slots;
  }

  function passwordSlot(from: Crypto, key: Keys): Slot {
    const [exportKey] = exportKeys();
    if (!exportKey) throw new Error("Enter your password first.");
    wrappedWith = exportKey;
    return from.passwordSlot(key, from.newSlotId(), "Sign-In Password", exportKey);
  }

  async function dropKeys() {
    await store?.remove();
    stored = null;
    keys = null;
    pending = null;
    header = null;
    known.clear();
    status = "off";
  }

  return {
    /** Asks the server what the vault is now, and unlocks it when the password can. */
    async follow(): Promise<void> {
      await read();
      // The other ways to unlock still work without it, and the next look tries again.
      await renewPassword().catch(() => undefined);
      await keep();
    },
    get status() {
      return status;
    },
    get slots(): Slot[] {
      return header?.slots ?? [];
    },
    /** The id of the key that new chapters carry. */
    get kid(): string | null {
      return status === "unlocked" ? (header?.kid ?? null) : null;
    },
    /** Every chapter has the current key now, so nothing with an earlier one is accepted again. */
    settle(): void {
      const { crypto, keys } = unlocked();
      const kid = crypto.keyId(keys);
      known.clear();
      known.set(kid, keys);
      memory.set({ settled: kid });
    },
    newId: () => unlocked().crypto.newSlotId(),
    seal(id: string, content: unknown): Envelope {
      const { crypto, keys } = unlocked();
      return crypto.sealValue(keys, LABEL, KIND, id, content);
    },
    /** Throws for a chapter that was changed, moved, or sealed with a key this device lacks. */
    open(id: string, envelope: Envelope): unknown {
      const key = known.get(envelope.kid);
      if (!crypto || !key) throw new Error("This chapter has an unknown key.");
      return crypto.openValue(key, LABEL, KIND, id, envelope);
    },

    async unlock(way: Unlock) {
      const from = await loaded();
      if (!header) throw new Error("Encryption is off.");
      if ("securityKey" in way) {
        const options = from.securityKeyRequestOptions(location.hostname, header.slots);
        const opened = from.openWithSecurityKey(header, await securityKey(options), seen());
        accept(from, header, opened.keys);
      } else {
        await painted();
        accept(from, header, tryPhrase(from, header, way, seen()));
      }
    },

    /** Creates the vault. The server wants a new sign-in for it, whose `token` this takes. */
    async create(recovery: string, password: boolean, token: string) {
      const from = await loaded();
      const next = await apiFetch(route(authRoutes.vaultNext), vaultNextBodySchema);
      const fresh = from.generateKeys();
      const slots = newSlots(from, fresh, recovery, password);
      const body = from.createVault(fresh, slots, Math.max(next.data.epoch, seen() + 1));
      pending = fresh;
      await post(authRoutes.vault, body, { token });
      memory.set({ epoch: body.epoch, isOn: true });
    },

    /** Replaces the key. */
    async rotate(recovery: string, password: boolean) {
      const { crypto, keys, header } = unlocked();
      const fresh = crypto.generateKeys();
      const slots = newSlots(crypto, fresh, recovery, password);
      const { rotation } = crypto.rotate(fresh, keys, header, slots, seen(), null);
      pending = fresh;
      await post(authRoutes.rotateVault, rotation);
      // A server that goes on with the replaced key is found out now.
      memory.saw(header.epoch + 1);
    },

    /**
     * Turns encryption off, because the person wants it now. `bringHome` moves the history to this
     * device. The end is signed last, because the server can keep a signed one that it refuses.
     */
    async end(bringHome: () => Promise<void>) {
      const { crypto, keys, header } = unlocked();
      const ask = () => send(route(authRoutes.disableVault));
      await ask();
      await bringHome();
      await ask();
      isEnding = true;
      try {
        await post(authRoutes.disableVault, crypto.disable(keys, header, seen()));
        // A server that goes on as before is found out now.
        memory.end(header.epoch + 1);
        await read();
        if (status !== "off") return;
        // Another device may have sent something at the last moment. The key still opens it.
        await bringHome();
        await dropKeys();
      } finally {
        isEnding = false;
      }
    },

    /** The server says that there is no vault. */
    get isGone(): boolean {
      return offered === null;
    },

    /** The person knows why the server answers something else than this device remembers. */
    async believe() {
      // A server that was restored from a backup has an older vault, which starts over here.
      if (offered && offered.epoch < seen()) memory.clear();
      else memory.end(0);
      await dropKeys();
    },

    remove: (id: string) => change({ remove: [id] }),
    async addPassword() {
      const { crypto, keys } = unlocked();
      await change({ insert: [passwordSlot(crypto, keys)] });
    },
    async addPassphrase(passphrase: string) {
      const { crypto, keys } = unlocked();
      await painted();
      const slot = crypto.passphraseSlot(keys, crypto.newSlotId(), "Passphrase", passphrase);
      await change({ insert: [slot] });
    },
    async replaceRecovery(recovery: string) {
      const { crypto, keys, header } = unlocked();
      const slot = crypto.recoverySlot(keys, crypto.newSlotId(), "Recovery Key", recovery);
      const old = header.slots.filter(({ kind }) => kind === "recovery_key").map(({ id }) => id);
      await change({ insert: [slot], remove: old });
    },
    async addSecurityKey(name: string) {
      const { crypto, keys, header } = unlocked();
      const rpId = location.hostname;
      const salt = crypto.newPrfSalt();
      const options = crypto.securityKeyCreationOptions(
        { rpId, rpName: "Homebeats", account: account.id, name: account.username },
        salt,
        header.slots
      );
      const made = crypto.readCreated(
        await navigator.credentials.create({
          publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(
            options as PublicKeyCredentialCreationOptionsJSON
          ),
        })
      );
      const evaluate = async () => {
        const request = crypto.securityKeyEvaluationOptions(rpId, made.credentialId, salt);
        return crypto.readAsserted(await securityKey(request)).output;
      };
      const output = made.output ?? (await evaluate());
      const id = crypto.newSlotId();
      const label = name.trim() || "Security Key";
      const slot = crypto.securityKeySlot(keys, id, label, made.credentialId, salt, output, rpId);
      // Some platforms answer differently later than at creation. Such a key would never unlock.
      crypto.confirmSlot(keys, slot, { kind: "security_key", output: await evaluate() });
      await change({ insert: [slot] });
    },
  };
}

function tryPhrase(
  from: Crypto,
  header: Header,
  way: { passphrase: string } | { recovery: string },
  seen: number
): Keys {
  const secret: Secret =
    "passphrase" in way
      ? { kind: "passphrase", passphrase: way.passphrase }
      : { kind: "recovery_key", recovery: way.recovery };
  for (const { id } of header.slots.filter(({ kind }) => kind === secret.kind)) {
    try {
      return from.open(header, id, secret, seen);
    } catch (error) {
      if (!from.isVaultError(error, "WrongSecret")) throw error;
    }
  }
  throw new Error(
    "passphrase" in way ? "That passphrase is not right." : "That recovery key is not right."
  );
}

const MESSAGES: Record<string, string> = {
  RecoveryTypo: "That recovery key has a typing mistake. Check it and try again.",
  WeakPassphrase: "Use at least 12 characters.",
  WrongSecret: "This security key cannot unlock your history. Try another one.",
  MissingSlot: "This security key cannot unlock your history. Try another one.",
  NoPrf: "This security key or browser cannot unlock encrypted data. Try another one.",
  NotAllowedError: "The security key was not used. Try again.",
  InvalidStateError: "This security key is already added.",
  Seal: tampered().message,
  Rollback: tampered().message,
};

/** Text for the person, for anything that a step of encryption throws. */
export function explain(error: unknown): string {
  return (error instanceof Error && MESSAGES[error.name]) || describe(error);
}

/** Browsers bind a security key to a domain, never to an address such as 127.0.0.1. */
export function securityKeysWork(): boolean {
  const isAddress = /^[\d.]+$|:/.test(location.hostname);
  return (
    !isAddress &&
    typeof PublicKeyCredential !== "undefined" &&
    "parseCreationOptionsFromJSON" in PublicKeyCredential &&
    "parseRequestOptionsFromJSON" in PublicKeyCredential
  );
}
