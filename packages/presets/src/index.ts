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
];
