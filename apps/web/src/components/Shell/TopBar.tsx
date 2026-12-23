import icon from "@web/assets/images/icon.svg";
import { useUser } from "@web/auth/session";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { openDialog } from "@web/components/Shell/openDialogs";
import { SearchBox } from "@web/components/Shell/SearchBox";
import { TAB_PLACES } from "@web/components/Shell/tabs";
import { DEVICE_URL } from "@web/config";
import { leave } from "@web/history/useHistory";
import { useServer } from "@web/hooks/useDevice";
import { usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import type { FC } from "react";
import {
  LuCircleArrowDown,
  LuCircleHelp,
  LuLogOut,
  LuMusic,
  LuSearch,
  LuSettings,
} from "react-icons/lu";
import { NavLink, useLocation } from "react-router-dom";

const TAB_CLASSES =
  "tab h-14.5 min-w-0 flex-1 text-2xl lg:h-13.5 lg:text-xl xl:h-15.5 xl:flex-none xl:px-3.5";
const BAR_CLASSES =
  "flex shrink-0 items-center border-b border-line pr-1 lg:max-xl:bg-canvas xl:bg-surface xl:pr-3 xl:pl-6";

const Avatar: FC<{ name: string; className?: string }> = ({ name, className }) => (
  <span
    aria-hidden
    className={`flex size-7.5 shrink-0 items-center justify-center rounded-full bg-[#3f6a88] text-[13px] font-semibold text-white ${className ?? ""}`}
  >
    {name.slice(0, 1).toUpperCase()}
  </span>
);

/** The tabs, which are icons on a phone, the search, and the menu. */
export const TopBar: FC = () => {
  const user = useUser();
  const server = useServer();
  const { tabs, hiddenTabs } = usePreferences();
  const { pathname } = useLocation();
  const isPlaying = pathname === path.playing;
  // On a phone the screen of an album has a bar of its own.
  const hasOwnBar = pathname.startsWith(path.album(""));
  const downloads: MenuItem[] = [
    { label: "Offline Downloads", icon: <LuCircleArrowDown />, action: path.settings("downloads") },
  ];
  return (
    <header
      className={`${BAR_CLASSES} ${isPlaying ? "max-lg:border-tint-line max-lg:bg-tint" : "bg-surface"} ${hasOwnBar ? "max-lg:hidden" : ""}`}
    >
      <NavLink
        to={path.home}
        aria-label="Homebeats"
        className="mr-4 hidden items-center gap-2.5 font-brand text-[21px] font-semibold xl:flex"
      >
        <img src={icon} alt="" className="size-8" />
        <span className="hidden min-[1400px]:block">Homebeats</span>
      </NavLink>
      <nav aria-label="Main" className="flex min-w-0 flex-1 xl:flex-none">
        {tabs
          .filter((name) => !hiddenTabs.includes(name))
          .map((name) => {
            const { to, label, icon: picture, large } = TAB_PLACES[name];
            return (
              <NavLink
                key={name}
                to={to}
                aria-label={label}
                title={label}
                className={`${TAB_CLASSES} ${large ? "max-xl:hidden" : ""}`}
              >
                {picture}
                <span className="hidden truncate text-[13px] lg:block">{label}</span>
              </NavLink>
            );
          })}
        <NavLink to={path.search} aria-label="Search" className={`${TAB_CLASSES} xl:hidden`}>
          <LuSearch />
          <span className="hidden truncate text-[13px] lg:block">Search</span>
        </NavLink>
      </nav>
      <div className="ml-auto hidden pl-3 xl:block">
        <SearchBox />
      </div>
      <div className="ml-auto flex items-center gap-2 xl:ml-4.5">
        <span className="hidden items-center gap-2 font-semibold xl:flex">
          <Avatar name={user.displayName} />
          <span className="max-w-32 truncate">{user.displayName}</span>
        </span>
        <Menu
          label="More Options"
          header={
            <div className="mb-2 flex items-center gap-3 border-b border-line px-3 pt-1 pb-4 max-sm:-mx-1 sm:pb-3">
              <Avatar name={user.displayName} className="max-sm:size-11 max-sm:text-base" />
              <span className="min-w-0">
                <b className="block truncate font-semibold max-sm:text-base">{user.displayName}</b>
                <span className="block truncate text-xs text-muted max-sm:text-sm">
                  {server.replace(/^https?:\/\//, "")}
                </span>
              </span>
            </div>
          }
          items={[
            { label: "Songs", icon: <LuMusic />, action: path.songs, className: "xl:hidden" },
            { label: "Settings", icon: <LuSettings />, action: path.settings("general") },
            ...(DEVICE_URL ? downloads : []),
            {
              label: "Help and Shortcuts",
              icon: <LuCircleHelp />,
              action: () => openDialog({ name: "shortcuts" }),
            },
            {
              label: "Sign Out",
              icon: <LuLogOut />,
              action: () => void leave().catch(() => undefined),
              apart: true,
            },
          ]}
        />
      </div>
    </header>
  );
};
