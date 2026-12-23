import type { UserResponse } from "@rsauth/contracts";
import { isAdministrator, useUser } from "@web/auth/session";
import { AccountPanel } from "@web/components/Account/AccountPanel";
import { GeneralPanel } from "@web/components/Account/GeneralPanel";
import { LibraryPanel } from "@web/components/Account/LibraryPanel";
import { PeoplePanel } from "@web/components/Account/PeoplePanel";
import { PlayersPanel } from "@web/components/Account/PlayersPanel";
import { SessionsPanel } from "@web/components/Account/SessionsPanel";
import { SharesPanel } from "@web/components/Account/SharesPanel";
import { TokensPanel } from "@web/components/Account/TokensPanel";
import { DownloadsPanel } from "@web/components/Device/DownloadsPanel";
import { HistoryPanel } from "@web/components/History/HistoryPanel";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { DEVICE_URL } from "@web/config";
import path from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { Navigate, NavLink, useParams } from "react-router-dom";

type Section = { name: string; label: string; content: (user: UserResponse) => ReactNode };

const SECTIONS: Section[] = [
  { name: "general", label: "General", content: () => <GeneralPanel /> },
  { name: "library", label: "Library Folders", content: () => <LibraryPanel /> },
  ...(DEVICE_URL === undefined
    ? []
    : [{ name: "downloads", label: "Offline Downloads", content: () => <DownloadsPanel /> }]),
  {
    name: "devices",
    label: "Devices and Subsonic",
    content: () => (
      <>
        <SessionsPanel />
        <PlayersPanel />
      </>
    ),
  },
  { name: "history", label: "History", content: () => <HistoryPanel /> },
  { name: "links", label: "Shared Links", content: () => <SharesPanel /> },
  { name: "assistants", label: "Assistants", content: () => <TokensPanel /> },
  { name: "account", label: "Account", content: (user) => <AccountPanel user={user} /> },
];
const PEOPLE: Section = {
  name: "people",
  label: "People",
  content: (user) => <PeoplePanel self={user} />,
};

const SettingsPage: FC = () => {
  const user = useUser();
  const { section } = useParams();
  const sections = isAdministrator(user) ? [...SECTIONS, PEOPLE] : SECTIONS;
  const open = sections.find(({ name }) => name === section);
  if (!open) return <Navigate to={path.settings("general")} replace />;
  return (
    <div className="flex flex-col gap-x-7 gap-y-5 @3xl:flex-row">
      <PageTitle page={`Settings, ${open.label}`} />
      <div className="@3xl:w-54 @3xl:shrink-0">
        <h1 className="page-heading mb-3">Settings</h1>
        <nav
          aria-label="Settings"
          className="flex gap-1 overflow-x-auto font-semibold @3xl:flex-col"
        >
          {sections.map(({ name, label }) => (
            <NavLink
              key={name}
              to={path.settings(name)}
              replace
              className="list-row min-h-9.5 px-3 whitespace-nowrap"
            >
              {label}
            </NavLink>
          ))}
        </nav>
      </div>
      <div className="min-w-0 max-w-160 flex-1 @3xl:pt-0.5">{open.content(user)}</div>
    </div>
  );
};

export default SettingsPage;
