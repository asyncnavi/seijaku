/** Names and descriptions. The sound itself is defined in `crates/engine`. */
export type Category = "Deep Work" | "Debugging" | "Reading" | "Creative Coding";

export interface PresetInfo {
  readonly id: string;
  readonly name: string;
  readonly category: Category;
  readonly description: string;
}

export const CATEGORIES: readonly Category[] = ["Deep Work", "Debugging", "Reading", "Creative Coding"];

export const PRESETS: readonly PresetInfo[] = [
  { id: "midnight-kernel", name: "Midnight Kernel", category: "Deep Work", description: "Dark noise with a slow, low drone" },
  { id: "undertow", name: "Undertow", category: "Deep Work", description: "A deep, moving current with no notes" },
  { id: "long-horizon", name: "Long Horizon", category: "Deep Work", description: "Slow, wide chords that change one note at a time" },
  { id: "tape-loom", name: "Tape Loom", category: "Deep Work", description: "Warm, worn synth chords" },
  { id: "steady-state", name: "Steady State", category: "Debugging", description: "Unchanging, dark noise" },
  { id: "idle-loop", name: "Idle Loop", category: "Debugging", description: "A soft, slow pulse over quiet noise" },
  { id: "cold-aisle", name: "Cold Aisle", category: "Debugging", description: "Server room air and a faint hum" },
  { id: "watchpoint", name: "Watchpoint", category: "Debugging", description: "One still chord with shifting balance" },
  { id: "quiet-stacks", name: "Quiet Stacks", category: "Reading", description: "Soft, dark room tone" },
  { id: "rain-on-slate", name: "Rain on Slate", category: "Reading", description: "Steady rain on a roof" },
  { id: "paper-lantern", name: "Paper Lantern", category: "Reading", description: "One warm chord that swells and settles" },
  { id: "long-grass", name: "Long Grass", category: "Reading", description: "Gentle wind across a field" },
  { id: "side-project", name: "Side Project", category: "Creative Coding", description: "Relaxed keys, bass and brushes" },
  { id: "hot-reload", name: "Hot Reload", category: "Creative Coding", description: "A quick, bright synth pattern" },
  { id: "paper-prototype", name: "Paper Prototype", category: "Creative Coding", description: "Two interlocking mallet patterns" },
  { id: "open-canvas", name: "Open Canvas", category: "Creative Coding", description: "Scattered bells over slow chords" },
];
