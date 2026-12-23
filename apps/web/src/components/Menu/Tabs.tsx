import type { ReactNode } from "react";

type TabsProps<T extends string> = {
  tabs: Record<T, { label: string; icon: ReactNode }>;
  value: T;
  onChange: (tab: T) => void;
};

/** The tabs of a dialog. */
export function Tabs<T extends string>({ tabs, value, onChange }: TabsProps<T>) {
  return (
    <div role="tablist" className="-mt-2 mb-3 flex border-b border-line max-sm:-mx-5 max-sm:mb-5">
      {Object.entries<{ label: string; icon: ReactNode }>(tabs).map(([name, { label, icon }]) => (
        <button
          key={name}
          type="button"
          role="tab"
          className="tab h-11 px-2.5 max-sm:flex-1 max-sm:text-sm"
          aria-selected={name === value}
          onClick={() => onChange(name as T)}
        >
          {icon}
          {label}
        </button>
      ))}
    </div>
  );
}

type PillsProps<T extends string> = {
  options: Record<T, string>;
  value: T;
  onChange: (value: T) => void;
};

/** Two or three ways to do something, side by side. */
export function Pills<T extends string>({ options, value, onChange }: PillsProps<T>) {
  return (
    <div role="tablist" className="flex gap-2">
      {Object.entries<string>(options).map(([name, label]) => (
        <button
          key={name}
          type="button"
          role="tab"
          className="pill"
          aria-selected={name === value}
          onClick={() => onChange(name as T)}
        >
          {label}
        </button>
      ))}
    </div>
  );
}
