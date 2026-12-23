import { Panel } from "@web/components/Account/Panel";
import { Choice, Setting } from "@web/components/Form/Choice";
import { Switch } from "@web/components/Form/Switch";
import { TAB_PLACES } from "@web/components/Shell/tabs";
import { ACCENTS, setPreferences, type TabName, usePreferences } from "@web/preferences";
import { type FC, type PointerEvent, useRef } from "react";
import { LuEqual } from "react-icons/lu";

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
    <Panel title="General">
      <Setting label="Theme">
        <Choice
          label="Theme"
          options={THEMES}
          value={preferences.theme}
          onChange={(theme) => setPreferences({ theme })}
        />
      </Setting>
      <Setting label="Player Background" hint="A Flat Colour Taken From the Cover, No Gradients">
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
              className={`size-7 rounded-full border border-line outline-offset-2 outline-accent-strong aria-pressed:outline-2 ${SWATCHES[accent]}`}
              onClick={() => setPreferences({ accent })}
            />
          ))}
        </fieldset>
      </Setting>
      <Setting label="Open On" hint="Homebeats Has No Home Page. Pick the Tab It Opens On.">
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
      <Switch
        label="Gapless Playback"
        checked={preferences.gapless}
        onChange={(gapless) => setPreferences({ gapless })}
      />
    </Panel>
  );
};

const TabSettings: FC = () => {
  const { tabs, hiddenTabs } = usePreferences();
  const list = useRef<HTMLOListElement>(null);
  const dragged = useRef<TabName>(undefined);

  const move = (name: TabName, to: number) => {
    if (to < 0 || to >= tabs.length || tabs[to] === name) return;
    const next = tabs.filter((other) => other !== name);
    next.splice(to, 0, name);
    setPreferences({ tabs: next });
  };
  const toggle = (name: TabName) =>
    setPreferences({
      hiddenTabs: hiddenTabs.includes(name)
        ? hiddenTabs.filter((hidden) => hidden !== name)
        : [...hiddenTabs, name],
    });
  /** The tab goes to the place under the mouse or the finger. */
  const drag = ({ clientX, clientY }: PointerEvent) => {
    if (!dragged.current) return;
    const place = [...(list.current?.children ?? [])].findIndex((item) => {
      const { left, right, top, bottom } = item.getBoundingClientRect();
      return clientX > left && clientX < right && clientY > top && clientY < bottom;
    });
    move(dragged.current, place);
  };

  return (
    <div className="border-b border-line py-3">
      Tabs
      <p className="text-xs text-muted">
        Drag to Reorder. Tap to Hide.
        <span className="sr-only"> The arrow keys move a tab too.</span>
      </p>
      <ol ref={list} className="mt-2.5 flex flex-wrap gap-2">
        {tabs.map((name, index) => {
          const { label, icon } = TAB_PLACES[name];
          return (
            <li key={name} className="chip gap-0 p-0">
              <span
                className="cursor-grab touch-none self-stretch pt-2 pl-3 pointer-coarse:pt-3"
                aria-hidden
                onPointerDown={(event) => {
                  dragged.current = name;
                  event.currentTarget.setPointerCapture(event.pointerId);
                }}
                onPointerMove={drag}
                onPointerUp={() => {
                  dragged.current = undefined;
                }}
                onPointerCancel={() => {
                  dragged.current = undefined;
                }}
              >
                <LuEqual className="text-base text-muted" />
              </span>
              <button
                type="button"
                className="flex min-h-[inherit] items-center gap-1.5 rounded-full pr-3 pl-1.5 aria-[pressed=false]:line-through aria-[pressed=false]:opacity-45"
                aria-pressed={!hiddenTabs.includes(name)}
                onClick={() => toggle(name)}
                onKeyDown={({ key }) => {
                  if (key === "ArrowLeft") move(name, index - 1);
                  if (key === "ArrowRight") move(name, index + 1);
                }}
              >
                {icon}
                {label}
              </button>
            </li>
          );
        })}
      </ol>
    </div>
  );
};
