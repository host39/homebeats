import { USER_ROLES, type UserResponse, type UserRole } from "@rsauth/contracts";
import { useQuery } from "@tanstack/react-query";
import {
  approve,
  changePerson,
  deletePerson,
  fetchPeople,
  invite,
  resetPassword,
} from "@web/auth/account";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Confirm } from "@web/components/Dialog/Confirm";
import { Dialog } from "@web/components/Dialog/Dialog";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Field } from "@web/components/Form/Field";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { Loaded } from "@web/components/Suspense/Loaded";
import { useServer } from "@web/hooks/useDevice";
import { useMutate } from "@web/hooks/useMutate";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuCheck, LuKeyRound, LuTrash2, LuUserCheck, LuUserX } from "react-icons/lu";

const ROLES: Record<UserRole, string> = {
  administrator: "Administrator",
  manager: "Manager",
  user: "Listener",
};

type Asking = { what: "reset" | "delete"; person: UserResponse };

function state(person: UserResponse): string {
  if (person.pending) return "Waits for approval";
  return person.disabled ? "Disabled" : ROLES[person.role];
}

/** Accounts. Managers may change and delete everyone's music, listeners only their own uploads. */
export const PeoplePanel: FC<{ self: UserResponse }> = ({ self }) => {
  const server = useServer();
  const people = useQuery({ queryKey: ["people"], queryFn: fetchPeople });
  const [inviting, setInviting] = useState(false);
  const [asking, setAsking] = useState<Asking>();
  /** The token of a link that sets a password. It is shown once. */
  const [enrollment, setEnrollment] = useState<string>();
  const change = useMutate(
    ({ id, ...changes }: { id: string; role?: UserRole; disabled?: boolean }) =>
      changePerson(id, changes),
    ["people"]
  );
  const accept = useMutate(approve, ["people"]);
  const remove = useMutate(deletePerson, ["people"]);

  const actions = (person: UserResponse): MenuItem[] => {
    const { id, disabled } = person;
    if (person.pending) {
      return [
        { label: "Approve", icon: <LuCheck />, action: () => accept.mutate(id) },
        {
          label: "Delete",
          icon: <LuTrash2 />,
          action: () => setAsking({ what: "delete", person }),
        },
      ];
    }
    return [
      ...USER_ROLES.filter((role) => role !== person.role).map((role) => ({
        label: `Make ${ROLES[role]}`,
        icon: <LuUserCheck />,
        action: () => change.mutate({ id, role }),
      })),
      {
        label: "New Password Link",
        icon: <LuKeyRound />,
        action: () => setAsking({ what: "reset", person }),
      },
      {
        label: disabled ? "Enable" : "Disable",
        icon: disabled ? <LuUserCheck /> : <LuUserX />,
        action: () => change.mutate({ id, disabled: !disabled }),
      },
      { label: "Delete", icon: <LuTrash2 />, action: () => setAsking({ what: "delete", person }) },
    ];
  };

  return (
    <Panel
      title="People"
      about="Managers change and delete everyone's music. Listeners change only what they uploaded."
    >
      <Loaded of={people}>
        <ul>
          {people.data?.map((person) => (
            <li key={person.id} className="list-row text-sm">
              <span className="min-w-0 flex-1 truncate font-medium">{person.username}</span>
              <span className="text-muted">{state(person)}</span>
              {person.id === self.id ? (
                <span className="w-10 text-center text-xs text-muted">You</span>
              ) : (
                <Menu label={`Actions for ${person.username}`} items={actions(person)} />
              )}
            </li>
          ))}
        </ul>
      </Loaded>
      <Button className="mt-4" onClick={() => setInviting(true)}>
        Invite Someone
      </Button>
      {inviting && (
        <InviteDialog
          onClose={() => setInviting(false)}
          onInvited={(token) => {
            setInviting(false);
            setEnrollment(token);
          }}
        />
      )}
      {enrollment && (
        <Dialog title="Password Link" onClose={() => setEnrollment(undefined)}>
          <CopyLink label="Link" link={`${server}${path.enroll}#${enrollment}`} />
          <p className="mt-3 text-sm text-muted">
            Give it only to this person. It works once, sets the password, and is shown only now.
          </p>
        </Dialog>
      )}
      {asking?.what === "reset" && (
        <Confirm
          title="New Password Link"
          action="Create Link"
          onClose={() => setAsking(undefined)}
          onConfirm={async () => setEnrollment(await resetPassword(asking.person.id))}
        >
          {asking.person.username} is signed out everywhere, and the current password stops working.
        </Confirm>
      )}
      {asking?.what === "delete" && (
        <Confirm
          title="Delete Account"
          action="Delete"
          onClose={() => setAsking(undefined)}
          onConfirm={() => remove.mutateAsync(asking.person.id)}
        >
          The playlists and links of {asking.person.username} are deleted too. The music stays.
        </Confirm>
      )}
    </Panel>
  );
};

type InviteDialogProps = { onClose: () => void; onInvited: (enrollment: string) => void };

const InviteDialog: FC<InviteDialogProps> = ({ onClose, onInvited }) => {
  const [username, setUsername] = useState("");
  const send = useMutate((name: string) => invite(name, "user"), ["people"]);
  return (
    <Dialog title="Invite Someone" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          send.mutate(username, { onSuccess: onInvited });
        }}
      >
        <Field
          label="Username"
          required
          autoCapitalize="none"
          value={username}
          onChange={(event) => setUsername(event.currentTarget.value)}
        />
        <Button type="submit" variant="primary" className="mt-5" disabled={send.isPending}>
          Create Link
        </Button>
      </form>
    </Dialog>
  );
};
