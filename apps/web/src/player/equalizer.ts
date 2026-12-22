// Five bands on the Web Audio API. The audio only runs through it once someone turns it on,
// because browsers may stop such a graph in the background.

export const BANDS = [60, 230, 910, 3600, 14000] as const;
/** The most a band can be raised or lowered, in decibels. */
export const MAX_GAIN = 12;

export type Equalizer = { on: boolean; gains: number[] };

export const FLAT: Equalizer = { on: false, gains: BANDS.map(() => 0) };

type Graph = { context: AudioContext; input: GainNode; filters: BiquadFilterNode[] };

let graph: Graph | undefined;

function build(audio: HTMLAudioElement): Graph {
  const context = new AudioContext();
  const input = context.createGain();
  const filters = BANDS.map((frequency, index) => {
    const filter = context.createBiquadFilter();
    filter.type = index === 0 ? "lowshelf" : index === BANDS.length - 1 ? "highshelf" : "peaking";
    filter.frequency.value = frequency;
    return filter;
  });
  let last: AudioNode = context.createMediaElementSource(audio);
  for (const node of [input, ...filters]) {
    last.connect(node);
    last = node;
  }
  last.connect(context.destination);
  return { context, input, filters };
}

export function applyEqualizer(audio: HTMLAudioElement, equalizer: Equalizer): void {
  if (!equalizer.on && !graph) return;
  graph ??= build(audio);
  const gains = equalizer.on ? equalizer.gains : BANDS.map(() => 0);
  // Lowers everything by the largest raise, so loud passages do not clip.
  graph.input.gain.value = 10 ** (-Math.max(0, ...gains) / 20);
  graph.filters.forEach((filter, index) => {
    filter.gain.value = gains[index] ?? 0;
  });
  void graph.context.resume();
}

/** Browsers suspend the graph until the person does something. */
export function wakeEqualizer(): void {
  void graph?.context.resume();
}
