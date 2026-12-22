import { Panel } from "@web/components/Account/Panel";
import { Choice, Setting } from "@web/components/Form/Choice";
import { Switch } from "@web/components/Form/Switch";
import { TAB_PLACES } from "@web/components/Shell/tabs";
import { useReorder } from "@web/hooks/useReorder";
import { ACCENTS, setPreferences, type TabName, usePreferences } from "@web/preferences";
import type { FC } from "react";
import { LuArrowLeft, LuArrowRight, LuEye, LuEyeOff } from "react-icons/lu";

const THEMES = { light: "Light", dark: "Dark", system: "System" };
const BACKGROUNDS = { tint: "Tint From Album Art", plain: "Plain" };
const FONTS = { serif: "Serif", sans: "Sans" };
/** The light form of each accent colour, for its button. */
const SWATCHES: Record<(typeof ACCENTS)[number], string> = {
  ember: "bg-[#e07a5f]",
  blue: "bg-[#3f6a88]",
  green: "bg-[#477359]",
  ink: "bg-[#23303a]",
  plum: "bg-[#7d5a78]",
};
const NAMES = Object.fromEntries(
  Object.entries(TAB_PLACES).map(([name, { label }]) => [name, label])
) as Record<TabName, string>;

/** How the app looks on this device. */
export const GeneralPanel: FC = () => {
  const preferences = usePreferences();
  return (
    <Panel title="General" about="These settings stay on this device.">
      <Setting label="Theme">
        <Choice
          label="Theme"
          options={THEMES}
          value={preferences.theme}
          onChange={(theme) => setPreferences({ theme })}
        />
      </Setting>
      <Setting label="Player Background" hint="A flat colour taken from the cover">
        <Choice
          label="Player Background"
          options={BACKGROUNDS}
          value={preferences.tint ? "tint" : "plain"}
          onChange={(value) => setPreferences({ tint: value === "tint" })}
        />
      </Setting>
      <Setting label="Accent Colour">
        <fieldset aria-label="Accent Colour" className="flex gap-3">
          {ACCENTS.map((accent) => (
            <button
              key={accent}
              type="button"
              aria-label={accent}
              title={accent}
              aria-pressed={preferences.accent === accent}
              className={`size-7 rounded-full border border-line outline-offset-2 outline-fg aria-pressed:outline-2 ${SWATCHES[accent]}`}
              onClick={() => setPreferences({ accent })}
            />
          ))}
        </fieldset>
      </Setting>
      <Setting label="Open On" hint="There is no home page. Pick the tab the app opens on.">
        <Choice
          label="Open On"
          options={NAMES}
          value={preferences.openOn}
          onChange={(openOn) => setPreferences({ openOn })}
        />
      </Setting>
      <TabSettings />
      <Setting label="Lyrics Font">
        <Choice
          label="Lyrics Font"
          options={FONTS}
          value={preferences.lyricsFont}
          onChange={(lyricsFont) => setPreferences({ lyricsFont })}
        />
      </Setting>
      <Switch
        label="Keep Screen On While Lyrics Show"
        checked={preferences.keepAwake}
        onChange={(keepAwake) => setPreferences({ keepAwake })}
      />
    </Panel>
  );
};

const TabSettings: FC = () => {
  const { tabs, hiddenTabs } = usePreferences();
  const move = (from: number, to: number) => {
    const next = [...tabs];
    const [moved] = next.splice(from, 1);
    if (moved) next.splice(to, 0, moved);
    setPreferences({ tabs: next });
  };
  const reorder = useReorder(move);
  const toggle = (name: TabName) =>
    setPreferences({
      hiddenTabs: hiddenTabs.includes(name)
        ? hiddenTabs.filter((hidden) => hidden !== name)
        : [...hiddenTabs, name],
    });
  return (
    <Setting label="Tabs" hint="Drag them or use the arrows. The eye hides a tab.">
      <ol className="flex flex-wrap gap-2">
        {tabs.map((name, index) => {
          const { label, icon } = TAB_PLACES[name];
          const hidden = hiddenTabs.includes(name);
          return (
            <li key={name} className="chip gap-1 px-1 pointer-fine:cursor-grab" {...reorder(index)}>
              <button
                type="button"
                className="p-1.5 disabled:opacity-30"
                aria-label={`Move ${label} Left`}
                disabled={index === 0}
                onClick={() => move(index, index - 1)}
              >
                <LuArrowLeft />
              </button>
              <span className={`flex items-center gap-1.5 ${hidden ? "opacity-45" : ""}`}>
                {icon}
                {label}
              </span>
              <button
                type="button"
                className="p-1.5"
                aria-label={hidden ? `Show ${label}` : `Hide ${label}`}
                onClick={() => toggle(name)}
              >
                {hidden ? <LuEyeOff /> : <LuEye />}
              </button>
              <button
                type="button"
                className="p-1.5 disabled:opacity-30"
                aria-label={`Move ${label} Right`}
                disabled={index === tabs.length - 1}
                onClick={() => move(index, index + 1)}
              >
                <LuArrowRight />
              </button>
            </li>
          );
        })}
      </ol>
    </Setting>
  );
};
