import icon from "@web/assets/images/icon.svg";
import { useUser } from "@web/auth/session";
import { Menu } from "@web/components/Menu/Menu";
import { openDialog } from "@web/components/Shell/openDialogs";
import { SearchBox } from "@web/components/Shell/SearchBox";
import { TAB_PLACES } from "@web/components/Shell/tabs";
import { leave } from "@web/history/useHistory";
import { useServer } from "@web/hooks/useDevice";
import { usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuCircleHelp, LuHistory, LuLogOut, LuPlus, LuSearch, LuSettings } from "react-icons/lu";
import { NavLink } from "react-router-dom";

const TAB_CLASSES = "tab h-13 min-w-0 flex-1 px-1 lg:h-14 lg:flex-none lg:px-3";

const Avatar: FC<{ name: string }> = ({ name }) => (
  <span
    aria-hidden
    className="flex size-8 shrink-0 items-center justify-center rounded-full bg-[#3f6a88] text-[13px] font-semibold text-white"
  >
    {name.slice(0, 1).toUpperCase()}
  </span>
);

/** The tabs, which are icons on a phone, the search, and the menu. */
export const TopBar: FC = () => {
  const user = useUser();
  const server = useServer();
  const { tabs, hiddenTabs } = usePreferences();
  return (
    <header className="flex h-13 shrink-0 items-center border-b border-line bg-surface pr-1 lg:h-14 lg:pr-3 lg:pl-4">
      <NavLink
        to={path.home}
        aria-label="Homebeats"
        className="mr-4 hidden items-center gap-2.5 text-lg font-semibold lg:flex"
      >
        <img src={icon} alt="" className="size-8" />
        <span className="hidden min-[1400px]:block">Homebeats</span>
      </NavLink>
      <nav aria-label="Main" className="flex min-w-0 flex-1 lg:flex-none">
        {tabs
          .filter((name) => !hiddenTabs.includes(name))
          .map((name) => {
            const { to, label, icon: picture } = TAB_PLACES[name];
            return (
              <NavLink key={name} to={to} aria-label={label} title={label} className={TAB_CLASSES}>
                <span className="text-xl">{picture}</span>
                <span className="hidden truncate lg:block">{label}</span>
              </NavLink>
            );
          })}
        <NavLink to={path.search} aria-label="Search" className={`${TAB_CLASSES} xl:hidden`}>
          <LuSearch className="text-xl" />
        </NavLink>
      </nav>
      <div className="ml-auto hidden pl-3 xl:block">
        <SearchBox />
      </div>
      <div className="ml-auto flex items-center gap-2 xl:ml-3.5">
        <span className="hidden items-center gap-2 font-semibold xl:flex">
          <Avatar name={user.displayName} />
          <span className="max-w-32 truncate">{user.displayName}</span>
        </span>
        <Menu
          label="More Options"
          header={
            <div className="mb-2 flex items-center gap-2.5 border-b border-line px-3 pt-1 pb-3">
              <Avatar name={user.displayName} />
              <span className="min-w-0">
                <b className="block truncate">{user.displayName}</b>
                <span className="block truncate text-xs text-muted">
                  {server.replace(/^https?:\/\//, "")}
                </span>
              </span>
            </div>
          }
          items={[
            { label: "Add Music", icon: <LuPlus />, action: () => openDialog({ name: "add" }) },
            { label: "History", icon: <LuHistory />, action: path.history },
            { label: "Settings", icon: <LuSettings />, action: path.settings("general") },
            {
              label: "Keyboard Shortcuts",
              icon: <LuCircleHelp />,
              action: () => openDialog({ name: "shortcuts" }),
            },
            {
              label: "Sign Out",
              icon: <LuLogOut />,
              action: () => void leave().catch(() => undefined),
            },
          ]}
        />
      </div>
    </header>
  );
};
