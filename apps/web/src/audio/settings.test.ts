import "fake-indexeddb/auto";
import { expect, test } from "vitest";
import { loadSettings, parseSettings, type Settings, saveSettings } from "./settings.ts";

const defaults: Settings = { presetId: "a", silent: false, volume: 0.5, seed: [1, 2] };
const ids = ["a", "b"];

test("settings survive a reload", async () => {
  expect(await loadSettings(defaults, ids)).toEqual(defaults);
  const saved: Settings = { presetId: "b", silent: false, volume: 0.25, seed: [4294967295, 0] };
  await saveSettings(saved);
  expect(await loadSettings(defaults, ids)).toEqual(saved);
});

test("silence keeps the soundscape and its seed", async () => {
  const saved: Settings = { presetId: "b", silent: true, volume: 0.25, seed: [3, 4] };
  await saveSettings(saved);
  expect(await loadSettings(defaults, ids)).toEqual(saved);
});

test("silence saved by the first version is understood", () => {
  expect(parseSettings({ presetId: undefined, volume: 0.5, seed: [1, 2] }, defaults, ids)).toEqual({ ...defaults, silent: true });
});

test.each([
  [null, defaults],
  ["text", defaults],
  [{ presetId: "removed", volume: 7, seed: [1] }, defaults],
  [{ presetId: "b", volume: Number.NaN, seed: [-1, 2] }, { ...defaults, presetId: "b" }],
])("damaged data %j falls back field by field", (value, want) => {
  expect(parseSettings(value, defaults, ids)).toEqual(want);
});
