import type { FC, ReactNode } from "react";

type ChoiceProps<T extends string> = {
  label: string;
  options: Record<T, string>;
  value: T;
  onChange: (value: T) => void;
};

/** A few options as chips, of which one is chosen. */
export function Choice<T extends string>({ label, options, value, onChange }: ChoiceProps<T>) {
  return (
    <fieldset aria-label={label} className="flex flex-wrap gap-2">
      {Object.entries<string>(options).map(([name, text]) => (
        <button
          key={name}
          type="button"
          className="chip"
          aria-pressed={name === value}
          onClick={() => onChange(name as T)}
        >
          {text}
        </button>
      ))}
    </fieldset>
  );
}

type SettingProps = { label: string; hint?: string; children: ReactNode };

/** A line of the settings: the name on the left, the control on the right. */
export const Setting: FC<SettingProps> = ({ label, hint, children }) => (
  <div className="setting-row">
    <div>
      {label}
      {hint && <p className="text-xs text-muted">{hint}</p>}
    </div>
    {children}
  </div>
);
