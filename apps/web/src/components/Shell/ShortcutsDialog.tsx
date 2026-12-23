import { Dialog } from "@web/components/Dialog/Dialog";
import type { FC } from "react";

const GROUPS: { name: string; keys: [string, string[]][] }[] = [
  {
    name: "Playback",
    keys: [
      ["Play or Pause", ["Space"]],
      ["Next Song", ["Shift", "N"]],
      ["Previous Song", ["Shift", "P"]],
      ["Seek 10 Seconds", ["Left", "Right"]],
    ],
  },
  {
    name: "Go To",
    keys: [
      ["Now Playing", ["G", "P"]],
      ["Queue", ["G", "Q"]],
      ["Playlists", ["G", "L"]],
      ["Albums", ["G", "A"]],
      ["Artists", ["G", "R"]],
      ["Folders", ["G", "F"]],
      ["Songs", ["G", "S"]],
    ],
  },
  {
    name: "General",
    keys: [
      ["Search", ["Ctrl", "K"]],
      ["Show Lyrics", ["L"]],
      ["Keyboard Shortcuts", ["Shift", "?"]],
    ],
  },
  {
    name: "Songs",
    keys: [
      ["Add to Queue", ["Q"]],
      ["Add to Playlist", ["Shift", "L"]],
      ["Edit Tags", ["E"]],
      ["Favourite", ["F"]],
    ],
  },
];

export const ShortcutsDialog: FC<{ onClose: () => void }> = ({ onClose }) => (
  <Dialog title="Keyboard Shortcuts" onClose={onClose} width="large">
    <div className="gap-8 sm:columns-2">
      {GROUPS.map(({ name, keys }) => (
        <section key={name} className="mb-5 break-inside-avoid">
          <h3 className="mb-1 text-xs font-semibold text-muted">{name}</h3>
          <dl>
            {keys.map(([label, caps]) => (
              <div
                key={label}
                className="flex min-h-9 items-center justify-between border-b border-line"
              >
                <dt>{label}</dt>
                <dd className="flex gap-1">
                  {caps.map((cap) => (
                    <kbd key={cap} className="key-cap">
                      {cap}
                    </kbd>
                  ))}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      ))}
    </div>
  </Dialog>
);
