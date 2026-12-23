import type { FC, ReactNode } from "react";
import { LuChevronDown } from "react-icons/lu";

type ChipSelectProps = {
  label: string;
  /** Shows before the value. */
  before?: ReactNode;
  options: Record<string, string> | [string, string][];
  value: string;
  onChange: (value: string) => void;
  /** Dark, because it changes what the list shows. */
  on?: boolean;
  className?: string;
};

/** A choice from a list, in the shape of a chip. */
export const ChipSelect: FC<ChipSelectProps> = ({
  label,
  before,
  options,
  value,
  onChange,
  on,
  className = "",
}) => (
  <label className={`chip relative gap-1 p-0 ${className}`} data-on={on || undefined}>
    {before && <span className="pointer-events-none pl-3">{before}</span>}
    <select
      aria-label={label}
      className={`min-h-[inherit] rounded-full pr-7.5 ${before ? "" : "pl-3"}`}
      value={value}
      onChange={(event) => onChange(event.currentTarget.value)}
    >
      {(Array.isArray(options) ? options : Object.entries(options)).map(([name, text]) => (
        <option key={name} value={name}>
          {text}
        </option>
      ))}
    </select>
    <LuChevronDown className="pointer-events-none absolute right-2.5 size-4" aria-hidden />
  </label>
);
