import { expect, test } from "@rstest/core";
import { fetchMe } from "@web/auth/account";
import { getToken, startSession } from "@web/auth/token";

function answerAs(username: string) {
  const time = "2026-01-01T00:00:00Z";
  const data = {
    id: "0190a5a0-0000-7000-8000-000000000001",
    username,
    displayName: username,
    role: "user",
    disabled: false,
    pending: false,
    createdAt: time,
    updatedAt: time,
  };
  globalThis.fetch = async () => Response.json({ data });
}

test("a session ends when the server answers for somebody else", async () => {
  startSession("token", " Alice ");
  answerAs("alice");
  expect((await fetchMe()).username).toBe("alice");

  answerAs("bob");
  await expect(fetchMe()).rejects.toThrow("another account");
  expect(getToken()).toBeNull();
});
