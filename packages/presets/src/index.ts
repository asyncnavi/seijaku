/** Names and descriptions. The sound itself is defined in `crates/engine`. */
export type Category = "Deep Work" | "Debugging" | "Reading" | "Creative Coding";

export interface PresetInfo {
  readonly id: string;
  readonly name: string;
  readonly category: Category;
  readonly description: string;
  /** How many the engine has, including the first. */
  readonly variations: number;
}

/** The fifth mode. It has no preset, because the engine does not run. */
export const SILENCE = { category: "Silence", name: "/dev/null", description: "The sound of absolutely nothing." } as const;

export const CATEGORIES: readonly Category[] = ["Deep Work", "Debugging", "Reading", "Creative Coding"];

export const PRESETS: readonly PresetInfo[] = [
  { id: "midnight-kernel", name: "Midnight Kernel", category: "Deep Work", description: "Dark textures and a slow, grounding drone.", variations: 3 },
  { id: "undertow", name: "Undertow", category: "Deep Work", description: "A deep, gently shifting current.", variations: 1 },
  { id: "long-horizon", name: "Long Horizon", category: "Deep Work", description: "Wide, slowly evolving chords.", variations: 1 },
  { id: "tape-loom", name: "Tape Loom", category: "Deep Work", description: "Warm synths with a worn, analog feel.", variations: 3 },
  { id: "steady-state", name: "Steady State", category: "Debugging", description: "Dark, uninterrupted background noise.", variations: 1 },
  { id: "idle-loop", name: "Idle Loop", category: "Debugging", description: "A gentle pulse beneath quiet textures.", variations: 3 },
  { id: "cold-aisle", name: "Cold Aisle", category: "Debugging", description: "The familiar hum of a server room.", variations: 1 },
  { id: "watchpoint", name: "Watchpoint", category: "Debugging", description: "A single chord, subtly shifting in balance.", variations: 1 },
  { id: "quiet-stacks", name: "Quiet Stacks", category: "Reading", description: "The stillness of an empty library.", variations: 1 },
  { id: "rain-on-slate", name: "Rain on Slate", category: "Reading", description: "Steady rainfall against a rooftop.", variations: 3 },
  { id: "paper-lantern", name: "Paper Lantern", category: "Reading", description: "A warm chord that slowly blooms and fades.", variations: 1 },
  { id: "long-grass", name: "Long Grass", category: "Reading", description: "A soft breeze across an open field.", variations: 3 },
  { id: "side-project", name: "Side Project", category: "Creative Coding", description: "Laid-back keys, bass and brushed percussion.", variations: 3 },
  { id: "hot-reload", name: "Hot Reload", category: "Creative Coding", description: "Bright synths with a playful pulse.", variations: 3 },
  { id: "paper-prototype", name: "Paper Prototype", category: "Creative Coding", description: "Two interwoven mallet patterns.", variations: 3 },
  { id: "open-canvas", name: "Open Canvas", category: "Creative Coding", description: "Scattered bells over slowly evolving chords.", variations: 1 },
];
