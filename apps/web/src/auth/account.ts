// Sign-in with rsauth. Passwords go through OPAQUE, so the server never sees one.

import {
  type AccessTokenScope,
  accessTokenListBodySchema,
  authRoutes,
  bindToServer,
  createdAccessTokenBodySchema,
  enrollmentBodySchema,
  mfaChallengeBodySchema,
  newPasswordSchema,
  opaqueEnrollStartBodySchema,
  opaqueLoginStartBodySchema,
  opaquePasswordStartBodySchema,
  opaqueRegisterStartBodySchema,
  sessionListBodySchema,
  setupStatusBodySchema,
  signInBodySchema,
  type UserRole,
  userBodySchema,
  userListBodySchema,
} from "@rsauth/contracts";
import * as opaque from "@serenity-kit/opaque";
import { apiFetch, send } from "@web/api/client";
import { keepExportKey } from "@web/auth/exportKeys";
import { deviceToken, keepDeviceToken, serverAddress } from "@web/auth/server";
import { endPageSession, getUsername, startSession, toUsername } from "@web/auth/token";
import { log } from "@web/logging";

const post = (json: unknown) => ({ method: "POST" as const, json });
const route = (path: string) => `/api${path}`;

/** A sign-in that still needs a code from an authenticator app, or a recovery code. */
export type Challenge = { username: string; challenge: string };

export async function fetchSetup() {
  return (await apiFetch(route(authRoutes.setup), setupStatusBodySchema)).data;
}

/**
 * What this device keeps belongs to the typed name. A server that answers for somebody else could
 * mix up two people.
 */
function checkPerson(username: string, user: { username: string }): void {
  if (toUsername(user.username) !== toUsername(username)) {
    throw new Error("The server answered for another account. Nothing was changed.");
  }
}

export async function fetchMe() {
  const { data } = await apiFetch(route(authRoutes.me), userBodySchema);
  try {
    checkPerson(getUsername() ?? "", data);
  } catch (error) {
    endPageSession();
    throw error;
  }
  return data;
}

/** Only this side can check a new password: the server never sees it. */
function checkPassword(password: string): void {
  const checked = newPasswordSchema.safeParse(password);
  if (!checked.success) throw new Error(checked.error.issues[0]?.message ?? "Choose another one.");
}

type Login = { exportKey: string } & (
  | { challenge: string }
  | { challenge?: undefined; token: string; rekey: string | null | undefined }
);

/** Proves the password, which starts a session or leads to the challenge of the second step. */
async function logIn(username: string, password: string): Promise<Login> {
  await opaque.ready;
  const server = await serverAddress();
  const { clientLoginState, startLoginRequest } = opaque.client.startLogin({ password });
  const started = await apiFetch(
    route(authRoutes.opaqueLoginStart),
    opaqueLoginStartBodySchema,
    post({
      username,
      credentialRequest: startLoginRequest,
      device: deviceToken(server, username),
    })
  );
  const loginResponse = started.data.credentialResponse;
  const login = opaque.client.finishLogin({ clientLoginState, loginResponse, password });
  if (!login) throw new Error("The username or the password is wrong.");
  const response = await send(
    route(authRoutes.opaqueLoginFinish),
    post({
      login: started.data.login,
      credentialFinalization: login.finishLoginRequest,
      serverProof: await bindToServer(server, login.sessionKey),
    })
  );
  const { exportKey } = login;
  const body: unknown = await response.json();
  if (response.status === 202) {
    const { data } = mfaChallengeBodySchema.parse(body);
    if (data.status !== "mfa_required") {
      throw new Error("This account must set up two-factor sign-in, which this app cannot do yet.");
    }
    keepDeviceToken(server, username, data.device);
    return { exportKey, challenge: data.challenge };
  }
  const { data } = signInBodySchema.parse(body);
  checkPerson(username, data.user);
  keepDeviceToken(server, username, data.device);
  return { exportKey, token: data.token, rekey: data.rekey };
}

/** Signs in, or answers with the challenge of the second step. */
export async function signIn(username: string, password: string): Promise<Challenge | null> {
  const login = await logIn(username, password);
  keepExportKey(login.exportKey);
  if (login.challenge !== undefined) return { username, challenge: login.challenge };
  startSession(login.token, username);
  // The server's sign-in secret was replaced: the same password is registered again under the
  // new one. Signing in worked either way.
  if (login.rekey) {
    await rekey(login.rekey, password).catch(() => log("warn", "web.auth.rekey.failed"));
  }
  return null;
}

async function answerChallenge({ username, challenge }: Challenge, code: string): Promise<string> {
  const options = post({ challenge, code });
  const { data } = await apiFetch(route(authRoutes.mfaVerify), signInBodySchema, options);
  checkPerson(username, data.user);
  return data.token;
}

export async function verifyCode(challenge: Challenge, code: string): Promise<void> {
  startSession(await answerChallenge(challenge, code), challenge.username);
}

/** Ends a session made here. `logout` would also sign out the native app that passes it on. */
async function end(token: string): Promise<void> {
  const options = { token };
  const made = await apiFetch(route(authRoutes.sessions), sessionListBodySchema, options);
  const session = made.items.find(({ current }) => current);
  if (session) await endSession(session.id);
}

/** Checks the password of the signed-in person and keeps what it unlocks. */
export async function confirmPassword(username: string, password: string): Promise<void> {
  // The server counts a sign-in that is not finished as a failed one, so this finishes it.
  const login = await logIn(username, password);
  keepExportKey(login.exportKey);
  if (login.challenge === undefined) await end(login.token);
}

/** The account has two-factor sign-in, and the code is missing. */
export class CodeNeeded extends Error {
  constructor() {
    super("Enter the code from your authenticator app, or a recovery code.");
  }
}

/** Does `work` with a sign-in made for it, for what the server only allows right after one. */
export async function withNewSignIn<T>(
  { username, password, code }: { username: string; password: string; code: string },
  work: (token: string) => Promise<T>
): Promise<T> {
  const login = await logIn(username, password);
  keepExportKey(login.exportKey);
  if (login.challenge !== undefined && !code) throw new CodeNeeded();
  const token =
    login.challenge === undefined
      ? login.token
      : await answerChallenge({ username, challenge: login.challenge }, code);
  try {
    return await work(token);
  } finally {
    await end(token).catch(() => undefined);
  }
}

async function rekey(grant: string, password: string): Promise<void> {
  const { clientRegistrationState, registrationRequest } = opaque.client.startRegistration({
    password,
  });
  const { data } = await apiFetch(
    route(authRoutes.opaqueRekeyStart),
    opaqueRegisterStartBodySchema,
    post({ rekey: grant, registrationRequest })
  );
  const { registrationRecord, exportKey } = opaque.client.finishRegistration({
    clientRegistrationState,
    registrationResponse: data.registrationResponse,
    password,
  });
  const { registration } = data;
  await send(route(authRoutes.opaqueRekeyFinish), post({ registration, registrationRecord }));
  keepExportKey(exportKey);
}

export type NewAccount = {
  username: string;
  password: string;
  /** For the first account, which becomes the administrator. */
  setupToken?: string;
};

export async function register({ username, password, setupToken }: NewAccount): Promise<void> {
  checkPassword(password);
  await opaque.ready;
  const { clientRegistrationState, registrationRequest } = opaque.client.startRegistration({
    password,
  });
  const { data } = await apiFetch(
    route(authRoutes.opaqueRegisterStart),
    opaqueRegisterStartBodySchema,
    post({ username, registrationRequest })
  );
  const { registrationRecord, exportKey } = opaque.client.finishRegistration({
    clientRegistrationState,
    registrationResponse: data.registrationResponse,
    password,
  });
  const finish = {
    registration: data.registration,
    displayName: username,
    setupToken,
    registrationRecord,
  };
  const signedIn = await apiFetch(
    route(authRoutes.opaqueRegisterFinish),
    signInBodySchema,
    post(finish)
  );
  checkPerson(username, signedIn.data.user);
  keepExportKey(exportKey);
  startSession(signedIn.data.token, username);
}

/** Sets the password of an invited account, or of one that was reset. Answers its name. */
export async function enroll(enrollment: string, password: string): Promise<string> {
  checkPassword(password);
  await opaque.ready;
  const { clientRegistrationState, registrationRequest } = opaque.client.startRegistration({
    password,
  });
  const { data } = await apiFetch(
    route(authRoutes.opaqueEnrollStart),
    opaqueEnrollStartBodySchema,
    post({ enrollment, registrationRequest })
  );
  const { registrationRecord } = opaque.client.finishRegistration({
    clientRegistrationState,
    registrationResponse: data.registrationResponse,
    password,
  });
  const { registration } = data;
  await send(route(authRoutes.opaqueEnrollFinish), post({ registration, registrationRecord }));
  return data.username;
}

export async function changePassword(password: string, newPassword: string): Promise<void> {
  checkPassword(newPassword);
  await opaque.ready;
  const server = await serverAddress();
  const { clientLoginState, startLoginRequest } = opaque.client.startLogin({ password });
  const { clientRegistrationState, registrationRequest } = opaque.client.startRegistration({
    password: newPassword,
  });
  const { data } = await apiFetch(
    route(authRoutes.opaquePasswordStart),
    opaquePasswordStartBodySchema,
    post({
      credentialRequest: startLoginRequest,
      registrationRequest,
      device: deviceToken(server, getUsername() ?? ""),
    })
  );
  const loginResponse = data.credentialResponse;
  const login = opaque.client.finishLogin({ clientLoginState, loginResponse, password });
  if (!login) throw new Error("The current password is wrong.");
  const { registrationRecord, exportKey } = opaque.client.finishRegistration({
    clientRegistrationState,
    registrationResponse: data.registrationResponse,
    password: newPassword,
  });
  const finish = {
    change: data.change,
    credentialFinalization: login.finishLoginRequest,
    serverProof: await bindToServer(server, login.sessionKey),
    registrationRecord,
  };
  await send(route(authRoutes.opaquePasswordFinish), post(finish));
  keepExportKey(login.exportKey);
  keepExportKey(exportKey);
}

export async function signOut(): Promise<void> {
  try {
    await send(route(authRoutes.logout), { method: "POST" });
  } finally {
    endPageSession();
  }
}

// Devices, and tokens for assistants.

export async function fetchSessions() {
  return (await apiFetch(route(authRoutes.sessions), sessionListBodySchema)).items;
}

export async function endSession(id: string): Promise<void> {
  await send(route(authRoutes.session(id)), { method: "DELETE" });
}

export async function fetchAccessTokens() {
  return (await apiFetch(route(authRoutes.accessTokens), accessTokenListBodySchema)).items;
}

export async function createAccessToken(name: string, scopes: AccessTokenScope[], days: number) {
  const json = { name, scopes, expiresInDays: days };
  const path = route(authRoutes.accessTokens);
  return (await apiFetch(path, createdAccessTokenBodySchema, post(json))).data;
}

export async function deleteAccessToken(id: string): Promise<void> {
  await send(route(authRoutes.accessToken(id)), { method: "DELETE" });
}

// Accounts, for administrators.

export async function fetchPeople() {
  return (await apiFetch(`${route(authRoutes.users)}?limit=100`, userListBodySchema)).items;
}

/** Creates an account and answers the token of the link that sets its password. */
export async function invite(username: string, role: UserRole): Promise<string> {
  const json = { username, displayName: username, role };
  const { data } = await apiFetch(route(authRoutes.inviteUser), enrollmentBodySchema, post(json));
  return data.enrollment;
}

/** Ends the account's password and sessions, and answers the token of a link for a new one. */
export async function resetPassword(id: string): Promise<string> {
  const options = { method: "POST" as const };
  const path = route(authRoutes.enrollUser(id));
  return (await apiFetch(path, enrollmentBodySchema, options)).data.enrollment;
}

export async function approve(id: string): Promise<void> {
  await send(route(authRoutes.approveUser(id)), { method: "POST" });
}

export async function changePerson(
  id: string,
  json: { role?: UserRole; disabled?: boolean }
): Promise<void> {
  await send(route(authRoutes.user(id)), { method: "PATCH", json });
}

export async function deletePerson(id: string): Promise<void> {
  await send(route(authRoutes.user(id)), { method: "DELETE" });
}
