import type { AccessTokenScope } from "@rsauth/contracts";
import { useQuery } from "@tanstack/react-query";
import { createAccessToken, deleteAccessToken, fetchAccessTokens } from "@web/auth/account";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Choice } from "@web/components/Form/Choice";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Field } from "@web/components/Form/Field";
import { Switch } from "@web/components/Form/Switch";
import { Loaded } from "@web/components/Suspense/Loaded";
import { API_URL } from "@web/config";
import { day } from "@web/format";
import { useMutate } from "@web/hooks/useMutate";
import { type FC, useState } from "react";

const DAYS = { 30: "30 Days", 90: "90 Days", 365: "1 Year" };

/** Access tokens: an assistant signs in with one over MCP. */
export const TokensPanel: FC = () => {
  const tokens = useQuery({ queryKey: ["tokens"], queryFn: fetchAccessTokens });
  const remove = useMutate(deleteAccessToken, ["tokens"]);
  const [creating, setCreating] = useState(false);
  return (
    <Panel
      title="Assistants"
      about="An assistant that speaks MCP finds music and manages playlists with a token of yours."
    >
      <CopyLink label="MCP Address" link={mcpAddress()} />
      <div className="my-3">
        <Loaded of={tokens}>
          <ul>
            {tokens.data?.map((token) => (
              <li key={token.id} className="setting-row">
                <div>
                  <p className="font-semibold">{token.name}</p>
                  <p className="text-xs text-muted">
                    {token.scopes.includes("write") ? "Reads and Changes" : "Only Reads"} · Until{" "}
                    {day(token.expiresAt)} ·{" "}
                    {token.lastUsedAt ? `Last used ${day(token.lastUsedAt)}` : "Never used"}
                  </p>
                </div>
                <Button variant="danger" onClick={() => remove.mutate(token.id)}>
                  Remove
                </Button>
              </li>
            ))}
          </ul>
        </Loaded>
      </div>
      <Button onClick={() => setCreating(true)}>Create Token</Button>
      {creating && <TokenDialog onClose={() => setCreating(false)} />}
    </Panel>
  );
};

function mcpAddress(): string {
  return `${API_URL || window.location.origin}/mcp`;
}

const TokenDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const [name, setName] = useState("");
  const [canWrite, setCanWrite] = useState(false);
  const [days, setDays] = useState<`${keyof typeof DAYS}`>("90");
  const create = useMutate(() => {
    const scopes: AccessTokenScope[] = canWrite ? ["read", "write"] : ["read"];
    return createAccessToken(name, scopes, Number(days));
  }, ["tokens"]);

  if (create.data) {
    const { token } = create.data;
    return (
      <Dialog title="Your Token" onClose={onClose}>
        <div className="flex flex-col gap-3">
          <CopyLink label="Token" link={token} />
          <CopyLink
            label="Command for Claude Code"
            link={`claude mcp add --transport http homebeats ${mcpAddress()} --header "Authorization: Bearer ${token}"`}
          />
          <p className="text-muted">
            The token is shown only now. Whoever has it can use your account.
          </p>
        </div>
      </Dialog>
    );
  }
  return (
    <Dialog title="Create Token" onClose={onClose}>
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          create.mutate(undefined);
        }}
      >
        <Field
          label="Name"
          required
          maxLength={64}
          placeholder="Claude"
          value={name}
          onChange={(event) => setName(event.currentTarget.value)}
        />
        <Switch
          label="Allow Changes"
          hint="Playlists, tags, and lyrics, as far as you may change them"
          checked={canWrite}
          onChange={setCanWrite}
        />
        <p className="field-label">Works For</p>
        <Choice label="Works for" options={DAYS} value={days} onChange={setDays} />
        <div className="mt-2 flex justify-end">
          <Button type="submit" variant="primary" disabled={create.isPending}>
            Create Token
          </Button>
        </div>
      </form>
    </Dialog>
  );
};
