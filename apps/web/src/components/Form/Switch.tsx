import type { FC } from "react";

type SwitchProps = {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
};

/** A setting that is on or off. */
export const Switch: FC<SwitchProps> = ({ label, hint, checked, onChange }) => (
  <label className="setting-row">
    <span>
      {label}
      {hint && <span className="block text-xs text-muted">{hint}</span>}
    </span>
    <input
      type="checkbox"
      role="switch"
      aria-checked={checked}
      className="switch"
      checked={checked}
      onChange={(event) => onChange(event.currentTarget.checked)}
    />
  </label>
);
