import { Slider } from "@web/components/Form/Slider";
import { Switch } from "@web/components/Form/Switch";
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
  const { on, gains } = usePlayer((state) => state.equalizer);
  return (
    <>
      <Switch
        label="Equalizer"
        hint="Applies on This Device Only"
        checked={on}
        onChange={(next) => setEqualizer({ on: next, gains })}
      />
      <div className="my-3 flex gap-1.5">
        {Object.entries(PRESETS).map(([preset, values]) => (
          <button
            key={preset}
            type="button"
            className="chip"
            aria-pressed={on && values.every((value, index) => value === gains[index])}
            onClick={() => setEqualizer({ on: true, gains: values })}
          >
            {preset}
          </button>
        ))}
      </div>
      <div className="flex justify-between">
        {BANDS.map((frequency, index) => {
          const gain = gains[index] ?? 0;
          return (
            <div key={frequency} className="flex w-12 flex-col items-center gap-1 text-xs">
              <span className="text-muted tabular-nums">{gain > 0 ? `+${gain}` : gain}</span>
              <Slider
                label={`${name(frequency)} hertz`}
                text={`${gain} decibels`}
                value={gain}
                min={-MAX_GAIN}
                max={MAX_GAIN}
                step={1}
                onChange={(value) => setEqualizer({ on: true, gains: gains.with(index, value) })}
                className="upright h-28"
              />
              <span className="font-medium">{name(frequency)}</span>
            </div>
          );
        })}
      </div>
    </>
  );
};
