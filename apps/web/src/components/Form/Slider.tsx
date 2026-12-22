import type { CSSProperties, FC } from "react";

type SliderProps = {
  label: string;
  value: number;
  min?: number;
  max: number;
  step: number;
  /** The value in words, for screen readers. */
  text: string;
  onChange: (value: number) => void;
  className?: string;
};

export const Slider: FC<SliderProps> = ({
  label,
  text,
  value,
  min = 0,
  max,
  onChange,
  className,
  ...rest
}) => (
  <input
    type="range"
    aria-label={label}
    aria-valuetext={text}
    value={value}
    min={min}
    max={max}
    onChange={(event) => onChange(event.currentTarget.valueAsNumber)}
    style={{ "--at": `${((value - min) / (max - min)) * 100}%` } as CSSProperties}
    className={`slider ${className ?? ""}`}
    {...rest}
  />
);
