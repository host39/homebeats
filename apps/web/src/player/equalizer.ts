// Five bands on the Web Audio API. The audio only runs through it once someone turns it on,
// because browsers may stop such a graph in the background.

export const BANDS = [60, 230, 910, 3600, 14000] as const;
/** The most a band can be raised or lowered, in decibels. */
export const MAX_GAIN = 12;

/** What the boost adds, in decibels, before a limiter keeps loud passages from clipping. */
const BOOST_GAIN = 6;

export type Equalizer = {
  on: boolean;
  gains: number[];
  /** Makes quiet music louder. Works without the bands too. */
  boost: boolean;
};

export const FLAT: Equalizer = { on: false, gains: BANDS.map(() => 0), boost: false };

type Graph = {
  context: AudioContext;
  input: GainNode;
  filters: BiquadFilterNode[];
  limiter: DynamicsCompressorNode;
};

let graph: Graph | undefined;

function build(players: HTMLAudioElement[]): Graph {
  const context = new AudioContext();
  const input = context.createGain();
  const filters = BANDS.map((frequency, index) => {
    const filter = context.createBiquadFilter();
    filter.type = index === 0 ? "lowshelf" : index === BANDS.length - 1 ? "highshelf" : "peaking";
    filter.frequency.value = frequency;
    return filter;
  });
  const limiter = context.createDynamicsCompressor();
  limiter.threshold.value = -BOOST_GAIN;
  limiter.knee.value = 0;
  for (const player of players) context.createMediaElementSource(player).connect(input);
  let last: AudioNode = input;
  for (const node of [...filters, limiter, context.destination]) {
    last.connect(node);
    last = node;
  }
  return { context, input, filters, limiter };
}

export function applyEqualizer(players: HTMLAudioElement[], equalizer: Equalizer): void {
  const { on, boost } = equalizer;
  if (!on && !boost && !graph) return;
  graph ??= build(players);
  const gains = on ? equalizer.gains : BANDS.map(() => 0);
  // Lowers everything by the largest raise, so loud passages do not clip.
  const input = (boost ? BOOST_GAIN : 0) - Math.max(0, ...gains);
  graph.input.gain.value = 10 ** (input / 20);
  // At a ratio of one the limiter changes nothing.
  graph.limiter.ratio.value = boost ? 20 : 1;
  graph.filters.forEach((filter, index) => {
    filter.gain.value = gains[index] ?? 0;
  });
  void graph.context.resume();
}

/** Browsers suspend the graph until the person does something. */
export function wakeEqualizer(): void {
  void graph?.context.resume();
}
