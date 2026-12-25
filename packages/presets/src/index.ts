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
];
