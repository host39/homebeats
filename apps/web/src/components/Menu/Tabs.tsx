type TabsProps<T extends string> = {
  tabs: Record<T, string>;
  value: T;
  onChange: (tab: T) => void;
};

/** The tabs of a dialog. */
export function Tabs<T extends string>({ tabs, value, onChange }: TabsProps<T>) {
  return (
    <div role="tablist" className="mb-4 flex border-b border-line">
      {Object.entries<string>(tabs).map(([name, label]) => (
        <button
          key={name}
          type="button"
          role="tab"
          className="tab h-10 flex-1"
          aria-selected={name === value}
          onClick={() => onChange(name as T)}
        >
          {label}
        </button>
      ))}
    </div>
  );
}
