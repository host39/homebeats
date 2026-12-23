import { Slider } from "@web/components/Form/Slider";
import { BANDS, MAX_GAIN } from "@web/player/equalizer";
import { setEqualizer, usePlayer } from "@web/player/player";
import type { FC } from "react";

const PRESETS = {
  Flat: [0, 0, 0, 0, 0],
  Warm: [4, 3, 0, -1, -2],
  Vocal: [-3, 0, 4, 3, 0],
  Bass: [7, 4, 0, 0, 0],
};

function name(frequency: number): string {
  return frequency < 1000 ? String(frequency) : `${frequency / 1000}k`;
}

export const EqualizerView: FC = () => {
  const equalizer = usePlayer((state) => state.equalizer);
  const { on, gains, boost } = equalizer;
  return (
    <>
      <label className="flex items-center justify-between text-base font-bold max-sm:text-xl">
        Equalizer
        <input
          type="checkbox"
          role="switch"
          aria-checked={on}
          className="switch"
          checked={on}
          onChange={(event) => setEqualizer({ ...equalizer, on: event.currentTarget.checked })}
        />
      </label>
      <div className="mt-2.5 mb-4 flex gap-1.5">
        {Object.entries(PRESETS).map(([preset, values]) => (
          <button
            key={preset}
            type="button"
            className="chip"
            aria-pressed={on && values.every((value, index) => value === gains[index])}
            onClick={() => setEqualizer({ ...equalizer, on: true, gains: values })}
          >
            {preset}
          </button>
        ))}
      </div>
      <div className="flex justify-between">
        {BANDS.map((frequency, index) => {
          const gain = gains[index] ?? 0;
          return (
            <div key={frequency} className="flex w-12 flex-col items-center gap-2 text-xs">
              <Slider
                label={`${name(frequency)} hertz`}
                text={`${gain} decibels`}
                value={gain}
                min={-MAX_GAIN}
                max={MAX_GAIN}
                step={1}
                onChange={(value) =>
                  setEqualizer({ ...equalizer, on: true, gains: gains.with(index, value) })
                }
                className="upright h-34 max-sm:h-44"
              />
              <span className="text-muted">{name(frequency)}</span>
            </div>
          );
        })}
      </div>
      <label
        className={`mt-6 flex items-center justify-between text-base ${boost ? "" : "sm:hidden"}`}
      >
        Volume Boost
        <input
          type="checkbox"
          role="switch"
          aria-checked={boost}
          className="switch"
          checked={boost}
          onChange={(event) => setEqualizer({ ...equalizer, boost: event.currentTarget.checked })}
        />
      </label>
      <p className="mt-3 text-xs text-muted max-sm:hidden">Applies on This Device Only</p>
    </>
  );
};
