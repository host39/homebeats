import "@web/components/Suspense/loading.css";

/** Height of each bar, and how far into its movement it starts, so no two move together. */
const BARS = [
  { height: 30, start: 0.2 },
  { height: 52, start: 0.9 },
  { height: 70, start: 0.5 },
  { height: 44, start: 1.4 },
  { height: 60, start: 0.1 },
  { height: 36, start: 1.7 },
  { height: 24, start: 0.7 },
];

/** The bars of a song that plays. */
export function AppLoading({ label = "Opening Homebeats" }: { label?: string }) {
  return (
    <div role="status" className="app-loading">
      <svg aria-hidden="true" className="app-loading-art" viewBox="0 0 120 80">
        {BARS.map(({ height, start }, index) => (
          <rect
            key={start}
            className="art-accent art-bar"
            x={14 + index * 14}
            y={40 - height / 2}
            width={8}
            height={height}
            rx={4}
            style={{ animationDelay: `${-start}s` }}
          />
        ))}
      </svg>
      {label}
    </div>
  );
}
