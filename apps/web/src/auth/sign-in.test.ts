import { bindToServer } from "@rsauth/contracts";
import { beforeAll, expect, test } from "@rstest/core";
import * as opaque from "@serenity-kit/opaque";
import { changePassword, signIn, signOut } from "@web/auth/account";

const SERVER = "https://music.example.com";
const PASSWORD = "a long password one";
const TIME = "2026-01-01T00:00:00Z";

type Body = Record<string, string | undefined>;
let sent: { path: string; body: Body }[];

/** The password sign-in of RSAuth for one account, which refuses what is made for another server. */
function serve(origin: string) {
  const setup = opaque.server.createSetup();
  const [client, server] = [opaque.client, opaque.server];
  const { clientRegistrationState, registrationRequest } = client.startRegistration({
    password: PASSWORD,
  });
  const { registrationResponse } = server.createRegistrationResponse({
    serverSetup: setup,
    userIdentifier: "alice",
    registrationRequest,
  });
  const { registrationRecord } = client.finishRegistration({
    clientRegistrationState,
    registrationResponse,
    password: PASSWORD,
  });
  let state = "";

  function start(startLoginRequest = "") {
    const started = server.startLogin({
      serverSetup: setup,
      userIdentifier: "alice",
      registrationRecord,
      startLoginRequest,
    });
    state = started.serverLoginState;
    return started.loginResponse;
  }

  async function proves({ credentialFinalization = "", serverProof }: Body) {
    const { sessionKey } = server.finishLogin({
      finishLoginRequest: credentialFinalization,
      serverLoginState: state,
    });
    return serverProof === (await bindToServer(origin, sessionKey));
  }

  async function answer(path: string, body: Body): Promise<Response> {
    const step = path.split("/opaque/")[1];
    if (step?.endsWith("/start")) {
      const credentialResponse = start(body.credentialRequest);
      const tokens = { login: "login", change: "change", expiresAt: TIME };
      return Response.json({ data: { ...tokens, credentialResponse, registrationResponse } });
    }
    if (!step) return new Response(null, { status: 204 });
    if (!(await proves(body))) {
      return Response.json(
        { error: "Invalid username or password.", code: "INVALID_CREDENTIALS" },
        { status: 401 }
      );
    }
    if (step === "password/finish") return Response.json({ data: { passkeysEnded: 0 } });
    const user = {
      id: "0190a5a0-0000-7000-8000-000000000001",
      username: "Alice",
      displayName: "Alice",
      role: "user",
      disabled: false,
      pending: false,
      createdAt: TIME,
      updatedAt: TIME,
    };
    const session = { token: "token", expiresAt: TIME, user, device: "known-here" };
    return Response.json({ data: session });
  }

  sent = [];
  globalThis.fetch = async (url, options) => {
    const path = String(url);
    const body: Body = options?.body ? JSON.parse(String(options.body)) : {};
    sent.push({ path, body });
    return answer(path, body);
  };
}

beforeAll(async () => {
  Object.assign(globalThis, { location: { origin: SERVER } });
  await opaque.ready;
});

const starts = () => sent.filter(({ path }) => path.endsWith("/start"));

test("a sign-in works at the server that it was made for, and nowhere else", async () => {
  // This server passes everything on to another one.
  serve("https://other.example.com");
  await expect(signIn("alice", PASSWORD)).rejects.toThrow("Invalid username");
  serve(SERVER);
  await signIn("alice", PASSWORD);
});

test("the device stays known after signing out, for each person", async () => {
  serve(SERVER);
  await signIn(" ALICE", PASSWORD);
  await signOut();
  await signIn("alice", PASSWORD);
  await changePassword(PASSWORD, "a long password two");
  await signIn("bob", PASSWORD).catch(() => undefined);
  const devices = starts().map(({ body }) => body.device);
  expect(devices.slice(1)).toEqual(["known-here", "known-here", undefined]);
});
